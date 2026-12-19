//! [`ControlState`]: what the UI knows of the Control Center, folded from
//! the [`ControlEvent`]s `control_task` sends.

use super::client::ControlEvent;
use super::types::*;
use std::collections::BTreeMap;

// ── UI-facing state and channels ───────────────────────────────────────

/// What `DashboardRuntime` needs each frame — updated by folding
/// [`ControlEvent`]s drained from `control_task`'s channel (mirrors how
/// `PollStats` feeds `DashboardRuntime::drain`). Populated in
/// `src-egui/src/dashboard.rs` (Stage 3), defined here so the wire types and
/// the state they feed live together.
#[derive(Debug, Clone, Default)]
pub struct ControlState {
    pub connected: bool,
    /// Set (and `connected` forced false) when `hello` reports a protocol
    /// version this app doesn't understand — the UI should disable control
    /// and show why, per the design doc, rather than keep retrying.
    pub protocol_mismatch: Option<ProtocolMismatch>,
    /// The service keeps closing the connection before answering `hello` —
    /// it refuses this app (e.g. not the installed, signed `rigstats.exe`).
    pub refused: bool,
    pub capabilities: Vec<CapabilitySet>,
    pub profiles: Vec<Profile>,
    pub active_profile: Option<String>,
    pub dry_run: bool,
    pub last_apply_result: Option<ApplyResult>,
    /// Counts every apply result, also those pushed after the answer when a
    /// switch's lighting and devices are done (#495) — the Headset and Mouse
    /// pages read their devices again on it.
    pub apply_seq: u64,
    /// The profile active before a switch the app showed at once (#495);
    /// put back if the service refuses the switch.
    pub switching_from: Option<Option<String>>,
    pub last_error: Option<String>,
    /// Number of `Error` events this session, so the UI can tell a new
    /// error from one already dismissed (the text alone may repeat).
    pub errors: u32,
    /// Live commanded duty % per controlled header (`fan_duty` events).
    pub fan_duty: BTreeMap<String, f64>,
    /// Reason of the last critical-temperature override (`safety_tripped`).
    pub safety_tripped: Option<String>,
    /// Number of `safety_tripped` events this session, so the app can raise
    /// one notification per trip (the reason text alone may repeat).
    pub safety_trips: u32,
    /// Per header id: the RPM sensors its last identify made speed up
    /// (`fan_identified`). Channel and RPM sensor numbers don't always match.
    pub fan_identified: BTreeMap<String, Vec<FanResponder>>,
    /// Set when the boot-crash guard kept CPU limits at BIOS values this boot.
    pub crash_guard_notice: Option<String>,
    /// `profiles.json` could not be read and was restored from its backup or
    /// reset to the built-ins (#221) — until profiles are saved again.
    pub profiles_notice: Option<String>,
    /// A running `preview`: which profile, and when the service reverts it.
    pub preview: Option<PreviewState>,
    /// Shown once a preview ended without "Keep" (timed out or undone).
    pub preview_reverted: bool,
    /// A Hue request (search, pair, ...) is waiting for the service.
    pub hue_busy: bool,
    /// The bridges the last search found.
    pub hue_found: Vec<HueBridgeFound>,
    /// Why the last Hue request failed ("press the link button", ...).
    pub hue_message: Option<String>,
    /// ROG mice with settings (#431), as last read from the service.
    pub mice: Vec<MouseInfo>,
    /// A mouse request is in flight.
    pub mouse_busy: bool,
    /// Headsets with settings (#428), as last read from the service.
    pub headsets: Vec<HeadsetInfo>,
    /// A headset request is in flight.
    pub headset_busy: bool,
    /// Keyboards with energy settings (#460), as last read from the service.
    pub keyboard_settings: Vec<KeyboardSettingsInfo>,
    /// A keyboard settings request is in flight.
    pub keyboard_busy: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PreviewState {
    pub profile_id: String,
    pub reverts_at: std::time::Instant,
}

impl ControlState {
    /// The fan capability, when the service reports writable headers.
    pub fn fan_caps(&self) -> Option<FanCaps> {
        self.capabilities
            .iter()
            .find(|c| c.domain == "fan" && c.supported)
            .and_then(|c| c.details.clone())
            .and_then(|d| serde_json::from_value(d).ok())
    }

    /// Cheap check (no `details` parsing) for per-frame use by panels.
    pub fn has_fan_control(&self) -> bool {
        self.capabilities
            .iter()
            .any(|c| c.domain == "fan" && c.supported)
    }

    /// The header that drives the RPM sensor `fan_label` ("Fan #5"), as
    /// measured by identify: this session's result first, then the map the
    /// service persisted. Never guessed from names — on some boards one
    /// channel drives several fans.
    pub fn header_for_fan(&self, fan_label: &str) -> Option<String> {
        self.fan_identified
            .iter()
            .find(|(_, rs)| rs.iter().any(|r| r.label == fan_label))
            .map(|(id, _)| id.clone())
            .or_else(|| {
                self.fan_caps()?
                    .headers
                    .into_iter()
                    .find(|h| {
                        h.drives
                            .as_ref()
                            .is_some_and(|d| d.iter().any(|l| l == fan_label))
                    })
                    .map(|h| h.id)
            })
    }

    /// The CPU limit capability, when the service can set limits here.
    pub fn cpu_caps(&self) -> Option<CpuLimitCaps> {
        self.capabilities
            .iter()
            .find(|c| c.domain == "cpu_limit" && c.supported)
            .and_then(|c| c.details.clone())
            .and_then(|d| serde_json::from_value(d).ok())
    }

