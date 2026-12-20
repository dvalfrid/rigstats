//! The profile, capability and answer shapes of the control pipe, as
//! `sensor-sidecar/Control/ControlProtocol.cs` writes them, and the
//! readers of a profile's saved parts (#680).

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

// ── Profile model (mirrors ControlProtocol.cs) ─────────────────────────

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ProfilePart {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub power_plan: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fan: Option<FanPart>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cpu_limit: Option<CpuLimitPart>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub curve_opt: Option<CurveOptPart>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gpu: Option<GpuPart>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aura: Option<AuraPart>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mouse: Option<MousePart>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keyboard: Option<KeyboardPart>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub headset: Option<HeadsetPart>,
}

/// A profile's headset part (#483): the equalizer preset (by name) the
/// headsets switch to with the profile; `None` leaves the equalizer as it is.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeadsetPart {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eq_preset: Option<String>,
}

/// A headset with an equalizer, as the `headset` domain reports it (#483).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(test, derive(Serialize))]
pub struct HeadsetEqInfo {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub presets: Vec<String>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[cfg_attr(test, derive(Serialize))]
pub(super) struct HeadsetCaps {
    #[serde(default)]
    pub(super) headsets: Vec<HeadsetEqInfo>,
}

/// A profile's keyboard part (#458): which of the keyboard's own onboard
/// profiles it uses (1-based, as its Fn + 1…6 keys count); `None` leaves the
/// keyboard as it is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyboardPart {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<u8>,
}

/// A keyboard with onboard profiles, as the `keyboard` domain reports it (#458).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(test, derive(Serialize))]
pub struct KeyboardInfo {
    pub id: String,
    pub name: String,
    pub profiles: u8,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[cfg_attr(test, derive(Serialize))]
pub(super) struct KeyboardCaps {
    #[serde(default)]
    pub(super) keyboards: Vec<KeyboardInfo>,
}

/// A profile's mouse part (#431): which of the mouse's own onboard profiles
/// it uses (1-based); `None` leaves the mouse as it is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MousePart {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile: Option<u8>,
}

/// One DPI stage: its value and, on models with stage colours, "#rrggbb".
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DpiStage {
    pub dpi: u32,
    #[serde(default)]
    pub color: String,
}

/// A ROG mouse's settings in its active onboard profile (#431) — kept in
/// the mouse (`mouse_settings` / `mouse_set`). A setting the model lacks is
/// `None`. `debounce` is the button-response code (ms = 4 × code + 4),
/// `lift_off` 0 low / 1 high, `power_off` the auto-power-off code (0–4 =
/// 1, 2, 3, 5, 10 min; 255 = never).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MouseSettings {
    pub profile: u8,
    pub active_stage: u8,
    pub stages: Vec<DpiStage>,
    pub polling_hz: Option<u32>,
    pub debounce: Option<u8>,
    pub angle_snapping: Option<bool>,
    pub angle_tuning: Option<i16>,
    pub acceleration: Option<u8>,
    pub deceleration: Option<u8>,
    pub motion_sync: Option<bool>,
    pub lift_off: Option<u8>,
    pub power_off: Option<u8>,
    pub low_battery_warning: Option<u8>,
    /// Each button's action code, in `MouseSpec::buttons` order (#433).
    #[serde(default)]
    pub buttons: Option<Vec<u16>>,
}

/// A mouse button that can be bound (#433): its own action code and name.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[cfg_attr(test, derive(Serialize))]
pub struct MouseButton {
    pub source: u16,
    pub name: String,
}

/// Something a mouse button can do.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[cfg_attr(test, derive(Serialize))]
pub struct MouseAction {
    pub code: u16,
    pub name: String,
}

