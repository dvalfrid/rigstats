//! The pipe itself: connect, `hello`, requests and their answers, pushed
//! events — `control_task` and the [`ControlEvent`] / [`ControlCmd`]
//! channels to and from the UI.

use crate::debug::{append_debug_log, log_error, log_warn};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender as SyncSender;
use std::time::Duration;
use tokio::io::{AsyncBufRead, AsyncBufReadExt, AsyncWrite, AsyncWriteExt, BufReader};
use tokio::net::windows::named_pipe::{ClientOptions, NamedPipeClient};
use tokio::sync::mpsc::Receiver as AsyncReceiver;

use super::types::*;

const PIPE_NAME: &str = r"\\.\pipe\rigstats-control";
const PROTOCOL_VERSION: u32 = 1;
const RECONNECT_BACKOFF: Duration = Duration::from_secs(2);
/// Upper bound of the retry delay while the service keeps refusing this app
/// (#231) — it doubles from `RECONNECT_BACKOFF` up to this.
const REFUSED_BACKOFF_MAX: Duration = Duration::from_secs(60);
/// Consecutive refusals before the UI says "refused" rather than
/// "connecting" — a single close can also be the service restarting.
const REFUSALS_SHOWN_AFTER: u32 = 2;
/// Generous — `apply_profile` can involve validate→snapshot→apply→verify
/// across several providers; `hello`/`capabilities`/etc. return far sooner.
const REQUEST_TIMEOUT: Duration = Duration::from_secs(5);
/// Hue requests talk to the bridge over the network: pairing is up to four
/// HTTPS calls of up to 3 s each in the service.
const HUE_REQUEST_TIMEOUT: Duration = Duration::from_secs(15);
/// Mirrors `lhm.rs`'s `MAX_PIPE_LINE_BYTES` — a healthy service emits at
/// most a few KB per line; anything past this means a buggy/runaway peer.
const MAX_PIPE_LINE_BYTES: usize = 256 * 1024;

// ── Wire protocol ───────────────────────────────────────────────────────

#[derive(Debug, Serialize)]
struct RequestOut<'a> {
    id: u64,
    method: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    params: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
struct ResponseIn {
    id: u64,
    #[serde(default)]
    result: Option<serde_json::Value>,
    #[serde(default)]
    error: Option<ErrorBody>,
}

#[derive(Debug, Clone, Deserialize)]
struct ErrorBody {
    code: String,
    message: String,
}

#[derive(Debug, Deserialize)]
#[cfg_attr(test, derive(Serialize))]
struct EventIn {
    event: String,
    #[serde(default)]
    data: Option<serde_json::Value>,
}

/// One incoming NDJSON line is either a response to a request we sent
/// (has `id`) or a server-pushed event (has `event`) — untagged
/// deserialization disambiguates by which required field is present.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum IncomingLine {
    Response(ResponseIn),
    Event(EventIn),
}

/// Pushed from `control_task` to the UI thread over a `std::sync::mpsc`
/// channel (the UI's frame loop is synchronous — it drains with
/// `try_recv()`, the same shape as `PollStats`, not an async channel).
#[derive(Debug, Clone)]
pub enum ControlEvent {
    Connected,
    Disconnected,
    /// The service refused this app (see [`ControlState::refused`](super::ControlState::refused)).
    Refused,
    ProtocolMismatch {
        expected: u32,
        got: u32,
    },
    Capabilities(Vec<CapabilitySet>),
    Profiles(Vec<Profile>),
    ActiveProfile(Option<String>),
    DryRun(bool),
    ApplyResult(ApplyResult),
    /// An error response to a request the UI cares about (distinct from
    /// `last_apply_result`'s own `ok: false` — this is for requests like
    /// `apply_profile` on an unknown id, `save_profile`, etc.).
    Error(String),
    FanDuty(BTreeMap<String, f64>),
    SafetyTripped(String),
    FanIdentified {
        header: String,
        responders: Vec<FanResponder>,
    },
    CrashGuardNotice(Option<String>),
    ProfilesNotice(Option<String>),
    PreviewStarted {
        profile_id: String,
        revert_in: Duration,
    },
    /// Kept (`confirm`), or reverted — by the user or by the service's timer.
    PreviewEnded {
        kept: bool,
    },
    /// A Hue request started (`true`) or was answered (`false`).
    HueBusy(bool),
    /// The bridges a search found.
    HueFound(Vec<HueBridgeFound>),
    /// Every headset with settings, freshly read (#428).
    Headsets(Vec<HeadsetInfo>),
    /// One headset after a change, as it read back.
    HeadsetUpdated(HeadsetInfo),
    /// Every ROG mouse with settings, freshly read (#431).
    Mice(Vec<MouseInfo>),
    /// One mouse after a change, as it read back.
    MouseUpdated(Box<MouseInfo>),
    /// A mouse request started (`true`) or ended without an answer.
    MouseBusy(bool),
    /// A headset request started (`true`) or ended without an answer.
    HeadsetBusy(bool),
    /// A switch to this profile was asked for: shown at once, before the
    /// service answers (#495); a refusal puts the one before back.
    Switching(String),
    /// Every keyboard with energy settings, freshly read (#460).
    KeyboardSettings(Vec<KeyboardSettingsInfo>),
    /// One keyboard after a change, as it read back.
    KeyboardUpdated(KeyboardSettingsInfo),
    /// A keyboard settings request started (`true`) or ended without an answer.
    KeyboardBusy(bool),
}

/// Sent from the UI to `control_task` (async-native channel — the task
/// `.await`s `recv()` inside its own loop; the UI sends with the
/// non-blocking `try_send`).
#[derive(Debug, Clone)]
pub enum ControlCmd {
    ApplyProfile(String),
    /// Re-fetch capabilities/profiles/active state (e.g. after the Control
    /// Center window is opened).
    Refresh,
    ReleaseToFirmware,
    /// Store `profile`, then apply it when `apply` (the Fans tab edits the
    /// active profile, so its changes take effect on save).
    SaveProfile {
        profile: Box<Profile>,
        apply: bool,
    },
    /// Spin one fan header to full speed for a few seconds.
    IdentifyFan(String),
    /// Apply an edited, unsaved profile for a while; the service reverts it
    /// unless [`ControlCmd::ConfirmPreview`] keeps it (which also saves it).
    /// Set the lights at once without saving — the Lighting tab's live
    /// preview while an effect or colour is being picked.
    AuraPreview(AuraPart),
    /// Switch the desk lamp(s) off, or back on as they last were (the tray).
    /// Not saved in any profile.
    ToggleLamp,
    /// Let this lighting device (id) follow lighting writes — switches a
    /// setting saved in the device, so only on the user's request.
    EnableWdl(String),
    /// Delete a custom profile; the service applies whichever profile becomes
    /// active if it was the active one.
    DeleteProfile(String),
    /// Put a built-in profile back to its defaults (re-applied when active).
    ResetProfile(String),
    Preview(Box<Profile>),
    ConfirmPreview {
        keep: bool,
    },
    /// Philips Hue (#215): look for bridges — every one on the network, or
    /// only the one at this address.
    HueDiscover(Option<String>),
    /// Pair with the bridge at this address (after its link button).
    HuePair(String),
    /// Read the paired bridge's rooms and zones again.
    HueRefresh,
    /// The rooms and zones (ids) that follow the rig.
    HueChoose(Vec<String>),
    /// Forget the paired bridge.
    HueUnpair,
    /// Read every ROG mouse's settings (#431) — when the Mouse page opens.
    ReadMice,
    /// Change one mouse's settings in its active onboard profile.
    SetMouse {
        id: String,
        settings: Box<MouseSettings>,
    },
    /// Read every headset's settings (#428) — when the Headset page opens.
    ReadHeadsets,
    /// Change one headset's settings; saved in the headset.
    SetHeadset {
        id: String,
        settings: HeadsetSettings,
    },
    /// Change one headset's equalizer (#483); kept in the headset.
    SetHeadsetEq {
        id: String,
        eq: HeadsetEq,
    },
    /// Read every keyboard's energy settings (#460) — when the Keyboard page opens.
    ReadKeyboards,
    /// Change one keyboard's energy settings; saved in the keyboard.
    SetKeyboard {
        id: String,
        settings: KeyboardSettings,
    },
    /// The service's sensor tree as read now, for the diagnostics ZIP
    /// (#557); `None` when the service didn't send one.
    SensorTree(std::sync::mpsc::SyncSender<Option<String>>),
}