    /// The PPT limit the active profile lowers to, for the CPU panel —
    /// `None` at BIOS values, or when the crash guard skipped limits.
    pub fn active_ppt_limit(&self) -> Option<f64> {
        if self.crash_guard_notice.is_some() {
            return None;
        }
        self.active()?.part.cpu_limit.as_ref()?.amd?.ppt_w
    }

    /// The lighting capability, when a controller is usable here.
    pub fn aura_caps(&self) -> Option<AuraCaps> {
        self.capabilities
            .iter()
            .find(|c| c.domain == "aura" && c.supported)
            .and_then(|c| c.details.clone())
            .and_then(|d| serde_json::from_value(d).ok())
    }

    /// The Hue Bridge pairing state — whether or not lighting is otherwise
    /// supported (a PC with no RGB device can still pair a bridge).
    pub fn hue_caps(&self) -> Option<HueCaps> {
        self.capabilities
            .iter()
            .find(|c| c.domain == "aura")
            .and_then(|c| c.details.as_ref()?.get("hue").cloned())
            .and_then(|h| serde_json::from_value(h).ok())
    }

    /// A ROG mouse with known settings is connected (#431) — the Control
    /// Center's Mouse page.
    /// The keyboards with onboard profiles (#458) — the Control Center's
    /// Keyboard page; empty when there are none.
    /// Headsets with an equalizer the `headset` domain can switch (#483).
    pub fn headset_eqs(&self) -> Vec<HeadsetEqInfo> {
        self.capabilities
            .iter()
            .find(|c| c.domain == "headset" && c.supported)
            .and_then(|c| c.details.clone())
            .and_then(|d| serde_json::from_value::<HeadsetCaps>(d).ok())
            .map(|c| c.headsets)
            .unwrap_or_default()
    }

    pub fn keyboards(&self) -> Vec<KeyboardInfo> {
        self.capabilities
            .iter()
            .find(|c| c.domain == "keyboard" && c.supported)
            .and_then(|c| c.details.clone())
            .and_then(|d| serde_json::from_value::<KeyboardCaps>(d).ok())
            .map(|c| c.keyboards)
            .unwrap_or_default()
    }

    pub fn has_mouse(&self) -> bool {
        self.capabilities
            .iter()
            .any(|c| c.domain == "mouse" && c.supported)
    }

    /// A headset with settings RIGStats knows is connected (#428) — the
    /// Control Center's Headset page.
    pub fn has_headset(&self) -> bool {
        self.aura_caps()
            .is_some_and(|c| c.devices.iter().any(|d| d.headset_settings))
    }

    /// A lighting device with a desk lamp is connected (the tray toggle).
    pub fn has_lamp(&self) -> bool {
        self.aura_caps()
            .is_some_and(|c| c.devices.iter().any(|d| d.lamp && d.blocked.is_none()))
    }

    /// Why lighting is blocked by another app (Armoury Crate) — the one
    /// unsupported case the Lighting tab shows instead of hiding. `None`
    /// when it works or there is simply no controller.
    pub fn aura_unavailable(&self) -> Option<String> {
        self.capabilities
            .iter()
            .find(|c| {
                c.domain == "aura"
                    && !c.supported
                    && c.details
                        .as_ref()
                        .and_then(|d| d.get("conflict")?.as_bool())
                        == Some(true)
            })
            .and_then(|c| c.reason.clone())
    }

    /// The problem that makes `domain` unavailable, if it failed rather than
    /// being absent (#370). Its page is shown with the problem.
    pub fn domain_problem(&self, domain: &str) -> Option<&Problem> {
        self.capabilities
            .iter()
            .find(|c| c.domain == domain && !c.supported)
            .and_then(|c| c.problem.as_ref())
    }

    /// The service's notices, as problems: CPU limits kept at BIOS values
    /// after a crash (shown on the CPU page), and profiles restored from a
    /// backup (shown above every page).
    pub fn crash_guard_problem(&self) -> Option<Problem> {
        self.crash_guard_notice.as_ref().map(|notice| Problem {
            id: "crash_guard".into(),
            severity: Severity::Attention,
            title: "Reverted after a restart".into(),
            message: notice.clone(),
            actions: Vec::new(),
            detail: None,
        })
    }

    pub fn profiles_problem(&self) -> Option<Problem> {
        self.profiles_notice.as_ref().map(|notice| Problem {
            id: "profiles_restored".into(),
            severity: Severity::Attention,
            title: "Profiles recovered".into(),
            message: notice.clone(),
            actions: Vec::new(),
            detail: None,
        })
    }

    /// The power schemes a profile can choose from.
    pub fn power_schemes(&self) -> Vec<PowerScheme> {
        self.capabilities
            .iter()
            .find(|c| c.domain == "power_plan" && c.supported)
            .and_then(|c| c.details.as_ref()?.get("schemes").cloned())
            .and_then(|s| serde_json::from_value(s).ok())
            .unwrap_or_default()
    }

    /// The Curve Optimizer capability, when this CPU supports it.
    pub fn curve_opt_caps(&self) -> Option<CurveOptCaps> {
        self.capabilities
            .iter()
            .find(|c| c.domain == "curve_opt" && c.supported)
            .and_then(|c| c.details.clone())
            .and_then(|d| serde_json::from_value(d).ok())
    }

    /// The GPU capability, when the service can set a power limit here.
    pub fn gpu_caps(&self) -> Option<GpuCaps> {
        self.capabilities
            .iter()
            .find(|c| c.domain == "gpu" && c.supported)
            .and_then(|c| c.details.clone())
            .and_then(|d| serde_json::from_value(d).ok())
    }