/// What a mouse model offers (`MouseCatalog` in the service).
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[cfg_attr(test, derive(Serialize))]
pub struct MouseSpec {
    pub profiles: u8,
    pub dpi_stages: u8,
    pub dpi_min: u32,
    pub dpi_max: u32,
    pub dpi_step: u32,
    #[serde(default)]
    pub dpi_colors: bool,
    #[serde(default)]
    pub polling_hz: Vec<u32>,
    /// Button-response codes (min, max).
    #[serde(default)]
    pub debounce: Option<(u8, u8)>,
    #[serde(default)]
    pub lift_off: bool,
    #[serde(default)]
    pub angle_snapping: bool,
    /// Degrees (min, max, step).
    #[serde(default)]
    pub angle_tuning: Option<(i16, i16, i16)>,
    /// Maximum, 0 = not offered.
    #[serde(default)]
    pub acceleration: u8,
    #[serde(default)]
    pub deceleration: u8,
    #[serde(default)]
    pub motion_sync: bool,
    #[serde(default)]
    pub auto_power_off: bool,
    /// Percent (step, max).
    #[serde(default)]
    pub low_battery_warning: Option<(u8, u8)>,
    /// Bindable buttons (#433): each by its own action code, which is also
    /// its default. `None` for models whose layout isn't built.
    #[serde(default)]
    pub buttons: Option<Vec<MouseButton>>,
    /// What a button can be bound to.
    #[serde(default)]
    pub actions: Option<Vec<MouseAction>>,
    /// Where the DPI button sits when known (#435): "underside" or "top".
    #[serde(default)]
    pub dpi_button: Option<String>,
    /// The DPI level in use can be picked from the PC (#432); false on older
    /// models where only the mouse's DPI button picks it.
    #[serde(default = "yes")]
    pub can_switch_stage: bool,
}

fn yes() -> bool {
    true
}

/// A connected ROG mouse with known settings (`mouse_settings`).
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[cfg_attr(test, derive(Serialize))]
pub struct MouseInfo {
    pub id: String,
    pub name: String,
    /// "wired", "dongle" or "omni".
    #[serde(default)]
    pub link: String,
    #[serde(default)]
    pub verified: bool,
    pub spec: MouseSpec,
    /// `None` while the mouse doesn't answer (asleep, out of range).
    pub settings: Option<MouseSettings>,
}

/// A profile's fan part (#188). Headers missing from `headers` are on BIOS
/// control; an empty map releases every header when the profile applies.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct FanPart {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub headers: Option<BTreeMap<String, FanHeaderConfig>>,
}

/// A profile's CPU package limits (#189). An empty part (or a `None`
/// value) means the BIOS value for this boot.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CpuLimitPart {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub amd: Option<AmdCpuLimit>,
    /// Intel PL1/PL2 — not implemented by the service yet; passed through.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub intel: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct AmdCpuLimit {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ppt_w: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdc_a: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edc_a: Option<f64>,
}

impl AmdCpuLimit {
    pub fn is_stock(&self) -> bool {
        self.ppt_w.is_none() && self.tdc_a.is_none() && self.edc_a.is_none()
    }
}

/// A profile's lighting (#192): one effect for every zone. No part = the
/// lights are left as they are.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AuraPart {
    /// "off", "static", "breathing", "spectrum_cycle".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effect: Option<String>,
    /// "#rrggbb".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    /// 0–1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub brightness: Option<f64>,
    /// White lamps beside the RGB (the ROG light bar's desk lamp, #214).
    /// `None` leaves them alone; a part with a lamp and no effect leaves the
    /// RGB alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lamp: Option<LampPart>,
}

/// A white lamp: on or off, how bright (0–1 of its allowed maximum) and how
/// warm (kelvin, 2700–6500).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LampPart {
    pub on: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub brightness: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub temperature: Option<u32>,
}

impl LampPart {
    pub const MIN_KELVIN: u32 = 2700;
    pub const MAX_KELVIN: u32 = 6500;
    /// The service's defaults for a lamp switched on without values.
    pub const DEFAULT_BRIGHTNESS: f64 = 0.5;
    pub const DEFAULT_KELVIN: u32 = 4000;
}

/// The "aura" capability's `details`, typed. Aura Sync: the profile's one
/// effect goes to every device listed.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[cfg_attr(test, derive(Serialize))]
pub struct AuraCaps {
    #[serde(default)]
    pub effects: Vec<String>,
    #[serde(default)]
    pub devices: Vec<AuraDeviceCap>,
}