// ── The task ────────────────────────────────────────────────────────────

/// Owns the control pipe connection for the app's lifetime: connects,
/// performs the `hello` handshake, fetches initial state, then services
/// [`ControlCmd`]s from the UI and forwards server-pushed events — all
/// events funnel through `event_tx` as [`ControlEvent`]s. Reconnects with a
/// fixed backoff on any disconnect, except a protocol mismatch (doc: "the
/// UI disables control and says why" — retrying can't fix a version skew).
/// `cmd_rx` is shared so a restart after a panic (`debug::supervise`) can
/// take the same channel up again.
pub async fn control_task(
    cmd_rx: std::sync::Arc<tokio::sync::Mutex<AsyncReceiver<ControlCmd>>>,
    event_tx: SyncSender<ControlEvent>,
    dir: PathBuf,
    app_version: String,
) {
    control_task_on(PIPE_NAME, cmd_rx, event_tx, dir, app_version).await;
}

/// [`control_task`] on any pipe — tests serve their own (#226).
async fn control_task_on(
    pipe_name: &str,
    cmd_rx: std::sync::Arc<tokio::sync::Mutex<AsyncReceiver<ControlCmd>>>,
    event_tx: SyncSender<ControlEvent>,
    dir: PathBuf,
    app_version: String,
) {
    let mut cmd_rx = cmd_rx.lock().await;
    // Connections the service closed before answering `hello` in a row.
    let mut refusals: u32 = 0;
    loop {
        let Some(client) = connect(pipe_name, &dir).await else {
            tokio::time::sleep(RECONNECT_BACKOFF).await;
            continue;
        };
        let (read_half, mut writer) = tokio::io::split(client);
        let mut reader = BufReader::new(read_half);
        let mut next_id: u64 = 1;

        let hello_params =
            serde_json::json!({ "protocol": PROTOCOL_VERSION, "app_version": app_version });
        // Logged with "connected", so an app and service that don't match
        // show in a diagnostics ZIP (#679).
        let mut service_version = String::from("?");
        match request(
            &mut writer,
            &mut reader,
            &mut next_id,
            "hello",
            Some(hello_params),
            &event_tx,
            &dir,
        )
        .await
        {
            Ok(Some(result)) => {
                if let Some(v) = result.get("service_version").and_then(|v| v.as_str()) {
                    service_version = v.chars().filter(|c| !c.is_control()).take(40).collect();
                }
                let protocol = result
                    .get("protocol")
                    .and_then(serde_json::Value::as_u64)
                    .unwrap_or(0) as u32;
                if protocol != PROTOCOL_VERSION {
                    log_error(
                        &dir,
                        &format!("control: protocol mismatch (app={PROTOCOL_VERSION}, service={protocol}) — control disabled"),
                    );
                    let _ = event_tx.send(ControlEvent::ProtocolMismatch {
                        expected: PROTOCOL_VERSION,
                        got: protocol,
                    });
                    return; // Not retryable — a reconnect won't change the service's protocol version.
                }
            }
            Err(RequestError::Closed) => {
                // The service verifies the client before reading anything and
                // just closes on a refusal, so retrying fast only fills its
                // log (#231). "Pipe not there" stays on the fast retry above.
                refusals += 1;
                log_pipe_trouble_throttled(
                    &dir,
                    "control: the service closed the connection before answering hello — refused?",
                );
                if refusals == REFUSALS_SHOWN_AFTER {
                    let _ = event_tx.send(ControlEvent::Refused);
                }
                tokio::time::sleep(refused_backoff(refusals)).await;
                continue;
            }
            _ => {
                // An error response or no answer to hello — treat like any
                // other failed connection attempt.
                tokio::time::sleep(RECONNECT_BACKOFF).await;
                continue;
            }
        }

        refusals = 0;
        append_debug_log(
            &dir,
            &format!(
                "control: connected to rigstats-control (service {service_version}, app {app_version}, protocol {PROTOCOL_VERSION})"
            ),
        );
        let _ = event_tx.send(ControlEvent::Connected);
        fetch_and_publish(&mut writer, &mut reader, &mut next_id, &event_tx, &dir).await;
        // Start the event stream (fan_duty, safety_tripped) — the service
        // pushes nothing to a connection until it subscribes.
        let _ = request(
            &mut writer,
            &mut reader,
            &mut next_id,
            "subscribe",
            None,
            &event_tx,
            &dir,
        )
        .await;

        // Main loop: whichever happens first — a command from the UI, or a
        // line pushed by the server with nothing pending (an unsolicited
        // event; a response would only arrive while `request` itself is
        // reading, not here).
        loop {
            tokio::select! {
                cmd = cmd_rx.recv() => {
                    match cmd {
                        Some(cmd) => {
                            if handle_cmd(cmd, &mut writer, &mut reader, &mut next_id, &event_tx, &dir).await.is_err() {
                                break;
                            }
                        }
                        None => return, // UI dropped its sender — app is shutting down.
                    }
                }
                line = read_line(&mut reader) => {
                    match line {
                        Ok(Some(text)) => handle_pushed_line(&text, &event_tx, &dir),
                        _ => break, // EOF or read error — reconnect.
                    }
                }
            }
        }

        log_warn(&dir, "control: disconnected — reconnecting");
        let _ = event_tx.send(ControlEvent::Disconnected);
        tokio::time::sleep(RECONNECT_BACKOFF).await;
    }
}

/// Retry delay after the `refusals`-th refusal in a row: `RECONNECT_BACKOFF`,
/// doubling, capped at `REFUSED_BACKOFF_MAX`.
fn refused_backoff(refusals: u32) -> Duration {
    let doublings = refusals.saturating_sub(1).min(16);
    (RECONNECT_BACKOFF * 2u32.pow(doublings)).min(REFUSED_BACKOFF_MAX)
}

async fn connect(pipe_name: &str, dir: &Path) -> Option<NamedPipeClient> {
    match ClientOptions::new().open(pipe_name) {
        Ok(client) if !crate::pipe_server::is_service_pipe(&client) => {
            log_pipe_trouble_throttled(
                dir,
                "control: rigstats-control is not served by the RIGStats service — ignoring it",
            );
            None
        }
        Ok(client) => Some(client),
        Err(e) => {
            log_pipe_trouble_throttled(
                dir,
                &format!("control: connect failed: {e} (os={:?})", e.raw_os_error()),
            );
            None
        }
    }
}

async fn read_line(reader: &mut (impl AsyncBufRead + Unpin)) -> std::io::Result<Option<String>> {
    let mut buf = String::new();
    let n = reader.read_line(&mut buf).await?;
    Ok(if n == 0 { None } else { Some(buf) })
}