    /// The power limit the active profile sets on the GPU named
    /// `gpu_name` (as the GPU panel shows it), for that panel — `None` when
    /// it leaves the GPU at its original value.
    pub fn active_gpu_limit(&self, gpu_name: &str) -> Option<i32> {
        let caps = self.gpu_caps()?;
        let adapter = caps
            .adapters
            .iter()
            .find(|a| crate::lhm::gpu_names_match(&a.name, gpu_name))?;
        self.active()?
            .part
            .gpu
            .as_ref()?
            .adapters
            .as_ref()?
            .get(&adapter.id)?
            .power_limit_pct
            .filter(|&pct| pct != adapter.original)
    }

    pub fn active(&self) -> Option<&Profile> {
        let id = self.active_profile.as_deref()?;
        self.profiles.iter().find(|p| p.id == id)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProtocolMismatch {
    pub expected: u32,
    pub got: u32,
}

impl ControlState {
    /// Folds one event into the state. Returns whether anything visible
    /// changed, mirroring `DashboardRuntime::drain`'s `bool` return.
    pub fn apply(&mut self, event: ControlEvent) -> bool {
        match event {
            ControlEvent::Connected => {
                self.connected = true;
                self.refused = false;
                self.protocol_mismatch = None;
                self.last_error = None;
            }
            ControlEvent::Disconnected => self.connected = false,
            ControlEvent::Refused => {
                self.connected = false;
                self.refused = true;
            }
            ControlEvent::ProtocolMismatch { expected, got } => {
                self.connected = false;
                self.protocol_mismatch = Some(ProtocolMismatch { expected, got });
            }
            ControlEvent::Capabilities(c) => self.capabilities = c,
            ControlEvent::Profiles(p) => self.profiles = p,
            ControlEvent::ActiveProfile(p) => self.active_profile = p,
            ControlEvent::DryRun(d) => self.dry_run = d,
            ControlEvent::ApplyResult(r) => {
                // A refused switch the app already showed: back to the one
                // before (#495).
                if !r.ok {
                    if let Some(before) = self.switching_from.take() {
                        self.active_profile = before;
                    }
                } else {
                    self.switching_from = None;
                }
                self.last_apply_result = Some(r);
                self.apply_seq += 1;
            }
            ControlEvent::Switching(id) => {
                if self.active_profile.as_deref() != Some(id.as_str()) {
                    self.switching_from = Some(self.active_profile.replace(id));
                }
            }
            ControlEvent::Error(e) => {
                // The Lighting tab shows why its Hue request failed.
                if self.hue_busy {
                    self.hue_message = Some(e.clone());
                }
                self.errors += 1;
                self.last_error = Some(e);
            }
            ControlEvent::HueBusy(busy) => {
                if busy {
                    self.hue_message = None;
                }
                self.hue_busy = busy;
            }
            ControlEvent::HueFound(found) => self.hue_found = found,
            ControlEvent::Headsets(list) => {
                self.headsets = list;
                self.headset_busy = false;
            }
            ControlEvent::HeadsetUpdated(headset) => {
                match self.headsets.iter_mut().find(|h| h.id == headset.id) {
                    Some(known) => *known = headset,
                    None => self.headsets.push(headset),
                }
                self.headset_busy = false;
            }
            ControlEvent::HeadsetBusy(busy) => self.headset_busy = busy,
            ControlEvent::KeyboardSettings(list) => {
                self.keyboard_settings = list;
                self.keyboard_busy = false;
            }
            ControlEvent::KeyboardUpdated(keyboard) => {
                match self
                    .keyboard_settings
                    .iter_mut()
                    .find(|k| k.id == keyboard.id)
                {
                    Some(known) => *known = keyboard,
                    None => self.keyboard_settings.push(keyboard),
                }
                self.keyboard_busy = false;
            }
            ControlEvent::KeyboardBusy(busy) => self.keyboard_busy = busy,
            ControlEvent::Mice(list) => {
                self.mice = list;
                self.mouse_busy = false;
            }
            ControlEvent::MouseUpdated(mouse) => {
                let mouse = *mouse;
                match self.mice.iter_mut().find(|m| m.id == mouse.id) {
                    Some(known) => *known = mouse,
                    None => self.mice.push(mouse),
                }
                self.mouse_busy = false;
            }
            ControlEvent::MouseBusy(busy) => self.mouse_busy = busy,
            ControlEvent::FanDuty(duty) => {
                // Arrives every second while curves run — only a change is
                // worth a repaint.
                if self.fan_duty == duty {
                    return false;
                }
                self.fan_duty = duty;
            }
            ControlEvent::SafetyTripped(reason) => {
                self.safety_tripped = Some(reason);
                self.safety_trips += 1;
            }
            ControlEvent::FanIdentified { header, responders } => {
                self.fan_identified.insert(header, responders);
            }
            ControlEvent::CrashGuardNotice(n) => self.crash_guard_notice = n,
            ControlEvent::ProfilesNotice(n) => self.profiles_notice = n,
            ControlEvent::PreviewStarted {
                profile_id,
                revert_in,
            } => {
                self.preview_reverted = false;
                self.preview = Some(PreviewState {
                    profile_id,
                    reverts_at: std::time::Instant::now() + revert_in,
                });
            }
            ControlEvent::PreviewEnded { kept } => {
                // Only a preview that was running can have been reverted.
                // (`take()` first: inside `!kept && …` it would be skipped
                // for a kept preview, leaving it running in the UI.)
                let was_running = self.preview.take().is_some();
                self.preview_reverted = !kept && was_running;
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    /// `mouse_settings`' answer as `MouseProvider.List` writes it, and the
    /// settings `mouse_set` sends as `MouseProtocolTests` reads them (#431).
    #[test]
    fn mouse_wire_shapes_match_the_service() {
        let mouse: MouseInfo = serde_json::from_value(serde_json::json!({
            "id": "asus-mouse-1a94-omni", "name": "ROG Harpe Ace Aim Lab Edition",
            "link": "omni", "verified": false,
            "spec": {"profiles": 5, "dpi_stages": 4, "dpi_min": 50, "dpi_max": 36000, "dpi_step": 50,
                     "dpi_colors": true, "polling_hz": [125, 250, 500, 1000], "debounce": [2, 7],
                     "lift_off": true, "angle_snapping": true, "angle_tuning": [-30, 30, 1],
                     "acceleration": 9, "deceleration": 9, "motion_sync": false,
                     "auto_power_off": true, "low_battery_warning": [10, 50],
                     "buttons": [{"source": 496, "name": "Left click"}, {"source": 486, "name": "DPI button"}],
                     "actions": [{"code": 483, "name": "Double click"}, {"code": 0, "name": "Disabled"}]},
            "settings": {"profile": 2, "active_stage": 3,
                         "stages": [{"dpi": 400, "color": "#ff0000"}, {"dpi": 800, "color": "#ff00ff"}],
                         "polling_hz": 1000, "debounce": 2, "angle_snapping": false, "angle_tuning": -5,
                         "acceleration": 2, "deceleration": 1, "motion_sync": null, "lift_off": 1,
                         "power_off": 2, "low_battery_warning": 20, "buttons": [496, 0]}
        }))
        .unwrap();
        assert_eq!(mouse.spec.angle_tuning, Some((-30, 30, 1)));
        assert_eq!(mouse.spec.low_battery_warning, Some((10, 50)));
        assert_eq!(
            mouse.spec.buttons.as_ref().map(|b| b[1].source),
            Some(0x01E6)
        );
        assert_eq!(mouse.spec.actions.as_ref().map(|a| a.len()), Some(2));
        assert_eq!(
            mouse.settings.as_ref().unwrap().buttons,
            Some(vec![0x01F0, 0])
        );
        let settings = mouse.settings.clone().unwrap();
        assert_eq!(settings.stages[1].dpi, 800);
        assert_eq!(settings.angle_tuning, Some(-5));
        let sent = serde_json::to_value(&settings).unwrap();
        assert_eq!(sent["active_stage"], 3);
        assert_eq!(sent["stages"][0]["color"], "#ff0000");
        assert_eq!(sent["motion_sync"], serde_json::Value::Null);

        let mut state = ControlState::default();
        state.apply(ControlEvent::Mice(vec![mouse.clone()]));
        let mut changed = mouse;
        changed.settings.as_mut().unwrap().polling_hz = Some(500);
        state.apply(ControlEvent::MouseUpdated(Box::new(changed)));
        assert_eq!(state.mice.len(), 1);
        assert_eq!(
            state.mice[0].settings.as_ref().unwrap().polling_hz,
            Some(500)
        );

        // A profile's mouse part round-trips; a profile without one stays without.
        let part: ProfilePart =
            serde_json::from_value(serde_json::json!({"mouse": {"profile": 3}})).unwrap();
        assert_eq!(part.mouse, Some(MousePart { profile: Some(3) }));
        assert!(serde_json::to_value(ProfilePart::default())
            .unwrap()
            .get("mouse")
            .is_none());
    }

    /// A switch shows at once and goes back when the service refuses it;
    /// every apply result counts, so device pages read again (#495).
    #[test]
    fn a_switch_shows_at_once_and_a_refusal_puts_the_one_before_back() {
        let mut state = ControlState {
            active_profile: Some("balanced".into()),
            ..ControlState::default()
        };
        state.apply(ControlEvent::Switching("gaming".into()));
        assert_eq!(state.active_profile.as_deref(), Some("gaming"));
        state.apply(ControlEvent::ApplyResult(ApplyResult {
            ok: false,
            message: Some("Profile Gaming not applied: CPU limit locked".into()),
            profile_id: Some("gaming".into()),
        }));
        assert_eq!(state.active_profile.as_deref(), Some("balanced"));
        assert_eq!(state.apply_seq, 1);

        state.apply(ControlEvent::Switching("gaming".into()));
        state.apply(ControlEvent::ApplyResult(ApplyResult {
            ok: true,
            message: None,
            profile_id: Some("gaming".into()),
        }));
        assert_eq!(state.active_profile.as_deref(), Some("gaming"));
        // The devices' result, pushed later, keeps it and counts.
        state.apply(ControlEvent::ApplyResult(ApplyResult {
            ok: true,
            message: None,
            profile_id: Some("gaming".into()),
        }));
        assert_eq!(state.active_profile.as_deref(), Some("gaming"));
        assert_eq!(state.apply_seq, 3);
    }

    /// A headset's equalizer as `LightingProvider.HeadsetJson` writes it, the
    /// `headset` part and caps as `HeadsetEqTests` reads them (#483).
    #[test]
    fn headset_eq_wire_shapes_match_the_service() {
        let headset: HeadsetInfo = serde_json::from_value(serde_json::json!({
            "id": "asus-headset-1afa-1", "name": "ROG Delta II", "verified": true,
            "sidetone_max": 20, "noise_levels": 3, "settings": null,
            "eq_verified": false, "eq_max": 100, "eq_first_band": 2,
            "eq_presets": [{"name": "Default", "gains": [50,50,50,50,50,50,50,50,50,50]}],
            "eq": {"on": true, "gains": [50,50,60,50,50,50,50,50,50,40]}
        }))
        .unwrap();
        assert_eq!(headset.eq_max, 100);
        assert_eq!(headset.eq_first_band, 2);
        assert_eq!(headset.eq.as_ref().unwrap().gains[2], 60);
        assert_eq!(headset.eq_presets[0].name, "Default");
        // A headset without an equalizer leaves the fields out.
        let plain: HeadsetInfo = serde_json::from_value(serde_json::json!({
            "id": "x", "name": "y", "sidetone_max": 20, "settings": null
        }))
        .unwrap();
        assert_eq!(plain.eq_max, 0);
        assert!(plain.eq.is_none());

        let part: ProfilePart =
            serde_json::from_value(serde_json::json!({"headset": {"eq_preset": "FPS"}})).unwrap();
        assert_eq!(
            part.headset.as_ref().and_then(|h| h.eq_preset.as_deref()),
            Some("FPS")
        );
        let sent = serde_json::to_value(HeadsetEq {
            on: true,
            gains: vec![12; 10],
        })
        .unwrap();
        assert_eq!(sent["on"], true);
        assert_eq!(sent["gains"][9], 12);

        let mut state = ControlState::default();
        state.capabilities = vec![serde_json::from_value(serde_json::json!({
            "domain": "headset", "supported": true,
            "details": {"headsets": [{"id": "h", "name": "ROG Pelta", "presets": ["Default", "FPS"]}]}
        }))
        .unwrap()];
        assert_eq!(state.headset_eqs()[0].presets, ["Default", "FPS"]);
    }

    /// `keyboard_settings`' answer as `LightingProvider.KeyboardSettingsList`
    /// writes it, and `keyboard_set`'s settings as `KeyboardSettingsTests`
    /// read them (#460).
    #[test]
    fn keyboard_settings_wire_shapes_match_the_service() {
        let list: Vec<KeyboardSettingsInfo> = serde_json::from_value(serde_json::json!([
            {"id": "asus-keyboard-1ace-1", "name": "ROG Azoth X", "verified": false,
             "settings": {"idle_code": 2, "power_saving": 1, "low_battery_level": 20}},
            {"id": "asus-keyboard-1c24-1", "name": "ROG Azoth X", "verified": true, "settings": null}
        ]))
        .unwrap();
        assert_eq!(
            list[0].settings,
            Some(KeyboardSettings {
                idle_code: 2,
                power_saving: 1,
                low_battery_level: 20
            })
        );
        assert!(list[1].settings.is_none());
        let sent = serde_json::to_value(KeyboardSettings {
            idle_code: 255,
            power_saving: 0,
            low_battery_level: 25,
        })
        .unwrap();
        assert_eq!(sent["idle_code"], 255);
        assert_eq!(sent["low_battery_level"], 25);

        let mut state = ControlState::default();
        state.apply(ControlEvent::KeyboardSettings(list));
        state.apply(ControlEvent::KeyboardUpdated(KeyboardSettingsInfo {
            id: "asus-keyboard-1ace-1".into(),
            name: "ROG Azoth X".into(),
            verified: false,
            settings: Some(KeyboardSettings {
                idle_code: 4,
                power_saving: 1,
                low_battery_level: 20,
            }),
        }));
        assert_eq!(state.keyboard_settings[0].settings.unwrap().idle_code, 4);
        assert!(!state.keyboard_busy);
    }

    /// `headset_settings`' answer as `LightingProvider.Headsets` writes it,
    /// and `headset_set`'s settings as `HeadsetSettingsTests` reads them (#428).
    #[test]
    fn headset_wire_shapes_match_the_service() {
        let list: Vec<HeadsetInfo> = serde_json::from_value(serde_json::json!([
            {"id": "asus-headset-1afa-1", "name": "ROG Delta II", "verified": false,
             "sidetone_max": 20, "noise_levels": 3,
             "settings": {"sidetone_on": true, "sidetone_level": 8,
                          "noise_reduction_on": false, "noise_reduction_level": 1}},
            {"id": "asus-headset-1afa-2", "name": "ROG Delta II (2)", "verified": false,
             "sidetone_max": 20, "noise_levels": 3, "settings": null}
        ]))
        .unwrap();
        let settings = HeadsetSettings {
            sidetone_on: true,
            sidetone_level: 8,
            noise_reduction_on: false,
            noise_reduction_level: 1,
        };
        assert_eq!(list[0].settings, Some(settings));
        assert_eq!(list[1].settings, None);
        assert_eq!(
            serde_json::to_value(settings).unwrap(),
            serde_json::json!({"sidetone_on": true, "sidetone_level": 8,
                               "noise_reduction_on": false, "noise_reduction_level": 1})
        );

        let mut state = ControlState::default();
        state.apply(ControlEvent::Headsets(list));
        let mut changed = state.headsets[1].clone();
        changed.settings = Some(settings);
        state.apply(ControlEvent::HeadsetUpdated(changed));
        assert_eq!(state.headsets.len(), 2);
        assert_eq!(state.headsets[1].settings, Some(settings));
    }

    fn problem(id: &str) -> Problem {
        Problem {
            id: id.into(),
            severity: Severity::Error,
            title: "T".into(),
            message: "M".into(),
            ..Default::default()
        }
    }

    #[test]
    fn a_domain_problem_counts_only_when_the_domain_is_unavailable() {
        let mut state = ControlState {
            capabilities: vec![
                CapabilitySet {
                    domain: "gpu".into(),
                    supported: false,
                    problem: Some(problem("gpu_driver_crashed")),
                    ..Default::default()
                },
                CapabilitySet {
                    domain: "fan".into(),
                    supported: false,
                    reason: Some("No writable fan headers found.".into()),
                    problem: None,
                    ..Default::default()
                },
            ],
            ..Default::default()
        };

        assert_eq!(
            state.domain_problem("gpu").map(|p| p.id.as_str()),
            Some("gpu_driver_crashed")
        );
        assert_eq!(state.domain_problem("fan"), None); // absent, not failed: hidden
        assert_eq!(state.domain_problem("aura"), None);

        state.capabilities[0].supported = true; // a stale problem on a working domain
        assert_eq!(state.domain_problem("gpu"), None);
    }

    #[test]
    fn the_services_notices_read_as_problems() {
        let state = ControlState {
            crash_guard_notice: Some("The PC restarted shortly after …".into()),
            profiles_notice: Some("Profiles could not be read …".into()),
            ..Default::default()
        };

        let crash = state.crash_guard_problem().unwrap();
        assert_eq!(
            (crash.id.as_str(), crash.severity, crash.title.as_str()),
            (
                "crash_guard",
                Severity::Attention,
                "Reverted after a restart"
            )
        );
        assert_eq!(crash.message, "The PC restarted shortly after …");
        assert_eq!(
            state.profiles_problem().map(|p| p.title),
            Some("Profiles recovered".into())
        );
        assert_eq!(ControlState::default().crash_guard_problem(), None);
        assert_eq!(ControlState::default().profiles_problem(), None);
    }

    #[test]
    fn control_state_apply_connected_clears_mismatch_and_error() {
        let mut state = ControlState {
            protocol_mismatch: Some(ProtocolMismatch {
                expected: 1,
                got: 2,
            }),
            last_error: Some("boom".to_string()),
            ..Default::default()
        };

        state.apply(ControlEvent::Connected);

        assert!(state.connected);
        assert!(state.protocol_mismatch.is_none());
        assert!(state.last_error.is_none());
    }

    #[test]
    fn control_state_profiles_notice_set_and_cleared() {
        let mut state = ControlState::default();

        state.apply(ControlEvent::ProfilesNotice(Some("restored".into())));
        assert_eq!(state.profiles_notice.as_deref(), Some("restored"));

        state.apply(ControlEvent::ProfilesNotice(None));
        assert_eq!(state.profiles_notice, None);
    }

    #[test]
    fn control_state_refused_until_connected() {
        let mut state = ControlState::default();

        state.apply(ControlEvent::Refused);
        assert!(state.refused);
        assert!(!state.connected);

        state.apply(ControlEvent::Connected);
        assert!(!state.refused);
        assert!(state.connected);
    }

    #[test]
    fn control_state_apply_protocol_mismatch_forces_disconnected() {
        let mut state = ControlState {
            connected: true,
            ..Default::default()
        };

        state.apply(ControlEvent::ProtocolMismatch {
            expected: 1,
            got: 2,
        });

        assert!(!state.connected);
        assert_eq!(
            state.protocol_mismatch,
            Some(ProtocolMismatch {
                expected: 1,
                got: 2
            })
        );
    }

    #[test]
    fn control_state_apply_updates_the_targeted_field_only() {
        let mut state = ControlState::default();

        state.apply(ControlEvent::Profiles(vec![Profile {
            id: "gaming".into(),
            name: "Gaming".into(),
            icon: None,
            builtin: true,
            part: ProfilePart {
                power_plan: Some("high_performance".into()),
                ..Default::default()
            },
        }]));
        state.apply(ControlEvent::ActiveProfile(Some("gaming".into())));
        state.apply(ControlEvent::DryRun(true));

        assert_eq!(state.profiles.len(), 1);
        assert_eq!(state.active_profile.as_deref(), Some("gaming"));
        assert!(state.dry_run);
    }

    #[test]
    fn hue_caps_are_read_even_when_no_rgb_device_makes_lighting_supported() {
        let state = ControlState {
            capabilities: vec![CapabilitySet {
                domain: "aura".into(),
                supported: false,
                reason: Some("No lighting controller found.".into()),
                problem: None,
                details: Some(serde_json::json!({
                    "hue": {
                        "paired": true,
                        "bridge": {"id": "001788fffe000001", "name": "Hue Bridge", "model": "BSB002",
                                   "firmware": "1967054020", "ip": "192.168.1.20"},
                        "groups": [{"id": "r1", "name": "Office", "kind": "room", "chosen": true}],
                    }
                })),
            }],
            ..ControlState::default()
        };
        assert!(state.aura_caps().is_none());
        let hue = state.hue_caps().unwrap();
        assert!(hue.paired);
        assert_eq!(hue.bridge.unwrap().ip, "192.168.1.20");
        assert!(hue.groups[0].chosen);
    }

    #[test]
    fn a_failed_hue_request_leaves_its_message_until_the_next_one() {
        let mut state = ControlState::default();
        state.apply(ControlEvent::HueBusy(true));
        state.apply(ControlEvent::Error("Press the link button".into()));
        state.apply(ControlEvent::HueBusy(false));
        assert_eq!(state.hue_message.as_deref(), Some("Press the link button"));
        assert_eq!(state.errors, 1);
        assert!(!state.hue_busy);
        // An error from anything else isn't the Hue card's.
        state.apply(ControlEvent::HueBusy(true));
        state.apply(ControlEvent::HueBusy(false));
        state.apply(ControlEvent::Error("save failed".into()));
        assert!(state.hue_message.is_none());
    }

    #[test]
    fn fan_caps_are_read_only_from_a_supported_fan_capability() {
        let details = serde_json::json!({
            "headers": [{"id": "/lpc/x/0/control/0", "label": "Fan #1", "min": 0.0, "max": 100.0}],
            "sources": ["cpu_package", "mb:System"],
        });
        let mut state = ControlState {
            capabilities: vec![CapabilitySet {
                domain: "fan".into(),
                supported: true,
                reason: None,
                problem: None,
                details: Some(details),
            }],
            ..ControlState::default()
        };
        let caps = state.fan_caps().unwrap();
        assert_eq!(caps.headers[0].label, "Fan #1");
        assert_eq!(caps.sources, vec!["cpu_package", "mb:System"]);

        state.capabilities[0].supported = false;
        assert!(state.fan_caps().is_none());
    }

    #[test]
    fn header_for_fan_prefers_this_sessions_identify_then_the_stored_map() {
        let details = serde_json::json!({
            "headers": [
                {"id": "c0", "label": "Fan #1", "min": 0.0, "max": 100.0, "drives": ["Fan #1"]},
                {"id": "c1", "label": "Fan #2", "min": 0.0, "max": 100.0, "drives": ["Fan #2", "Fan #5"]},
                {"id": "c4", "label": "Fan #5", "min": 0.0, "max": 100.0},
            ],
        });
        let mut state = ControlState {
            capabilities: vec![CapabilitySet {
                domain: "fan".into(),
                supported: true,
                reason: None,
                problem: None,
                details: Some(details),
            }],
            ..ControlState::default()
        };
        assert!(state.has_fan_control());
        // Not "c4": channel 5's name matches, but channel 2 drives that fan.
        assert_eq!(state.header_for_fan("Fan #5").as_deref(), Some("c1"));
        assert_eq!(state.header_for_fan("Fan #7"), None);

        state.fan_identified.insert(
            "c4".into(),
            vec![FanResponder {
                label: "Fan #7".into(),
                before_rpm: 900.0,
                peak_rpm: 1800.0,
            }],
        );
        assert_eq!(state.header_for_fan("Fan #7").as_deref(), Some("c4"));
    }

    #[test]
    fn cpu_caps_parse_the_capability_details() {
        let details = serde_json::json!({
            "vendor": "amd", "generation": "Granite Ridge", "pm_table": "0x620105",
            "stock": {"ppt_w": 162.0, "tdc_a": 120.0, "edc_a": 180.0},
            "min": {"ppt_w": 45.0, "tdc_a": 30.0, "edc_a": 45.0},
            "current": {"ppt_w": 88.0, "tdc_a": 120.0, "edc_a": 180.0},
        });
        let state = ControlState {
            capabilities: vec![CapabilitySet {
                domain: "cpu_limit".into(),
                supported: true,
                reason: None,
                problem: None,
                details: Some(details),
            }],
            ..ControlState::default()
        };
        let caps = state.cpu_caps().unwrap();
        assert_eq!(caps.generation, "Granite Ridge");
        assert!((caps.stock.edc_a - 180.0).abs() < f64::EPSILON);
        assert!((caps.current.ppt_w - 88.0).abs() < f64::EPSILON);
    }

    #[test]
    fn active_ppt_limit_is_hidden_at_bios_values_and_after_a_crash_guard_skip() {
        let profile = |cpu_limit| Profile {
            id: "p".into(),
            name: "P".into(),
            icon: None,
            builtin: false,
            part: ProfilePart {
                cpu_limit,
                ..Default::default()
            },
        };
        let mut state = ControlState {
            profiles: vec![profile(Some(CpuLimitPart {
                amd: Some(AmdCpuLimit {
                    ppt_w: Some(88.0),
                    ..Default::default()
                }),
                intel: None,
            }))],
            active_profile: Some("p".into()),
            ..ControlState::default()
        };
        assert_eq!(state.active_ppt_limit(), Some(88.0));

        state.crash_guard_notice = Some("skipped".into());
        assert_eq!(state.active_ppt_limit(), None);

        state.crash_guard_notice = None;
        state.profiles = vec![profile(Some(CpuLimitPart::default()))];
        assert_eq!(state.active_ppt_limit(), None);
    }

    #[test]
    fn preview_ends_as_reverted_only_if_one_was_running() {
        let mut state = ControlState::default();
        state.apply(ControlEvent::PreviewEnded { kept: false });
        assert!(!state.preview_reverted);

        state.apply(ControlEvent::PreviewStarted {
            profile_id: "p".into(),
            revert_in: Duration::from_secs(15),
        });
        assert!(state.preview.is_some());
        state.apply(ControlEvent::PreviewEnded { kept: false });
        assert!(state.preview.is_none());
        assert!(state.preview_reverted);

        state.apply(ControlEvent::PreviewStarted {
            profile_id: "p".into(),
            revert_in: Duration::from_secs(15),
        });
        assert!(!state.preview_reverted);
        state.apply(ControlEvent::PreviewEnded { kept: true });
        assert!(state.preview.is_none()); // kept also ends it
        assert!(!state.preview_reverted);
    }

    fn gpu_state(profile_pct: Option<i32>, original: i32) -> ControlState {
        let details = serde_json::json!({
            "adapters": [{
                "id": "pci-9070", "name": "AMD Radeon RX 9070 XT",
                "min": -30, "max": 10, "step": 1, "default": 0,
                "original": original, "current": profile_pct.unwrap_or(original),
            }],
        });
        let mut adapters = BTreeMap::new();
        adapters.insert(
            "pci-9070".to_owned(),
            GpuAdapterConfig {
                power_limit_pct: profile_pct,
            },
        );
        ControlState {
            capabilities: vec![CapabilitySet {
                domain: "gpu".into(),
                supported: true,
                reason: None,
                problem: None,
                details: Some(details),
            }],
            profiles: vec![Profile {
                id: "p".into(),
                name: "P".into(),
                icon: None,
                builtin: false,
                part: ProfilePart {
                    gpu: Some(GpuPart {
                        adapters: Some(adapters),
                    }),
                    ..Default::default()
                },
            }],
            active_profile: Some("p".into()),
            ..ControlState::default()
        }
    }

    #[test]
    fn gpu_caps_parse_the_capability_details() {
        let caps = gpu_state(None, 0).gpu_caps().unwrap();
        let adapter = &caps.adapters[0];
        assert_eq!(adapter.name, "AMD Radeon RX 9070 XT");
        assert_eq!((adapter.min, adapter.max, adapter.step), (-30, 10, 1));
    }

    #[test]
    fn active_gpu_limit_matches_the_panels_gpu_by_name() {
        let state = gpu_state(Some(-15), 0);
        // LHM and ADLX spell names differently; the panel uses LHM's.
        assert_eq!(state.active_gpu_limit("AMD Radeon RX 9070 XT"), Some(-15));
        assert_eq!(state.active_gpu_limit("AMD Radeon(TM) Graphics"), None);

        // No value, or the original value, is nothing worth showing.
        assert_eq!(
            gpu_state(None, 0).active_gpu_limit("AMD Radeon RX 9070 XT"),
            None
        );
        assert_eq!(
            gpu_state(Some(5), 5).active_gpu_limit("AMD Radeon RX 9070 XT"),
            None
        );
    }

    #[test]
    fn curve_opt_caps_parse_the_capability_details() {
        let details = serde_json::json!({
            "min": -30, "max": 0, "cores": 8, "per_core": true,
            "bios": [0, 0, 0, 0, 0, 0, 0, 0], "current": [-15, -15, -15, -15, -15, -15, -15, -15],
        });
        let state = ControlState {
            capabilities: vec![CapabilitySet {
                domain: "curve_opt".into(),
                supported: true,
                reason: None,
                problem: None,
                details: Some(details),
            }],
            ..ControlState::default()
        };
        let caps = state.curve_opt_caps().unwrap();
        assert_eq!((caps.min, caps.max, caps.cores), (-30, 0, 8));
        assert!(caps.per_core);
        assert_eq!(caps.current[0], -15);
    }

    #[test]
    fn power_schemes_come_from_the_power_plan_capability() {
        let state = ControlState {
            capabilities: vec![CapabilitySet {
                domain: "power_plan".into(),
                supported: true,
                reason: None,
                problem: None,
                details: Some(serde_json::json!({
                    "schemes": [{"id": "balanced", "name": "Balanced"}, {"id": "e9a42b02", "name": "Ultimate"}],
                })),
            }],
            ..ControlState::default()
        };
        let schemes = state.power_schemes();
        assert_eq!(schemes.len(), 2);
        assert_eq!(schemes[1].name, "Ultimate");
        assert!(ControlState::default().power_schemes().is_empty());
    }

    #[test]
    fn lighting_is_shown_when_supported_or_blocked_by_armoury_crate_only() {
        let cap =
            |supported: bool, reason: Option<&str>, details: serde_json::Value| CapabilitySet {
                domain: "aura".into(),
                supported,
                reason: reason.map(str::to_owned),
                problem: None,
                details: Some(details),
            };
        let supported = ControlState {
            capabilities: vec![cap(
                true,
                None,
                serde_json::json!({
                    "effects": ["off", "static"],
                    "devices": [{
                        "id": "aura-usb-19af", "name": "ASUS Aura motherboard controller", "kind": "motherboard",
                        "firmware": "AULA3-AR32-0304",
                        "zones": [{"id": "argb1", "name": "ARGB header 1", "addressable": true, "leds": 1}],
                    }, {
                        "id": "lamparray-0b05-1ace-2", "name": "ROG Harpe Ace Aim Lab Edition", "kind": "mouse",
                        "wdl_on": false, "wdl_toggle": true, "static_only": true, "zones": [],
                    }],
                }),
            )],
            ..ControlState::default()
        };
        let caps = supported.aura_caps().unwrap();
        assert_eq!(caps.devices[0].kind, "motherboard");
        assert_eq!(caps.devices[0].zones[0].id, "argb1");
        // Absent = not offered; false = the device ignores lighting (#236).
        assert_eq!(caps.devices[0].wdl_on, None);
        assert_eq!(caps.devices[1].wdl_on, Some(false));
        assert_eq!(caps.devices[1].wdl_toggle, Some(true));
        assert_eq!(caps.devices[0].wdl_toggle, None);
        // Absent (an older service) = animates (#659).
        assert!(!caps.devices[0].static_only);
        assert!(caps.devices[1].static_only);
        assert_eq!(supported.aura_unavailable(), None);

        let blocked = ControlState {
            capabilities: vec![cap(
                false,
                Some("Armoury Crate controls the lighting."),
                serde_json::json!({"conflict": true}),
            )],
            ..ControlState::default()
        };
        assert!(blocked.aura_caps().is_none());
        assert!(blocked
            .aura_unavailable()
            .unwrap()
            .contains("Armoury Crate"));

        // No controller at all: hidden, not explained.
        let absent = ControlState {
            capabilities: vec![cap(
                false,
                Some("No ASUS Aura USB controller found."),
                serde_json::Value::Null,
            )],
            ..ControlState::default()
        };
        assert_eq!(absent.aura_unavailable(), None);
    }
}