/// The paired Hue Bridge (#215), from the "aura" capability's `details.hue`
/// — present even when no other lighting device is, so a bridge can be
/// paired there. Its chosen rooms are also among the `devices`.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[cfg_attr(test, derive(Serialize))]
pub struct HueCaps {
    #[serde(default)]
    pub paired: bool,
    #[serde(default)]
    pub bridge: Option<HueBridgeCap>,
    #[serde(default)]
    pub groups: Vec<HueGroupCap>,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[cfg_attr(test, derive(Serialize))]
pub struct HueBridgeCap {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub model: String,
    #[serde(default)]
    pub firmware: String,
    #[serde(default)]
    pub ip: String,
}

/// A room or zone on the bridge; `chosen` ones follow the rig.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[cfg_attr(test, derive(Serialize))]
pub struct HueGroupCap {
    pub id: String,
    pub name: String,
    /// "room" or "zone".
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub chosen: bool,
}

/// A headset's own settings (#428): sidetone and microphone noise
/// reduction, kept in the headset (`headset_settings` / `headset_set`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeadsetSettings {
    pub sidetone_on: bool,
    pub sidetone_level: u8,
    pub noise_reduction_on: bool,
    pub noise_reduction_level: u8,
}

/// A wireless keyboard's own energy settings (#460), kept in the keyboard
/// for every profile (`keyboard_settings` / `keyboard_set`): `idle_code`
/// 0 → 1 min, 1 → 2, 2 → 3, 3 → 5, 4 → 10, 255 → never; `power_saving`
/// 0 off, 1 lighting off, 2 lighting dimmed; `low_battery_level` 0–100 %.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyboardSettings {
    pub idle_code: u8,
    pub power_saving: u8,
    pub low_battery_level: u8,
}

/// A connected keyboard with energy settings (`keyboard_settings`).
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[cfg_attr(test, derive(Serialize))]
pub struct KeyboardSettingsInfo {
    pub id: String,
    pub name: String,
    /// Settings seen working on this model.
    #[serde(default)]
    pub verified: bool,
    /// `None` while the keyboard doesn't answer (asleep behind its receiver).
    pub settings: Option<KeyboardSettings>,
}

/// A connected headset with settings RIGStats knows (`headset_settings`).
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[cfg_attr(test, derive(Serialize))]
pub struct HeadsetInfo {
    /// The lighting device id — the same id as its battery in the telemetry.
    pub id: String,
    pub name: String,
    /// Settings seen working on this model.
    #[serde(default)]
    pub verified: bool,
    pub sidetone_max: u8,
    /// Noise-reduction levels; 0 = on/off only.
    #[serde(default)]
    pub noise_levels: u8,
    /// `None` while the headset doesn't answer (off behind its dongle).
    pub settings: Option<HeadsetSettings>,
    /// Its equalizer's scale (0–`eq_max`, flat in the middle); 0 = no
    /// equalizer RIGStats knows (#483).
    #[serde(default)]
    pub eq_max: u8,
    /// The first band shown and written (the Delta II family starts at
    /// 125 Hz, band 2).
    #[serde(default)]
    pub eq_first_band: u8,
    #[serde(default)]
    pub eq_verified: bool,
    #[serde(default)]
    pub eq_presets: Vec<HeadsetEqPreset>,
    /// `None` while it doesn't answer.
    #[serde(default)]
    pub eq: Option<HeadsetEq>,
}

/// A headset's equalizer as the headset keeps it (#483): on/off and ten band
/// gains, 32 Hz … 16 kHz, on the model's scale.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeadsetEq {
    pub on: bool,
    pub gains: Vec<u8>,
}

/// An equalizer preset with its ten gains (G-Helper's tables).
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[cfg_attr(test, derive(Serialize))]
pub struct HeadsetEqPreset {
    pub name: String,
    pub gains: Vec<u8>,
}

/// The equalizer's band labels, band 0 first.
pub const EQ_BANDS: [&str; 10] = [
    "32 Hz", "64 Hz", "125 Hz", "250 Hz", "500 Hz", "1 kHz", "2 kHz", "4 kHz", "8 kHz", "16 kHz",
];