/// Sends one request and reads lines until the matching response arrives
/// (any event lines seen along the way are forwarded immediately, not
/// buffered — see the module doc's note on why this connection doesn't need
/// a general pending-request map: the UI only ever has one command
/// in flight at a time).
/// Why a [`request`] got no response.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RequestError {
    /// The service closed the pipe (EOF, broken pipe).
    Closed,
    /// Timed out, an oversized frame, or the request couldn't be encoded.
    Failed,
}

async fn request(
    writer: &mut (impl AsyncWrite + Unpin),
    reader: &mut (impl AsyncBufRead + Unpin),
    next_id: &mut u64,
    method: &str,
    params: Option<serde_json::Value>,
    event_tx: &SyncSender<ControlEvent>,
    dir: &Path,
) -> Result<Option<serde_json::Value>, RequestError> {
    let id = *next_id;
    *next_id += 1;

    let mut line = serde_json::to_string(&RequestOut { id, method, params })
        .map_err(|_| RequestError::Failed)?;
    line.push('\n');
    if writer.write_all(line.as_bytes()).await.is_err() {
        return Err(RequestError::Closed);
    }

    let timeout = if method.starts_with("hue_") {
        HUE_REQUEST_TIMEOUT
    } else {
        REQUEST_TIMEOUT
    };
    let deadline = tokio::time::Instant::now() + timeout;
    loop {
        let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
        if remaining.is_zero() {
            log_pipe_trouble_throttled(
                dir,
                &format!("control: '{method}' timed out waiting for a response"),
            );
            return Err(RequestError::Failed);
        }

        let mut buf = String::new();
        let read = tokio::time::timeout(remaining, reader.read_line(&mut buf)).await;
        match read {
            Ok(Ok(0)) => return Err(RequestError::Closed), // EOF.
            Ok(Ok(_)) => {
                if buf.len() > MAX_PIPE_LINE_BYTES {
                    log_warn(
                        dir,
                        &format!(
                            "control: oversized frame ({} bytes) — dropping connection",
                            buf.len()
                        ),
                    );
                    return Err(RequestError::Failed);
                }
                match serde_json::from_str::<IncomingLine>(buf.trim()) {
                    Ok(IncomingLine::Response(resp)) if resp.id == id => {
                        if let Some(err) = resp.error {
                            log_warn(
                                dir,
                                &format!(
                                    "control: '{method}' failed: {} — {}",
                                    err.code, err.message
                                ),
                            );
                            let _ = event_tx.send(ControlEvent::Error(err.message));
                            return Ok(None);
                        }
                        return Ok(resp.result);
                    }
                    // A response to some earlier, already-abandoned request
                    // (e.g. after a prior timeout) — ignore and keep waiting.
                    Ok(IncomingLine::Response(_)) => {}
                    Ok(IncomingLine::Event(ev)) => handle_event(ev, event_tx, dir),
                    Err(e) => {
                        let preview = buf.trim().chars().take(120).collect::<String>();
                        log_error(
                            dir,
                            &format!("control: JSON parse error: {e} — raw: {preview}"),
                        );
                    }
                }
            }
            Ok(Err(_)) => return Err(RequestError::Closed),
            Err(_) => return Err(RequestError::Failed),
        }
    }
}

async fn fetch_and_publish(
    writer: &mut (impl AsyncWrite + Unpin),
    reader: &mut (impl AsyncBufRead + Unpin),
    next_id: &mut u64,
    event_tx: &SyncSender<ControlEvent>,
    dir: &Path,
) {
    if let Ok(Some(caps)) =
        request(writer, reader, next_id, "capabilities", None, event_tx, dir).await
    {
        if let Some(list) = parse_reply::<Vec<CapabilitySet>>(&caps, "capabilities", dir) {
            let _ = event_tx.send(ControlEvent::Capabilities(list));
        }
    }
    if let Ok(Some(profiles)) = request(
        writer,
        reader,
        next_id,
        "list_profiles",
        None,
        event_tx,
        dir,
    )
    .await
    {
        if let Some(list) = parse_reply::<Vec<Profile>>(&profiles, "list_profiles", dir) {
            let _ = event_tx.send(ControlEvent::Profiles(list));
        }
    }
    if let Ok(Some(state)) =
        request(writer, reader, next_id, "get_state", None, event_tx, dir).await
    {
        let active = state
            .get("active_profile")
            .and_then(|v| v.as_str())
            .map(str::to_owned);
        let _ = event_tx.send(ControlEvent::ActiveProfile(active));
        if let Some(dry_run) = state.get("dry_run").and_then(serde_json::Value::as_bool) {
            let _ = event_tx.send(ControlEvent::DryRun(dry_run));
        }
        let notice = state
            .get("crash_guard_notice")
            .and_then(|v| v.as_str())
            .map(str::to_owned);
        let _ = event_tx.send(ControlEvent::CrashGuardNotice(notice));
        let notice = state
            .get("profiles_notice")
            .and_then(|v| v.as_str())
            .map(str::to_owned);
        let _ = event_tx.send(ControlEvent::ProfilesNotice(notice));
    }
}

/// The device pages' answers (`mouse_settings`, `headset_settings`,
/// `keyboard_settings`) — the same shapes the service's examples in
/// `sensor-sidecar.Tests/contract/` have (#679).
#[derive(Deserialize)]
#[cfg_attr(test, derive(Serialize))]
struct MiceReply {
    mice: Vec<MouseInfo>,
}

#[derive(Deserialize)]
#[cfg_attr(test, derive(Serialize))]
struct HeadsetsReply {
    headsets: Vec<HeadsetInfo>,
}

#[derive(Deserialize)]
#[cfg_attr(test, derive(Serialize))]
struct KeyboardsReply {
    keyboards: Vec<KeyboardSettingsInfo>,
}

/// An answer as `T`, or `None` with a warning in the log. A field renamed
/// on one side used to show as an empty page with nothing logged (#679).
fn parse_reply<T: serde::de::DeserializeOwned>(
    value: &serde_json::Value,
    method: &str,
    dir: &Path,
) -> Option<T> {
    match T::deserialize(value) {
        Ok(reply) => Some(reply),
        Err(e) => {
            log_warn(
                dir,
                &format!("control: the {method} answer didn't parse — {e}"),
            );
            None
        }
    }
}

