//! Control pipe client (`\\.\pipe\rigstats-control`) — Control Center phase 0
//! foundation (#187, Stage 2 of the plan). Duplex, newline-delimited JSON,
//! request/response correlated by `id`, plus server-pushed `event` lines.
//! Runs on its own tokio task (`control_task`), the same way `poll_loop`
//! does — the UI thread never blocks on the pipe, it only drains
//! [`ControlEvent`]s via a channel each frame. See
//! `docs/control-architecture.md`, "Control pipe protocol" and "App
//! integration (Rust / egui)".
//!
//! Wire shapes here mirror `sensor-sidecar/Control/ControlProtocol.cs`
//! field-for-field (snake_case on both sides, since this is Rust↔C# IPC,
//! not a settings file — unlike `settings.rs`'s `camelCase`).

mod client;
pub mod fan_curve;
mod state;
mod types;

pub use client::{control_task, ControlCmd, ControlEvent};
pub use state::{ControlState, PreviewState, ProtocolMismatch};
pub use types::*;