/// A bridge found on the network (`hue_discover`).
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct HueBridgeFound {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub model: String,
    pub ip: String,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[cfg_attr(test, derive(Serialize))]
pub struct AuraDeviceCap {
    pub id: String,
    pub name: String,
    /// "motherboard", later "monitor", "keyboard", ...
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub firmware: String,
    /// Why another controller owns it (Windows Dynamic Lighting) — skipped.
    #[serde(default)]
    pub blocked: Option<String>,
    /// Why its last write failed (a Hue room whose bridge doesn't answer) —
    /// as of when the capabilities were asked for.
    #[serde(default)]
    pub problem: Option<String>,
    /// Only a fixed colour in our protocol: breathing and colour cycle show
    /// as the colour (#659).
    #[serde(default)]
    pub static_only: bool,
    /// Has a white lamp beside its RGB (`AuraPart::lamp`).
    #[serde(default)]
    pub lamp: bool,
    /// Whether that lamp is lit now (read when the capabilities were asked
    /// for) — the tray or its own button may differ from the profile.
    #[serde(default)]
    pub lamp_on: Option<bool>,
    /// The device's own lighting mode, for devices that offer switching it
    /// (#236): `Some(false)` = "Device Lighting", every lighting write is
    /// ignored until [`ControlCmd::EnableWdl`](super::ControlCmd::EnableWdl); `None` = not offered or no answer.
    #[serde(default)]
    pub wdl_on: Option<bool>,
    /// `Some(false)`: a known model without that setting (newer ASUS mice
    /// follow Dynamic Lighting directly) — `None` when the model is unknown.
    #[serde(default)]
    pub wdl_toggle: Option<bool>,
    /// A headset with sidetone / noise-reduction settings (#428): the
    /// Control Center shows its Headset page.
    #[serde(default)]
    pub headset_settings: bool,
    #[serde(default)]
    pub zones: Vec<AuraZoneCap>,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[cfg_attr(test, derive(Serialize))]
pub struct AuraZoneCap {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub addressable: bool,
    #[serde(default)]
    pub leds: u32,
}

/// One Windows power scheme from the "power_plan" capability: `id` is the
/// symbolic name for the well-known schemes ("balanced", ...) or the GUID.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[cfg_attr(test, derive(Serialize))]
pub struct PowerScheme {
    pub id: String,
    pub name: String,
}

/// A profile's Curve Optimizer offsets (#191), in CO counts. A core's
/// value is `per_core[index]`, else `all_core`, else the BIOS value.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CurveOptPart {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub all_core: Option<i32>,
    /// Keyed by core index as a string ("0", "1", ...).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub per_core: Option<BTreeMap<String, i32>>,
}

impl CurveOptPart {
    pub fn is_bios(&self) -> bool {
        self.all_core.is_none() && self.per_core.as_ref().is_none_or(BTreeMap::is_empty)
    }
}

/// The "curve_opt" capability's `details`, typed.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[cfg_attr(test, derive(Serialize))]
pub struct CurveOptCaps {
    pub min: i32,
    pub max: i32,
    pub cores: usize,
    /// Whether per-core values are offered (unambiguous core numbering).
    #[serde(default)]
    pub per_core: bool,
    #[serde(default)]
    pub bios: Vec<i32>,
    #[serde(default)]
    pub current: Vec<i32>,
}

/// A profile's GPU power limits (#190). Adapters missing from `adapters`
/// (or a `None` value) go back to what was in force before RIGStats changed
/// them.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct GpuPart {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub adapters: Option<BTreeMap<String, GpuAdapterConfig>>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct GpuAdapterConfig {
    /// Offset from the driver default in % (0 = default).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub power_limit_pct: Option<i32>,
}

/// The "gpu" capability's `details`, typed.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[cfg_attr(test, derive(Serialize))]
pub struct GpuCaps {
    #[serde(default)]
    pub adapters: Vec<GpuAdapterCap>,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[cfg_attr(test, derive(Serialize))]
pub struct GpuAdapterCap {
    /// PNP device instance path.
    pub id: String,
    pub name: String,
    pub min: i32,
    pub max: i32,
    #[serde(default = "one")]
    pub step: i32,
    #[serde(default)]
    pub default: i32,
    /// In force before RIGStats changed it — what "no value" means.
    #[serde(default)]
    pub original: i32,
    #[serde(default)]
    pub current: i32,
}

fn one() -> i32 {
    1
}

/// The "cpu_limit" capability's `details`, typed. Limits only go down:
/// `stock` (the BIOS values this boot) is the ceiling, `min` the floor.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[cfg_attr(test, derive(Serialize))]
pub struct CpuLimitCaps {
    #[serde(default)]
    pub vendor: String,
    #[serde(default)]
    pub generation: String,
    pub stock: AmdLimitValues,
    pub min: AmdLimitValues,
    pub current: AmdLimitValues,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Deserialize)]
#[cfg_attr(test, derive(Serialize))]
pub struct AmdLimitValues {
    pub ppt_w: f64,
    pub tdc_a: f64,
    pub edc_a: f64,
}