async fn handle_cmd(
    cmd: ControlCmd,
    writer: &mut (impl AsyncWrite + Unpin),
    reader: &mut (impl AsyncBufRead + Unpin),
    next_id: &mut u64,
    event_tx: &SyncSender<ControlEvent>,
    dir: &Path,
) -> Result<(), RequestError> {
    match cmd {
        ControlCmd::ApplyProfile(id) => {
            // The dashboard's look, desktop background and Wallpaper Engine
            // follow the active profile: switch it now, not when the service
            // has set every device (#495).
            let _ = event_tx.send(ControlEvent::Switching(id.clone()));
            let params = serde_json::json!({ "id": id.clone() });
            let result = request(
                writer,
                reader,
                next_id,
                "apply_profile",
                Some(params),
                event_tx,
                dir,
            )
            .await?;
            if let Some(value) = result {
                if let Ok(r) = serde_json::from_value::<ApplyResult>(value) {
                    // The service doesn't push a separate "profile_changed"
                    // event for the apply that just succeeded (only for
                    // later out-of-band changes, e.g. a future admin tool) —
                    // update active_profile from this same response instead
                    // of waiting for one that never comes. Without this the
                    // tray checkmark / header chip / Control Center's
                    // highlighted row never move after a successful switch.
                    if r.ok {
                        let _ = event_tx.send(ControlEvent::ActiveProfile(Some(
                            r.profile_id.clone().unwrap_or(id),
                        )));
                        // The service acknowledged the crash-guard notice and
                        // reverted any pending preview before this apply.
                        let _ = event_tx.send(ControlEvent::CrashGuardNotice(None));
                        // Applying saved the active profile, which ends the
                        // profiles notice the same way.
                        let _ = event_tx.send(ControlEvent::ProfilesNotice(None));
                        let _ = event_tx.send(ControlEvent::PreviewEnded { kept: false });
                    }
                    publish_apply_result(r, event_tx, dir);
                }
            }
            Ok(())
        }
        ControlCmd::Refresh => {
            fetch_and_publish(writer, reader, next_id, event_tx, dir).await;
            Ok(())
        }
        ControlCmd::ReleaseToFirmware => {
            request(
                writer,
                reader,
                next_id,
                "release_to_firmware",
                None,
                event_tx,
                dir,
            )
            .await?;
            Ok(())
        }
        ControlCmd::SaveProfile { profile, apply } => {
            let id = profile.id.clone();
            let params = serde_json::to_value(&profile).map_err(|_| RequestError::Failed)?;
            let saved = request(
                writer,
                reader,
                next_id,
                "save_profile",
                Some(params),
                event_tx,
                dir,
            )
            .await?;
            // `request` already forwarded an error response as
            // ControlEvent::Error; don't apply a profile that wasn't stored.
            if saved.is_some() {
                // The service cleared it with this save.
                let _ = event_tx.send(ControlEvent::ProfilesNotice(None));
                if let Some(Ok(list)) = request(
                    writer,
                    reader,
                    next_id,
                    "list_profiles",
                    None,
                    event_tx,
                    dir,
                )
                .await?
                .map(serde_json::from_value::<Vec<Profile>>)
                {
                    let _ = event_tx.send(ControlEvent::Profiles(list));
                }
                if apply {
                    Box::pin(handle_cmd(
                        ControlCmd::ApplyProfile(id),
                        writer,
                        reader,
                        next_id,
                        event_tx,
                        dir,
                    ))
                    .await?;
                }
            }
            Ok(())
        }
        ControlCmd::IdentifyFan(header) => {
            request(
                writer,
                reader,
                next_id,
                "identify_fan",
                Some(serde_json::json!({ "header": header })),
                event_tx,
                dir,
            )
            .await?;
            Ok(())
        }
        ControlCmd::AuraPreview(aura) => {
            request(
                writer,
                reader,
                next_id,
                "aura_preview",
                Some(serde_json::json!({ "aura": aura })),
                event_tx,
                dir,
            )
            .await?;
            Ok(())
        }
        ControlCmd::ToggleLamp => {
            request(writer, reader, next_id, "lamp_toggle", None, event_tx, dir).await?;
            Ok(())
        }
        ControlCmd::ReadMice => {
            let _ = event_tx.send(ControlEvent::MouseBusy(true));
            let result = request(
                writer,
                reader,
                next_id,
                "mouse_settings",
                None,
                event_tx,
                dir,
            )
            .await;
            match result
                .as_ref()
                .ok()
                .and_then(|r| parse_reply::<MiceReply>(r.as_ref()?, "mouse_settings", dir))
            {
                Some(reply) => {
                    let _ = event_tx.send(ControlEvent::Mice(reply.mice));
                }
                None => {
                    let _ = event_tx.send(ControlEvent::MouseBusy(false));
                }
            }
            result.map(|_| ())
        }
        ControlCmd::SetMouse { id, settings } => {
            let _ = event_tx.send(ControlEvent::MouseBusy(true));
            let result = request(
                writer,
                reader,
                next_id,
                "mouse_set",
                Some(serde_json::json!({ "id": id, "settings": settings })),
                event_tx,
                dir,
            )
            .await;
            match result
                .as_ref()
                .ok()
                .and_then(|r| r.as_ref()?.get("mouse").cloned())
                .and_then(|m| serde_json::from_value(m).ok())
            {
                Some(mouse) => {
                    let _ = event_tx.send(ControlEvent::MouseUpdated(Box::new(mouse)));
                }
                None => {
                    let _ = event_tx.send(ControlEvent::MouseBusy(false));
                }
            }
            result.map(|_| ())
        }
        ControlCmd::SensorTree(reply) => {
            let result = request(writer, reader, next_id, "sensor_tree", None, event_tx, dir).await;
            let tree = result
                .as_ref()
                .ok()
                .and_then(|r| r.as_ref()?.get("tree")?.as_str().map(str::to_string));
            let _ = reply.try_send(tree);
            result.map(|_| ())
        }
        ControlCmd::ReadHeadsets => {
            let _ = event_tx.send(ControlEvent::HeadsetBusy(true));
            let result = request(
                writer,
                reader,
                next_id,
                "headset_settings",
                None,
                event_tx,
                dir,
            )
            .await;
            match result
                .as_ref()
                .ok()
                .and_then(|r| parse_reply::<HeadsetsReply>(r.as_ref()?, "headset_settings", dir))
            {
                Some(reply) => {
                    let _ = event_tx.send(ControlEvent::Headsets(reply.headsets));
                }
                None => {
                    let _ = event_tx.send(ControlEvent::HeadsetBusy(false));
                }
            }
            result.map(|_| ())
        }
        ControlCmd::SetHeadset { id, settings } => {
            let _ = event_tx.send(ControlEvent::HeadsetBusy(true));
            let result = request(
                writer,
                reader,
                next_id,
                "headset_set",
                Some(serde_json::json!({ "id": id, "settings": settings })),
                event_tx,
                dir,
            )
            .await;
            match result
                .as_ref()
                .ok()
                .and_then(|r| r.as_ref()?.get("headset").cloned())
                .and_then(|h| serde_json::from_value(h).ok())
            {
                Some(headset) => {
                    let _ = event_tx.send(ControlEvent::HeadsetUpdated(headset));
                }
                None => {
                    let _ = event_tx.send(ControlEvent::HeadsetBusy(false));
                }
            }
            result.map(|_| ())
        }
        ControlCmd::SetHeadsetEq { id, eq } => {
            let _ = event_tx.send(ControlEvent::HeadsetBusy(true));
            let result = request(
                writer,
                reader,
                next_id,
                "headset_eq_set",
                Some(serde_json::json!({ "id": id, "eq": eq })),
                event_tx,
                dir,
            )
            .await;
            match result
                .as_ref()
                .ok()
                .and_then(|r| r.as_ref()?.get("headset").cloned())
                .and_then(|h| serde_json::from_value(h).ok())
            {
                Some(headset) => {
                    let _ = event_tx.send(ControlEvent::HeadsetUpdated(headset));
                }
                None => {
                    let _ = event_tx.send(ControlEvent::HeadsetBusy(false));
                }
            }
            result.map(|_| ())
        }
        ControlCmd::ReadKeyboards => {
            let _ = event_tx.send(ControlEvent::KeyboardBusy(true));
            let result = request(
                writer,
                reader,
                next_id,
                "keyboard_settings",
                None,
                event_tx,
                dir,
            )
            .await;
            match result
                .as_ref()
                .ok()
                .and_then(|r| parse_reply::<KeyboardsReply>(r.as_ref()?, "keyboard_settings", dir))
            {
                Some(reply) => {
                    let _ = event_tx.send(ControlEvent::KeyboardSettings(reply.keyboards));
                }
                None => {
                    let _ = event_tx.send(ControlEvent::KeyboardBusy(false));
                }
            }
            result.map(|_| ())
        }
        ControlCmd::SetKeyboard { id, settings } => {
            let _ = event_tx.send(ControlEvent::KeyboardBusy(true));
            let result = request(
                writer,
                reader,
                next_id,
                "keyboard_set",
                Some(serde_json::json!({ "id": id, "settings": settings })),
                event_tx,
                dir,
            )
            .await;
            match result
                .as_ref()
                .ok()
                .and_then(|r| r.as_ref()?.get("keyboard").cloned())
                .and_then(|k| serde_json::from_value(k).ok())
            {
                Some(keyboard) => {
                    let _ = event_tx.send(ControlEvent::KeyboardUpdated(keyboard));
                }
                None => {
                    let _ = event_tx.send(ControlEvent::KeyboardBusy(false));
                }
            }
            result.map(|_| ())
        }
        ControlCmd::EnableWdl(id) => {
            request(
                writer,
                reader,
                next_id,
                "aura_enable_wdl",
                Some(serde_json::json!({ "id": id })),
                event_tx,
                dir,
            )
            .await?;
            // The Lighting tab shows the new mode from the capabilities.
            fetch_and_publish(writer, reader, next_id, event_tx, dir).await;
            Ok(())
        }
        ControlCmd::DeleteProfile(id) => {
            request(
                writer,
                reader,
                next_id,
                "delete_profile",
                Some(serde_json::json!({ "id": id })),
                event_tx,
                dir,
            )
            .await?;
            fetch_and_publish(writer, reader, next_id, event_tx, dir).await;
            Ok(())
        }
        ControlCmd::ResetProfile(id) => {
            if let Some(value) = request(
                writer,
                reader,
                next_id,
                "reset_profile",
                Some(serde_json::json!({ "id": id })),
                event_tx,
                dir,
            )
            .await?
            {
                if let Ok(r) = serde_json::from_value::<ApplyResult>(value) {
                    publish_apply_result(r, event_tx, dir);
                }
            }
            fetch_and_publish(writer, reader, next_id, event_tx, dir).await;
            Ok(())
        }
        ControlCmd::Preview(profile) => {
            let params = serde_json::json!({ "profile": profile.as_ref() });
            if let Some(value) = request(
                writer,
                reader,
                next_id,
                "preview",
                Some(params),
                event_tx,
                dir,
            )
            .await?
            {
                if let Ok(r) = serde_json::from_value::<ApplyResult>(value.clone()) {
                    let revert_in = value
                        .get("revert_in_s")
                        .and_then(serde_json::Value::as_u64)
                        .map(Duration::from_secs);
                    if let (true, Some(revert_in)) = (r.ok, revert_in) {
                        let _ = event_tx.send(ControlEvent::PreviewStarted {
                            profile_id: profile.id.clone(),
                            revert_in,
                        });
                    }
                    publish_apply_result(r, event_tx, dir);
                }
            }
            Ok(())
        }
        ControlCmd::ConfirmPreview { keep } => {
            let result = request(
                writer,
                reader,
                next_id,
                "confirm",
                Some(serde_json::json!({ "keep": keep })),
                event_tx,
                dir,
            )
            .await?;
            // Kept: the service saved it and made it active. Either way the
            // limits in force changed — refresh profiles, active and caps
            // *before* ending the preview, so the UI never sees "preview over"
            // with the old profile list (its CPU draft would look unsaved and
            // the footer would offer "Try" again for a moment).
            fetch_and_publish(writer, reader, next_id, event_tx, dir).await;
            // An error response (already forwarded as ControlEvent::Error)
            // means the service had reverted it already.
            let _ = event_tx.send(ControlEvent::PreviewEnded {
                kept: keep && result.is_some(),
            });
            Ok(())
        }
        ControlCmd::HueDiscover(ip) => {
            let params = ip.map(|ip| serde_json::json!({ "ip": ip }));
            let _ = event_tx.send(ControlEvent::HueBusy(true));
            let result = request(
                writer,
                reader,
                next_id,
                "hue_discover",
                params,
                event_tx,
                dir,
            )
            .await;
            let found = result
                .as_ref()
                .ok()
                .and_then(|r| r.as_ref()?.get("bridges").cloned())
                .and_then(|b| serde_json::from_value::<Vec<HueBridgeFound>>(b).ok())
                .unwrap_or_default();
            if result.as_ref().is_ok_and(Option::is_some) && found.is_empty() {
                let _ = event_tx.send(ControlEvent::Error(
                    "No Hue Bridge answered. Check that it is on and on this network, or enter its IP address."
                        .to_owned(),
                ));
            }
            let _ = event_tx.send(ControlEvent::HueFound(found));
            hue_done(result, event_tx)
        }
        ControlCmd::HuePair(ip) => {
            hue_request(
                "hue_pair",
                Some(serde_json::json!({ "ip": ip })),
                writer,
                reader,
                next_id,
                event_tx,
                dir,
            )
            .await
        }
        ControlCmd::HueRefresh => {
            hue_request("hue_refresh", None, writer, reader, next_id, event_tx, dir).await
        }
        ControlCmd::HueChoose(groups) => {
            hue_request(
                "hue_choose",
                Some(serde_json::json!({ "groups": groups })),
                writer,
                reader,
                next_id,
                event_tx,
                dir,
            )
            .await
        }
        ControlCmd::HueUnpair => {
            hue_request("hue_unpair", None, writer, reader, next_id, event_tx, dir).await
        }
    }
}

