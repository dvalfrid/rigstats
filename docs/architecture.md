# Architecture

## Contents

- [Overview](#overview)
- [Data Flow](#data-flow)
- [File Structure](#file-structure)
- [Backend Modules](#backend-modules)
- [Dashboard Panels](#dashboard-panels)
- [Diagnostics Export](#diagnostics-export)
- [Resource Budget](#resource-budget)
- [Design Decisions](#design-decisions)

---

## Overview

RIGStats is a Windows-only **egui** desktop app (`src-egui/`) that displays
live hardware telemetry on a secondary portrait or landscape monitor. The UI is rendered
natively via eframe/wgpu — no WebView2, no JavaScript at runtime. The backend
is Rust and uses three data sources: a managed sensor sidecar (GPU/sensor data
via named pipe), sysinfo (CPU/RAM/disk/network), and WMI (hardware metadata at
startup).

The repository is a Cargo workspace with two members:

| Crate | Path | Role |
| --- | --- | --- |
| `rigstats-backend` | `rigstats-backend/` | Shared lib — all backend modules, no framework coupling |
| `rigstats-egui` | `src-egui/` | egui library + two binaries: `rigstats` (main app — panels, tray, settings windows) and `rigstats-wallpaper` (the WorkerW desktop-wallpaper host process). Both embed `dashboard::DashboardRuntime` and render via `dashboard::DashboardView` |

### Layered separation: shared core, swappable shell

The codebase is structured as a **shared telemetry+render core** with a thin,
per-target **application shell** on top:

```
rigstats-sensor.exe   ── Sensor   (separate .NET process, named pipe)
        │
rigstats-backend      ── Backend  (hardware, settings, logging, lhm pipe)
   poll.rs            ── poll_loop (the ~1 Hz telemetry loop)          ← shared
   dashboard.rs       ── DashboardRuntime (telemetry glue) + DashboardView (render core) ← shared
        │
   ┌────┴───────────────────────────┐
rigstats (main.rs)            rigstats-wallpaper (bin/wallpaper.rs)
RigStatsApp shell             WallpaperHost shell
```

Both binaries link the same library, embed the same `DashboardRuntime` (which
owns sparklines, theme, thresholds, textures, and the `drain`/`view` wiring),
and render through the same `DashboardView` driven by the same `poll_loop` —
so the wallpaper host is not a fork of the dashboard, it is the *same*
dashboard with a different shell.

What differs between the two is only the **app shell**, and the difference is
deliberate (not historical):

- **`rigstats` (main)** — interactive: mouse, floating-panel drag/lock, the tray
  menu, the Settings/About/Status/Updater dialogs, live preview, and the
  wallpaper supervisor.
- **`rigstats-wallpaper` (host)** — display-only: no mouse, reads settings from
  disk (~1 Hz), and reparents into the desktop `WorkerW` layer. It also runs
  for a screen panel in the desktop background (#737), with or without the
  dashboard.

A **separate process is mandatory**, not a convenience: a WorkerW child window is
destroyed when Explorer restarts, which must never be allowed to take the main
app down with it. So the two shells cannot be collapsed into one process; the
boundary is a correctness requirement (see *Desktop wallpaper mode* below).

The telemetry→renderer glue that was previously duplicated across both shells
(sparklines, theme, thresholds, textures, `drain()`, `view()`, settings
mapping) now lives in a single `DashboardRuntime` struct (issue #135). Each
shell embeds one instance and keeps only its own concerns on top.

---

## Data Flow

```text
rigstats-sensor.exe  (sensor-sidecar/, .NET 10, Windows Service / LocalSystem)
    ├─► rigstats-sensor.exe --hardware-worker  (child process, restarted after a crash or hang)
    │       └─► LibreHardwareMonitor NuGet → PawnIO kernel driver
    ├─► rigstats-sensor.exe --gpu-worker  (child process: ADLX / NVML for the GPU power limit)
    ├─► HardwareHost: one shared ≤1 Hz sample for every client
    │       └─► named pipe \\.\pipe\rigstats-sensors  (newline-delimited JSON)
    │               └─► lhm.rs (rigstats-backend): pipe client → LhmData struct
    └─► Control Center (same service; fan writes go through the hardware worker,
        under the same hardware lock as the sample):
            ControlBroker + providers (power plan, fans, CPU limits, Curve Optimizer, GPU power, lighting), FanCurveLoop (~1 Hz)
            └─► named pipe \\.\pipe\rigstats-control  (duplex, request/response + events)
                    └─► control/ (rigstats-backend): control_task → ControlState

sysinfo crate           CPU load/freq, RAM, disk space, network
process_list.rs         processes + disk read/write (NtQuerySystemInformation, one call per tick)
wmi crate               GPU name, VRAM, RAM spec, system brand (startup only)

    └─► poll_loop (src-egui/poll.rs): samples hardware → PollStats → mpsc::Sender
            └─► egui UI thread: receives PollStats each 1 s tick
                    ├─► panel draw() calls (portrait mode — single window)
                    └─► panel draw() calls (floating mode — one viewport per panel)
```

**Tick rate:** 1 second. The sidecar pushes one JSON line per second; on
failure the last successful sample is reused so the UI never resets to `--`.
While the service's hardware worker restarts, the service sends its last
sample with `sample_age_ms`; one older than 5 s is no data to the app.

**Floating mode:** Each visible panel is rendered in its own `egui` deferred
viewport (a separate OS window). The main window is moved off-screen (`-32000,
-32000`) rather than hidden so egui continues ticking. Panel positions are
persisted to settings on change via a dirty-flag debounce.

**Overlay mode** (`Settings.overlay_enabled`, issue #183): an independent
add-on, not a `window_layer` value — it renders in its own always-on-top
viewport (`RigStatsApp::render_overlay_viewport` in `main.rs`) showing a
compact, optionally click-through strip of user-selected metrics
(`overlay.rs`), corner-anchored or free-dragged, and coexists with whatever
the main window (portrait/landscape/floating/wallpaper) is doing underneath.
Metrics are laid out in `Settings.overlay_columns` columns (`0` = one row,
1 = vertical list, up to 6), filled row by row; each cell has the label flush
left and the value flush right, every column has a fixed width measured from
a probe value (so nothing shifts as values change), and a thin divider
separates columns. Older settings files' `overlayLayout` is migrated to a
column count on load (`migrate_overlay_layout`).
Click-through uses `egui::ViewportCommand::MousePassthrough` — no raw Win32
FFI is needed for it, unlike Always-Behind (`win32_behind.rs`). Per-pixel
transparency (where DComp is available) required a hide → reapply-burst →
reveal sequence to avoid a transient white box on activation/resize (the
DWM redirection-bitmap binding doesn't reliably follow a live resize), tuned
to a handful of frames after measuring that a hidden window's paint/present
cadence is throttled to a fixed ~100 ms/frame regardless of work done inside
it. Every undecorated transparent viewport (dashboard, overlay, floating
panels, tray card, wallpaper host) sets `with_has_shadow(false)`: since egui
0.35 (emilk/egui#8169), egui-winit otherwise asks winit for the undecorated-window shadow, which
extends the DWM frame under the whole client area and shows it light through
every transparent pixel. Upstream ignores `has_shadow` on Windows, hence the
patched copy in `third_party/egui-winit` (`docs/upstream/egui-winit-shadow.md`).
A live Scale-slider drag debounces before committing to a new size, to
avoid re-triggering that burst on every intermediate value. A fixed global
hotkey (`hotkey.rs`, `Ctrl+Alt+O`) shows/hides the overlay without leaving
the game — the conventional in-game-overlay toggle; locking/unlocking
click-through is a separate, less-frequent action left to the tray row
and Settings switch only.

---

## File Structure

```text
rig-dashboard/
├── src-egui/               egui library + binaries (rigstats.exe, rigstats-wallpaper.exe)
│   ├── src/
│   │   ├── lib.rs          Shared library root — re-exports the modules below
│   │   ├── main.rs         `rigstats` bin: RigStatsApp, eframe::App (ui() = list of calls into app/), alerts, profile cycling
│   │   ├── app/            `rigstats`-only parts of RigStatsApp split out of main.rs (#225):
│   │   │                   state.rs (field groups), main_window.rs, floating.rs, overlay_window.rs,
│   │   │                   dialogs.rs, settings_reload.rs, tray_actions.rs, tray_card.rs (tray hover card,
│   │   │                   #290), startup.rs, background.rs
│   │   ├── update_flow.rs  run_check_and_download — the one check → download → verify path (unit-tested)
│   │   ├── wallpaper_supervisor.rs  Wallpaper-mode enter/leave + host spawn/backoff behind a Host trait (unit-tested)
│   │   ├── authenticode.rs WinVerifyTrust + signer subject, for the updater
│   │   ├── bin/wallpaper.rs  `rigstats-wallpaper` bin: WorkerW desktop-wallpaper host
│   │   ├── dashboard.rs    Shared DashboardView render core + PanelThresholds
│   │   ├── geometry.rs     Profile dimensions, monitor selection, pinned position
│   │   ├── poll.rs         Poll thread (PollMode Full/Light), PollStats/DriveInfo/ProcessInfo
│   │   ├── alerts.rs       Pure threshold-breach detection (pending_alerts); cooldowns/notify in main.rs
│   │   ├── problems.rs     Every problem the app reports, one wording; active_problems for Status (#373)
│   │   ├── notify.rs       Windows toasts sent as RIGStats; app id registration; notifications-off watch (#447, #449)
│   │   ├── dcomp_burst.rs  DcompRevealBurst — hidden reveal policy for per-pixel-transparent viewports
│   │   ├── dialog_reveal.rs DialogReveal — dialogs hidden until rendered, hidden before torn down
│   │   ├── gpu_process.rs  Per-process GPU engine % via PDH \GPU Engine counters + DXGI LUID→adapter map
│   │   ├── gpu_guard.rs    wgpu device-loss guard (uncaptured-error/device-lost callbacks)
│   │   ├── overlay.rs      Overlay mode: selectable metric registry + compact chip renderer
│   │   ├── hotkey.rs       Global hotkey listener (chords from Settings → Shortcuts, #569; defaults Ctrl+Alt+O overlay, Ctrl+Alt+P / F1–F9 profile, Ctrl+Alt+M mic mute; the tray actions of #594 off until chosen)
│   │   ├── tray.rs         System tray icon, menu (incl. GPU submenu), TrayCmd, panel-label helpers
│   │   ├── menu_icons.rs   Procedurally-drawn tray context-menu glyph icons
│   │   ├── lock_ext.rs     LockSafe — poison-tolerant `.lock_safe()` mutex helper
│   │   ├── theme.rs        AppTheme, colours, panel_frame(), dialog button API
│   │   ├── brand.rs        Brand logo PNG loading
│   │   ├── tempcolor.rs    temp_color() — value → green/yellow/red
│   │   ├── ring.rs         Ring gauge renderer
│   │   ├── spark.rs        Sparkline ring buffer
│   │   ├── update_check.rs Update detection, download, installer launch
│   │   ├── win_opacity.rs  Window opacity, DComp/DWM window styles, foreground/restore, force_repaint
│   │   ├── win32_dark_mode.rs  Dark-mode tray context menu
│   │   ├── win32_wallpaper.rs  Progman/WorkerW discovery + SetParent reparenting
│   │   ├── win32_behind.rs Always-Behind window layer: apply_behind/prepare_for_drag/keep_behind
│   │   ├── single_instance.rs  Named-mutex + FindWindowW guard: focuses an already-running instance
│   │   ├── panels/         One file per panel (cpu, gpu, ram, net, disk, …)
│   │   └── windows/        Secondary windows (settings, about, status, updater, history)
│   ├── assets/             Embedded PNGs (brand logos, tray icon)
│   └── Cargo.toml
├── rigstats-backend/       Shared Rust lib (telemetry, hardware, settings)
│   └── src/
│       ├── stats.rs        StatsPayload + sub-structs (session-recording row shape), DiskKind
│       ├── hardware.rs     WMI/PowerShell hardware detection at startup
│       ├── lhm.rs          Named pipe client → LhmData; GPU selection
│       ├── lhm_process.rs  LHM connection state tracking
│       ├── settings.rs     Settings struct, JSON persistence, atomic_write
│       ├── autostart.rs    Windows startup registry management
│       ├── logging.rs      Session-based CSV stats logging, sessions.json index
│       └── debug.rs        Debug log helpers
├── sensor-sidecar/         .NET 10 C# sidecar (rigstats-sensor.exe)
│   ├── Program.cs          Entry point (Windows service host)
│   ├── SensorWorker.cs     Multi-client telemetry pipe server (a line a second per client)
│   ├── SensorReader.cs     SensorPayload model + Extract() mapping
│   ├── Control/            Control Center service side: control pipe, ControlBroker, providers,
│   │                       Lighting/, safety; HardwareHost + SensorHardware (the shared sample,
│   │                       the one way to LHM); Workers/ (the hardware and GPU worker processes)
│   │                       — see docs/control-architecture.md
│   └── sensor-sidecar.csproj
├── sensor-sidecar.Tests/   xUnit tests: Extract rules, fixtures corpus, Control providers + protocol
├── docs/
├── website/
├── assets/                 Screenshot PNGs for website/README
└── build/
    ├── installer.nsi       NSIS installer script
    ├── pawnio/             Official PawnIO setup (pinned, SHA-256 checked)
    └── nsis-plugins/       StdUtils 1.14 (pinned, SHA-256 checked): starts the app as the
                            desktop user, not the account that approved UAC (#416)
```

---

## Backend Modules

### Quick reference

**`rigstats-backend/src/`** — shared lib consumed by the egui binary:

| Module | Responsibility |
| --- | --- |
| `stats.rs` | `StatsPayload` and its sub-structs — the serialisable row shape for session recording (built from `PollStats`); `DiskKind` |
| `hardware.rs` | Hardware detection via WMI (PowerShell only as a fallback when WMI fails) |
| `lhm.rs` | Named pipe client → `LhmData`; GPU selection and sensor extraction |
| `process_list.rs` | The running processes from one `NtQuerySystemInformation(SystemProcessInformation)` call per tick (#463): `ProcessReader::read` (the call, buffer reused) → `RawProcess` totals (name, CPU time, working set, I/O bytes); pure `parse` checks every offset, length and name pointer against the buffer; `UsageTracker::update` → `ProcessUsage` rates (CPU % of the machine, bytes since the last tick; 0 on a process's first tick or a reused pid; idle process left out). Feeds the Processes panel, GPU Apps names and the disk read/write totals. Replaces sysinfo's process refresh (~80 % of the poll loop's CPU), which also opened every process for five more calls: measured ~13 M cycles a tick against ~27 M; the call itself is ~90 % of what is left |
| `lhm_process.rs` | `track_lhm_connection_state` — sidecar pipe connect/disconnect logging, 30 s "still offline" throttle |
| `control/` | Control Center pipe client (`client.rs`: `control_task`) → `ControlState` (`state.rs`: capabilities, profiles, active profile, live `fan_duty`, `fan_identified` channel→fan mapping, safety trips, running preview, crash-guard notice); `ControlCmd` (apply/save profile, preview/confirm, identify fan, release to firmware); typed (`types.rs`) `FanPart`/`FanHeaderConfig`/`FanCaps`, `CpuLimitPart`/`AmdCpuLimit`/`CpuLimitCaps`, `GpuPart`/`GpuAdapterConfig`/`GpuCaps`, `CurveOptPart`/`CurveOptCaps`, `AuraPart`/`AuraCaps`, `HueCaps` (`hue_caps()`: Hue Bridge pairing state, read even when lighting is otherwise unsupported) and the `Hue*` commands (#215); `active_ppt_limit()` and `active_gpu_limit(name)` feed the CPU panel's `PPT … W` and the GPU panel's `PL … %` lines; `fan_curve.rs` holds the curve editor's pure rules, `saved_*` / `normalized_co` (`types.rs`) read a profile's saved parts for the Control Center (#680). Design: `docs/control-architecture.md` |
| `settings.rs` | `Settings` struct, JSON persistence, `atomic_write` |
| `shortcut.rs` | The global shortcuts' chords (#569): `Shortcut` (modifiers + virtual-key code, stored as its name, `"Ctrl+Alt+O"`), `Shortcuts` (one per action, `null` = off; F1…F9 share one modifier set; a missing or unreadable value is that action's default, so older settings files change nothing), the rules a new chord must pass (`check`: two modifiers, not in use by another action) |
| `profile_rules.rs` | App rules (#307): `AppRule` (program → profile, optional foreground-only, in `Settings.app_rules`) and the pure `RuleEngine::tick` — a program counts after `SETTLE_SECS`; of several, one in front beats one that only runs, otherwise the last started decides; when the deciding program stops counting, `RELEASE_SECS` later the next one's profile takes over, or — when none is left — the profile from before the first rule (not a fixed default); a profile picked by hand sets aside the rule programs running at that moment until they close (a program started later still switches, and its close brings the hand-picked profile back); an unconfirmed switch is not repeated. Fed by `src-egui/src/app_rules.rs` |
| `microphone.rs` | The microphone's mute through Windows (#425): `current` / `set_muted` / `toggle` on the default *communications* capture endpoint via `IAudioEndpointVolume` (COM through the windows crate, #702 — the same `with_*` shape as `desktop_background`). Vendor-neutral, nothing written to a device: a headset's HID protocol has no microphone command (GearLink mutes through Windows too). The poll loop reads it each tick (`PollStats::microphone`) for the header, tray row and hover card. `level` / `set_level` (#427): Windows' input level, the Settings slider. `Meter` (#427): Windows meters a capture endpoint only while something records from it (verified: 0 without a stream, 0.04 silent / 0.5 talking with one), so reading a `Meter` opens a shared capture stream on its own thread — samples never read — and closes it a second after the last read, since Windows shows RIGStats as using the microphone meanwhile |
| `media.rs` | What is playing (#718): the title, artist, album, state and cover of a media session — the one shown keeps its place while it plays (`pick_session`: then Windows' current one if it plays, then any that plays, else Windows' current one; a browser video started over music playing in the background no longer takes over, seen 2026-11-19 with Twitch in Brave over Apple Music) — through `GlobalSystemMediaTransportControlsSessionManager` (WinRT through the windows crate; windows-core joins the MTA itself, so no `unsafe`). `Watcher` reads on a thread of its own once a second, started by the first `latest()` and ended 5 s after the last, so nothing runs while the panel is hidden or in `PollMode::Light` (unless a screen panel shows Now Playing, #737, which the main app draws in every mode); the cover is read on a new track, and again whenever the size of the player's picture differs from the one held (checked each second without reading it): players publish the picture after the title, and Apple Music a 3 399-byte placeholder first and the real cover about a second later for an album it hasn't cached (#787). Pure parts (`track`, `is_playing`, `read_cover`) are unit-tested. Nothing is logged, recorded or put in the diagnostics ZIP: what someone listens to is personal |
| `spectrum.rs` | The Now Playing spectrum (#719): the default output's mix caught by WASAPI loopback (`AUDCLNT_STREAMFLAGS_LOOPBACK` on the default render endpoint; only a 32-bit float mix, which a shared-mode mix is in practice), mixed to mono in a 4096-sample `Ring` (85 ms at 48 kHz, 11.7 Hz a bin), Hann window and an FFT of its own (no crate), 24 log bands from 60 Hz to 16 kHz, the loudest bin of each in dB between −70 and −10, bars that jump up and fall at 2.5 heights a second (`smooth`). For the oscilloscope (#732), `wave()` hands out the newest 1024 samples (~21 ms) as 256 points (`waveform`: started at the newest rising zero crossing in the 1024 samples before them, so a steady tone stands still; scaled so its peak reaches 0.9, with no more gain than a 0.1 peak gets, so hiss stays small). `bars()` or `wave()` starts the capture thread on first use; it ends 1 s after the last call, and a failed device (headset unplugged) ends a run and the next opens the new default; so does another output becoming the default, checked once a second (#747). Silence delivers no packets: the window empties after 120 ms and the bars fall. It hears all sound on the output, not only music; an exclusive-mode app isn't heard. The audio stays in memory for one window, never written anywhere. Pure parts unit-tested with synthetic tones |
| `autostart.rs` | Windows startup registry management (HKCU run key) |
| `logging.rs` | Session-based CSV stats logging — `start_session`/`end_session`/`append_stats_row`, `load_sessions`/`rename_session`/`set_session_pinned`/`delete_session`/`prune_old_sessions`, `reconcile_sessions_on_startup`; `ActiveSession` (the poll loop's active-session lookup, parsed again only when the index's modified time or size changed, #466); `sessions.json` index guarded by `SessionsLock` (cross-process file lock) and a `.bak` for corruption recovery |
| `local_time.rs` | Local time for everything shown or logged (#753, on `time` in place of the unmaintained chrono): `now`, `from_unix`, `format`/`format_unix` with the `SECONDS`/`MINUTES`/`DATE` formats, `today`, `parse_date`. The offset comes from Windows for each instant, so DST follows the timestamp |
| `debug.rs` | Debug log helpers — no deps on other modules except `local_time`. `install_panic_logger`: every panic (any thread) is written with thread, file:line and backtrace before the default hook; `supervise`: restarts a long-lived tokio task (poll loop, control pipe) after a panic, 2 s doubling to 60 s (#219) |

**`src-egui/src/`** — egui library + binaries:

| Module | Responsibility |
| --- | --- |
| `lib.rs` | Shared library root — declares + re-exports the modules below so both bins link them |
| `main.rs` | `rigstats` bin: eframe `run_native`, `RigStatsApp` + `eframe::App` impl, panel rendering, wallpaper-mode supervisor |
| `bin/wallpaper.rs` | `rigstats-wallpaper` bin: minimal eframe host that renders the dashboard into the desktop WorkerW layer |
| `dashboard.rs` | `DashboardRuntime` (owned telemetry→renderer glue: sparklines, theme, thresholds, textures, `drain`/`apply_settings`/`view`); `DashboardView` (borrowed per-frame render state + `draw_one_panel`/`render_landscape_grid`); `PanelThresholds` |
| `geometry.rs` | Profile dimensions (`profile_to_size`), monitor enumeration/selection, pinned-position resolution (unit-tested) |
| `poll.rs` | Background `poll_loop` (tokio), `PollStats`/`DriveInfo`/`ProcessInfo` data types, CSV log payload mapping. `PollMode` (shared via `PollModeHandle`): `Full` normally; `Light` in wallpaper mode (the host is the dashboard's poller) — enough for the overlay, the tray hover card and the alerts the main app still owns; no per-app lists, no session recording. There is no paused mode: it froze the hover card and silenced every alert in wallpaper mode (#299) |
| `alerts.rs` | `pending_alerts` — pure warn/crit threshold-breach detection (no I/O, unit-tested); `notify_on_*` checks, per-alert cooldowns and sending the notification are the caller's job in `main.rs`. Wireless devices' batteries (#290) use the `battery` charge thresholds while discharging, each with its own cooldown key (`peripheral_<id>`) |
| `problems.rs` | One place for every problem the app reports itself and the control connection's state words (#373): `Problem` builders (service not answering / refused / version mismatch, sensor readings lost, profile not or partly applied, fan safety override, service error, dry-run, update / Wallpaper Engine failed), `active_problems` — the service's `CapabilitySet::problem`s and the app's own, most serious first, for Status's Problems group — and `apply_notification` (one toast for a failed profile switch while the Control Center is closed). All shown with `ui_kit::notice` / `row_problem` (rules in `src-egui/src/windows/CLAUDE.md`, "Problems") |
| `notify.rs` | Windows notifications sent as RIGStats (#447): `send(title, message)` — a toast under the app id `se.codeby.rigstats`; `register(dir)` — that id's name and icon in HKCU, at start-up (the uninstaller removes the key). `watch_setting` / `off` — whether Windows has turned the notifications off and why (#449), shown by Settings and Status via `problems::notifications_off` |
| `dcomp_burst.rs` | `DcompRevealBurst` — decision logic for revealing a per-pixel-transparent (DComp) viewport only after its style/resize burst settles; used by the overlay and floating panels |
| `dialog_reveal.rs` | `DialogReveal` — each dialog window is created hidden and revealed after it has rendered, and hidden for one frame before it's torn down (no white flash on open/close); see the dialog lifecycle under `windows/` below |
| `gpu_process.rs` | `GpuEngineQuery` — persistent PDH query on `\GPU Engine(*)\Utilization Percentage` (Task Manager's data source); `adapter_luid_map()` maps each sample's LUID to a physical GPU via DXGI. Vendor-neutral, unelevated. Pure `parse_instance`/`aggregate` are unit-tested; the Win32 FFI carries a scoped `#![allow(unsafe_code)]` |
| `gpu_guard.rs` | `install_gpu_loss_guard` — wgpu `on_uncaptured_error`/`set_device_lost_callback` handlers that flag a fatal device error instead of letting wgpu panic the process. `render_power_preference` — the adapter choice for every wgpu setup: `LowPower` when the system has a battery (`GetSystemPowerStatus`), else egui-wgpu's `HighPerformance`; `WGPU_POWER_PREF` overrides. On a hybrid laptop this keeps the app off the dGPU, so Eco mode — G-Helper/Armoury Crate kill every app with a dGPU context before powering it off — can't terminate it, and the dGPU can sleep on battery. `log_render_adapter` logs the result (`gpu: render adapter=…`). The preference alone isn't enough: stock egui-wgpu keeps every enumerated adapter — each with its own D3D12 device — for the app's lifetime, so `third_party/egui-wgpu` (via `[patch.crates-io]`, see its `RIGSTATS-PATCH.md`) drops that list after the adapter is chosen |
| `overlay.rs` | `ALL_OVERLAY_METRICS` registry (key/label/unit/`extract` fn/`color` fn) and `draw_overlay` — the compact column renderer (label left, value right, dividers) for the overlay add-on |
| `hotkey.rs` | Global hotkey listener (`RegisterHotKey`/`WM_HOTKEY` on a dedicated thread). The chords come from `Settings.shortcuts` (#569, `rigstats_backend::shortcut`); `apply` re-registers them when Settings change, without a restart; `set_paused` holds them off while Settings → Shortcuts waits for new keys; `taken()` lists the chords another program holds (Status → Problems and the row in Settings, #568); `alt_gr_char` asks Windows whether AltGr types a character with a chord on the installed layouts, which is refused. The tray menu's desk lamp, Control Center, Settings, Status, recording and overlay lock can have one too (#594, off by default; run through `RigStatsApp::run_tray_cmd`, the same code as the tray). Defaults, unchanged from before: `Ctrl+Alt+O` shows/hides the overlay, `Ctrl+Alt+P` cycles the profile, `Ctrl+Alt+F1`…`F9` switch to the profile at that place in the profile bar (#456; F-keys because Ctrl+Alt is AltGr, which types characters with digits), `Ctrl+Alt+M` mutes/unmutes the microphone (#425) |
| `tray.rs` | System tray icon + menu, `TrayCmd` channel, `load_app_icon`, `panel_label`/`panel_initial_h`. `GpuMenu`: the "GPU ▸" submenu (Automatic + one check row per adapter), filled in once background adapter detection reports back; rows use deterministic ids decoded by `gpu_choice_from_menu_id`. "Toggle Desk Lamp" (`TrayCmd::ToggleLamp` → `ControlCmd::ToggleLamp`) is inserted into the menu only while a lighting device with a lamp is connected (`set_lamp_available`, from `ControlState::has_lamp`) |
| `menu_icons.rs` | Procedurally-rasterized glyph icons (circle/ring/triangle/rect/line primitives, supersampled) for each tray context-menu row — no external image assets |
| `lock_ext.rs` | `LockSafe` trait — `.lock_safe()` recovers a poisoned `Mutex` instead of panicking; used throughout `windows/*.rs` |
| `theme.rs` | `AppTheme`, colour constants, `panel_frame()`, sparkline/bar helpers, dialog button API, `apply_dashboard_fonts` |
| `brand.rs` | Brand logo PNG loading (14 logos embedded at compile time) |
| `tempcolor.rs` | `temp_color(value, warn, crit)` → green/yellow/red |
| `update_check.rs` | Update detection (`check()`), download with progress, `launch_installer()` |
| `win_opacity.rs` | Raw Win32 window helpers: `SetLayeredWindowAttributes` opacity, `set_no_redirection_bitmap` (DComp), `disable_dwm_transitions`, `bring_to_foreground` (restores a minimized window first), `force_repaint`, `find_hwnd` |
| `win32_dark_mode.rs` | Dark-mode tray context menu via `uxtheme.dll` ordinals; `apply_titlebar_theme` (dark DWM title bar per dialog) |
| `win32_wallpaper.rs` | Progman/WorkerW discovery, `SetParent` reparenting, `attach`/`is_attached`, parent-process liveness |
| `win32_behind.rs` | Always-Behind window layer: `apply_behind`, `prepare_for_drag` (called before a floating-panel drag so `SC_MOVE` works under `WS_EX_NOACTIVATE`), `keep_behind` |
| `single_instance.rs` | `ensure_single_instance` — named kernel mutex (`CreateMutexW`) acquired first thing in `main()`; if already held, `FindWindowW` + `SetForegroundWindow` focuses the running instance's window and this process exits |
| `panels/` | One file per panel — each exports `draw(ui, stats, opacity, th, sc, ...)` returning `egui::Rect`. Panels: `cpu`, `gpu`, `ram`, `net`, `disk`, `motherboard`, `process`, `gpu_processes`, `power`, `battery`, `peripherals`, `media`, `clock`, `header`. `spectrum` draws the Now Playing spectrum's styles (#732): bars, bars with falling peaks (the only one with state, kept in egui's memory), mirrored bars, neon lines (resampled to one line per ~3.5 px, a fixed texture per line, a glow under each), mountain (a Catmull-Rom resample filled with a vertex-coloured mesh), LED segments (always green/yellow/red), dots, a star field (round 2: 6 stars per band, placed by a fixed hash of their number, lit by their band's level, twinkling with the clock, so no state; a few big ones flare with the mean of the 4 lowest bands) and an oscilloscope (round 2: the wave from `spectrum::wave()`, not the bands, as one glowing line; the gradient through a `PathStroke::new_uv`), and two drawn around the cover (round 3, `paint_around`): a ring of 64 bars radiating from a round cover, and a pulse ring of 40 dots whose radius breathes with the mean of the 4 lowest bands (both mirrored, low notes at the top); colour is the theme's accent or a cyan–violet–pink gradient by pitch. The compact layout draws the same style small on its title row, right of NOW PLAYING and as tall as the title (the ring styles as bars and dots there, `compact_style`), so the shared compact height (#604) holds; LED blocks fit the height (3–10, `led_segments`). With a ring style, `media` lays itself out differently: the round cover (61 px radius at scale 1) in the middle of a square as wide as the panel up to 300 px, with the spectrum around it, title and artist centred below, about 390 px tall at scale 1 where the window or card grows with it. The cover keeps its size as the square grows, so the bars get ~85 px to grow in (they had 40 with the first 210 px square), and the pulse ring's dots reach 5 px. In the landscape grid, whose full rows are a fixed 224 px × scale and clip, the grid hands the cell's height to the panel (`theme::panel_budget_id`, read with `theme::panel_room`) and the ring shrinks so the text still fits. `media` (NOW PLAYING, #718) decodes the cover with the `image` crate once per picture (cut to a square, at most 256 px) and keeps the texture in egui's memory under the cover's id. `media::draw_screen` is Now Playing filling a screen of its own (#737, a screen panel): laid out at the screen's size (one unit per pixel of a 1080-pixel screen), the cover large at up to 1024 px (`SCREEN_COVER_MAX_PX`) beside the title, artist, album and state (above them on a portrait screen) with the profile's spectrum across the bottom, or the ring styles around a round cover in the middle; behind it the cover shrunk to 48 px and blurred once per track (`backdrop`), drawn stretched and darkened |
| `windows/` | Secondary windows, all built from `ui_kit.rs` (the design system: hero, sidebar `nav_item`s with tinted `Icon`s, `page_header`, `group`s of `row`s, `toggle`, `segmented`, `dropdown`, `slider_pct`, `swatches`, `ordered_rows`, `chip`, `tile`; contract in `src-egui/src/windows/CLAUDE.md`). `settings.rs` — app-wide settings: General, Display, Overlay (placement), Notifications and Shortcuts (#569: a dropdown per global shortcut — New shortcut… waits for the keys, Default, Off) pages. `control/` — the Control Center (`mod.rs`: the window, `ControlUi`, drafts and shared helpers; a file per page: `overview.rs`, `power.rs`, `fans.rs`, `cpu.rs`, `gpu.rs`, `lighting.rs` incl. Hue, `headset.rs`, `mouse.rs`, `keyboard.rs`, and `profile_bar.rs`): a profile bar (chips, + copy, ⋯ rename/delete/reset) over a sidebar of the profile's pages — Overview (a compact tile per page summarising what the profile does, the mouse's onboard profile included, #440), Dashboard / Overlay / Alerts (`profile_look.rs`, #305: accent colour, opacity, panels and order with a Full / Compact choice per panel (`ui_kit::ordered_rows_with`, #596, every panel since #604), overlay content, thresholds — live preview, Save/Revert in the footer) and the hardware pages Power (Windows power plan), Fans (curve editor, identify, "Automatic (BIOS)" / "Custom curve"), CPU (PPT/TDC/EDC, Eco presets, Curve Optimizer), Graphics card (power limit per adapter), Lighting (effect, colour dots, desk lamp, the devices — a wireless one with its connection and battery from the telemetry, matched by id — and Philips Hue #215; live preview of only what changed), Headset (#428: sidetone and noise reduction, kept in the headset, sent at once), Mouse (#431: the onboard profile the RIGStats profile uses, and that profile's DPI levels, performance, button bindings on a drawing of the mouse (`mouse_drawing.rs`, #433/#435) and energy, kept in the mouse, sent at once), and in an Automation section the App rules page (`rules_page.rs`, #307: a status line, a row per rule — the program's icon and own name (`app_icons.rs`: `SHGetFileInfo` icon, `FileDescription` from its version info, else the file name without .exe), profile, "Runs / In front", Remove — and an Add form: pick a running program, Choose… one with the Open dialog (it needn't be running), or type its file name); the Overview shows which programs start each profile; limit changes go Try → Keep/Undo. The two windows link to each other where a setting lives in the other (`windows::OpenRequest`, handled in `app/tray_actions.rs`); debug builds open either at start-up with `RIGSTATS_OPEN=control:<page>` / `settings:<page>`. Also `about.rs`, `status.rs`, `updater.rs`, `history.rs`. The Control Center opens from the tray, the header's profile chip, or a fan name in the Motherboard panel (the curve of the channel that drives that fan, as measured by identify — never matched by name) |

### Module details

#### `main.rs`

Entry point: settings load, window placement, and `eframe::run_native`, hosting `RigStatsApp` and its per-frame `ui()` loop. Monitor selection lives in `geometry.rs`, tray setup in `tray.rs`, and the poll thread in `poll.rs`. Starts a tokio runtime for the poll loop and the background auto-update check (first check after 10 s, then every 6 h). The poll loop samples hardware once per second and sends a `PollStats` snapshot to the UI thread via `mpsc::SyncSender`. On startup, checks for `--just-updated=VERSION` argument (set by the NSIS in-app updater) and opens the updater dialog in `JustUpdated` state if present.

#### `stats.rs`

Defines the serialisable `StatsPayload` and its sub-structs — the row shape
written by session recording (`logging::append_stats_row`), built from each
tick's `PollStats` by `poll_stats_to_log_payload` in `src-egui/src/poll.rs`.
Live per-tick state (sysinfo collectors, the sensor-pipe reader, ping/battery
caches, startup detection results) is held as locals of each `poll_loop`,
not in a shared struct.

**Payload structs:**

| Struct | Contents |
| --- | --- |
| `StatsPayload` | Top-level snapshot (one CSV row per tick while recording) |
| `CpuStats` | Load, per-core loads, temp, freq, power |
| `GpuStats` | Load, temps, clocks, VRAM, fan, power, D3D, and `available_gpus` selector metadata |
| `RamStats` | Used/free/total, spec string, DIMM temp |
| `NetStats` | Up/down throughput, interface name, ping |
| `DiskStats` | Read/write throughput, per-drive entries |
| `DiskDrive` | Filesystem label, size, used, pct, temp |
| `MotherboardStats` | Fans, temps, voltages, chip name, board name |
| `ProcessEntry` | Process name, CPU % of total system, RAM in MB |
| `BatteryStats` | `present`, charge %, charging state, time remaining, power draw (W) |

The `power` panel (`panels/power.rs`) is opt-in and derives its estimate entirely from fields already in `PollStats` — no new sidecar data. It computes `cpu_power + gpu_power + platform_overhead` (25 W desktop / 10 W laptop) and exposes CPU/GPU breakdown bars plus a bottom gauge. The gauge ceiling is `Settings.psu_watts` when set by the user, otherwise the auto reference.

`StatsPayload.top_processes` is a `Vec<ProcessEntry>` pre-sorted by CPU usage
and capped at 8 entries before serialisation.


#### `hardware.rs`

All startup hardware detection. Each function queries WMI (the `wmi` crate) and
only falls back to a PowerShell `Get-CimInstance` process (~1 s each) when the
WMI query itself fails. Row structs used with a typed `conn.query::<T>()` must
carry a container `#[serde(rename = "Win32_…")]` — `wmi` derives the `FROM`
class from the serde name, so a missing rename queries a non-existent class and
silently forces the slow fallback (#198); `wmi_classes_tests` guards this.
Callers run these off the UI thread (`spawn_blocking` in `poll_loop`, or a
startup background thread in `main.rs`) and keep the results.

| Function | What it detects |
| --- | --- |
| `detect_gpu_name` | Primary discrete GPU name |
| `detect_gpu_names` | All physical adapter names (virtual/basic adapters filtered, deduped by normalized name) — the choices for the tray "GPU ▸" submenu and Settings → Display → Graphics card shown |
| `detect_battery_present` | Whether a battery exists (gates the Battery panel / `battery_pct` overlay metric in Settings); a WMI failure counts as "present" |
| `detect_gpu_drivers` | Installed GPU driver name/version/date per adapter (`Vec<GpuDriverInfo>`); `driver_age_days` derives age from `DriverDate` |
| `detect_system_brand` | Brand key: `rog`, `asus`, `msi`, `alienware`, etc. |
| `classify_system_brand` | Brand classification logic: product lines first; `rog` only for a model or board that says ROG / Strix / Republic of Gamers, any other ASUS machine is `asus` |
| `detect_model_name` | System model name |
| `detect_motherboard_name` | Board manufacturer + product (normalised) |
| `detect_ram_spec` | Type + speed string, e.g. "DDR5 6000 MT/s" |
| `detect_ram_details` | Stick count, capacity, vendor, part number |
| `detect_disk_model_map` | `HashMap<drive_letter, model_name>` via WMI join |
| `detect_ping_target` | First IPv4 default gateway (`Win32_NetworkAdapterConfiguration`), else `1.1.1.1`. Pinged every 5 s only while someone sees it (`poll::pings_wanted`, #468): the Network panel (also pings `1.1.1.1` for WAN), the overlay's PING, or a recording (the CSV's ping column) |
| `probe_wmi_status` | Checks whether WMI is reachable |
| `system_battery_present` | Whether Windows reports a system battery — `GetSystemPowerStatus` (`BatteryFlag` 128 none, 255 unknown → no), microseconds, no COM/WMI. Asked by the poll loop every tick and by `gpu_guard::render_power_preference` (#473) |
| `sample_battery_wmi` | Battery query via `Win32_Battery` + `root\wmi BatteryStatus` (charge/discharge rate in mW). Asked only when `system_battery_present` says yes, every 10 s — after a miss too, which keeps the last good reading (`BatteryPoll`, #464/#473); `probe_wmi_status` runs only on the first miss of a run. Before #464 a PC without a battery ran two WMI queries every second; after it, once a minute; since #473 none. The poll loop logs `battery: system battery present/absent (GetSystemPowerStatus)` once and on a change |

`detect_disk_model_map` builds its map via a three-table WMI join:
`Win32_DiskDrive → Win32_DiskDriveToDiskPartition → Win32_LogicalDiskToPartition`.
`poll_loop` keeps the map for its lifetime so LHM temperatures can be matched by
model name rather than by index (stable when USB drives are inserted/removed).

#### `lhm.rs`

Named pipe client that connects to `\\.\pipe\rigstats-sensors` (written by the
`sensor-sidecar` process) and deserialises the newline-delimited JSON stream
into `LhmData`.

`fetch_lhm_pipe` is called once per tick. It reuses an established connection
held by the calling `poll_loop` (`tokio::sync::Mutex<Option<LhmPipeReader>>`).
The sidecar serves several clients at once (e.g. the wallpaper host plus the
main app feeding the overlay) from one shared, at most ~1 Hz LHM sample.
On connection failure, errors are logged at most once every 30 s via a
`LAST_PIPE_FAIL_LOG_SECS` atomic to avoid log spam. The pipe client requests
read-only access (`.write(false)` on `ClientOptions`) because the sidecar pipe
is `PipeDirection.Out` and Windows denies write-access requests to outbound-only
pipes.

The incoming JSON deserialises into `SidecarPayload`, which mirrors the
`SensorPayload` record from `SensorReader.cs`. All extraction logic (sensor-name
matching, SensorId-prefix filtering) is implemented by the sidecar; `lhm.rs`
handles GPU selection and assembles `LhmData` from the payload.

A sample the service couldn't refresh (its hardware worker restarting)
carries `sample_age_ms`; `fetch_lhm_pipe` treats one older than 5 s
(`STALE_SAMPLE_MS`) as no data and keeps the connection. `hardware_problems`
— hardware the service no longer reads because it kept crashing the worker
(#374) — goes through `LhmData` and `PollStats` to Status's Problems group.

**GPU selection:** `SidecarPayload.gpu_devices` carries one `SidecarGpuDevice`
per detected GPU (name, VRAM total, core load). `select_gpu_idx` picks the
index:

- Use `preferred_gpu` if it matches a candidate — exact match on the
  normalized name first (`normalize_gpu_name`: case-insensitive, `(TM)`/`(R)`/
  `™`/`®` stripped, whitespace collapsed, so WMI and LHM spellings agree), then
  a normalized substring match (`gpu_names_match`)
- Otherwise pick the highest VRAM GPU (stable default)
- Tie-break by load

The tray "GPU ▸" submenu and Settings' GPU list tick the same adapter via
`tray::selected_gpu_index`, which uses the same matching.

When `preferred_gpu` is set but none of the GPUs the service sends matches it
(left out after crashing the hardware worker, #374, or a laptop dGPU switched
off), `LhmData.gpu_missing` / `PollStats.gpu_missing` carry its name, and the
GPU panel draws a hollow dot in the warning colour next to the selector dots,
with the hover text "<name> isn't read right now — showing <shown> instead"
(#528). Nothing else changes: the values are the shown card's, and its name
stays under GPU LOAD. With no GPUs at all (no telemetry) nothing is missing.

Extracted GPU fields: core load, core temp, hot-spot, core clock (`gpu_freq`),
memory clock (`gpu_mem_freq`), power, fan, VRAM used/total, D3D 3D load
(`gpu_d3d_3d`), D3D Video Decode load (`gpu_d3d_vdec`), plus
`gpu_devices: Vec<(device_name, vram_total_mb)>` for the GPU selector in the UI.

**Disk temperatures**, **RAM temperature**, **CPU temperature**, and
**Motherboard Super I/O** sensor extraction are all performed inside the sidecar
(`SensorReader.cs`) using the same filtering rules previously in `lhm.rs`
(every `HardwareType.Storage` item for disks, SensorId prefixes `/memory/dimm/`,
`/lpc/`, etc.). The
`LhmData` fields for these are populated directly from the sidecar payload.

`SensorReader.Extract` and the `SensorPayload` JSON contract are covered by the
`sensor-sidecar.Tests` xUnit project (run by `cargo xtask verify`).

#### `lhm_process.rs`

Just one function: `track_lhm_connection_state(dir, connected)`, called each
stats tick. Logs a message when the sidecar pipe transitions
connected→disconnected or back, and throttles the repeated "still offline"
warning to once per 30 s so a prolonged outage doesn't spam the debug log.
Diagnostics-ZIP collection (including the LHM sensor tree) lives in
`src-egui/src/windows/status.rs` (`collect_and_open_diagnostics`), not a
separate module.

#### App rules (#307)

`src-egui/src/app_rules.rs` runs a background thread in the main app (not on
the UI thread, and also in wallpaper mode): every 2 s, while there are rules or
the Control Center's App rules page is open, it snapshots process names and
start times (sysinfo, no CPU/memory refresh) and the foreground window's
program (`GetForegroundWindow`), feeds `profile_rules::RuleEngine` and sends
`ControlCmd::ApplyProfile` when it answers — logged as `app rules: switching
to profile …`. It reads the active profile from `active_profile_shared` and
the valid profile ids from `RulesShared` (both updated on control events),
and fills `RulesShared.status` and `running_apps` (programs with a visible,
titled window) for the page. The service is unchanged and stays
user-agnostic; with the app closed, no rules run.

#### `settings.rs`

`Settings` struct persisted as JSON to
`%APPDATA%\se.codeby.rigstats\rigstats-settings.json`.

All fields use `#[serde(default)]` for backwards-compatible schema evolution —
new fields deserialise cleanly from older settings files. The other way round
— a value this build doesn't know, e.g. an enum variant a newer build added —
fails the whole parse; `load_settings` then keeps the file as
`rigstats-settings.json.corrupt` and takes every top-level field that still
parses on its own, so only that one setting falls back to its default (#676).
`last_seen_version`
is compared against `CARGO_PKG_VERSION` at startup to detect the first launch
after an upgrade.

Alert thresholds are stored as `thresholds: HashMap<String, ComponentThresholds>`
where `ComponentThresholds { warn: Option<u8>, crit: Option<u8> }` and the keys
are `"cpu"`, `"gpu"`, `"ram"`, `"disk"`, `"cpu_load"`, `"gpu_load"`,
`"ram_load"`, `"disk_usage"`, `"battery"`, `"battery_power"`.

Dashboard look per Control Center profile (#305): a `ProfileLook` is the part
of a profile that is the app's own — accent colour (`theme`), opacity,
visible panels and their order, which of them are compact (#596), floating
or not and the floating panels' size (#599: `Option`s, `None` in a look saved
before — applying it leaves the current value), overlay shown, overlay metrics and columns,
alert thresholds, desktop background (#306). A profile always holds all of it. The current settings *are*
the active profile's look; `profile_looks` keeps the others by profile id and
`look_profile` names the profile the current look belongs to.
`switch_profile_look` runs in the main app (`follow_profile_look`) whenever the
control pipe reports the active profile: on a real switch it stores the current
look in the outgoing profile and loads the incoming one (a profile seen for the
first time starts from the current look, so nothing changes on the first run);
the same profile again (restart, reconnect) does nothing. So every change — the
Control Center, the tray, Ctrl+Alt+O — simply applies to the active profile.
`prune_profile_looks` forgets deleted profiles. The wallpaper host follows
through its own reload of the settings file. Looks are per Windows user, here,
not in the service's `profiles.json`. Everything else in `Settings` is
app-wide. The Settings window carries the look (and click-through) over from
the live settings whenever it writes its draft back (`carry_live`), so a draft
from when it opened can't undo a Control Center edit or a profile switch.
It carries the app rules and the kept Windows background over the same way.

Desktop background per profile (#306): `ProfileLook::desktop_background` is a
picture — the same on every screen, or one per screen (`screens`, keyed by
Windows' monitor id; a screen not listed shows `path`) — and how it fits
(`desktop_background::DesktopBackground`, `Fit` = the choices Windows' Settings
offers; Windows has one fit for all screens); `None` = Windows' own background.
Windows' `IDesktopWallpaper` (COM) reads and sets it per monitor. The main
app's `sync_desktop_background` (`src-egui/src/app/desktop_background.rs`)
checks every frame whether the active profile's background changed — a profile
switch, a preview in the Control Center's Desktop page and a Revert all arrive
that way — and asks the pure `desktop_background::step` what to show: the first
time a profile replaces the background, Windows' own (each screen's picture and
the fit) is kept
in `Settings::desktop_background_before` (app-wide, not in a look); a profile
without a picture puts it back and forgets it. Setting it blocks while Windows notifies every window, so a worker thread does it and shows only the latest of
several quick changes. The Desktop page (its own sidebar section, "Windows") shows previews of the pictures
(`app_icons::PictureCache`: one decode thread with a queue — newest request first, so the rows in view load first, at most 64 waiting — rows up to 384 × 216, list lines 128 × 72, at most 150 kept, the least recently used dropped first; decoded with the `image` crate — format read from the
content, as Windows' `TranscodedWallpaper` has no extension — on a thread of its
own), Windows' own background included (the kept one, else what Windows
shows now), and lists the connected screens left to right. The page is laid
out per screen (#737): on top what every screen shares (the picture or one per
screen, Fit, Windows' own; Wallpaper Engine's state and what it does in the
profile), then a tab per connected screen (`ui_kit::tabs`, none with one
screen) with only that screen's picture, Wallpaper Engine wallpaper and screen
panel with its spectrum — so the page doesn't grow with the number of screens.
A tab names the dashboard's screen or the screen's panel; the page opens on
the first screen the dashboard isn't on. The wallpaper host doesn't touch it.

Wallpaper Engine per profile (#306, step 2): RIGStats doesn't draw live
wallpapers itself — that would mean a video player, a web renderer and a scene
engine — it drives Wallpaper Engine through its documented command line
(`wallpaper64.exe -control openWallpaper -file <project.json> -monitor N`,
`pause`, `play`; help.wallpaperengine.io/en/functionality/cli.html), which
only reaches a running instance. `ProfileLook::wallpaper_engine` is `None`
(leave it alone), `Pause` (freezes the frame, frees the graphics card — for Gaming), `Off` (`-control stop`: the Windows background — the profile's own picture — shows; the next profile that uses it plays it again) or `Show`
(a `project.json` per Windows monitor id). `rigstats-backend/src/wallpaper_engine.rs`:
`find` (`HKCU\Software\WallpaperEngine\installPath`), `Install::library` (the
Workshop folder `steamapps\workshop\content\431960` in the Steam library
Wallpaper Engine sits in, plus `projects\myprojects`; title, type and preview
from each `project.json`), `Install::config` (`config.json`: `user.monitormap`
maps Windows' monitor id — written with `/` — to Wallpaper Engine's screen
number, and `wallpaperconfig.selectedwallpapers.MonitorN` is what shows now;
Wallpaper Engine rewrites it on every change), `is_running` (process list).
The pure `step` mirrors the Windows background's: the first time a profile
pauses or shows wallpapers, Wallpaper Engine's own are kept in
`Settings::wallpaper_engine_before`; a profile that leaves it alone resumes it and
reopens its own. `prune` follows the playback state (`Playback`: playing, paused, stopped) command by command, plays stopped wallpapers before pausing them, and drops commands that change nothing (a screen that
already shows the wallpaper isn't reloaded, `play` isn't sent while playing).
The main app's `sync_wallpaper_engine` checks every 5 s whether it is installed
and running and applies the profile's choice again when it starts (after
RIGStats at boot, or restarted); the commands run on the same worker thread as
the Windows background. The Desktop page's "Wallpaper Engine" group (only when
it is installed): As it is / Wallpapers / Paused, and on each screen's tab the wallpaper
from the library with its preview (jpg or gif). The library is read on a thread
of its own — never on the UI thread, a large Workshop library takes a while —
when the Desktop page is opened and again when a wallpaper list is opened, so a
new subscription shows up; nothing is read while the page is closed.

Error handling and troubleshooting (#306): every change of state is logged
once (`wallpaper engine: found at …` / `not installed` / `running` /
`not running (closed or crashed)` / `starting …` / `stopped by the user` /
`resumed by the user`), a failed command as a warning with its reason, an
unreadable `config.json`, a screen missing from its monitor map and a wallpaper
that is gone (not sent) as warnings. `src-egui/src/we_link.rs` (`WeLink`) is
shared between the Desktop page and the main app: the page's Start / Stop
buttons queue a `WeAction` (Start launches it, Stop sends `-control stop` —
the Windows background shows and it stays in the tray; Wallpaper Engine has no
documented way to quit, and a polite close request is ignored — Resume sends
`play`), and the app reports back `running`, `stopped`, `starting` and the
last error, which the page shows in red until a command succeeds. The worker, the preview decoder and the library read catch a panic (logged by the panic logger) and carry on. A launch that isn't running 30 s later is reported
(`starting_since`) instead of "Starting…" for ever. Not
installed: the page shows what it would add and **Get it on Steam**
(`store_link`: `steam://store/431960` when Steam is installed, else the store
web page). Status → Health has a Wallpaper Engine row; the diagnostics ZIP has
`wallpaper-engine.txt` (`wallpaper_engine::diagnostics`: path, running, monitor
map, library size, no titles). User-facing steps: "Wallpaper Engine" in
`docs/troubleshooting.md`.

Threshold semantics differ by key:

- **Temperature keys** (`cpu`/`gpu`/`ram`/`disk`): alert fires when the reading
  **exceeds** the threshold. `warn < crit` is enforced.
- **Load/usage percentage keys** (`cpu_load`/`gpu_load`/`ram_load`/
  `disk_usage`): same "exceeds" direction as temperature, but a distinct key
  since the values are percentages, not °C — kept separate from `cpu`/`gpu`/
  `ram`/`disk` (which are temperature-only) so a load % reading is never
  colored against a °C-calibrated cutoff. Read into `PanelThresholds` in
  `dashboard.rs` and consumed by the overlay's per-metric `color` functions
  (`overlay.rs`) and the main Disk panel's per-drive usage bar.
- **Battery key**: alert fires when charge % **drops below** the threshold.
  `warn > crit` is enforced (warn at 20 %, crit at 10 % is the default).
  Only fires when discharging. Alert message: "Battery WARNING — 18% remaining".

A `settings_version: u8` field acts as a migration sentinel (0 = legacy format,
1 = current). When `load_settings` reads a version-0 file it runs
`migrate_v0_thresholds` once — copying the eight old flat fields into the map —
then re-persists. The eight legacy flat fields are kept as private
`#[serde(default, skip_serializing)]` shims so old files can be read but are
never written back.

Floating panel layout adds four fields — all `#[serde(default)]`, no migration
needed:

- **`panel_spacing: u8`** — the space between panels in px (#606, default 6,
  Settings 0–30): `add_space(spacing × sc)` after each panel in the portrait
  stack (`main_window.rs`, `bin/wallpaper.rs`), the gap between landscape grid
  cells as is (`render_landscape_grid`, `landscape_grid_layout`), and in the
  window-height estimates. Carried as `DashboardRuntime/DashboardView.panel_spacing`;
  floating panels don't use it.
- **`floating_mode: bool`** — whether the app runs floating panels; part of
  the profile's look (#599), set in Control Center → Dashboard; switching profile
  switches it. The tray's Toggle Floating Mode and its shortcut are gone (#599).
- **`floating_panel_scale: f64`** — floating panel size multiplier in the
  range `0.4..=2.0` (clamped where it is read); part of the profile's look (#599).
- **`floating_panels_locked: bool`** — when true, drag handles are disabled on
  all panel windows. The per-panel padlock toggles a shared `floating_lock_arc`
  (`AtomicBool`); each frame's `update()` compares it against
  `self.floating_panels_locked` and persists on change (`main.rs`, ~line 1002) —
  there is no single `toggle_floating_lock` function.
- **`panel_layouts: HashMap<String, PanelLayout>`** — last known `outer_position`
  (`x: i32, y: i32`) per panel key. Positions are tracked directly in
  `render_floating_panels` (`src-egui/src/main.rs`) from each panel viewport's
  `outer_rect` and persisted to `rigstats-settings.json`; no JavaScript or
  debounce is involved. They are the active profile's (#599).
- **`profile_panel_layouts: HashMap<String, HashMap<String, PanelLayout>>`** —
  the other Control Center profiles' panel positions, keyed by profile id.
  `switch_profile_look` stores `panel_layouts` in the outgoing profile and lays
  the incoming one's over it (a panel it has no place for stays put); the app
  writes a drag not yet flushed first (`write_floating_positions`) and moves the
  panels after (`load_floating_positions`, which clears `panels_positioned`).
  A panel being placed gets `ViewportCommand::OuterPosition` itself: the
  builder's `with_position` only sends one when the position differs from the
  last one the builder sent, and a drag since then doesn't count, so a switch
  back to that place left the panel where it was dragged and the tracking stored
  that in the profile (seen live: Silent took Eco's places). Each switch logs
  `floating: profile A → B: leaving with …` and `floating: profile loaded … —
  moving the panels` / `no move` in `rigstats-debug.log`.
  Kept beside `ProfileLook`, not in it, so the Control Center's preview and
  Revert never move a panel.

Multi-GPU pinning adds one field:

- **`preferred_gpu: Option<String>`** — user-selected GPU device name for stable
  display across ticks; `None` means use backend stable default (highest VRAM).
  Set from three places, all through `RigStatsApp::select_gpu`: the GPU panel's
  click dots (fixed/floating mode), the tray "GPU ▸" submenu, and Settings →
  Display → GPU (only shown with more than one adapter). The tray and Settings
  are the only ways in Desktop Wallpaper mode, where the dashboard is
  click-through. The main app pushes it into its `poll_loop` on every settings
  reload; the wallpaper host re-reads it from disk in `refresh_settings`, so a
  change applies to the dashboard and the overlay within ~1 s.

Fullscreen (fill-screen) mode adds two fields — both `#[serde(default ...)]`, no
migration needed:

- **`fullscreen_mode: bool`** — when true (and not floating), the fixed window
  fills the portrait monitor's height instead of fitting panel content; the
  dashboard background fills the rest. Width stays at the profile width so panel
  proportions never stretch.
- **`fullscreen_align: String`** — `"top"` or `"center"` (default `"center"`):
  where the panel stack sits within the filled window.

#### `windows/` (`settings.rs`, `about.rs`, `status.rs`, `updater.rs`, `history.rs`)

Secondary egui windows, each rendered via `show_viewport_immediate` from
`RigStatsApp::render_dialogs` in `app/dialogs.rs` (called from `ui()`) while
its `*_open` flag is set (tray commands set the flags). Every dialog is centred with `geometry::dialog_center(w, h)`, which
enumerates real monitors via `geometry::win_monitor::list()` (falls back to
`[100.0, 100.0]` when none are found) rather than tracking a tray-click
position. Settings is 760×620 and the Control Center 940×700 (`SETTINGS_SIZE` /
`CONTROL_SIZE` in `app/dialogs.rs`); About, Status, History and Updater have their own
fixed sizes set at their `show_viewport_immediate` call sites. Visual design:
`src-egui/src/windows/CLAUDE.md`.

**Dialog lifecycle** (every dialog must follow this — see #203):

- **Open hidden, reveal when rendered.** The builder gets
  `.with_visible(self.dialog_reveal.visible(id))`; the window renders
  `DialogReveal::FRAMES` frames hidden before it's shown. A window shown before
  its first wgpu present flashes white (worst on a slow/power-saving GPU).
- **Hide before teardown.** `DialogReveal::track` queues a just-closed dialog;
  it gets one content-less `with_visible(false)` frame, so eframe drops its GPU
  surface from an already-hidden window.
- **`finish_dialog_frame`** (after each dialog's `show_viewport_immediate`)
  applies the dark title bar, disables DWM transitions
  (`win_opacity::disable_dwm_transitions` — DWM's close animation used a white
  snapshot of the flip-model swap chain), forces repaints while hidden, and
  brings the dialog to the foreground once visible.
- **Reopen restores.** Dialogs have no taskbar button, so
  `win_opacity::bring_to_foreground` restores a minimized dialog (e.g. after
  Win+D) before focusing it.

A new dialog is added by giving it an `id`, a `*_open`/`*_focus` flag pair, a
`dialog_reveal.track` entry, `.with_visible(visible)` on its builder, and a
`finish_dialog_frame` call.

Floating panel management lives in `render_floating_panels` (`main.rs`), not a
separate `windows.rs` module:

- Iterates `self.runtime.visible_panels` and opens one frameless,
  `WindowLevel`-matched viewport per panel via `show_viewport_immediate`,
  sized from `panel_initial_h(key)` scaled by `floating_panel_scale`.
- A panel's position is only set on first creation (`with_position`); after
  that the OS owns it via drag, and the viewport's `outer_rect` is read back
  each frame to update `floating_positions` (persisted to
  `settings.panel_layouts` when it changes). A profile switch re-sends each
  panel's position once (#599). Panels without a saved position stagger
  diagonally from `[100.0, 80.0]`.
- Each panel draws its own drag zone (top 24 px) and padlock hit-rect inline;
  dragging is triggered by a raw `just_pressed` check in that zone rather than
  `egui::Sense::drag()`, so it can call `win32_behind::prepare_for_drag` first
  when the window layer is "Always Behind" (`SC_MOVE` needs the window
  active, which `WS_EX_NOACTIVATE` normally prevents).
- The per-panel lock toggle flips `floating_lock_arc`, shared across all
  panel viewports.

#### Updates (`update_check.rs` + `windows/updater.rs`)

`update_check.rs` is plain blocking I/O: `check(channel)` fetches `latest.json`
and compares it with `APP_VERSION` (the tag's version from the release build,
so an RC knows it is one; `Cargo.toml`'s in local builds). On the "Release
candidates too" channel (Settings → General → Updates, #535) it also takes the
newest published pre-release's `latest.json` from GitHub's releases API and
uses whichever is newer; versions compare as semver, `1.51.0-rc.2` <
`1.51.0`. Details in "Update channels" in `docs/release.md`. `download()` streams the installer with a progress
callback and returns a `VerifiedInstaller`, `launch_installer()` runs it, and
`BUNDLED_CHANGELOG` embeds `CHANGELOG.md`. The installer is launched elevated,
so nothing unverified gets that far: the manifest's link must be a file in
this repo's GitHub releases, the download must match the manifest's SHA-256,
it must carry a valid Authenticode signature (`authenticode.rs`) from the same
publisher as the running app, and the file is kept open without write or
delete sharing from the check until the launch so it can't be swapped. The background check is a tokio task
spawned in `main.rs` (first check after 10 s, then every 6 h) that runs these
via `spawn_blocking`, downloads an available update, and drives
`windows/updater.rs`'s `UpdaterState`/`UpdateStatus` (shown by the Update
dialog and the clock panel's update badge).

#### `history.rs`

Session History window, opened via `TrayCmd::OpenHistory`. The sidebar lists
recordings (`ui_kit::list_item`: name, start or "Recording", duration,
pinned). The selected one shows its name and time span with Pin / Rename /
Show File / Delete… under it — renaming turns the title into a `TextEdit`
(Enter/Escape commit/cancel), Delete asks first (`HistoryState::confirm_delete`) —
then average/peak cards for CPU, GPU and memory. New recordings are named in
local time (`logging::default_session_name`; it used to be UTC). Selecting a
session loads its CSV rows on a background thread
(`spawn_load_rows`/`spawn_load_sessions`, guarded by an `AtomicBool` so a
second load while one is in flight is a no-op) and renders CPU/GPU/RAM/
network/disk/ping charts via `egui_plot`, one `Plot` per metric group linked
by a shared group id so hovering any chart shows a synced crosshair and
per-curve value readout across all of them. The list refreshes on open, after
any pin/rename/delete action, and whenever `TrayCmd::ToggleRecording` fires
while the window is open (otherwise a session ending while History is open
would keep showing it as still recording until a manual Refresh).

#### `autostart.rs`

Per-user Windows autostart via
`HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\Run`. Uses `winreg` for direct
registry access (no subprocesses). Also manages `StartupApproved\Run` to stay
in sync with Windows Settings → Apps → Startup.

#### `debug.rs`

`append_debug_log` (INFO) and the `log_debug` / `log_warn` / `log_error` level
variants (all via `append_debug_log_lvl` + the `LogLevel` enum), `reset_debug_log`,
`run_hidden_command`, `unix_now_secs`. Log lines are formatted as
`[YYYY-MM-DD HH:MM:SS] [LEVEL] message` using local time (`local_time`, on the `time` crate — #753).

`rigstats-debug.log` is rotated to `-prev` only at start, and the app can run
for days, so it is also bounded while running (#563): after each line the
open handle's size is checked, and over 1 MB (a normal session writes a few KB)
the file is cut to its newest 256 KB at a line boundary, through a temp file,
behind a line `debug log: over … KB — older lines cut`. Both binaries append
to the file, so every append and cut holds an OS lock (`File::try_lock`) on
`rigstats-debug.lock` — a separate file, so readers aren't blocked; the OS
frees it if a process dies. Without the lock within 250 ms a line is still
written but no cut is made; if it was another writer's stalled cut that held
the lock, that line can be lost with the file the cut replaces (#793) —
accepted, since waiting longer could hang the UI. Like the service's `LogFile` (#223). A cut drops
the session's first lines (settings dir, hardware); `debug-prev.log` keeps the
previous session's. `LineLimit` caps a line that can repeat: the poll loop's
`gpu: showing` at 10 an hour, then one `gpu: changes keep coming — next ones
not logged until <time>`.
No dependencies on other crate modules — safe to import from anywhere.

---

## Dashboard Panels

| Key | Panel name | Default | Data source |
| --- | --- | --- | --- |
| `header` | System Identity | ✓ | WMI · sysinfo |
| `clock` | Clock | ✓ | system time |
| `cpu` | CPU | ✓ | sysinfo · sidecar |
| `gpu` | GPU | ✓ | sidecar |
| `ram` | RAM | ✓ | sysinfo · WMI · sidecar |
| `net` | Network | ✓ | sysinfo |
| `disk` | Storage | ✓ | sidecar · sysinfo |
| `motherboard` | Motherboard | opt-in | sidecar · WMI |
| `process` | Processes | opt-in | `process_list` |
| `gpu_processes` | GPU Apps | opt-in | PDH `\GPU Engine` · DXGI · `process_list` |
| `battery` | Battery | opt-in | sidecar · WMI |
| `peripherals` | Peripherals | opt-in | sidecar (battery of wireless devices — which ones: [supported-devices.md](supported-devices.md#battery); disconnected ones greyed, #351) |
| `power` | System Power | opt-in | sidecar (derived, no new sensors) |
| `media` | Now Playing | opt-in | Windows' media sessions (`rigstats_backend::media`), read only while the panel shows |

Panel visibility and order are saved as a plain `Vec<String>` of keys in
`Settings.visible_panels` (`rigstats-backend/src/settings.rs`) — there is no
separate validation function; an unrecognized key is simply ignored by the
renderer's key→panel match. `Settings.compact_panels` (#596, part of the profile's
look) lists the panels drawn in their compact layout: CPU and GPU with a
temperature ring beside the load ring plus FREQ and POWER, RAM as a usage ring
with USED/FREE under its spec line (in line with the CPU's and GPU's model names), Network as UP / DOWN (the unit under the value) / LAN / WAN in the same columns; since #604 every other panel too —
Header (name as the title, model and profile chip centred beside a 90 px
logo), Clock (TIME, DATE, UPTIME), Disk (READ, WRITE, the hottest drive's
temperature labelled "TEMP D:"),
Motherboard (HOTTEST, VCORE — only when the board names a Vcore rail — and FAN under the board's name), System Power (the
total as a ring of the PSU or reference watts, then CPU, GPU, OTHER), Battery
(a charge ring, TIME LEFT or STATUS while charging, POWER), and the list panels
Processes / GPU Apps (top `COMPACT_LIST_ROWS` = 3; GPU Apps shows the GPU
each app runs on, not its engines) and Peripherals (no bars; at most three,
the lowest batteries, and "+N more" on the title's line), whose rows are
`COMPACT_LIST_SCALE` bigger. A `CompactCell::Stat` label is a
`Cow<'static, str>` so it can carry data ("TEMP D:"). All compact
panels are one height: `panels::with_compact_height` (called by
`DashboardView::draw_one_panel` and the floating panels) records each one's own
height and stretches it to the tallest compact panel's from the last frame
(`compact_height`).
The height is measured, not fixed, because some egui spacing doesn't scale.
The ring panels (CPU, GPU, RAM) are the tallest and set it; every other one
fits in their height with real-looking data
(`dashboard::tests::the_ring_panels_set_the_compact_height`; the Network
panel's old two-row layout was 140 px against their 120, which left every other
panel airy), and all are one height
(`dashboard::tests::every_compact_panel_is_one_height_at_every_scale`). A
shorter panel isn't packed to the top: half of what it lacks goes above its
body (`panels::body_pad`, after the title; Header and Clock, which have none,
are centred whole), the rest below, and its own height is recorded without that
pad. In `compact_row` a stat beside a ring has its value on the line of the
ring's number ("12%  54°C  4.70 GHz  37 W"), its label above. No graphs or per-core bars, and no
fixed `PANEL_DATA_H` height. The CPU, GPU and RAM rows are laid out by
`panels::compact_row`: each ring and value in an equal column across the
panel, centred, so they spread evenly at any width and scale. Their plain values (FREQ, POWER, FREE) are
`theme::C_VALUE` (white, like Network's), not the full panels' `C_TEXT`, for
contrast over a bright desktop behind see-through panels, and 17 px × scale
(full panels: 14) — as big as the rings' numbers, so a row reads as one; it
still fits the 360 px floating card (`panels::tests`). Which panels
offer it: `panels::COMPACT_PANELS`;
each panel's `draw` takes `compact`, passed by `DashboardView::draw_one_panel`
and by the floating panels (`DashboardRuntime::is_compact`). A compact floating
card is `panels::COMPACT_FLOATING_W` (360) wide before the panel scale instead
of 450, so it can be scaled up to read without growing as wide as a full one;
the CPU/GPU logo is 30 px tall instead of 38 (`panels::logo_size`), as tall
as the title and model name. The model name is capped at 44 characters, so it
ends before the logo at every scale (`panels::tests`). In the landscape grid a
row of compact panels only is as tall as its tallest panel, not a full
panel's 224 px × scale: `theme::panel_frame` leaves each panel's own height
(`panel_natural_id`), the grid keeps it per panel and sizes the row from
last frame's values, and asks every panel in the row to stretch to it
(`panel_stretch_id`) so the frames end in line. Outside Fill Screen the window
fits the shorter strip; with Fill Screen (and in the wallpaper) the row is
centred in its cell. A row with a full panel is as before (`dashboard::tests`).
The GPU title row is as tall as its text (`interact_size.y = 0`), so its rings
line up with the CPU's beside it.

---

## Diagnostics Export

Invoked from Status dialog → **Collect Diagnostics…**. Opens a native Windows
save dialog via `rfd::FileDialog` (Win32 requires STA; runs on a dedicated OS
thread). Produces a self-contained ZIP for bug reports.

### Collection flow

1. Native save dialog opened on a blocking OS thread
2. On cancel → `Ok(None)`, no file written
3. On confirm → assemble and compress the following files, return path to UI

### ZIP contents

| File | Source | Key fields |
| --- | --- | --- |
| `manifest.json` | inline | Unix timestamp + `update_check::APP_VERSION` (e.g. `1.51.0-rc.3`) |
| `debug.log` | `std::fs::read(debug_log_path)` | Current session: first lines include `settings dir`, `os_dark_mode`, settings summary — unless the log grew past 1 MB and was cut to its newest 256 KB (first line `debug log: over … KB — older lines cut`, #563). Ends with `shutdown: clean` on normal exit. |
| `debug-prev.log` | `rigstats-debug-prev.log` (renamed from `debug.log` on previous startup) | Previous session log — preserved so crash evidence survives restart. Missing `shutdown: clean` at end = crash. |
| `install.log` | `%PROGRAMDATA%\se.codeby.rigstats\` | Written by NSIS installer |
| `settings.json` | `rigstats-settings.json` read from disk | All persisted user settings |
| `sidecar-log.txt` | `%PROGRAMDATA%\se.codeby.rigstats\rigstats-sensor.log` | Sidecar file log: start/stop, per-client connect/disconnect, and Control Center outcomes (#207): every profile apply/rollback with its reason, failed fan verifies (header, commanded vs. read-back duty), fan identify results (`control/1 -> Fan #2 (...), Fan #5 (...)`), safety overrides. Since #219 also fatal unhandled exceptions, start failures and unexpected pipe errors with stack traces; since #242 also earlier crashes no handler could log (a native access violation inside a driver call): at start the service copies its ".NET Runtime" 1026 / "Application Error" 1000 entries since the last one logged (`crash-report-mark.txt`) from the Windows event log, with the stack — plus a line per new crash dump (#220: WER `LocalDumps`, set by the installer, writes minidumps of `rigstats-sensor.exe` to `%PROGRAMDATA%\se.codeby.rigstats\dumps`, newest 3; the service locks that folder to SYSTEM/Administrators, so the dump itself is not in the ZIP). Local time with UTC offset. No parsed sensor values. Since #374 also the hardware worker's crashes and hangs (with the hardware it was reading), its restarts, and hardware left out after repeated crashes. Since #438 also each ROG mouse and headset settings read that differs from the last: what it was read as and the raw replies (zero padding left out), for verifying a model. |
| `control-capabilities.json` | `ControlState.capabilities` (UI snapshot) | What the board supports: writable fan channels with min/max and their measured `drives` (channel→fan mapping, persisted in `fan-channels.json`), available curve sources, power schemes, CPU limit support (generation, PM table version, BIOS/min/current limits — or why unsupported), GPU power-limit adapters (name, PNP id, driver range, default/original/current), Curve Optimizer support (cores, per-core, BIOS/current offsets), lighting controller (firmware, zones — or why unavailable, e.g. Armoury Crate), the paired Hue Bridge (id, name, model, firmware, IP) with its rooms/zones and which follow the rig — never the key — and each device's `problem` (why its last background write failed, e.g. a Hue room whose bridge doesn't answer) |
| `lighting-devices.json` | `%PROGRAMDATA%\se.codeby.rigstats\lighting-devices.json` (written by the service after every device discovery — at start and when devices change) | Lighting devices RIGStats drives (Aura USB firmware + config table, Aura monitor config reply, LampArray kind/lamp count/update interval/report layout), conflict state (OpenRGB, Armoury Crate, Windows Dynamic Lighting), chosen Hue rooms with the bridge's id, model and firmware, and a scan of every HID collection (VID/PID, interface, usage page/usage, report lengths, product name; `known_as` null = not supported yet; `asus_mouse_settings` = a ROG mouse's own settings collection, #438). No HID paths or serials. Enough to add or fix a device from a user's export (#212) |
| `profiles.json` | `%PROGRAMDATA%\se.codeby.rigstats\profiles.json` | The service-owned profile store (power plan, fan curves, CPU limits, Curve Optimizer, GPU power limit, lighting incl. desk lamp) |
| `hue.json` | `%PROGRAMDATA%\se.codeby.rigstats\hue.json` — **not** in the diagnostics ZIP | The paired Hue Bridge (#215): id, name, model, firmware, IP, rooms/zones, which are chosen, and the application key (DPAPI-encrypted, machine scope). File ACL: SYSTEM + Administrators only |
| `sensor-tree.txt` | `%PROGRAMDATA%\se.codeby.rigstats\sensor-tree.txt` | Full LHM hardware/sensor tree written by the sidecar at service start — the raw input for `/sensor-fixture` |
| `sensor-tree-now.txt` | control pipe `sensor_tree`, asked when the ZIP is collected (`status::sensor_tree_now`) | The same tree read at collection time (#557). Next to `sensor-tree.txt` it shows a sensor that was there at start and went missing later (#556); without a control connection or an answer within 8 s it says why instead |
| `sidecar-service.txt` | `sc query` + `sc qc` + legacy schtasks | Service status, config, and any lingering LHM scheduled tasks |
| `hardware.json` | PowerShell `Get-CimInstance` | OS, CPU, GPU, board, RAM modules, disks |
| `environment.txt` | `std::env::var` | `USERNAME`, `USERDOMAIN`, `USERPROFILE`, `APPDATA`, `LOCALAPPDATA`, `COMPUTERNAME`, `PROCESSOR_ARCHITECTURE` — exposes child/standard account path redirections |
| `event-log.txt` | PowerShell `Get-WinEvent` | Windows Application Event Log: first RIGStats crashes of the last 30 days (".NET Runtime" 1026 with the managed stack, "Application Error" 1000, WER 1001 — #242), then other rigstats errors — catches crashes not recorded in the in-app log |
| `sysinfo.json` | sysinfo snapshot + WMI probe + RAM shell probe | See sysinfo diagnostics below |
| `displays.json` | `geometry::win_monitor::list()` + `pick_window_rect_for_profile()` | Each monitor's position/resolution, `is_primary`, and `is_selected` for the active dashboard profile |
| `gpu-engine.txt` | `gpu_process::dump_diagnostics()` | Raw PDH `\GPU Engine(*)` instance names/values + the full DXGI adapter list. The exact input `gpu_process::parse_instance`/`aggregate` consume — doubles as a ready-made fixture for `src-egui/fixtures/gpu-engine/` (see its README, and `/gpu-engine-fixture`). Blocks ~1s (PDH needs two collects spaced in time). |
| `driver-updates.txt` | PowerShell `Get-CimInstance` + `Get-WinEvent` (System, WindowsUpdateClient 19/20) | The graphics drivers installed now, and every driver Windows Update installed or failed to install in the last 60 days — the clue to #370, where Windows Update replaced the Adrenalin driver and AMD's ADLX crashed the service. Since #559 also the last 7 days of System-log events: display driver resets (`Display` 4101), the graphics drivers' own events (`nvlddmkm`, `amdkmdag`, `amdwddmg`), sleep/wake (Kernel-Power 42/107, Power-Troubleshooter 1) and unexpected restarts (Kernel-Power 41), each provider queried alone (one that isn't installed fails a query naming it) |
| `dashboard-now.json` | `lhm::diagnostics_now` (the last line `fetch_lhm_pipe` read, kept in `LAST_LINE`) | The last telemetry line the sensor service sent (`service_line`, as sent), its age, the `preferred_gpu` setting and `shown` — that line through `into_lhm_data`, i.e. what the dashboard shows (#559). With `sensor-tree.txt` it tells a value the service never read from one the app didn't show. The debug log's `gpu: showing <card> — temperature …, power …` lines (written when the shown card or whether its temperature/power are there changes) give the time it changed — at most 10 an hour, then `gpu: changes keep coming — next ones not logged until <time>` (#563) |
| `gpu-worker.txt` | `%PROGRAMDATA%\se.codeby.rigstats\gpu-worker-crash.marker` via `status::gpu_worker_status` | Whether the GPU worker crashed or hung this boot, the driver files and the reason (#370) |

### `sysinfo.json` — key fields

| Field | What it tells you |
| --- | --- |
| `cpu_brand`, `cpu_count` | sysinfo's view of the CPU at collection time |
| `total_memory_mb`, `used_memory_mb` | sysinfo memory snapshot |
| `wmi_available` | `probe_wmi_status()` at collection time (`SELECT Caption FROM Win32_OperatingSystem`). `false` means WMI is unreachable, so every detection falls back to PowerShell (slow) or comes back empty |
| `sysinfo_available` | Always `true` (kept for format compatibility) |
| `ram_spec_probe` | Stdout of an independent PowerShell `Win32_PhysicalMemory` query ("<type> <speed> MT/s (<n> DIMMs)"), to compare with the `hardware: ram_spec=` line in `debug.log` when RAM detection looks wrong |

The detected startup values themselves (`ram_spec`, `ram_details`, `mb_board`,
`model_name`, `system_brand`, `gpu_name`, `gpu_names`, `ping_target`,
`battery_present`, `disk_model_map entries`) are logged as `hardware: …` lines in
`debug.log`.

---

## Resource Budget

What RIGStats may cost the PC it watches (#463, part of #462), and what it
costs today. Measure with `tools/measure-resources.ps1` (see `tools/README.md`).
It only reads Windows' performance counters, so WmiPrvSE can be measured with it.

**Targets**

- About 1 % of one core in steady state for the app, with the dashboard showing
  and no dialog open.
- No WMI query every second on a desktop. WMI work lands in `WmiPrvSE.exe`,
  where Task Manager doesn't charge it to RIGStats.
- Handles and threads stay flat over an hour, with no drift.

**Baseline (2026-10-19)**

Measured on the owner's PC: 16 logical cores, a desktop with no battery, the
dev sidecar running. Each variant ran 10 minutes, sampled every 10 s, starting
30 s after launch. CPU is a percentage of one core.

| | A: installed 1.50.0 | B: release build with #471 + #505 |
| --- | --- | --- |
| App CPU, after the first 2 min | 2.59 % | 2.48 % |
| WmiPrvSE busy samples | 48 of 60, avg 0.20 % | 0 of 38 |
| App working set / private | ~220 / ~355 MB | ~220 / ~355 MB |
| App GPU dedicated memory | 214 MB | 214 MB |
| App threads / handles | 54 / ~1 090 | 54 / ~1 090 |

Results:

- **WMI (verified).** Since #471 and #505, a desktop never asks WMI for the
  battery. `GetSystemPowerStatus` answers first, and WmiPrvSE stayed idle in B.
- **Service.** The hardware worker uses about 2.2 % of one core and the service
  process about 0.35 %. The variants differ only in the app, so this is the
  service's own share.
- **Startup burst: AMD's driver, not RIGStats (verified, #515).** For about
  90 s after start, one thread takes a whole core. It is not RIGStats code: the
  thread starts in AMD's driver (`amdxc64.dll` for D3D12, `amdvlk64.dll` for
  Vulkan), its `cdb` stacks hold only driver frames, and it polls, mostly in
  the kernel.

  | What runs | Burst |
  | --- | --- |
  | RIGStats normally (D3D12 + DComp) | yes |
  | RIGStats with DComp off (Vulkan) | yes |
  | RIGStats on the iGPU, a different driver version | yes |
  | A bare eframe window, D3D12 or Vulkan | yes |
  | A bare eframe window, OpenGL | no |
  | A wgpu device with no window | no |

  OpenGL would avoid it, but DComp transparency needs D3D12, so the app keeps
  D3D12. Which Adrenalin feature causes it is a hypothesis, not tested: the
  overlay or metrics, Anti-Lag, Chill and Fluid Motion Frames are the
  candidates. Whether NVIDIA or Intel GPUs see it is also not tested.

  How it was found: CPU per thread with `GetThreadDescription` and the thread's
  start address (`NtQueryInformationThread`, class 9), then `cdbX64 -pv -p
  <pid> -c "!runaway 1; ~*kn 25; qd"` from WinDbg.

  Also on a Radeon 890M (ROG G14, driver 32.0.21036.1002, #663): every
  process that renders gets its own burst — the wallpaper host ~30–60 s, the
  main app ~60–120 s — and then 2–3 % (1.52.0 and main alike). In the burst
  the thread loops on zero-timeout `WaitForSingleObject` and `Sleep(0)`. It
  ends sooner when the app draws more often (a frame every 250 ms: ~5 % in the
  first 35 s instead of ~100 %), but that costs ~2.5 points of one core for
  good, so the app keeps one frame a second.

  On the owner's RX 9070 XT (Ryzen 7 9800X3D, driver 32.0.32015.7029, renders
  on the 9070 XT, #663), wallpaper mode, % of one core:

  | | 15–35 s (host / main app) | from ~50 s, up to 380 s |
  |---|---|---|
  | 1.52.0, 3 runs | 101 / 0.7, 101 / 0.9, 100 / ~1 (10 s windows: host 100 % from 1 s to ~45 s) | 0.6–1.7 % each |
  | main after #664, 2 runs | 0.8 / 1.4; host 9 → 1, main app 97–102 (10 s windows: host 100 % 1–11 s, main app 100 % ~12–45 s) | 0.6–2.3 % each |
  | main + the `WindowContent` refactor (no behaviour change), 3 runs | 1.6 / 101, 1.5 / 101, 0.6 / 101 (one run: main app still 64 % at 60–80 s) | 0.7–1.7 % each |

  So #664 did not shorten the burst: in main it moves from the host to the
  main app in four runs of five (1.52.0's main app had none in three), and
  with 10 s windows both versions spend ~45 s of a whole core in total. Why
  the main app gets it since #664 is not known, nor whether it is the same
  `amdxc64.dll` thread there (not traced on this PC; CPU per thread with the
  start address in both processes during the first minute would show it). One main run showed no
  burst after 15 s at all; the 20 s windows can't say whether it came
  earlier. The burst's start and length vary
  between runs, so one window can show it or miss it. **Measure CPU from two minutes
  after start** (`tools/measure-startup-cpu.ps1`); a window right after start
  only measures the burst.
- **Steady state.** About 2.5 % against the 1 % target. This is the
  baseline; the changes below brought it to ~0.95 %.

**Where the steady-state CPU went, and what changed it (2026-10-20)**

Found with CPU per thread, then `QueryThreadCycleTime` laps around each
section of `poll_loop`, both from temporary code that was then removed.

| Change | App CPU (% of one core) | Evidence |
| --- | --- | --- |
| Baseline (1.50.0 + #505) | ~2.4–2.7 | one rayon thread per core took ~1.3 % together |
| #517: sysinfo without `multithread` (no rayon pool) | 1.10–1.62 | A/B 2.41 → 1.22; threads 53 → 38; a refresh takes 7–8 ms on one thread |
| #518: `process_list.rs`, one `NtQuerySystemInformation` call | **~0.95** | the process part went from ~27 M to ~13 M cycles a tick; two rounds gave 0.95 and 0.96; ~140 fewer handles |

Remaining split of `poll_loop` before #518, which cost ~0.75 % in total:

| Section | Share | Note |
| --- | --- | --- |
| process refresh | ~80 % | halved by #518 |
| GPU Apps PDH (`gpu_process`) | ~9 % | |
| microphone mute (`microphone::current`, COM) | ~5.5 % | |
| everything else | ~6 % | |

What is left in the process part is the call itself, ~90 % of it; sysinfo
made the same call. Going lower means reading the list less often than once a
second. For example, when Processes and GPU Apps are hidden, disk throughput
could come from Windows' disk counters instead; that changes what the numbers
mean. Not done.

**The sensor service (2026-10-20, verified, #469).** The hardware worker uses
~2.15 % of one core. Almost all of it is LibreHardwareMonitor's hardware reads:
the parts add up to the worker's own CPU, and .NET, the progress lines and the
extract together are under 1 %. Per one-second sample on the owner's PC:

| Hardware | Share | Per read |
| --- | --- | --- |
| RX 9070 XT (dGPU) | ~27 % | 5.5 ms |
| Radeon iGPU | ~27 % | 5.4 ms |
| NVMe (SMART) | ~16 % | 4.8 ms |
| DIMM SPD temperatures (2) | ~11 % | 2 × 1.1 ms |
| Motherboard Super I/O | ~9 % | 1.9 ms |
| SATA disk | ~6 % | 7 ms |
| CPU | ~4 % | 1.2 ms |

Not done, measured as possible:
- disks and DIMMs every 5 s (~0.5 % of one core)
- the iGPU only when it is the displayed GPU (~0.6 %)

**When to optimise.** Only for what users notice: the experience, or resources
taken from a game. Fractions of a percent of one core, or minutes of battery on
a laptop that runs 6–7 hours, are not worth the code (owner's decision,
2026-10-20).

**An hour with #517 + #518 (2026-10-20, verified).** 120 samples, 30 s apart,
with the PC in use for builds and tests meanwhile:
- handles 942 → 939 (926–956)
- threads 35–39
- private bytes 352.8 → 353.8 MB
- GPU memory flat at 214 MB
- CPU 1.12 % of one core on average, noisier than the quiet runs because the
  PC was busy

The working set dropped to 84 MB at one point and came back: Windows trimming
it, not the app. No drift.

**The Now Playing spectrum (#719, 2026-11-06, verified).** The owner's PC
(RX 9070 XT, 16 logical cores), release builds, the dashboard showing Clock,
Now Playing and CPU with music playing; each variant 3 minutes, sampled every
10 s, after 150 s (AMD's start-up burst, #515). CPU in % of one core, for the
process that draws: the app in the Normal layer, `rigstats-wallpaper` in the
desktop wallpaper.

| | Off | Calm (10 fps) | Smooth (30 fps) |
| --- | --- | --- | --- |
| Normal layer | 1.69 % | 5.60 % (peaks 10.4) | 8.97 % |
| Desktop wallpaper | 1.20 % | 2.64 % | 4.15 % |

- Drawing is most of it. A throwaway build with fake bars and no audio cost
  6.56 % at 20 fps and 8.60 % at 30 fps in the Normal layer, and 4.13 % at
  30 fps in the wallpaper. Capturing and the FFT add about a point at most.
- The Normal layer costs more than the wallpaper for the same frames.
  Hypothesis: there the whole window is redrawn, not only the panel. Not
  tested.
- GPU engine use in the Normal layer: 0.02 % off, 0.42 % at 30 fps. The script
  doesn't read the wallpaper host's GPU.
- Not measured: a laptop on battery (the G14).
- Styles (#732), Normal layer, 30 fps, gradient. Mountain, the heaviest shape
  (a filled mesh), cost 9.10 %, the same as bars (8.97 %): the style hardly
  matters, the frame rate does. Neon lines measured 3.61 % with half the GPU
  use, which suggests fewer frames were drawn. Hypothesis: the window was
  partly covered while the owner used the PC. Undetermined; measure again on
  an idle PC.

**A screen panel (#737, 2026-11-16, verified).** The same PC, a release build
of a throwaway spike: a borderless window covering a 2560×1440 screen in the
Normal layer, the spectrum (bars, gradient) across its width plus a
cover-sized box and the title, music playing; the dashboard showed Clock, Now
Playing (its own spectrum off) and CPU. 3 minutes per variant, `rigstats.exe`.

| | CPU, % of one core | GPU engine | GPU memory |
| --- | --- | --- | --- |
| No screen window | 1.1 % | 0.01 % | 208 MB |
| Screen window, 10 fps | 2.5 % | 0.19 % | 254 MB |
| Screen window, 30 fps | 4.2 % / 4.0 % (two runs) | 0.55 % | 255 MB |

- The window adds about 1.4 % of a core at 10 fps and 3 % at 30 fps: the frame
  rate costs, not the size.
- Not measured: the real layout (cover texture, blurred background), the
  desktop wallpaper, a 4K screen, the G14 on battery.
- Seen once, unexplained: the baseline used a full core for ~25 s about a
  minute after start, then ~1 %; those samples are left out.

**A screen panel in the desktop background (#737, 2026-11-16, verified).**
Release build, the same PC: Now Playing transparent on a 2560×1440 screen in
WorkerW, the ring around the cover at 30 fps (Smooth), music playing; the
dashboard in a normal window with floating panels (its own Now Playing panel
also with the Smooth ring). 90 s after 40 s of settling.

| Process | CPU, % of one core | Memory |
| --- | --- | --- |
| `rigstats-wallpaper` (the panel only) | 3.6 % | 207 MB |
| `rigstats` (dashboard, its own spectrum) | 9.4 % | 246 MB |

- The host costs what the window did in the spike (4 % at 30 fps): drawing
  in WorkerW with transparency adds nothing measurable. GPU not measured.
  Round 2, the same way (2026-11-07): star field 8.97 %, oscilloscope 8.94 %,
  both with normal GPU use (0.43 / 0.46 %): no more than bars.
  Round 3 (2026-11-07): the ring around the cover 9.01 %, the same as bars.

That is well over the ~1 % target, so the spectrum is off by default and set
per profile. It runs only while something plays and the panel is shown in
full; otherwise there are no extra frames and no capture, and the cost is the
Off column.
---

## Design Decisions

### Sensor identification

- **Disk temperatures** are matched to drive letters by physical disk model name
  (startup WMI query) rather than by index. Index-based matching silently assigns
  temperatures to the wrong drives when a USB device is inserted.
- **LHM disk sensors** come from every `HardwareType.Storage` item, whatever its
  id: LHM names it after the drive's bus (`/nvme/`, `/ahci/`, `/usb/`, `/raid/`
  for an NVMe behind Intel RST/VMD, …), and a list of those prefixes dropped
  drives twice (#610, and `/raid/` on an ASUS ExpertBook). The Warning/Critical
  threshold sensors are left out and the hottest of the rest is kept.
- **RAM DIMM temperature** uses `SensorId` prefix `/memory/dimm/` with suffix
  `/temperature/0`. Each DIMM slot exposes 6 temperature-category sensors;
  index 0 is the actual reading, indices 1–5 are resolution and threshold limits.
- **CPU temperature** is restricted to `parent == "Temperatures"` to prevent the
  Intel CPU Package *power* sensor (same name, different parent) from being
  returned instead of the thermal sensor.

### Data sources

- **Processes and disk throughput** come from `process_list.rs`: one
  `NtQuerySystemInformation` call returns every process with its CPU times,
  working set and I/O byte counts, the source Task Manager reads too. sysinfo's
  process refresh asked the same call and then opened every process for five
  more calls each, ~1 300 calls a second; it also couldn't open protected
  processes (System, Memory Compression), which now count. Disk read/write is
  the sum of every process's bytes since the last tick (#463).
- **Network throughput** always comes from sysinfo, not LHM. Sysinfo reads the
  same OS counters as Task Manager. LHM tracks adapters by GUID and can latch
  onto a VPN or Hyper-V bridge, producing near-zero readings.
- **GPU identification** anchors on the `GPU Memory Total` sensor with the
  highest value, selecting the dGPU over iGPU on multi-GPU systems without
  hardcoding device names.

### Reliability and correctness

- **No tick overlap by construction** — `poll_loop` is a single `loop { ...;
  tokio::time::sleep(1s).await }` on one task, not a re-entrant timer callback,
  so there is no possibility of two ticks running concurrently or out of order.
- **Sidecar pipe read failures are per-tick, not sticky** — `fetch_lhm_pipe`
  returns `Option<LhmData>`; on a failed/timed-out read it returns `None` for
  *that* tick only (logged via `lhm_process::track_lhm_connection_state`, throttled
  to once per 30 s). There is currently no last-known-good LHM sample kept
  across ticks, so LHM-derived fields go blank for the duration of an outage
  rather than holding the previous value — non-LHM data (sysinfo, WMI) is
  unaffected since it's sourced independently each tick.
- **Notifications are Windows toasts sent as RIGStats** (`notify.rs`, #447).
  Alerts (`alerts::pending_alerts`, fired from `main.rs` with per-alert
  cooldowns, #179), a profile switch that failed, the fan safety override and
  the microphone toggle call `notify::send` on a background thread. The toast
  is sent under the app id `se.codeby.rigstats`; an unpackaged app gets that
  id's name and icon from `HKCU\Software\Classes\AppUserModelId\<id>`, which
  `notify::register` writes at start-up (icon file next to the settings) and
  the uninstaller deletes — `notify::tests` checks the two use the same key.
  Until 1.50 notifications were balloon tips from a hidden PowerShell, shown
  as "Windows PowerShell".
- **Windows can turn the notifications off** (#449). `notify::watch_setting`
  reads `ToastNotifier.Setting` every 3 s on its own thread; when it is off
  (for RIGStats, for all apps, or by policy) Settings → Notifications and
  Status → Problems show `problems::notifications_off`, with "Open Windows
  settings" (`ms-settings:notifications`) unless a policy decides. Do Not
  Disturb isn't reported, checked on Windows 11 (2026-10-18): with it on,
  `ToastNotifier.Setting` stays `Enabled` and `SHQueryUserNotificationState`
  says `QUNS_ACCEPTS_NOTIFICATIONS`. Only undocumented state shows it, so
  RIGStats doesn't try; Troubleshooting tells the user instead.
- **A problem's button is decided in one place** (`windows::action_effect`):
  every window carries it out through `run_problem_action` or, without
  `OpenRequests` (Status, Updates), `perform_local` — so no window can miss a
  kind (Status once ignored "Open Windows settings", #449).

### Window placement

- `pick_window_rect_for_profile` (in `src-egui/src/geometry.rs`) targets a monitor only when its resolution **matches** the active profile (both dimensions within ~10 %); among matches it picks the closest fit, so a dedicated strip/secondary that fits the profile is used automatically. When no monitor matches it falls back to the **primary** monitor (top-left at the virtual origin `0,0`), then to the first monitor. Both orientations use this path, so a portrait/side profile lands on a resolution-matching screen or the main screen rather than any small portrait monitor. The pure selection step is `select_profile_monitor`, which is unit-tested. The egui window is positioned at the chosen monitor's top-left origin.
- **Position carry-over on profile change**: switching display profiles keeps the window at its current position when it is still on a connected monitor, instead of re-targeting a monitor. `fixed_window_geometry` (settings reload) and startup return `last_fixed_pos` (the window's current outer position, tracked each fixed-mode frame and validated by `guard_panel_position`) and only auto-target the profile-matching monitor when that spot is off-screen. Skipped in fullscreen (which snaps to the filled monitor) and overridden by a pin; `last_fixed_pos` is frozen while the window is parked off-screen for wallpaper mode.
- **Pinned dashboard**: when `Settings::dashboard_pinned` is set, the non-floating window restores its saved position from `Settings::pinned_positions[profile]` (via `pinned_position()` / `guard_panel_position`) instead of auto-targeting — both at startup (`main()`) and on settings reload (`fixed_window_geometry`). A padlock in the fixed-mode drag strip toggles the pin and captures the current position. See CLAUDE.md → "Pinned dashboard (non-floating)".
- **Following the screens' layout** (#690): a game in exclusive fullscreen at a lower resolution than the main screen's (Spore) narrows the main screen, and Windows moves a screen to its right left by the difference — nothing moved the dashboard, which ended up off every screen. `geometry::LayoutWatch` asks `EnumDisplayMonitors` once a second for each screen's device name and rect; on a change `follow_layout` moves a window as far as its screen moved (same place on the same screen, by device name), and back when the game ends. The main app moves the fixed window or the floating panels (`app/main_window.rs`, `follow_screen_layout`); the wallpaper host moves its windows in WorkerW (`win32_wallpaper::move_to_screen`) — there a window keeps its place relative to the virtual screen, so it doesn't follow its screen by itself. Logged as "screens: layout changed — …; moved …". Seen and verified on the owner's rig with a temporary 1920×1080 mode (`ChangeDisplaySettingsEx` + `CDS_FULLSCREEN`, what such a game does): before, the dashboard left the small screen; after, it stayed, in the Normal layer and in Desktop wallpaper.
- The egui window is borderless and undecorated — `eframe::NativeOptions` sets `decorated: false`.

### Dashboard profiles & orientation

- Profiles are named with an orientation prefix: `portrait-*` (tall, e.g. `portrait-xl` 450×1920) and `landscape-*` (wide, e.g. `landscape-xl` 1920×450). Each landscape profile is the transpose of the matching portrait profile; `*-side` portrait profiles map to `*-top` landscape profiles. `profile_is_landscape(profile)` (key prefix check) drives the orientation branches.
- **Portrait** renders all visible panels in a single vertical stack; the window width is fixed to the profile width and the height fits panel content per frame.
- **Landscape** renders panels in an **adaptive grid** (`RigStatsApp::render_landscape_grid`). The column count is chosen to maximise the per-cell content scale (ties broken toward fewer rows); every cell is the same size and the panel content scale `sc` is derived from the cell dimensions, so panels shrink/grow to fill any landscape resolution. The window is fixed to the full profile size (no per-frame content-fit). Header and clock are ordinary equal-sized cells.
- Both orientations share `draw_one_panel`, so every panel, theme, and threshold works identically; floating mode is orientation-independent (each panel is its own positioned window).

### Floating mode

- **Stats delivery** — the single egui window receives `StatsPayload` from the poll thread via `mpsc::Receiver` and passes data to each panel's `draw()` call. No separate broadcast needed.
- **Drag** — panels in floating mode render a drag-zone overlay (three dots + padlock icon) painted directly onto the panel rect via `ui.painter()`. A click on the padlock toggles lock state via an egui temp-data key `"toggle_lock"`.
- **Position persistence** — floating panel positions are stored in `settings.panel_layouts` (keyed by panel key), per Control Center profile (`profile_panel_layouts`, #599), and written to `rigstats-settings.json` when a panel moves.

### Desktop wallpaper mode (WorkerW)

- **Why a separate process** — `window_layer == "wallpaper"` reparents a window into the desktop `WorkerW` (between wallpaper and icons) so it survives `Win+D`. A child window is destroyed when its parent is — cross-process included — so an Explorer restart would destroy the reparented window. Reparenting the *main* window would therefore kill the app; instead a dedicated **`rigstats-wallpaper`** host process owns the wallpaper window, and the main app supervises it.
- **Supervisor** (`RigStatsApp::update_wallpaper_mode`, called each frame) — on entering wallpaper mode the main app parks its own window off-screen and spawns the host, which becomes the dashboard's poller. Each frame it also sets its own `poll_loop`'s `PollMode`: `Light` in wallpaper mode (the main app still renders the overlay and the tray hover card and checks the alerts, so it keeps polling — the sidecar serves both processes from one shared sample; per-app lists and session recording are skipped so the host alone records; a paused mode used to stop all of that, #299). Since the parked main window renders nothing by itself, the supervisor keeps a frame a second there (`request_repaint_after(1 s)`) — each frame drains the poll channel and checks the alerts — and fixed mode skips laying out the panels while parked. The poll loop hands samples over with `try_send`: with blocking `send`, a full 4-sample channel stalled it until the service dropped the client for not reading ("Client has not read for 10 s"). Cost measured on the owner's rig: ~1–3 % of one core for the main app in wallpaper mode, and `Full` outside wallpaper mode. It relaunches the host if it exits (covers an Explorer restart that destroyed the host's window) and kills it on leaving the mode or quitting. With floating panels on (#170) the host draws them instead of the dashboard, and the main app draws none of its own (`main_window.rs` forgets its panel windows while the layer is the wallpaper, so they open fresh at their saved places on leaving).
- **Host** (`bin/wallpaper.rs`) — a minimal eframe app. Its own (root) window is a transparent 1×1 px anchor; the dashboard is drawn in a separate viewport (`render_windows`, `WindowContent::Dashboard`) so that it takes the same path as the floating panels — one way to create, reveal (DComp burst), attach and fit a window (#664). The CPU cost after AMD's start-up burst is the same as in 1.52.0, which drew the dashboard in the root window: ~1 % for the host on an RX 9070 XT (9800X3D) and 2–3 % on a Radeon 890M (#663; the ~100 % first reported was the burst, see "Startup burst" above). The dashboard window fits the dashboard rather than filling the monitor (that would break panel proportions): its width is the profile width, and its height the content's (`compute_window_height` / `compute_landscape_window_height` at creation, then a per-frame fit of the window's real height to the content's — otherwise the leftover of the full profile height renders as a black gap below). The content is measured in a `ui.scope` inside the `CentralPanel`, not with the panel's `ui.min_rect()`: egui's `CentralPanel` expands that to the whole window, so the fit could only grow, and a landscape dashboard of compact panels stayed at its 464 px estimate instead of 243 px (seen on the owner's desktop after #664; 1.52.0, drawing in the root window, had 243). The fit sends at most two `InnerSize` per window after start and then none — the second follows the DComp burst's own resize — at egui zoom 1.0, 1.25 and 1.5 (verified with temporary logging on the owner's 100 % monitors, before the `ui.scope` change; after it, a landscape window read back 10 times over 10 s stayed at 243 px; real Windows display scaling of 125 %/150 % not tested). Centred on the matching monitor, so the wallpaper shows around it. Once the host decides to close (wallpaper mode left, another profile or panel layout) it shows no window again in the frames before it exits: a viewport left out of one frame is destroyed, and showing it again created a fresh top-level window outside WorkerW — a white flash on leaving wallpaper mode after #664 (seen by the owner; a visible top-level `RIGStats Wallpaper — dashboard` window for ~100 ms in 2 runs of 2, none in 1.52.0 or after the fix in 3 runs). Renders the shared `DashboardView`. On the first frame it caches its own HWND (via `FindWindow`, before reparenting — afterwards the window is a WorkerW *child* and `FindWindow` can no longer find it) and attaches. It re-attaches each tick if `is_attached` reports it was detached, and exits if its parent PID (`RIGSTATS_PARENT_PID`) disappears so it never orphans.
- **Floating panels in the wallpaper** (#170) — when the profile uses floating panels, the host's own window is a transparent 1×1 px anchor and every visible panel gets its own window (`render_windows`, `WindowContent::Panel`), at its saved floating position (`panel_layouts`, else floating mode's default), with the floating panels' hide-until-settled DComp burst (#169). Each is reparented into WorkerW as soon as it exists, still hidden, and re-attached when Explorer rebuilds the hierarchy. A change of position, of the panels shown, of their size or compact state, or of floating on/off restarts the host (`panels_layout`): positions are only given while a window is still top-level, so a fresh host is the simple way to move them. Panels are placed in another layer first, as the dashboard is. **Known limit (seen on the owner's desktop):** panels that overlap clip each other — the upper one shows the wallpaper, not the panel under it — because they are sibling child windows of the WorkerW (hypothesis: Windows clips siblings), unlike top-level floating windows, which blend.
- **Screen panels in the desktop background** (#737) — a screen panel with **Where: Desktop background** is a window of the host covering its screen (`WindowContent::Screen`, `sync_screen_windows`: added when it is to show, left out — so destroyed — when not, made again when its screen's rect changed), in WorkerW like the dashboard. The main app keeps the host running for it in any window layer (`WallpaperSupervisor::supervise`'s `panels`, from `screen_panels::any_in_desktop`); without the wallpaper layer the host shows no dashboard (`hosts_dashboard`, fixed for its life: entering or leaving the layer restarts it), polls `Light` (Now Playing only; the main app polls fully and records) and closes when the settings on disk have no such panel left. Both sides read the same settings — the Control Center's preview writes them to disk — so they agree; a file edited behind the main app's back makes the host close and be started again until the supervisor gives up (seen in a test, 2026-11-16). **Background: Transparent** draws no backdrop (`draw_screen`'s `with_backdrop`), so the picture behind shows through the DComp window; every line of text has a soft shadow for a light picture. Verified on the owner's desktop (2026-11-16, debug build with the dev sidecar, a copy of the settings): the panel attached to WorkerW on the left screen above Wallpaper Engine's wallpaper (opaque cover: the screen's corners read the panel's grey 8,8,8); choosing **Desktop background** in the Control Center started the host within a second and showed the panel, **Transparent** showed the ring and cover over the Wallpaper Engine picture with the text readable, and going back to **Window** closed the host cleanly ("host exited cleanly") while the main app's window took the screen. Not verified: a portrait screen, a screen at another scale, the dashboard itself in the wallpaper layer together with a panel. **Wallpaper Engine behind a transparent panel** (the owner's, set to pause when another application is fullscreen or maximized): the owner saw its picture stand still at first and start moving after a while. Not reproduced: a 200 px corner where the panel draws nothing changed in every second of 60 s from the app's start, with the panel as much as without it (about 220 of 2,500 sampled pixels a second; 2 runs each), also when the panel had been a window covering the screen just before (2 runs). The first measurement, in the bottom corner, was wrong: the panel's own spectrum bars were drawn there. A hypothesis that Wallpaper Engine stays paused for a while after a covering **window** panel is moved to the desktop background was ruled out (2026-11-16): switched in the Control Center after 20 s as a window, the picture moved from the first second — by the measurement (60 of 60 seconds) and by the owner's eye ("directly"). The freeze seen earlier happened during a test that restarted the app about twenty times; its cause is not known and it has not been seen since.
- **Positioning** — the host window is placed at `Settings::wallpaper_position` (absolute screen coords, so it encodes both *which* monitor and *where*) when that point is still on a connected monitor, else centred on the profile-matching monitor. The supervisor captures that position from the main window's last on-screen position when **entering** wallpaper mode and persists it before spawning the host, so the workflow is: position the window in a normal layer, then switch to wallpaper. Leaving wallpaper mode restores the window to that spot. The host's dashboard leaves the main window's empty drag strip at its top (`DRAG_HANDLE_H` plus egui's item spacing, 17 px) and is 2 px narrower in portrait like it, so the two cover the same pixels: without the strip the panels sat 17 px higher in wallpaper mode (measured on the owner's desktop, portrait and landscape, also in 1.52.0). Verified to coexist with Wallpaper Engine (WE paints the wallpaper into the WorkerW; our child window sits above it).
- **WorkerW discovery** (`win32_wallpaper::find_wallpaper_workerw`) — Windows 11 keeps the wallpaper `WorkerW` as a *child* of `Progman` (checked first, no spawn); older Windows 10 needs `SendMessageTimeout(Progman, 0x052C)` then the top-level `WorkerW` sibling after Progman; a legacy `SHELLDLL_DefView`-sibling enumeration is the final fallback. Reparented coordinates are translated to WorkerW-client space so the window stays on the correct monitor.
- **v1 is display-only** — no mouse hook; drag/padlock are N/A, and the displayed GPU is chosen from the tray "GPU ▸" submenu or Settings → Display → Graphics card shown (the host picks the change up on its next settings refresh). The host binary is also the artifact a future Wallpaper Engine "Application wallpaper" integration (ROADMAP, v3.0) will reuse. While `window_layer == "wallpaper"` is selected, Settings disables the controls that have no effect in this mode — Fill Screen + Alignment — with an explanatory note; when the active profile uses floating panels, the Window layer row says they sit in the desktop background (#170). Opacity is supported (see below).
- **Settings apply on Save, not live preview** — the host is a separate process that reads `rigstats-settings.json` from disk (~1 Hz), while Settings live-preview only pushes the draft to the main app's in-memory `current_settings`. So theme/panel/threshold changes appear on **Save**, not while dragging. (A future enhancement could persist the draft to disk during preview in wallpaper mode.) A **display-profile** change on Save is applied by the host **self-exiting** when its `refresh_settings` sees the disk `dashboard_profile` differ from the one it started with; the supervisor's respawn-if-exited path then relaunches a fresh host for the new profile (new size/orientation/monitor), so a profile change in wallpaper mode takes effect on Save with a brief ~1 s relaunch flicker.
- **Opacity in wallpaper mode is per-pixel, via DirectComposition, not `WS_EX_LAYERED`** — `WS_EX_LAYERED`/`LWA_ALPHA` (used for window opacity in the normal/behind modes) cannot be applied to a WorkerW *child* window (`SetParent` strips the layered ex-style; setting it on a child is rejected — verified). Instead, the host forces the DX12 backend with `wgpu::Dx12SwapchainKind::DxgiFromVisual` (`NativeOptions.wgpu_options` in `bin/wallpaper.rs`), which makes wgpu create a DirectComposition-backed, per-pixel-alpha swap chain from the window's HWND automatically, and applies `WS_EX_NOREDIRECTIONBITMAP` after window creation (`win_opacity::set_no_redirection_bitmap`) — required for the swap chain to actually composite over the wallpaper instead of being masked by DWM's own opaque redirection bitmap. The dashboard window's fill and `theme::panel_frame()` premultiply the dashboard's fill/border colors by the opacity setting to match the swap chain's `PreMultiplied` composite alpha mode. Verified empirically (issue #131) that `WS_EX_NOREDIRECTIONBITMAP` can be applied *after* the wgpu surface already exists — despite Microsoft's docs suggesting creation-time-only — so no eframe replacement was needed.