/// One header's curve, keyed by LHM control identifier in [`FanPart`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FanHeaderConfig {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// `"cpu_package"`, `"gpu"`, or `"mb:<label>"` — see [`FanCaps::sources`].
    pub source: String,
    /// `[tempC, dutyPct]` points, ascending by temperature.
    pub curve: Vec<[f64; 2]>,
    #[serde(default = "default_hysteresis_c")]
    pub hysteresis_c: f64,
}

fn default_hysteresis_c() -> f64 {
    3.0
}

/// The "fan" capability's `details`, typed.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[cfg_attr(test, derive(Serialize))]
pub struct FanCaps {
    #[serde(default)]
    pub headers: Vec<FanHeaderCap>,
    #[serde(default)]
    pub sources: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[cfg_attr(test, derive(Serialize))]
pub struct FanHeaderCap {
    pub id: String,
    pub label: String,
    pub min: f64,
    pub max: f64,
    /// RPM sensors this header drove when last identified (persisted by
    /// the service); `None` until it has been identified.
    #[serde(default)]
    pub drives: Option<Vec<String>>,
}

/// An RPM sensor that sped up while a header was identified (#207).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[cfg_attr(test, derive(Serialize))]
pub struct FanResponder {
    pub label: String,
    pub before_rpm: f64,
    pub peak_rpm: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Profile {
    pub id: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    #[serde(default)]
    pub builtin: bool,
    pub part: ProfilePart,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CapabilitySet {
    pub domain: String,
    #[serde(default)]
    pub supported: bool,
    #[serde(default)]
    pub reason: Option<String>,
    /// Set when the domain is unavailable because something went wrong, not
    /// because the PC lacks it: the page is shown with the problem (#370).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub problem: Option<Problem>,
    #[serde(default)]
    pub details: Option<serde_json::Value>,
}

/// Something the user should know about and may be able to fix (#370) — the
/// one shape every problem takes, from the service or the app itself, shown
/// the same way everywhere (`ui_kit::notice`). Mirrors the service's
/// `Problem` (`sensor-sidecar/Control/ControlProtocol.cs`), pinned by the
/// shared contract example.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Problem {
    /// Stable ("gpu_driver_crashed"), to tell problems apart.
    pub id: String,
    pub severity: Severity,
    /// Short, in sentence case.
    pub title: String,
    /// What happened, what still works, what to do.
    pub message: String,
    #[serde(default)]
    pub actions: Vec<ProblemAction>,
    /// The technical detail for a bug report (exit code, driver files).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Info,
    Error,
    /// Also what a newer service's unknown severity reads as (`serde(other)`
    /// has to be the last variant).
    #[default]
    #[serde(other)]
    Attention,
}

/// A button on a problem.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProblemAction {
    pub kind: ProblemActionKind,
    pub label: String,
    /// The URL for `OpenUrl`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProblemActionKind {
    OpenUrl,
    CollectDiagnostics,
    /// App-only: try the failed thing again (the window that shows the
    /// problem handles it — an update check, a save).
    Retry,
    /// App-only: open the debug log (Status).
    OpenLog,
    /// App-only: open Windows' notification settings (#449). A fixed target,
    /// so nothing from the service can open another page.
    OpenNotificationSettings,
    /// App-only: open Settings → Shortcuts (#569).
    OpenShortcutSettings,
    /// A kind this app doesn't know (a newer service): not shown.
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ApplyResult {
    pub ok: bool,
    #[serde(default)]
    pub message: Option<String>,
    #[serde(default)]
    pub profile_id: Option<String>,
}

/// The active profile's saved fan headers, or none.
pub fn saved_fan_headers(profile: Option<&Profile>) -> BTreeMap<String, FanHeaderConfig> {
    profile
        .and_then(|p| p.part.fan.as_ref())
        .and_then(|f| f.headers.clone())
        .unwrap_or_default()
}

/// The active profile's saved AMD CPU limits, or none.
pub fn saved_cpu_limits(profile: Option<&Profile>) -> AmdCpuLimit {
    profile
        .and_then(|p| p.part.cpu_limit.as_ref())
        .and_then(|c| c.amd)
        .unwrap_or_default()
}

/// An empty per-core map means the same as none.
pub fn normalized_co(part: &CurveOptPart) -> CurveOptPart {
    CurveOptPart {
        all_core: part.all_core,
        per_core: part.per_core.clone().filter(|m| !m.is_empty()),
    }
}

/// The active profile's saved Curve Optimizer part, normalized, or none.
pub fn saved_curve_opt(profile: Option<&Profile>) -> CurveOptPart {
    profile
        .and_then(|p| p.part.curve_opt.as_ref())
        .map(normalized_co)
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_per_core_map_is_the_same_as_none() {
        let with_empty = CurveOptPart {
            all_core: Some(-10),
            per_core: Some(BTreeMap::new()),
        };
        assert_eq!(
            normalized_co(&with_empty),
            CurveOptPart {
                all_core: Some(-10),
                per_core: None
            }
        );
    }

    /// The `keyboard` domain's capability as `KeyboardProvider.Probe` writes
    /// it, and a profile's keyboard part (#458).
    #[test]
    fn keyboard_wire_shapes_match_the_service() {
        let caps: KeyboardCaps = serde_json::from_value(serde_json::json!({
            "keyboards": [{"id": "asus-kb-1ace-02", "name": "ROG Azoth X", "profiles": 6}]
        }))
        .unwrap();
        assert_eq!(caps.keyboards[0].profiles, 6);
        let part: ProfilePart =
            serde_json::from_value(serde_json::json!({"keyboard": {"profile": 2}})).unwrap();
        assert_eq!(part.keyboard, Some(KeyboardPart { profile: Some(2) }));
        assert!(serde_json::to_value(ProfilePart::default())
            .unwrap()
            .get("keyboard")
            .is_none());
    }

    /// The problem's wire shape against the example the service's
    /// `GpuWorkerTests.Capability_problem_serializes_as_the_shared_contract_example`
    /// writes — neither side can rename a field alone (#370).
    #[test]
    fn capability_problem_contract_parses() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../sensor-sidecar.Tests/contract/control-capability-problem.json");
        let text = std::fs::read_to_string(&path).expect("read the contract example");
        let caps: CapabilitySet = serde_json::from_str(&text).expect("parse the contract example");

        assert_eq!(caps.domain, "gpu");
        assert!(!caps.supported);
        let problem = caps.problem.expect("the problem");
        assert_eq!(problem.id, "gpu_driver_crashed");
        assert_eq!(problem.severity, Severity::Error);
        assert_eq!(problem.title, "The graphics driver crashed");
        assert!(problem
            .message
            .contains("Sensors, fans and lighting keep working"));
        assert_eq!(
            problem
                .actions
                .iter()
                .map(|a| (a.kind, a.label.as_str()))
                .collect::<Vec<_>>(),
            vec![
                (ProblemActionKind::OpenUrl, "Get the AMD driver"),
                (
                    ProblemActionKind::CollectDiagnostics,
                    "Collect diagnostics…"
                ),
                (ProblemActionKind::OpenUrl, "Read more"),
            ]
        );
        assert_eq!(
            problem.actions[0].target.as_deref(),
            Some("https://www.amd.com/en/support/download/drivers.html")
        );
        assert!(problem.detail.unwrap().contains("0xC0000005"));
    }