/// A Hue request that changes the pairing or the chosen rooms, then the
/// capabilities again — the Lighting tab shows the new state from there.
async fn hue_request(
    method: &str,
    params: Option<serde_json::Value>,
    writer: &mut (impl AsyncWrite + Unpin),
    reader: &mut (impl AsyncBufRead + Unpin),
    next_id: &mut u64,
    event_tx: &SyncSender<ControlEvent>,
    dir: &Path,
) -> Result<(), RequestError> {
    let _ = event_tx.send(ControlEvent::HueBusy(true));
    let result = request(writer, reader, next_id, method, params, event_tx, dir).await;
    if result.as_ref().is_ok_and(Option::is_some) {
        let _ = event_tx.send(ControlEvent::HueFound(Vec::new()));
        fetch_and_publish(writer, reader, next_id, event_tx, dir).await;
    }
    hue_done(result, event_tx)
}

/// Ends a Hue request. One that got no answer at all (the connection is
/// dropped and re-made) still says so on the Hue card.
fn hue_done(
    result: Result<Option<serde_json::Value>, RequestError>,
    event_tx: &SyncSender<ControlEvent>,
) -> Result<(), RequestError> {
    if result.is_err() {
        let _ = event_tx.send(ControlEvent::Error(
            "The RIGStats service didn't answer in time. Try again in a moment.".to_owned(),
        ));
    }
    let _ = event_tx.send(ControlEvent::HueBusy(false));
    result.map(|_| ())
}

/// A line read outside of any pending `request()` call — i.e. genuinely
/// unsolicited. A response here (no matching request in flight) is logged
/// as a protocol oddity rather than silently dropped.
fn handle_pushed_line(text: &str, event_tx: &SyncSender<ControlEvent>, dir: &Path) {
    match serde_json::from_str::<IncomingLine>(text.trim()) {
        Ok(IncomingLine::Event(ev)) => handle_event(ev, event_tx, dir),
        Ok(IncomingLine::Response(resp)) => {
            log_warn(
                dir,
                &format!(
                    "control: response id={} with no matching pending request",
                    resp.id
                ),
            );
        }
        Err(e) => log_warn(
            dir,
            &format!("control: JSON parse error on pushed line: {e}"),
        ),
    }
}

/// `subscribe`'s event stream: `profile_changed`, `apply_result`, and the
/// fan loop's `fan_duty` / `safety_tripped` (#188). Unknown events are
/// ignored, so a newer service can add events without breaking this app.
/// Hands an apply result to the UI and writes a failed one to the debug log
/// (the Status window shows that log; the service logs its own side).
fn publish_apply_result(r: ApplyResult, event_tx: &SyncSender<ControlEvent>, dir: &Path) {
    if !r.ok {
        let profile = r.profile_id.as_deref().unwrap_or("?");
        let why = r.message.as_deref().unwrap_or("no reason given");
        log_warn(
            dir,
            &format!("control: applying profile '{profile}' failed — {why}"),
        );
    }
    let _ = event_tx.send(ControlEvent::ApplyResult(r));
}

/// The events' data, as the service's example `contract/control-events.json`
/// has it (#679). Not logged when one doesn't parse: `fan_duty` comes every
/// second.
#[derive(Deserialize)]
#[cfg_attr(test, derive(Serialize))]
struct ProfileChangedData {
    id: Option<String>,
}

#[derive(Deserialize)]
#[cfg_attr(test, derive(Serialize))]
struct FanDutyData {
    duty: BTreeMap<String, f64>,
}

#[derive(Deserialize)]
#[cfg_attr(test, derive(Serialize))]
struct SafetyTrippedData {
    reason: Option<String>,
}

#[derive(Deserialize)]
#[cfg_attr(test, derive(Serialize))]
struct FanIdentifiedData {
    header: String,
    #[serde(default)]
    responders: Vec<FanResponder>,
}

fn event_data<T: serde::de::DeserializeOwned>(ev: EventIn) -> Option<T> {
    T::deserialize(ev.data?).ok()
}

fn handle_event(ev: EventIn, event_tx: &SyncSender<ControlEvent>, dir: &Path) {
    match ev.event.as_str() {
        "profile_changed" => {
            let id = event_data::<ProfileChangedData>(ev).and_then(|d| d.id);
            let _ = event_tx.send(ControlEvent::ActiveProfile(id));
        }
        "apply_result" => {
            if let Some(result) = event_data::<ApplyResult>(ev) {
                publish_apply_result(result, event_tx, dir);
            }
        }
        "fan_duty" => {
            if let Some(d) = event_data::<FanDutyData>(ev) {
                let _ = event_tx.send(ControlEvent::FanDuty(d.duty));
            }
        }
        "safety_tripped" => {
            let reason = event_data::<SafetyTrippedData>(ev)
                .and_then(|d| d.reason)
                .unwrap_or_else(|| "Critical temperature".to_owned());
            let _ = event_tx.send(ControlEvent::SafetyTripped(reason));
        }
        "fan_identified" => {
            if let Some(id) = event_data::<FanIdentifiedData>(ev) {
                let _ = event_tx.send(ControlEvent::FanIdentified {
                    header: id.header,
                    responders: id.responders,
                });
            }
        }
        "preview_reverted" => {
            let _ = event_tx.send(ControlEvent::PreviewEnded { kept: false });
        }
        _ => {}
    }
}