    #[test]
    fn a_newer_services_unknown_severity_and_action_still_parse() {
        let problem: Problem = serde_json::from_str(
            r#"{"id":"x","severity":"catastrophic","title":"T","message":"M",
                "actions":[{"kind":"reboot_now","label":"Reboot"}]}"#,
        )
        .unwrap();

        assert_eq!(problem.severity, Severity::Attention);
        assert_eq!(problem.actions[0].kind, ProblemActionKind::Unknown);
    }

    #[test]
    fn an_older_service_without_problems_still_parses() {
        let caps: CapabilitySet = serde_json::from_str(
            r#"{"domain":"gpu","supported":false,"reason":"GPU power limits are unavailable."}"#,
        )
        .unwrap();

        assert_eq!(caps.problem, None);
    }

    #[test]
    fn profile_round_trips_the_doc_gaming_example_shape() {
        let json = r#"{"id":"gaming","name":"Gaming","icon":"bolt","builtin":true,"part":{"power_plan":"high_performance"}}"#;
        let profile: Profile = serde_json::from_str(json).unwrap();
        assert_eq!(profile.id, "gaming");
        assert_eq!(profile.part.power_plan.as_deref(), Some("high_performance"));

        let round_tripped: Profile =
            serde_json::from_str(&serde_json::to_string(&profile).unwrap()).unwrap();
        assert_eq!(round_tripped, profile);
    }