/// Unix timestamp of the last pipe-trouble log message — throttled to one
/// entry per 30 s window, mirroring `lhm.rs`'s `log_pipe_trouble_throttled`
/// (kept as a separate, module-private throttle window: a broken telemetry
/// pipe and a broken control pipe are independent failures worth their own
/// log cadence, not sharing one budget).
static LAST_PIPE_FAIL_LOG_SECS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn log_pipe_trouble_throttled(dir: &Path, msg: &str) {
    use crate::debug::unix_now_secs;
    use std::sync::atomic::Ordering;
    let now = unix_now_secs();
    let last = LAST_PIPE_FAIL_LOG_SECS.load(Ordering::Relaxed);
    if now.saturating_sub(last) >= 30 {
        LAST_PIPE_FAIL_LOG_SECS.store(now, Ordering::Relaxed);
        log_warn(dir, msg);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::control::ControlState;

    /// The service's example `name` in `sensor-sidecar.Tests/contract/`,
    /// read as `T` and written back, gives the same JSON (#679): a field
    /// only one side has, or named differently, shows as a difference. The
    /// service checks it writes the same files (`ControlContractTests`,
    /// `MouseProtocolTests`); the reply types derive `Serialize` in tests
    /// only, for this.
    fn round_trips_exactly<T: serde::de::DeserializeOwned + Serialize>(name: &str) {
        assert_round_trip::<T>(name, contract_example(name));
    }

    fn contract_example(name: &str) -> serde_json::Value {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../sensor-sidecar.Tests/contract")
            .join(name);
        let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {name}: {e}"));
        serde_json::from_str(&text).unwrap()
    }

    fn assert_round_trip<T: serde::de::DeserializeOwned + Serialize>(
        name: &str,
        value: serde_json::Value,
    ) {
        // 88 and 88.0 are the same number here: an f64 is written as 88.0.
        fn numbers_as_f64(v: serde_json::Value) -> serde_json::Value {
            use serde_json::Value;
            match v {
                Value::Number(n) => serde_json::json!(n.as_f64()),
                Value::Array(a) => Value::Array(a.into_iter().map(numbers_as_f64).collect()),
                Value::Object(o) => {
                    Value::Object(o.into_iter().map(|(k, v)| (k, numbers_as_f64(v))).collect())
                }
                other => other,
            }
        }
        let read: T = serde_json::from_value(value.clone())
            .unwrap_or_else(|e| panic!("{name} doesn't parse: {e}"));
        assert_eq!(
            numbers_as_f64(serde_json::to_value(&read).unwrap()),
            numbers_as_f64(value),
            "{name}: the app's shape differs from what the service sends"
        );
    }

    /// One domain's `capabilities` entry (`control-caps-<domain>.json`): the
    /// part of its `details` at `pointer` round-trips exactly as `T`, after
    /// taking out `unread` — the fields the app doesn't read there, by path
    /// (`devices[].firmware`). Listing them is the point: a field the app
    /// starts to need can't be missed, and a rename is still caught.
    fn details_round_trip<T: serde::de::DeserializeOwned + Serialize>(
        domain: &str,
        pointer: &str,
        unread: &[&str],
    ) {
        fn remove(v: &mut serde_json::Value, path: &[&str]) {
            let Some((first, rest)) = path.split_first() else {
                return;
            };
            let (key, each) = match first.strip_suffix("[]") {
                Some(key) => (key, true),
                None => (*first, false),
            };
            let Some(obj) = v.as_object_mut() else {
                return;
            };
            if rest.is_empty() && !each {
                assert!(
                    obj.remove(key).is_some(),
                    "`{key}` isn't in the example any more"
                );
                return;
            }
            match obj.get_mut(key) {
                Some(serde_json::Value::Array(items)) if each => {
                    items.iter_mut().for_each(|item| remove(item, rest));
                }
                Some(inner) => remove(inner, rest),
                None => panic!("`{key}` isn't in the example any more"),
            }
        }
        let name = format!("control-caps-{domain}.json");
        let caps: CapabilitySet = serde_json::from_value(contract_example(&name))
            .unwrap_or_else(|e| panic!("{name}: the capability doesn't parse: {e}"));
        assert_eq!(caps.domain, domain);
        assert!(caps.supported);
        let mut details = caps
            .details
            .and_then(|d| d.pointer(pointer).cloned())
            .unwrap_or_else(|| panic!("{name}: no details at `{pointer}`"));
        for path in unread {
            remove(&mut details, &path.split('.').collect::<Vec<_>>());
        }
        assert_round_trip::<T>(&name, details);
    }

    /// Every event the service pushes (`control-events.json`): its data
    /// round-trips as the type the app reads it into; `preview_reverted`'s
    /// `id` isn't read (the app ends whichever preview runs).
    #[test]
    fn the_event_contracts_round_trip() {
        let events = contract_example("control-events.json");
        let mut seen = Vec::new();
        for event in events.as_array().expect("an array of events") {
            let ev: EventIn = serde_json::from_value(event.clone()).expect("an event");
            let data = ev.data.clone().expect("data");
            let name = format!("control-events.json: {}", ev.event);
            match ev.event.as_str() {
                "profile_changed" => assert_round_trip::<ProfileChangedData>(&name, data),
                "apply_result" => assert_round_trip::<ApplyResult>(&name, data),
                "fan_duty" => assert_round_trip::<FanDutyData>(&name, data),
                "safety_tripped" => assert_round_trip::<SafetyTrippedData>(&name, data),
                "fan_identified" => assert_round_trip::<FanIdentifiedData>(&name, data),
                "preview_reverted" => {}
                other => panic!("the app doesn't handle the event `{other}`"),
            }
            seen.push(ev.event);
        }
        assert_eq!(
            seen,
            [
                "profile_changed",
                "apply_result",
                "preview_reverted",
                "fan_duty",
                "safety_tripped",
                "fan_identified"
            ]
        );
    }

    #[test]
    fn the_capability_contracts_round_trip() {
        details_round_trip::<FanCaps>("fan", "", &[]);
        details_round_trip::<CpuLimitCaps>("cpu_limit", "", &["pm_table"]);
        details_round_trip::<CurveOptCaps>("curve_opt", "", &[]);
        details_round_trip::<GpuCaps>("gpu", "", &[]);
        details_round_trip::<Vec<PowerScheme>>("power_plan", "/schemes", &[]);
        details_round_trip::<AuraCaps>("aura", "", &["hue"]); // read as HueCaps below
        details_round_trip::<HueCaps>("aura", "/hue", &[]);
        details_round_trip::<HeadsetCaps>("headset", "", &[]);
        details_round_trip::<KeyboardCaps>("keyboard", "", &[]);
    }

    /// #679: an answer that doesn't parse is logged, not an empty page
    /// without a word.
    #[test]
    fn an_answer_that_does_not_parse_is_logged() {
        let dir = tempfile::tempdir().unwrap();
        let renamed = serde_json::json!({ "mouse_list": [] });

        assert!(parse_reply::<MiceReply>(&renamed, "mouse_settings", dir.path()).is_none());

        let log = std::fs::read_to_string(dir.path().join("rigstats-debug.log")).unwrap();
        assert!(
            log.contains("control: the mouse_settings answer didn't parse — missing field `mice`"),
            "{log}"
        );
    }

    #[test]
    fn the_profile_contract_round_trips() {
        round_trips_exactly::<Profile>("control-profile.json");
    }

    #[test]
    fn the_apply_result_contract_round_trips() {
        round_trips_exactly::<ApplyResult>("control-apply-result.json");
    }

    #[test]
    fn the_mouse_settings_contract_round_trips() {
        round_trips_exactly::<MiceReply>("control-mouse-settings.json");
    }

    #[test]
    fn the_headset_settings_contract_round_trips() {
        round_trips_exactly::<HeadsetsReply>("control-headset-settings.json");
    }

    #[test]
    fn the_keyboard_settings_contract_round_trips() {
        round_trips_exactly::<KeyboardsReply>("control-keyboard-settings.json");
    }

    #[test]
    fn a_failed_apply_is_written_to_the_debug_log() {
        let dir = tempfile::tempdir().unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        let failed = ApplyResult {
            ok: false,
            message: Some("fan header control/1 did not accept 40 %".into()),
            profile_id: Some("gaming".into()),
        };
        publish_apply_result(failed.clone(), &tx, dir.path());
        assert!(matches!(rx.try_recv(), Ok(ControlEvent::ApplyResult(r)) if r == failed));
        let log = std::fs::read_to_string(dir.path().join("rigstats-debug.log")).unwrap();
        assert!(log.contains("applying profile 'gaming' failed"), "{log}");
        assert!(log.contains("did not accept 40 %"), "{log}");
    }

    #[test]
    fn a_successful_apply_is_not_logged_as_a_problem() {
        let dir = tempfile::tempdir().unwrap();
        let (tx, _rx) = std::sync::mpsc::channel();
        let ok = ApplyResult {
            ok: true,
            message: None,
            profile_id: Some("gaming".into()),
        };
        publish_apply_result(ok, &tx, dir.path());
        let log =
            std::fs::read_to_string(dir.path().join("rigstats-debug.log")).unwrap_or_default();
        assert!(!log.contains("failed"), "{log}");
    }

    /// One session of a canned control service: answers the handshake and
    /// initial fetch, pushes a `fan_duty` event after `subscribe`, then hangs up.
    async fn serve_canned_session(server: tokio::net::windows::named_pipe::NamedPipeServer) {
        server.connect().await.expect("client connects");
        let (read_half, mut writer) = tokio::io::split(server);
        let mut lines = BufReader::new(read_half).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            let request: serde_json::Value = serde_json::from_str(&line).expect("request is JSON");
            let method = request["method"].as_str().unwrap_or_default().to_owned();
            let result = match method.as_str() {
                "hello" => {
                    serde_json::json!({ "protocol": PROTOCOL_VERSION, "service_version": "test" })
                }
                "capabilities" => serde_json::json!([{ "domain": "fan", "supported": true }]),
                "list_profiles" => serde_json::json!([
                    { "id": "balanced", "name": "Balanced", "builtin": true, "part": {} }
                ]),
                "get_state" => {
                    serde_json::json!({ "active_profile": "balanced", "dry_run": false })
                }
                _ => serde_json::json!({ "ok": true }),
            };
            let response = serde_json::json!({ "id": request["id"], "result": result });
            writer
                .write_all(format!("{response}\n").as_bytes())
                .await
                .unwrap();
            if method == "subscribe" {
                let event = r#"{"event":"fan_duty","data":{"duty":{"h0":42.0}}}"#;
                writer
                    .write_all(format!("{event}\n").as_bytes())
                    .await
                    .unwrap();
                break;
            }
        }
    }

    /// Waits for the first event `pick` accepts, yielding to the runtime.
    async fn next_matching<T>(
        rx: &std::sync::mpsc::Receiver<ControlEvent>,
        mut pick: impl FnMut(ControlEvent) -> Option<T>,
    ) -> T {
        let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
        loop {
            while let Ok(event) = rx.try_recv() {
                if let Some(found) = pick(event) {
                    return found;
                }
            }
            assert!(
                tokio::time::Instant::now() < deadline,
                "event not seen in time"
            );
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }

    #[tokio::test]
    async fn control_task_fetches_state_forwards_events_and_reconnects() {
        use tokio::net::windows::named_pipe::ServerOptions;

        let name: &'static str = Box::leak(
            format!(r"\\.\pipe\rigstats-control-test-{}", std::process::id()).into_boxed_str(),
        );
        let first = ServerOptions::new()
            .first_pipe_instance(true)
            .create(name)
            .unwrap();
        // The next instance exists before the first hangs up, so the name is
        // never free and the reconnect finds it.
        let second = ServerOptions::new().create(name).unwrap();

        let (event_tx, event_rx) = std::sync::mpsc::channel();
        let (_cmd_tx, cmd_rx) = tokio::sync::mpsc::channel(8);
        let task = tokio::spawn(control_task_on(
            name,
            std::sync::Arc::new(tokio::sync::Mutex::new(cmd_rx)),
            event_tx,
            std::env::temp_dir(),
            "test".to_owned(),
        ));

        let server = tokio::spawn(async move {
            serve_canned_session(first).await;
            serve_canned_session(second).await;
        });

        let mut state = ControlState::default();
        next_matching(&event_rx, |e| {
            let duty = matches!(e, ControlEvent::FanDuty(_));
            state.apply(e);
            duty.then_some(())
        })
        .await;
        assert_eq!(state.capabilities.len(), 1);
        assert_eq!(state.profiles.len(), 1);
        assert_eq!(state.active_profile.as_deref(), Some("balanced"));
        assert_eq!(state.fan_duty.get("h0"), Some(&42.0));

        // The service hangs up: the task says so and connects again.
        next_matching(&event_rx, |e| {
            matches!(e, ControlEvent::Disconnected).then_some(())
        })
        .await;
        next_matching(&event_rx, |e| {
            matches!(e, ControlEvent::Connected).then_some(())
        })
        .await;

        task.abort();
        server.abort();
    }

    #[test]
    fn refused_backoff_doubles_up_to_the_cap() {
        let delays: Vec<u64> = (1..=8).map(|n| refused_backoff(n).as_secs()).collect();
        assert_eq!(delays, [2, 4, 8, 16, 32, 60, 60, 60]);
        // Never overflows, however long the service keeps refusing.
        assert_eq!(refused_backoff(u32::MAX), REFUSED_BACKOFF_MAX);
    }

    #[tokio::test]
    async fn request_reports_a_closed_pipe_as_closed() {
        let (tx, _rx) = std::sync::mpsc::channel();
        let dir = std::env::temp_dir();
        let mut next_id = 1;

        // The service closes before answering (a refusal): EOF.
        let mut reader = BufReader::new(&b""[..]);
        let result = request(
            &mut tokio::io::sink(),
            &mut reader,
            &mut next_id,
            "hello",
            None,
            &tx,
            &dir,
        )
        .await;
        assert_eq!(result, Err(RequestError::Closed));
    }

    /// `sensor_tree` (#557): the tree goes back to whoever asked; an error
    /// reply still answers (`None`), so the diagnostics export doesn't wait.
    #[tokio::test]
    async fn sensor_tree_replies_with_the_tree_or_none() {
        let (event_tx, _event_rx) = std::sync::mpsc::channel();
        let dir = tempfile::tempdir().unwrap();

        for (line, expected) in [
            (
                r#"{"id":1,"result":{"tree":"HW  GpuNvidia  id=/gpu-nvidia/0"}}"#,
                Some("HW  GpuNvidia  id=/gpu-nvidia/0".to_string()),
            ),
            (
                r#"{"id":1,"error":{"code":"unknown_method","message":"unknown method 'sensor_tree'."}}"#,
                None,
            ),
        ] {
            let (reply_tx, reply_rx) = std::sync::mpsc::sync_channel(1);
            let response = format!("{line}\n");
            let mut reader = BufReader::new(response.as_bytes());
            let mut next_id = 1;
            handle_cmd(
                ControlCmd::SensorTree(reply_tx),
                &mut tokio::io::sink(),
                &mut reader,
                &mut next_id,
                &event_tx,
                dir.path(),
            )
            .await
            .unwrap();
            assert_eq!(reply_rx.try_recv(), Ok(expected));
        }
    }

    #[test]
    fn incoming_line_disambiguates_response_vs_event() {
        let response: IncomingLine =
            serde_json::from_str(r#"{"id":1,"result":{"ok":true}}"#).unwrap();
        assert!(matches!(response, IncomingLine::Response(r) if r.id == 1));

        let event: IncomingLine =
            serde_json::from_str(r#"{"event":"profile_changed","data":{"id":"gaming"}}"#).unwrap();
        assert!(matches!(event, IncomingLine::Event(e) if e.event == "profile_changed"));
    }

    #[test]
    fn request_out_serializes_snake_case_and_omits_null_params() {
        let req = RequestOut {
            id: 1,
            method: "hello",
            params: None,
        };
        let json = serde_json::to_string(&req).unwrap();
        assert_eq!(json, r#"{"id":1,"method":"hello"}"#);
    }

    #[test]
    fn fan_duty_event_updates_state_and_repaints_only_on_change() {
        let (tx, rx) = std::sync::mpsc::channel();
        let ev: EventIn = serde_json::from_str(
            r#"{"event":"fan_duty","data":{"duty":{"/lpc/nct6799d/0/control/1":42.5}}}"#,
        )
        .unwrap();
        handle_event(ev, &tx, &std::env::temp_dir());

        let mut state = ControlState::default();
        let event = rx.try_recv().unwrap();
        assert!(state.apply(event.clone()));
        assert!((state.fan_duty["/lpc/nct6799d/0/control/1"] - 42.5).abs() < f64::EPSILON);
        assert!(!state.apply(event));
    }

    #[test]
    fn fan_identified_event_records_the_responders_per_header() {
        let (tx, rx) = std::sync::mpsc::channel();
        let ev: EventIn = serde_json::from_str(
            r#"{"event":"fan_identified","data":{"header":"/lpc/x/0/control/1","responders":[{"label":"Fan #2","before_rpm":996,"peak_rpm":2015},{"label":"Fan #5","before_rpm":1007,"peak_rpm":1988}]}}"#,
        )
        .unwrap();
        handle_event(ev, &tx, &std::env::temp_dir());

        let mut state = ControlState::default();
        assert!(state.apply(rx.try_recv().unwrap()));
        let responders = &state.fan_identified["/lpc/x/0/control/1"];
        assert_eq!(
            responders
                .iter()
                .map(|r| r.label.as_str())
                .collect::<Vec<_>>(),
            vec!["Fan #2", "Fan #5"]
        );
        assert!((responders[0].peak_rpm - 2015.0).abs() < f64::EPSILON);
    }

    #[test]
    fn preview_reverted_event_ends_the_preview() {
        let (tx, rx) = std::sync::mpsc::channel();
        let ev: EventIn =
            serde_json::from_str(r#"{"event":"preview_reverted","data":{"id":"p"}}"#).unwrap();
        handle_event(ev, &tx, &std::env::temp_dir());
        assert!(matches!(
            rx.try_recv(),
            Ok(ControlEvent::PreviewEnded { kept: false })
        ));
    }

    #[test]
    fn safety_tripped_event_carries_the_reason() {
        let (tx, rx) = std::sync::mpsc::channel();
        let ev: EventIn =
            serde_json::from_str(r#"{"event":"safety_tripped","data":{"reason":"CPU 97°C"}}"#)
                .unwrap();
        handle_event(ev, &tx, &std::env::temp_dir());
        assert!(matches!(rx.try_recv(), Ok(ControlEvent::SafetyTripped(r)) if r == "CPU 97°C"));
    }
}