    #[test]
    fn fan_part_round_trips_the_service_shape() {
        // Same shape FanProvider's snapshot/ProfileStore write (snake_case,
        // [temp, duty] pairs, header ids as map keys).
        let json = r#"{"headers":{"/lpc/nct6799d/0/control/1":{"label":"CPU cooler","source":"cpu_package","curve":[[40.0,30.0],[85.0,100.0]],"hysteresis_c":3.0}}}"#;
        let part: FanPart = serde_json::from_str(json).unwrap();
        let header = &part.headers.as_ref().unwrap()["/lpc/nct6799d/0/control/1"];
        assert_eq!(header.label.as_deref(), Some("CPU cooler"));
        assert_eq!(header.curve, vec![[40.0, 30.0], [85.0, 100.0]]);
        assert_eq!(serde_json::to_string(&part).unwrap(), json);
    }

    #[test]
    fn fan_header_hysteresis_defaults_when_missing() {
        let header: FanHeaderConfig =
            serde_json::from_str(r#"{"source":"gpu","curve":[[50,40]]}"#).unwrap();
        assert!((header.hysteresis_c - 3.0).abs() < f64::EPSILON);
        assert_eq!(header.label, None);
    }

    #[test]
    fn cpu_limit_part_matches_the_service_shape() {
        let json = r#"{"amd":{"ppt_w":88.0,"edc_a":150.0}}"#;
        let part: CpuLimitPart = serde_json::from_str(json).unwrap();
        let amd = part.amd.unwrap();
        assert_eq!(amd.ppt_w, Some(88.0));
        assert_eq!(amd.tdc_a, None);
        assert_eq!(serde_json::to_string(&part).unwrap(), json);

        // The built-ins' "BIOS values" part.
        let stock: CpuLimitPart = serde_json::from_str("{}").unwrap();
        assert_eq!(stock, CpuLimitPart::default());
        assert!(AmdCpuLimit::default().is_stock());
    }

    #[test]
    fn gpu_part_matches_the_service_shape() {
        let json = r#"{"adapters":{"PCI\\VEN_1002&DEV_7550":{"power_limit_pct":-15}}}"#;
        let part: GpuPart = serde_json::from_str(json).unwrap();
        let adapter = part.adapters.as_ref().unwrap()["PCI\\VEN_1002&DEV_7550"];
        assert_eq!(adapter.power_limit_pct, Some(-15));
        assert_eq!(serde_json::to_string(&part).unwrap(), json);
        assert_eq!(
            serde_json::from_str::<GpuPart>("{}").unwrap(),
            GpuPart::default()
        );
    }

    #[test]
    fn curve_opt_part_matches_the_service_shape() {
        let json = r#"{"all_core":-15,"per_core":{"2":-20}}"#;
        let part: CurveOptPart = serde_json::from_str(json).unwrap();
        assert_eq!(part.all_core, Some(-15));
        assert_eq!(part.per_core.as_ref().unwrap()["2"], -20);
        assert_eq!(serde_json::to_string(&part).unwrap(), json);
        assert!(!part.is_bios());

        assert!(serde_json::from_str::<CurveOptPart>("{}")
            .unwrap()
            .is_bios());
        let empty_map = CurveOptPart {
            all_core: None,
            per_core: Some(BTreeMap::new()),
        };
        assert!(empty_map.is_bios());
    }

    #[test]
    fn aura_part_matches_the_service_shape() {
        let json = r##"{"effect":"static","color":"#ff0033","brightness":0.8}"##;
        let part: AuraPart = serde_json::from_str(json).unwrap();
        assert_eq!(part.effect.as_deref(), Some("static"));
        assert_eq!(serde_json::to_string(&part).unwrap(), json);
    }

    #[test]
    fn a_lamp_only_part_matches_the_service_shape() {
        let json = r#"{"lamp":{"on":true,"brightness":0.5,"temperature":4000}}"#;
        let part: AuraPart = serde_json::from_str(json).unwrap();
        assert_eq!(part.effect, None);
        assert_eq!(part.lamp.as_ref().map(|l| l.on), Some(true));
        assert_eq!(serde_json::to_string(&part).unwrap(), json);
    }
}
