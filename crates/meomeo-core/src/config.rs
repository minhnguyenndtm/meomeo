use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::i18n::Lang;
use crate::pomodoro::parse_ymd_to_days;

pub const MAX_CUSTOM_SKINS: usize = 16;
pub const MAX_CUSTOM_SKIN_NAME_LEN: usize = 32;
pub const MAX_FRAME_PACKS: usize = 16;
pub const MAX_PACK_ACCESSORIES: usize = 16;
pub const DESK_PACK_COLS: u32 = 5;
pub const DESK_PACK_ROWS: u32 = 3;
pub const DESK_PACK_SMOOTH_ROWS: u32 = 4;
pub const DESK_PACK_CELLS: usize = 15;
pub const DESK_PACK_SMOOTH_CELLS: usize = 20;
pub const DESK_PACK_AWAY_CELL: usize = 14;
pub const ROAM_PACK_COLS: u32 = 6;
pub const ROAM_PACK_ROWS: u32 = 4;
pub const ROAM_PACK_CELLS: usize = 24;
const MAX_CUSTOM_SKIN_BYTES: u64 = 32 * 1024;
pub const CONFIG_SCHEMA_VERSION: u32 = 1;

const BUILTIN_SKIN_NAMES: [&str; 7] = [
    "black", "orange", "white", "grey", "tuxedo", "siamese", "calico",
];

const RESERVED_WIN_DEVICE_NAMES: [&str; 22] = [
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkinNameError {
    Empty,
    TooLong,
    StartsWithUnderscore,
    PathTraversal,
    InvalidChars,
    ReservedDeviceName,
    DuplicateName,
    TooManySkins,
}

/// Validates a new custom skin name against Windows filename rules, built-in names, duplicates, and cap.
pub fn validate_custom_skin_name(
    raw: &str,
    existing_names: &[String],
) -> Result<String, SkinNameError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(SkinNameError::Empty);
    }
    if trimmed.chars().count() > MAX_CUSTOM_SKIN_NAME_LEN {
        return Err(SkinNameError::TooLong);
    }
    if trimmed.starts_with('_') {
        return Err(SkinNameError::StartsWithUnderscore);
    }
    if trimmed.contains("..") {
        return Err(SkinNameError::PathTraversal);
    }
    if trimmed.ends_with('.')
        || trimmed.chars().any(|c| {
            matches!(c, '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|') || c.is_control()
        })
    {
        return Err(SkinNameError::InvalidChars);
    }
    let stem_part = trimmed.split('.').next().unwrap_or(trimmed);
    if RESERVED_WIN_DEVICE_NAMES
        .iter()
        .any(|&dev| dev.eq_ignore_ascii_case(stem_part))
    {
        return Err(SkinNameError::ReservedDeviceName);
    }
    if BUILTIN_SKIN_NAMES
        .iter()
        .any(|&b| b.eq_ignore_ascii_case(trimmed))
        || existing_names
            .iter()
            .any(|n| n.eq_ignore_ascii_case(trimmed))
    {
        return Err(SkinNameError::DuplicateName);
    }
    if existing_names.len() >= MAX_CUSTOM_SKINS {
        return Err(SkinNameError::TooManySkins);
    }
    Ok(trimmed.to_string())
}

/// Tuple describing a monitor's full rect, work rect, and primary flag.
pub type MonitorGeometry = (i32, i32, i32, i32, i32, i32, i32, i32, bool);

/// Computes a deterministic 64-bit FNV-1a topology hash from monitor geometries.
/// Order-invariant: sorting guarantees the same hash regardless of enumeration order.
pub fn hash_display_topology(monitors: &[MonitorGeometry]) -> String {
    let mut sorted = monitors.to_vec();
    sorted.sort_unstable();

    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &(ml, mt, mr, mb, wl, wt, wr, wb, primary) in &sorted {
        for v in [ml, mt, mr, mb, wl, wt, wr, wb] {
            for b in v.to_le_bytes() {
                hash ^= b as u64;
                hash = hash.wrapping_mul(0x0100_0000_01b3);
            }
        }
        hash ^= u64::from(primary);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{hash:016x}")
}

/// Returns the 7 master RGB colors for a built-in `SkinId`.
pub const fn builtin_palette(skin: SkinId) -> CustomPalette {
    match skin {
        SkinId::Black => CustomPalette {
            outline: [14, 15, 20],
            fur_dark: [30, 32, 42],
            fur_mid: [46, 50, 62],
            fur_light: [66, 71, 86],
            eye_dark: [112, 58, 16],
            eye_mid: [188, 108, 28],
            eye_bright: [244, 188, 68],
        },
        SkinId::Orange => CustomPalette {
            outline: [72, 34, 16],
            fur_dark: [194, 96, 36],
            fur_mid: [238, 142, 62],
            fur_light: [252, 194, 122],
            eye_dark: [28, 48, 28],
            eye_mid: [74, 178, 86],
            eye_bright: [142, 232, 128],
        },
        SkinId::White => CustomPalette {
            outline: [76, 74, 92],
            fur_dark: [190, 192, 208],
            fur_mid: [234, 235, 244],
            fur_light: [254, 252, 255],
            eye_dark: [26, 44, 72],
            eye_mid: [78, 162, 240],
            eye_bright: [146, 218, 255],
        },
        SkinId::Grey => CustomPalette {
            outline: [34, 38, 48],
            fur_dark: [94, 100, 118],
            fur_mid: [144, 150, 168],
            fur_light: [194, 200, 216],
            eye_dark: [28, 52, 36],
            eye_mid: [86, 188, 120],
            eye_bright: [156, 234, 170],
        },
        SkinId::Tuxedo => CustomPalette {
            outline: [12, 13, 18],
            fur_dark: [18, 20, 28],
            fur_mid: [32, 35, 46],
            fur_light: [108, 116, 138],
            eye_dark: [22, 56, 34],
            eye_mid: [62, 186, 98],
            eye_bright: [138, 238, 152],
        },
        SkinId::Siamese => CustomPalette {
            outline: [58, 38, 30],
            fur_dark: [98, 68, 52],
            fur_mid: [228, 210, 184],
            fur_light: [248, 238, 220],
            eye_dark: [28, 58, 112],
            eye_mid: [72, 148, 236],
            eye_bright: [156, 216, 255],
        },
        SkinId::Calico => CustomPalette {
            outline: [52, 32, 24],
            fur_dark: [118, 72, 44],
            fur_mid: [232, 148, 74],
            fur_light: [250, 242, 226],
            eye_dark: [68, 44, 18],
            eye_mid: [156, 112, 42],
            eye_bright: [226, 188, 88],
        },
    }
}

/// Returns the active 7-color master palette for any built-in `SkinId` or `CustomPalette`.
pub const fn palette_for_skin(skin: SkinId, custom: Option<&CustomPalette>) -> CustomPalette {
    if let Some(pal) = custom {
        *pal
    } else {
        builtin_palette(skin)
    }
}

/// Returns a bright accent RGB color from the active cat skin for `Static` / `Breathing` / `ReactiveFlash` LEDs.
pub fn skin_static_accent(skin: SkinId, custom: Option<&CustomPalette>) -> [u8; 3] {
    let c = palette_for_skin(skin, custom).eye_bright;
    let luma = 0.299 * c[0] as f32 + 0.587 * c[1] as f32 + 0.114 * c[2] as f32;
    if luma < 70.0 {
        [72, 212, 248]
    } else {
        c
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum SkinId {
    #[default]
    Black,
    Orange,
    White,
    Grey,
    Tuxedo,
    Siamese,
    Calico,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum HeadAccessory {
    #[default]
    None,
    Glasses,
    Beanie,
    Bow,
    Crown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum DeskProp {
    #[default]
    None,
    CoffeeMug,
    MiniPlant,
    DeskLamp,
    Cactus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum RoamZone {
    #[default]
    FullScreen,
    TaskbarEdge,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum AudioSyncMode {
    #[default]
    Off,
    MediaOnly,
    AnyAudio,
}

impl AudioSyncMode {
    pub fn to_u8(self) -> u8 {
        match self {
            Self::Off => 0,
            Self::MediaOnly => 1,
            Self::AnyAudio => 2,
        }
    }

    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::MediaOnly,
            2 => Self::AnyAudio,
            _ => Self::Off,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BeatSensitivity {
    Low,
    #[default]
    Normal,
    High,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum DeskIdleMode {
    #[default]
    MusicThenDoze,
    MusicOnly,
    DozeOnly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KeyboardTheme {
    #[default]
    Dark,
    RetroBeige,
    Pastel,
    Mono,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RgbLedMode {
    Off,
    #[default]
    RainbowWave,
    Breathing,
    ReactiveFlash,
    Static,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HotkeyAction {
    ToggleClickThrough,
    PomodoroStartPause,
    ToggleDeskRoam,
    ToggleLaserPointer,
}

impl HotkeyAction {
    pub const ALL: [Self; 4] = [
        Self::ToggleClickThrough,
        Self::PomodoroStartPause,
        Self::ToggleDeskRoam,
        Self::ToggleLaserPointer,
    ];

    pub const fn index(self) -> usize {
        match self {
            Self::ToggleClickThrough => 0,
            Self::PomodoroStartPause => 1,
            Self::ToggleDeskRoam => 2,
            Self::ToggleLaserPointer => 3,
        }
    }
}

/// Bitmask matching Win32 MOD_* constants (without depending on windows crate).
/// bit 0: Alt (0x0001), bit 1: Ctrl (0x0002), bit 2: Shift (0x0004), bit 3: Win (0x0008).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct HotkeyBinding {
    pub modifiers: u32,
    pub vk: u32,
}

impl HotkeyBinding {
    pub const MOD_ALT: u32 = 0x0001;
    pub const MOD_CTRL: u32 = 0x0002;
    pub const MOD_SHIFT: u32 = 0x0004;
    pub const MOD_WIN: u32 = 0x0008;
    pub const MOD_MASK: u32 = 0x000F;

    pub const fn normalized(self) -> Self {
        Self {
            modifiers: self.modifiers & Self::MOD_MASK,
            vk: self.vk,
        }
    }

    pub const fn is_valid(&self) -> bool {
        if (self.modifiers & Self::MOD_MASK) == 0 {
            return false;
        }
        if self.vk == 0 || self.vk == 0x1B || self.vk > 0xFE {
            return false;
        }
        !matches!(
            self.vk,
            0x10..=0x12 | 0x5B | 0x5C | 0xA0..=0xA5
        )
    }

    pub fn format_label(&self) -> String {
        let mut parts: Vec<String> = Vec::with_capacity(5);
        if (self.modifiers & Self::MOD_CTRL) != 0 {
            parts.push("Ctrl".to_string());
        }
        if (self.modifiers & Self::MOD_ALT) != 0 {
            parts.push("Alt".to_string());
        }
        if (self.modifiers & Self::MOD_SHIFT) != 0 {
            parts.push("Shift".to_string());
        }
        if (self.modifiers & Self::MOD_WIN) != 0 {
            parts.push("Win".to_string());
        }
        let key_name = match self.vk {
            0x41..=0x5A => {
                let ch = self.vk as u8 as char;
                ch.to_string()
            }
            0x30..=0x39 => {
                let ch = self.vk as u8 as char;
                ch.to_string()
            }
            0x70..=0x87 => format!("F{}", self.vk - 0x6F),
            0x60..=0x69 => format!("Numpad{}", self.vk - 0x60),
            0x6A => "Numpad*".to_string(),
            0x6B => "Numpad+".to_string(),
            0x6D => "Numpad-".to_string(),
            0x6E => "Numpad.".to_string(),
            0x6F => "Numpad/".to_string(),
            0x08 => "Backspace".to_string(),
            0x09 => "Tab".to_string(),
            0x0D => "Enter".to_string(),
            0x20 => "Space".to_string(),
            0x21 => "PageUp".to_string(),
            0x22 => "PageDown".to_string(),
            0x23 => "End".to_string(),
            0x24 => "Home".to_string(),
            0x25 => "Left".to_string(),
            0x26 => "Up".to_string(),
            0x27 => "Right".to_string(),
            0x28 => "Down".to_string(),
            0x2D => "Insert".to_string(),
            0x2E => "Delete".to_string(),
            0xBA => ";".to_string(),
            0xBB => "=".to_string(),
            0xBC => ",".to_string(),
            0xBD => "-".to_string(),
            0xBE => ".".to_string(),
            0xBF => "/".to_string(),
            0xC0 => "`".to_string(),
            0xDB => "[".to_string(),
            0xDC => "\\".to_string(),
            0xDD => "]".to_string(),
            0xDE => "'".to_string(),
            vk => format!("VK_{vk:02X}"),
        };
        parts.push(key_name);
        parts.join(" + ")
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct HotkeyConfig {
    pub toggle_click_through: Option<HotkeyBinding>,
    pub pomodoro_start_pause: Option<HotkeyBinding>,
    pub toggle_desk_roam: Option<HotkeyBinding>,
    pub toggle_laser_pointer: Option<HotkeyBinding>,
}

impl Default for HotkeyConfig {
    fn default() -> Self {
        Self {
            // Ctrl (0x2) | Alt (0x1) | Shift (0x4) = 0x7, VK_M = 0x4D
            toggle_click_through: Some(HotkeyBinding {
                modifiers: 0x0007,
                vk: 0x4D,
            }),
            pomodoro_start_pause: None,
            toggle_desk_roam: None,
            toggle_laser_pointer: None,
        }
    }
}

impl HotkeyConfig {
    pub const fn get(&self, action: HotkeyAction) -> Option<HotkeyBinding> {
        match action {
            HotkeyAction::ToggleClickThrough => self.toggle_click_through,
            HotkeyAction::PomodoroStartPause => self.pomodoro_start_pause,
            HotkeyAction::ToggleDeskRoam => self.toggle_desk_roam,
            HotkeyAction::ToggleLaserPointer => self.toggle_laser_pointer,
        }
    }

    pub fn set(&mut self, action: HotkeyAction, binding: Option<HotkeyBinding>) {
        match action {
            HotkeyAction::ToggleClickThrough => self.toggle_click_through = binding,
            HotkeyAction::PomodoroStartPause => self.pomodoro_start_pause = binding,
            HotkeyAction::ToggleDeskRoam => self.toggle_desk_roam = binding,
            HotkeyAction::ToggleLaserPointer => self.toggle_laser_pointer = binding,
        }
    }

    pub const fn as_array(&self) -> [Option<HotkeyBinding>; 4] {
        [
            self.toggle_click_through,
            self.pomodoro_start_pause,
            self.toggle_desk_roam,
            self.toggle_laser_pointer,
        ]
    }

    pub fn find_duplicate(
        &self,
        target_action: HotkeyAction,
        binding: HotkeyBinding,
    ) -> Option<HotkeyAction> {
        let norm = binding.normalized();
        HotkeyAction::ALL.into_iter().find(|&action| {
            action != target_action && self.get(action).map(HotkeyBinding::normalized) == Some(norm)
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FramePackMode {
    Desk,
    Roam,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FramePackAccessory {
    pub id: String,
    pub name: String,
    pub file: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct FramePackManifest {
    #[serde(skip)]
    pub id: String,
    pub name: String,
    pub has_desk: bool,
    pub has_roam: bool,
    pub has_desk_away: bool,
    pub desk_smooth: bool,
    pub desk_accessories: Vec<FramePackAccessory>,
    pub roam_accessories: Vec<FramePackAccessory>,
}

impl FramePackManifest {
    pub fn desk_rows(&self) -> u32 {
        if self.desk_smooth {
            DESK_PACK_SMOOTH_ROWS
        } else {
            DESK_PACK_ROWS
        }
    }

    pub fn desk_cells(&self) -> usize {
        if self.desk_smooth {
            DESK_PACK_SMOOTH_CELLS
        } else {
            DESK_PACK_CELLS
        }
    }
    pub fn from_toml_str(id: String, s: &str) -> Result<Self, toml::de::Error> {
        let mut m: Self = toml::from_str(s)?;
        m.id = id;
        if m.name.trim().is_empty() {
            m.name = m.id.clone();
        }
        m.desk_accessories
            .retain(|a| is_safe_single_segment(&a.id) && is_safe_single_segment(&a.file));
        m.roam_accessories
            .retain(|a| is_safe_single_segment(&a.id) && is_safe_single_segment(&a.file));
        m.desk_accessories.truncate(MAX_PACK_ACCESSORIES);
        m.roam_accessories.truncate(MAX_PACK_ACCESSORIES);
        Ok(m)
    }

    pub fn to_toml_string(&self) -> Result<String, toml::ser::Error> {
        toml::to_string_pretty(self)
    }

    pub fn accessories(&self, mode: FramePackMode) -> &[FramePackAccessory] {
        match mode {
            FramePackMode::Desk => &self.desk_accessories,
            FramePackMode::Roam => &self.roam_accessories,
        }
    }

    pub fn accessories_mut(&mut self, mode: FramePackMode) -> &mut Vec<FramePackAccessory> {
        match mode {
            FramePackMode::Desk => &mut self.desk_accessories,
            FramePackMode::Roam => &mut self.roam_accessories,
        }
    }
}

pub fn is_safe_single_segment(s: &str) -> bool {
    let t = s.trim();
    !t.is_empty()
        && !t.starts_with('_')
        && !t.starts_with('.')
        && !t.ends_with('.')
        && !t.contains("..")
        && !t.chars().any(|c| {
            matches!(c, '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|') || c.is_control()
        })
}

/// Validates a Frame Pack display name and derives a unique safe directory ID.
pub fn validate_and_slugify_pack_name(
    raw: &str,
    existing_ids: &[String],
    existing_names: &[String],
) -> Result<(String, String), SkinNameError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(SkinNameError::Empty);
    }
    if trimmed.chars().count() > MAX_CUSTOM_SKIN_NAME_LEN {
        return Err(SkinNameError::TooLong);
    }
    if existing_names
        .iter()
        .any(|n| n.eq_ignore_ascii_case(trimmed))
    {
        return Err(SkinNameError::DuplicateName);
    }
    if existing_ids.len() >= MAX_FRAME_PACKS {
        return Err(SkinNameError::TooManySkins);
    }

    let mut base: String = trimmed
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else if c == '-' || c == '_' || c.is_whitespace() {
                '-'
            } else {
                '_'
            }
        })
        .collect();
    base = base.trim_matches(['-', '_', '.']).to_string();
    if base.is_empty()
        || RESERVED_WIN_DEVICE_NAMES
            .iter()
            .any(|&d| d.eq_ignore_ascii_case(&base))
    {
        base = format!("pack-{}", existing_ids.len() + 1);
    }
    let mut candidate = base.clone();
    let mut suffix = 2usize;
    while existing_ids
        .iter()
        .any(|id| id.eq_ignore_ascii_case(&candidate))
    {
        candidate = format!("{base}-{suffix}");
        suffix += 1;
    }
    Ok((candidate, trimmed.to_string()))
}

const PROMPT_HEADER: &str = "\
[CHARACTER / STYLE]
Character: <describe your character / pet / mascot here>
Art style: <e.g. crisp 2D pixel art or chibi illustration, clean outline>
";

const PROMPT_LIMITS_AND_ACC: &str = "\
[CUSTOM ACCESSORIES & FILE LIMITS]
- Optional custom accessories: draw on a transparent PNG matching either 1 single cell (150x120 Desk / 84x96 Roam) or the full sheet grid. Leave character areas transparent.
- PNG requirements: standard .png (RGBA/RGB with alpha background), max file size 8 MiB, max dimensions 4096x4096 px (<= 16,777,216 pixels).
- Do NOT draw key popups, KPM text, bubbles (heart/Zzz/music notes), or Pomodoro bar — the app overlays those automatically.";

fn desk_prompt_section(desk_smooth: bool) -> String {
    let (rows, total_cells, sheet_h, smooth_note, smooth_cells) = if desk_smooth {
        (
            4,
            20,
            480,
            "- SMOOTH MODE (5x4) ENABLED — IMPORTANT: Draw ALL 5 intermediate cells 15..19! Leaving any cell 15..19 blank makes that transition snap or stutter unevenly.\n",
            "\n  Row 3 (15..19 — Smooth intermediate frames, ALL REQUIRED in 5x4):\n\
  15 HALF-BLINK: Eyes half-closed transitioning into/out of blink, both paws raised.\n\
  16 L-MID: Left paw hovering halfway down toward keys, right paw raised.\n\
  17 R-MID: Right paw hovering halfway down toward keys, left paw raised.\n\
  18 BOTH-MID: Both paws hovering halfway above keyboard.\n\
  19 MUSIC-MID: Upright/center music pose between MUSIC-L and MUSIC-R.",
        )
    } else {
        (
            3,
            15,
            360,
            "- Tip: Enable 'Smooth 5x4' if you want a 4th row (cells 15..19 = half-blink, mid-air paws, music-mid).\n",
            "",
        )
    };
    format!(
        "\
[DESK SPRITE SHEET — {cols}x{rows} GRID = {total_cells} CELLS]
- Sheet size: 750x{sheet_h} px PNG, strictly divided into {cols} columns x {rows} rows (each cell = 150x120 px, transparent background, NO grid lines in final image).
- Full-scene rule & proportions: Draw the character + desk + keyboard TOGETHER cleanly in every Desk cell — NEVER draw an extra floating keyboard or desk on top of the character.
- Alignment per 150x120 cell: Character centered around X=75, head/upper body above Y=68, desk surface & horizontal keyboard anchored across the lower half (around Y=68..112) in the exact same position in every cell so there is zero jitter. Leave ~20 px headroom at top for HUD/bubbles.
- Paws direction: Viewer-left paw rests above/strikes left side of keyboard; viewer-right paw rests above/strikes right side of keyboard. Keep front-facing view unless specified below.
{smooth_note}- Cells (left-to-right, top-to-bottom):
  Row 0 (00..04):
  00 IDLE: Neutral alert eyes open, BOTH paws raised above keyboard.
  01 BLINK: Eyes closed, BOTH paws raised above keyboard.
  02 L-PAW: Left paw pressing down on left keys, right paw raised.
  03 R-PAW: Right paw pressing down on right keys, left paw raised.
  04 BOTH: BOTH paws pressing down on keyboard together.
  Row 1 (05..09):
  05 MUSIC-L: Wearing headphones/vibing, head tilted/bobbing slightly LEFT, paws raised/relaxed.
  06 MUSIC-R: Wearing headphones/vibing, head tilted/bobbing slightly RIGHT, paws raised/relaxed.
  07 DOZE: Sleepy/dozing head slumped lightly, eyes closed, paws resting/raised softly.
  08 HUNT-L: Alert curious/hunting expression looking/turning toward LEFT.
  09 HUNT-R: Alert curious/hunting expression looking/turning toward RIGHT.
  Row 2 (10..14):
  10 PET: Happy ^ ^ squinting eyes + rosy cheeks (being petted), paws raised.
  11 STRETCH: Morning stretch, arms/paws stretched upward cleanly, happy expression.
  12 YAWN: Wide yawn pose, mouth open, eyes squinted.
  13 TURBO: Intense focused eyes + energetic typing motion (faster/sweat/sparkle vibe).
  14 AWAY (Optional): Empty desk + keyboard ONLY, NO character (shown when pet leaves desk to roam; leave cell 14 fully transparent to auto-hide the desk window instead).{smooth_cells}",
        cols = DESK_PACK_COLS
    )
}

fn roam_prompt_section() -> &'static str {
    "\
[ROAM SPRITE SHEET — 6x4 GRID = 24 CELLS]
- Sheet size: 504x384 px PNG, strictly divided into 6 columns x 4 rows (each cell = 84x96 px, transparent background, NO grid lines in final image).
- Orientation & alignment: ALL 24 frames MUST face RIGHT (viewer's right) — the app mirrors left automatically. Keep feet/bottom resting consistently near Y=84, horizontally centered around X=42.
- IMPORTANT: Do NOT draw a desk or keyboard in any Roam cell.
- Cells (left-to-right, top-to-bottom):
  00..05 WALK0..WALK5: 6-frame smooth walk cycle facing right.
  06..09 GROOM0..GROOM3: 4-frame sitting & grooming/licking paw cycle facing right.
  10..11 SIT0..SIT1: 2-frame sitting idle (subtle breathing/tail/ear motion).
  12..13 LOAF0..LOAF1: 2-frame loaf/lying relaxed pose.
  14..15 SLEEP0..SLEEP1: 2-frame curled up sleeping pose (eyes closed).
  16..17 DRAG0..DRAG1: 2-frame dangling/picked-up pose (held by cursor).
  18..20 JUMP0..JUMP2: 3-frame jump arc (takeoff, mid-air, landing).
  21..23 POUNCE0..POUNCE2: 3-frame crouch-and-pounce pose toward right."
}

/// Generates a standardized technical English art prompt & spec for AI generators or artists.
pub fn frame_pack_prompt_spec(mode: Option<FramePackMode>, desk_smooth: bool) -> String {
    match mode {
        Some(FramePackMode::Desk) => format!(
            "{PROMPT_HEADER}\n{}\n\n{PROMPT_LIMITS_AND_ACC}",
            desk_prompt_section(desk_smooth)
        ),
        Some(FramePackMode::Roam) => {
            format!(
                "{PROMPT_HEADER}\n{}\n\n{PROMPT_LIMITS_AND_ACC}",
                roam_prompt_section()
            )
        }
        None => format!(
            "{PROMPT_HEADER}\n{}\n\n{}\n\n{PROMPT_LIMITS_AND_ACC}",
            desk_prompt_section(desk_smooth),
            roam_prompt_section()
        ),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CustomPalette {
    pub outline: [u8; 3],
    pub fur_dark: [u8; 3],
    pub fur_mid: [u8; 3],
    pub fur_light: [u8; 3],
    pub eye_dark: [u8; 3],
    pub eye_mid: [u8; 3],
    pub eye_bright: [u8; 3],
}

impl CustomPalette {
    pub fn from_toml_str(s: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(s)
    }

    pub fn to_toml_string(&self) -> Result<String, toml::ser::Error> {
        toml::to_string_pretty(self)
    }

    pub const fn as_rgb_array(&self) -> [[u8; 3]; 7] {
        [
            self.outline,
            self.fur_dark,
            self.fur_mid,
            self.fur_light,
            self.eye_dark,
            self.eye_mid,
            self.eye_bright,
        ]
    }

    pub fn set_color_at(&mut self, idx: usize, rgb: [u8; 3]) {
        match idx {
            0 => self.outline = rgb,
            1 => self.fur_dark = rgb,
            2 => self.fur_mid = rgb,
            3 => self.fur_light = rgb,
            4 => self.eye_dark = rgb,
            5 => self.eye_mid = rgb,
            6 => self.eye_bright = rgb,
            _ => {}
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScreenPos {
    pub x: i32,
    pub y: i32,
}

fn default_true() -> bool {
    true
}

fn default_turbo_kpm_threshold() -> u32 {
    200
}

fn default_gentle_nudge_minutes() -> u16 {
    50
}

fn default_schema_version() -> u32 {
    CONFIG_SCHEMA_VERSION
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PomodoroDayRecord {
    pub date: String,
    pub sessions: u32,
    pub focus_minutes: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    #[serde(default = "default_schema_version")]
    pub schema_version: u32,
    pub lang: Lang,
    pub scale: f32,
    /// Minutes of inactivity before the cat leaves the desk to roam. 0 = Never.
    pub idle_minutes: u32,
    pub desk_idle_mode: DeskIdleMode,
    pub full_click_through: bool,
    pub launch_at_login: bool,
    pub auto_update_check: bool,
    pub last_update_check_epoch_days: u64,
    pub desk_pos: Option<ScreenPos>,
    pub skin: SkinId,
    pub auto_hide_fullscreen: bool,
    pub opacity: f32,
    pub show_key_popups: bool,
    pub show_kpm_badge: bool,
    #[serde(default)]
    pub keyboard_theme: KeyboardTheme,
    #[serde(default)]
    pub rgb_led_mode: RgbLedMode,
    /// Flip Desk scene horizontally (180° mirror along vertical axis).
    #[serde(default)]
    pub desk_flip_horizontal: bool,
    /// Legacy field from v0.5.0-v0.8.x. Kept as Option<bool> for one-way migration.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rgb_keyboard_pulse: Option<bool>,
    #[serde(default)]
    pub hotkeys: HotkeyConfig,
    /// Per-monitor-topology desk position memory (key = 16-char hex FNV-1a hash).
    /// Capped at 16 entries in sanitize().
    #[serde(default)]
    pub desk_pos_by_display: std::collections::BTreeMap<String, ScreenPos>,
    pub head_accessory: HeadAccessory,
    pub desk_prop: DeskProp,
    pub roam_zone: RoamZone,
    pub audio_sync_mode: AudioSyncMode,
    pub audio_reactive_visuals: bool,
    #[serde(default)]
    pub audio_beat_sensitivity: BeatSensitivity,
    /// Legacy v0.5.0 flag kept only for migration into `audio_sync_mode`.
    #[serde(default, skip_serializing)]
    pub sync_system_audio: bool,
    pub pomodoro_focus_mins: u32,
    pub pomodoro_break_mins: u32,
    pub pomodoro_long_break_mins: u32,
    pub pomodoro_sessions_before_long_break: u32,
    pub pomodoro_auto_repeat: bool,
    pub pomodoro_sound_enabled: bool,
    pub pomodoro_stats_date: String,
    pub pomodoro_completed_today: u32,
    pub pomodoro_focus_mins_today: u32,
    #[serde(default)]
    pub pomodoro_current_streak: u32,
    #[serde(default)]
    pub pomodoro_best_streak: u32,
    #[serde(default)]
    pub pomodoro_last_streak_date: String,
    pub custom_skin: Option<String>,
    #[serde(default)]
    pub active_frame_pack: Option<String>,
    #[serde(default = "default_true")]
    pub roam_window_perching: bool,
    #[serde(default = "default_true")]
    pub petting_enabled: bool,
    #[serde(default)]
    pub petting_sound_enabled: bool,
    #[serde(default = "default_true")]
    pub turbo_typing_enabled: bool,
    #[serde(default = "default_turbo_kpm_threshold")]
    pub turbo_typing_kpm_threshold: u32,
    #[serde(default = "default_true")]
    pub daily_rhythm_enabled: bool,
    #[serde(default = "default_true")]
    pub gentle_nudge_enabled: bool,
    #[serde(default = "default_gentle_nudge_minutes")]
    pub gentle_nudge_minutes: u16,
    #[serde(default)]
    pub pomodoro_history: Vec<PomodoroDayRecord>,
    #[serde(default)]
    pub mute_all_sounds: bool,
    #[serde(default)]
    pub first_run_seen: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            schema_version: CONFIG_SCHEMA_VERSION,
            lang: Lang::Vi,
            scale: 1.0,
            idle_minutes: 3,
            desk_idle_mode: DeskIdleMode::MusicThenDoze,
            full_click_through: false,
            launch_at_login: false,
            auto_update_check: true,
            last_update_check_epoch_days: 0,
            desk_pos: None,
            skin: SkinId::Black,
            auto_hide_fullscreen: false,
            opacity: 1.0,
            show_key_popups: true,
            show_kpm_badge: false,
            keyboard_theme: KeyboardTheme::Dark,
            rgb_led_mode: RgbLedMode::RainbowWave,
            desk_flip_horizontal: false,
            rgb_keyboard_pulse: None,
            hotkeys: HotkeyConfig::default(),
            desk_pos_by_display: std::collections::BTreeMap::new(),
            head_accessory: HeadAccessory::None,
            desk_prop: DeskProp::None,
            roam_zone: RoamZone::FullScreen,
            audio_sync_mode: AudioSyncMode::Off,
            audio_reactive_visuals: true,
            audio_beat_sensitivity: BeatSensitivity::Normal,
            sync_system_audio: false,
            pomodoro_focus_mins: 25,
            pomodoro_break_mins: 5,
            pomodoro_long_break_mins: 15,
            pomodoro_sessions_before_long_break: 4,
            pomodoro_auto_repeat: true,
            pomodoro_sound_enabled: true,
            pomodoro_stats_date: String::new(),
            pomodoro_completed_today: 0,
            pomodoro_focus_mins_today: 0,
            pomodoro_current_streak: 0,
            pomodoro_best_streak: 0,
            pomodoro_last_streak_date: String::new(),
            custom_skin: None,
            active_frame_pack: None,
            roam_window_perching: true,
            petting_enabled: true,
            petting_sound_enabled: false,
            turbo_typing_enabled: true,
            turbo_typing_kpm_threshold: 200,
            daily_rhythm_enabled: true,
            gentle_nudge_enabled: true,
            gentle_nudge_minutes: 50,
            pomodoro_history: Vec::new(),
            mute_all_sounds: false,
            first_run_seen: false,
        }
    }
}

impl Config {
    pub fn sanitize(&mut self) {
        if self.schema_version < CONFIG_SCHEMA_VERSION {
            self.schema_version = CONFIG_SCHEMA_VERSION;
        }
        if !self.scale.is_finite() {
            self.scale = 1.0;
        }
        self.scale = self.scale.clamp(0.6, 1.5);
        if !self.opacity.is_finite() {
            self.opacity = 1.0;
        }
        self.opacity = self.opacity.clamp(0.4, 1.0);
        self.idle_minutes = self.idle_minutes.min(1440);
        if self.sync_system_audio && self.audio_sync_mode == AudioSyncMode::Off {
            self.audio_sync_mode = AudioSyncMode::AnyAudio;
        }
        self.sync_system_audio = false;
        if self.rgb_keyboard_pulse == Some(false) && self.rgb_led_mode == RgbLedMode::RainbowWave {
            self.rgb_led_mode = RgbLedMode::Off;
        }
        self.rgb_keyboard_pulse = None;
        let mut seen_hotkeys: Vec<HotkeyBinding> = Vec::with_capacity(4);
        for action in HotkeyAction::ALL {
            if let Some(binding) = self.hotkeys.get(action) {
                let norm = binding.normalized();
                if !norm.is_valid() || seen_hotkeys.contains(&norm) {
                    self.hotkeys.set(action, None);
                } else {
                    self.hotkeys.set(action, Some(norm));
                    seen_hotkeys.push(norm);
                }
            }
        }
        self.desk_pos_by_display.retain(|k, _| !k.trim().is_empty());
        while self.desk_pos_by_display.len() > 16 {
            let _ = self.desk_pos_by_display.pop_first();
        }
        self.pomodoro_focus_mins = self.pomodoro_focus_mins.clamp(1, 120);
        self.pomodoro_break_mins = self.pomodoro_break_mins.clamp(1, 60);
        self.pomodoro_long_break_mins = self.pomodoro_long_break_mins.clamp(1, 90);
        self.pomodoro_sessions_before_long_break =
            self.pomodoro_sessions_before_long_break.clamp(1, 12);
        let trimmed_date = self.pomodoro_stats_date.trim();
        if trimmed_date.len() != self.pomodoro_stats_date.len() {
            self.pomodoro_stats_date = trimmed_date.to_string();
        }
        let trimmed_streak_date = self.pomodoro_last_streak_date.trim();
        if trimmed_streak_date.len() != self.pomodoro_last_streak_date.len() {
            self.pomodoro_last_streak_date = trimmed_streak_date.to_string();
        }
        self.pomodoro_best_streak = self.pomodoro_best_streak.max(self.pomodoro_current_streak);
        self.turbo_typing_kpm_threshold = self.turbo_typing_kpm_threshold.clamp(100, 500);
        self.gentle_nudge_minutes = self.gentle_nudge_minutes.clamp(15, 180);

        let mut clean_history: Vec<PomodoroDayRecord> =
            Vec::with_capacity(self.pomodoro_history.len());
        for mut rec in self.pomodoro_history.drain(..) {
            let trimmed = rec.date.trim().to_string();
            if parse_ymd_to_days(&trimmed).is_none() {
                continue;
            }
            rec.date = trimmed;
            if let Some(existing) = clean_history.iter_mut().find(|r| r.date == rec.date) {
                existing.sessions = existing.sessions.max(rec.sessions);
                existing.focus_minutes = existing.focus_minutes.max(rec.focus_minutes);
            } else {
                clean_history.push(rec);
            }
        }
        clean_history.sort_by_key(|r| parse_ymd_to_days(&r.date).unwrap_or(0));
        self.pomodoro_history = clean_history;
        if let Some(name) = self.custom_skin.as_mut() {
            let trimmed = name.trim();
            if trimmed.is_empty()
                || trimmed.contains('/')
                || trimmed.contains('\\')
                || trimmed.contains("..")
            {
                self.custom_skin = None;
            } else if trimmed.len() != name.len() {
                *name = trimmed.to_string();
            }
        }
        if let Some(pack) = self.active_frame_pack.as_mut() {
            let trimmed = pack.trim();
            if !is_safe_single_segment(trimmed) {
                self.active_frame_pack = None;
            } else if trimmed.len() != pack.len() {
                *pack = trimmed.to_string();
            }
        }
    }

    pub fn sync_pomodoro_stats_date(&mut self, today: &str) -> bool {
        let mut changed = false;
        if self.pomodoro_history.is_empty()
            && self.pomodoro_stats_date == today
            && self.pomodoro_completed_today > 0
            && parse_ymd_to_days(today).is_some()
        {
            self.pomodoro_history.push(PomodoroDayRecord {
                date: today.to_string(),
                sessions: self.pomodoro_completed_today,
                focus_minutes: self.pomodoro_focus_mins_today,
            });
            changed = true;
        }
        if self.pomodoro_stats_date != today {
            self.pomodoro_stats_date = today.to_string();
            self.pomodoro_completed_today = 0;
            self.pomodoro_focus_mins_today = 0;
            changed = true;
        }
        if self.pomodoro_current_streak > 0 {
            if let (Some(today_days), Some(last_days)) = (
                parse_ymd_to_days(today),
                parse_ymd_to_days(&self.pomodoro_last_streak_date),
            ) {
                if today_days - last_days > 1 {
                    self.pomodoro_current_streak = 0;
                    changed = true;
                }
            }
        }
        if let Some(today_days) = parse_ymd_to_days(today) {
            let max_hist_day = self
                .pomodoro_history
                .iter()
                .filter_map(|r| parse_ymd_to_days(&r.date))
                .max();
            if max_hist_day.is_none_or(|m| m <= today_days) {
                let prev_len = self.pomodoro_history.len();
                self.pomodoro_history.retain(|r| {
                    parse_ymd_to_days(&r.date)
                        .is_some_and(|d| d >= today_days - 6 && d <= today_days)
                });
                if self.pomodoro_history.len() != prev_len {
                    changed = true;
                }
            }
            self.pomodoro_history
                .sort_by_key(|r| parse_ymd_to_days(&r.date).unwrap_or(0));
        }
        changed
    }

    pub fn record_pomodoro_focus_complete(&mut self, today: &str, focus_mins: u32) {
        self.sync_pomodoro_stats_date(today);
        self.pomodoro_completed_today = self.pomodoro_completed_today.saturating_add(1);
        self.pomodoro_focus_mins_today = self.pomodoro_focus_mins_today.saturating_add(focus_mins);

        if self.pomodoro_last_streak_date == today {
            self.pomodoro_current_streak = self.pomodoro_current_streak.max(1);
        } else if let (Some(today_days), Some(last_days)) = (
            parse_ymd_to_days(today),
            parse_ymd_to_days(&self.pomodoro_last_streak_date),
        ) {
            if today_days - last_days == 1 {
                self.pomodoro_current_streak = self.pomodoro_current_streak.saturating_add(1);
            } else {
                self.pomodoro_current_streak = 1;
            }
        } else {
            self.pomodoro_current_streak = 1;
        }
        self.pomodoro_last_streak_date = today.to_string();
        self.pomodoro_best_streak = self.pomodoro_best_streak.max(self.pomodoro_current_streak);

        if let Some(today_days) = parse_ymd_to_days(today) {
            if let Some(rec) = self.pomodoro_history.iter_mut().find(|r| r.date == today) {
                rec.sessions = self.pomodoro_completed_today;
                rec.focus_minutes = self.pomodoro_focus_mins_today;
            } else {
                self.pomodoro_history.push(PomodoroDayRecord {
                    date: today.to_string(),
                    sessions: self.pomodoro_completed_today,
                    focus_minutes: self.pomodoro_focus_mins_today,
                });
            }
            let max_hist_day = self
                .pomodoro_history
                .iter()
                .filter_map(|r| parse_ymd_to_days(&r.date))
                .max();
            if max_hist_day.is_none_or(|m| m <= today_days) {
                self.pomodoro_history.retain(|r| {
                    parse_ymd_to_days(&r.date)
                        .is_some_and(|d| d >= today_days - 6 && d <= today_days)
                });
            }
            self.pomodoro_history
                .sort_by_key(|r| parse_ymd_to_days(&r.date).unwrap_or(0));
        }
    }

    pub fn from_toml_str(s: &str) -> Result<Self, toml::de::Error> {
        let mut cfg: Self = toml::from_str(s)?;
        cfg.sanitize();
        Ok(cfg)
    }

    pub fn to_toml_string(&self) -> Result<String, toml::ser::Error> {
        toml::to_string_pretty(self)
    }
}

pub fn load_custom_skins_from_dir(dir: &Path) -> Vec<(String, CustomPalette)> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("toml") {
            continue;
        }
        let Ok(meta) = entry.metadata() else {
            continue;
        };
        if !meta.is_file() || meta.len() > MAX_CUSTOM_SKIN_BYTES {
            continue;
        }
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        if stem.starts_with('_') {
            continue;
        }
        if let Ok(content) = fs::read_to_string(&path) {
            if let Ok(pal) = CustomPalette::from_toml_str(&content) {
                out.push((stem.to_string(), pal));
            }
        }
    }
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out.truncate(MAX_CUSTOM_SKINS);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn legacy_toml_deserializes_with_v03_defaults() {
        let legacy = r#"
lang = "en"
scale = 1.25
idle_minutes = 5
skin = "orange"
"#;
        let cfg = Config::from_toml_str(legacy).expect("parse legacy config");
        assert_eq!(cfg.lang, Lang::En);
        assert!((cfg.scale - 1.25).abs() < f32::EPSILON);
        assert_eq!(cfg.idle_minutes, 5);
        assert_eq!(cfg.skin, SkinId::Orange);
        assert!(!cfg.auto_hide_fullscreen);
        assert!((cfg.opacity - 1.0).abs() < f32::EPSILON);
        assert!(cfg.show_key_popups);
        assert!(!cfg.show_kpm_badge);
        assert_eq!(cfg.keyboard_theme, KeyboardTheme::Dark);
        assert_eq!(cfg.rgb_led_mode, RgbLedMode::RainbowWave);
        assert!(!cfg.desk_flip_horizontal);
        assert!(cfg.rgb_keyboard_pulse.is_none());
        assert_eq!(cfg.hotkeys, HotkeyConfig::default());
        assert!(cfg.desk_pos_by_display.is_empty());
        assert!(!cfg.sync_system_audio);
        assert_eq!(cfg.audio_sync_mode, AudioSyncMode::Off);
        assert!(cfg.audio_reactive_visuals);
        assert_eq!(cfg.pomodoro_focus_mins, 25);
        assert_eq!(cfg.pomodoro_break_mins, 5);
        assert_eq!(cfg.pomodoro_long_break_mins, 15);
        assert_eq!(cfg.pomodoro_sessions_before_long_break, 4);
        assert!(cfg.pomodoro_auto_repeat);
        assert!(cfg.pomodoro_sound_enabled);
        assert!(cfg.custom_skin.is_none());
    }

    #[test]
    fn legacy_sync_system_audio_migrates_to_any_audio_without_overriding_explicit_mode() {
        let v05_toml = r#"
sync_system_audio = true
"#;
        let cfg = Config::from_toml_str(v05_toml).expect("parse v0.5.0 config");
        assert_eq!(cfg.audio_sync_mode, AudioSyncMode::AnyAudio);
        assert!(!cfg.sync_system_audio);
        let serialized = cfg.to_toml_string().expect("serialize");
        assert!(!serialized.contains("sync_system_audio"));

        let explicit_toml = r#"
sync_system_audio = true
audio_sync_mode = "media_only"
"#;
        let cfg_explicit = Config::from_toml_str(explicit_toml).expect("parse explicit mode");
        assert_eq!(cfg_explicit.audio_sync_mode, AudioSyncMode::MediaOnly);
        assert!(!cfg_explicit.sync_system_audio);
    }

    #[test]
    fn pomodoro_daily_stats_reset_on_new_date() {
        let mut cfg = Config {
            pomodoro_stats_date: "2026-12-08".to_string(),
            pomodoro_completed_today: 3,
            pomodoro_focus_mins_today: 75,
            pomodoro_history: vec![PomodoroDayRecord {
                date: "2026-12-08".to_string(),
                sessions: 3,
                focus_minutes: 75,
            }],
            ..Config::default()
        };
        assert!(!cfg.sync_pomodoro_stats_date("2026-12-08"));
        assert_eq!(cfg.pomodoro_completed_today, 3);

        assert!(cfg.sync_pomodoro_stats_date("2026-12-09"));
        assert_eq!(cfg.pomodoro_stats_date, "2026-12-09");
        assert_eq!(cfg.pomodoro_completed_today, 0);
        assert_eq!(cfg.pomodoro_focus_mins_today, 0);

        cfg.record_pomodoro_focus_complete("2026-12-09", 25);
        assert_eq!(cfg.pomodoro_completed_today, 1);
        assert_eq!(cfg.pomodoro_focus_mins_today, 25);
    }

    #[test]
    fn custom_palette_parses_from_toml() {
        let toml_str = r#"
outline = [10, 12, 16]
fur_dark = [40, 20, 60]
fur_mid = [90, 50, 130]
fur_light = [160, 120, 200]
eye_dark = [20, 60, 60]
eye_mid = [60, 180, 170]
eye_bright = [140, 240, 230]
"#;
        let pal = CustomPalette::from_toml_str(toml_str).expect("parse custom palette");
        assert_eq!(pal.fur_mid, [90, 50, 130]);
        assert_eq!(pal.eye_bright, [140, 240, 230]);
    }

    #[test]
    fn sanitize_clamps_invalid_values_and_rejects_bad_custom_skin_names() {
        let mut cfg = Config {
            scale: f32::NAN,
            opacity: -2.0,
            idle_minutes: 99_999,
            pomodoro_focus_mins: 0,
            pomodoro_break_mins: 999,
            pomodoro_long_break_mins: 999,
            pomodoro_sessions_before_long_break: 0,
            pomodoro_stats_date: " 2026-12-09 ".to_string(),
            custom_skin: Some("../secret".to_string()),
            ..Config::default()
        };
        cfg.sanitize();
        assert!((cfg.scale - 1.0).abs() < f32::EPSILON);
        assert!((cfg.opacity - 0.4).abs() < f32::EPSILON);
        assert_eq!(cfg.idle_minutes, 1440);
        assert_eq!(cfg.pomodoro_focus_mins, 1);
        assert_eq!(cfg.pomodoro_break_mins, 60);
        assert_eq!(cfg.pomodoro_long_break_mins, 90);
        assert_eq!(cfg.pomodoro_sessions_before_long_break, 1);
        assert_eq!(cfg.pomodoro_stats_date, "2026-12-09");
        assert!(cfg.custom_skin.is_none());

        let mut ok_cfg = Config {
            custom_skin: Some("  pastel_cat  ".to_string()),
            ..Config::default()
        };
        ok_cfg.sanitize();
        assert_eq!(ok_cfg.custom_skin.as_deref(), Some("pastel_cat"));
    }

    #[test]
    fn load_custom_skins_skips_corrupt_files_and_caps_at_limit() {
        let uniq = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(1);
        let dir = std::env::temp_dir().join(format!("meomeo_skins_test_{uniq}"));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp skins dir");

        fs::write(dir.join("broken.toml"), "not valid = [toml").expect("write broken");
        fs::write(dir.join("ignored.txt"), "outline = [1, 2, 3]").expect("write txt");

        let valid_toml = r#"
outline = [10, 12, 16]
fur_dark = [40, 20, 60]
fur_mid = [90, 50, 130]
fur_light = [160, 120, 200]
eye_dark = [20, 60, 60]
eye_mid = [60, 180, 170]
eye_bright = [140, 240, 230]
"#;
        fs::write(dir.join("_template.toml"), valid_toml).expect("write template");
        for i in 0..20 {
            fs::write(dir.join(format!("skin_{i:02}.toml")), valid_toml).expect("write skin");
        }

        let loaded = load_custom_skins_from_dir(&dir);
        assert_eq!(loaded.len(), MAX_CUSTOM_SKINS);
        assert_eq!(loaded[0].0, "skin_00");
        assert_eq!(loaded[15].0, "skin_15");

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn pomodoro_streak_tracks_consecutive_days_resets_on_gap_and_survives_clock_rollback() {
        let mut cfg = Config::default();

        // First session ever -> streak 1, best 1
        cfg.record_pomodoro_focus_complete("2026-12-08", 25);
        assert_eq!(cfg.pomodoro_current_streak, 1);
        assert_eq!(cfg.pomodoro_best_streak, 1);
        assert_eq!(cfg.pomodoro_last_streak_date, "2026-12-08");

        // Multiple sessions same day -> streak stays 1
        cfg.record_pomodoro_focus_complete("2026-12-08", 25);
        assert_eq!(cfg.pomodoro_current_streak, 1);
        assert_eq!(cfg.pomodoro_best_streak, 1);
        assert_eq!(cfg.pomodoro_completed_today, 2);

        // Next consecutive day -> streak 2, best 2
        cfg.record_pomodoro_focus_complete("2026-12-09", 25);
        assert_eq!(cfg.pomodoro_current_streak, 2);
        assert_eq!(cfg.pomodoro_best_streak, 2);

        // Clock rolled backward -> does not reset current streak
        let _ = cfg.sync_pomodoro_stats_date("2026-12-07");
        assert_eq!(cfg.pomodoro_current_streak, 2);

        // Skip a day (diff == 2 from 2026-12-09 to 2026-12-11) -> current resets to 0, best preserved
        assert!(cfg.sync_pomodoro_stats_date("2026-12-11"));
        assert_eq!(cfg.pomodoro_current_streak, 0);
        assert_eq!(cfg.pomodoro_best_streak, 2);

        // Completing a session after gap starts new streak at 1 while best stays 2
        cfg.record_pomodoro_focus_complete("2026-12-11", 25);
        assert_eq!(cfg.pomodoro_current_streak, 1);
        assert_eq!(cfg.pomodoro_best_streak, 2);
    }

    #[test]
    fn v06_toml_deserializes_with_v07_defaults() {
        let v06_toml = r#"
lang = "en"
audio_sync_mode = "media_only"
pomodoro_focus_mins = 50
"#;
        let cfg = Config::from_toml_str(v06_toml).expect("parse v0.6.0 config");
        assert_eq!(cfg.audio_sync_mode, AudioSyncMode::MediaOnly);
        assert_eq!(cfg.audio_beat_sensitivity, BeatSensitivity::Normal);
        assert_eq!(cfg.pomodoro_current_streak, 0);
        assert_eq!(cfg.pomodoro_best_streak, 0);
        assert!(cfg.pomodoro_last_streak_date.is_empty());
    }

    #[test]
    fn v07_toml_deserializes_with_v08_defaults() {
        let v07_toml = r#"
lang = "vi"
audio_sync_mode = "any_audio"
audio_beat_sensitivity = "high"
pomodoro_current_streak = 3
"#;
        let cfg = Config::from_toml_str(v07_toml).expect("parse v0.7.0 config");
        assert!(cfg.roam_window_perching);
        assert!(cfg.petting_enabled);
        assert!(!cfg.petting_sound_enabled);
        assert!(cfg.turbo_typing_enabled);
        assert_eq!(cfg.turbo_typing_kpm_threshold, 200);
    }

    #[test]
    fn sanitize_clamps_turbo_kpm_threshold() {
        let mut low = Config {
            turbo_typing_kpm_threshold: 50,
            ..Config::default()
        };
        low.sanitize();
        assert_eq!(low.turbo_typing_kpm_threshold, 100);

        let mut high = Config {
            turbo_typing_kpm_threshold: 999,
            ..Config::default()
        };
        high.sanitize();
        assert_eq!(high.turbo_typing_kpm_threshold, 500);
    }

    #[test]
    fn legacy_rgb_keyboard_pulse_migrates_to_rgb_led_mode_and_omits_legacy_flag() {
        let off_toml = r#"
rgb_keyboard_pulse = false
"#;
        let cfg_off = Config::from_toml_str(off_toml).expect("parse legacy rgb=false");
        assert_eq!(cfg_off.rgb_led_mode, RgbLedMode::Off);
        assert!(cfg_off.rgb_keyboard_pulse.is_none());
        let ser_off = cfg_off.to_toml_string().expect("serialize");
        assert!(!ser_off.contains("rgb_keyboard_pulse"));

        let on_toml = r#"
rgb_keyboard_pulse = true
"#;
        let cfg_on = Config::from_toml_str(on_toml).expect("parse legacy rgb=true");
        assert_eq!(cfg_on.rgb_led_mode, RgbLedMode::RainbowWave);
        assert!(cfg_on.rgb_keyboard_pulse.is_none());
    }

    #[test]
    fn v08_toml_deserializes_with_v09_defaults() {
        let v08_toml = r#"
lang = "en"
roam_window_perching = true
turbo_typing_kpm_threshold = 220
"#;
        let cfg = Config::from_toml_str(v08_toml).expect("parse v0.8.0 config");
        assert_eq!(cfg.keyboard_theme, KeyboardTheme::Dark);
        assert_eq!(cfg.rgb_led_mode, RgbLedMode::RainbowWave);
        assert!(!cfg.desk_flip_horizontal);
        assert_eq!(cfg.hotkeys, HotkeyConfig::default());
        assert!(cfg.desk_pos_by_display.is_empty());
    }

    #[test]
    fn hotkey_binding_validation_formatting_and_deduplication() {
        assert!(!HotkeyBinding {
            modifiers: 0,
            vk: 0x4D
        }
        .is_valid());
        assert!(!HotkeyBinding {
            modifiers: HotkeyBinding::MOD_CTRL,
            vk: 0x11
        }
        .is_valid());
        assert!(!HotkeyBinding {
            modifiers: HotkeyBinding::MOD_CTRL,
            vk: 0x1B
        }
        .is_valid());

        let b = HotkeyBinding {
            modifiers: HotkeyBinding::MOD_CTRL | HotkeyBinding::MOD_ALT | HotkeyBinding::MOD_SHIFT,
            vk: 0x4D,
        };
        assert!(b.is_valid());
        assert_eq!(b.format_label(), "Ctrl + Alt + Shift + M");

        let dup = HotkeyBinding {
            modifiers: HotkeyBinding::MOD_CTRL | HotkeyBinding::MOD_SHIFT,
            vk: 0x78, // F9
        };
        assert_eq!(dup.format_label(), "Ctrl + Shift + F9");

        let mut cfg = Config::default();
        cfg.hotkeys.toggle_click_through = Some(dup);
        cfg.hotkeys.pomodoro_start_pause = Some(dup);
        cfg.hotkeys.toggle_desk_roam = Some(HotkeyBinding {
            modifiers: 0,
            vk: 0x41,
        });
        cfg.sanitize();
        assert_eq!(cfg.hotkeys.toggle_click_through, Some(dup));
        assert_eq!(cfg.hotkeys.pomodoro_start_pause, None);
        assert_eq!(cfg.hotkeys.toggle_desk_roam, None);
    }

    #[test]
    fn desk_pos_by_display_is_capped_at_sixteen_entries() {
        let mut cfg = Config::default();
        for i in 0..24 {
            cfg.desk_pos_by_display
                .insert(format!("topo_{i:02}"), ScreenPos { x: i * 10, y: 20 });
        }
        cfg.sanitize();
        assert_eq!(cfg.desk_pos_by_display.len(), 16);
    }

    #[test]
    fn test_config_v050_to_v090_migration() {
        let old_toml = r#"
rgb_keyboard_pulse = false
sync_system_audio = true
"#;
        let cfg = Config::from_toml_str(old_toml).expect("parse v0.5.0/v0.8.0 config");
        assert_eq!(cfg.rgb_led_mode, RgbLedMode::Off);
        assert!(cfg.rgb_keyboard_pulse.is_none());
        assert_eq!(cfg.audio_sync_mode, AudioSyncMode::AnyAudio);
        assert_eq!(cfg.keyboard_theme, KeyboardTheme::Dark);
        assert!(!cfg.desk_flip_horizontal);
        assert_eq!(
            cfg.hotkeys.toggle_click_through,
            Some(HotkeyBinding {
                modifiers: 0x0007,
                vk: 0x4D,
            })
        );
        assert!(cfg.hotkeys.pomodoro_start_pause.is_none());
        assert!(cfg.hotkeys.toggle_desk_roam.is_none());
        assert!(cfg.hotkeys.toggle_laser_pointer.is_none());
    }

    #[test]
    fn test_config_rgb_pulse_true_migrates_rainbow() {
        let old_toml = r#"
rgb_keyboard_pulse = true
"#;
        let cfg = Config::from_toml_str(old_toml).expect("parse legacy pulse=true");
        assert_eq!(cfg.rgb_led_mode, RgbLedMode::RainbowWave);
        assert!(cfg.rgb_keyboard_pulse.is_none());
    }

    #[test]
    fn test_static_led_accent_all_skins_and_custom() {
        let built_ins = [
            SkinId::Black,
            SkinId::Orange,
            SkinId::White,
            SkinId::Grey,
            SkinId::Tuxedo,
            SkinId::Siamese,
            SkinId::Calico,
        ];
        for skin in built_ins {
            let c1 = skin_static_accent(skin, None);
            let c2 = skin_static_accent(skin, None);
            assert_eq!(c1, c2);
            assert_ne!(c1, [0, 0, 0]);
        }

        let dark_custom = CustomPalette {
            outline: [5, 5, 5],
            fur_dark: [10, 10, 10],
            fur_mid: [20, 20, 20],
            fur_light: [30, 30, 30],
            eye_dark: [0, 0, 0],
            eye_mid: [5, 5, 5],
            eye_bright: [10, 10, 10],
        };
        let fallback = skin_static_accent(SkinId::Black, Some(&dark_custom));
        assert_eq!(fallback, [72, 212, 248]);
        assert_ne!(fallback, [0, 0, 0]);

        let bright_custom = CustomPalette {
            eye_bright: [250, 120, 180],
            ..dark_custom
        };
        assert_eq!(
            skin_static_accent(SkinId::Black, Some(&bright_custom)),
            [250, 120, 180]
        );
    }

    #[test]
    fn test_hotkey_validation_rules() {
        // (1) Modifier-only Ctrl+Shift
        assert!(!HotkeyBinding {
            modifiers: HotkeyBinding::MOD_CTRL | HotkeyBinding::MOD_SHIFT,
            vk: 0x11,
        }
        .is_valid());
        // (2) Single key M without modifier
        assert!(!HotkeyBinding {
            modifiers: 0,
            vk: 0x4D,
        }
        .is_valid());
        // (3) Esc
        assert!(!HotkeyBinding {
            modifiers: HotkeyBinding::MOD_CTRL,
            vk: 0x1B,
        }
        .is_valid());
        // (4) Ctrl+Alt+Shift+M
        let valid = HotkeyBinding {
            modifiers: HotkeyBinding::MOD_CTRL | HotkeyBinding::MOD_ALT | HotkeyBinding::MOD_SHIFT,
            vk: 0x4D,
        };
        assert!(valid.is_valid());
        assert_eq!(valid.format_label(), "Ctrl + Alt + Shift + M");
    }

    #[test]
    fn test_hotkey_internal_conflict_detection() {
        let ctrl_alt_p = HotkeyBinding {
            modifiers: HotkeyBinding::MOD_CTRL | HotkeyBinding::MOD_ALT,
            vk: 0x50,
        };
        let mut cfg = Config::default();
        cfg.hotkeys.pomodoro_start_pause = Some(ctrl_alt_p);
        cfg.hotkeys.toggle_desk_roam = Some(ctrl_alt_p);

        assert_eq!(
            cfg.hotkeys
                .find_duplicate(HotkeyAction::ToggleDeskRoam, ctrl_alt_p),
            Some(HotkeyAction::PomodoroStartPause)
        );

        cfg.sanitize();
        assert_eq!(cfg.hotkeys.pomodoro_start_pause, Some(ctrl_alt_p));
        assert_eq!(cfg.hotkeys.toggle_desk_roam, None);
    }

    #[test]
    fn test_display_topology_hash_order_invariant() {
        let m1 = (0, 0, 1920, 1080, 0, 0, 1920, 1040, true);
        let m2 = (1920, 0, 3840, 1080, 1920, 0, 3840, 1040, false);

        let h1 = hash_display_topology(&[m1, m2]);
        let h2 = hash_display_topology(&[m2, m1]);
        assert_eq!(h1, h2);
        assert_eq!(h1.len(), 16);

        let m2_changed = (1920, 0, 4480, 1440, 1920, 0, 4480, 1400, false);
        assert_ne!(h1, hash_display_topology(&[m1, m2_changed]));
    }

    #[test]
    fn test_display_pos_map_cap_limit() {
        let mut cfg = Config::default();
        for i in 0..25 {
            cfg.desk_pos_by_display
                .insert(format!("display_{i:02}"), ScreenPos { x: i * 15, y: 40 });
        }
        cfg.sanitize();
        assert!(cfg.desk_pos_by_display.len() <= 16);
    }

    #[test]
    fn config_v090_backward_compat() {
        let v090 = r#"
lang = "en"
scale = 1.0
keyboard_theme = "pastel"
rgb_led_mode = "breathing"
desk_flip_horizontal = true
gentle_nudge_minutes = 999
"#;
        let cfg = Config::from_toml_str(v090).expect("parse v0.9.0 config");
        assert!(cfg.daily_rhythm_enabled);
        assert!(cfg.gentle_nudge_enabled);
        assert_eq!(cfg.gentle_nudge_minutes, 180);
        assert!(cfg.pomodoro_history.is_empty());

        let mut low_cfg = Config {
            gentle_nudge_minutes: 3,
            ..Config::default()
        };
        low_cfg.sanitize();
        assert_eq!(low_cfg.gentle_nudge_minutes, 15);
    }

    #[test]
    fn pack2_enum_roundtrip() {
        let cfg = Config {
            head_accessory: HeadAccessory::Crown,
            desk_prop: DeskProp::DeskLamp,
            ..Config::default()
        };
        let toml_str = cfg.to_toml_string().expect("serialize lamp");
        let parsed = Config::from_toml_str(&toml_str).expect("deserialize lamp");
        assert_eq!(parsed.head_accessory, HeadAccessory::Crown);
        assert_eq!(parsed.desk_prop, DeskProp::DeskLamp);

        let cfg_cactus = Config {
            desk_prop: DeskProp::Cactus,
            ..Config::default()
        };
        let parsed_cactus =
            Config::from_toml_str(&cfg_cactus.to_toml_string().expect("serialize cactus"))
                .expect("deserialize cactus");
        assert_eq!(parsed_cactus.desk_prop, DeskProp::Cactus);
    }

    #[test]
    fn pomodoro_7day_history_rolling() {
        let mut cfg = Config::default();
        // 8 consecutive days -> keeps only latest 7
        for day in 2..=9 {
            let ymd = format!("2026-12-{day:02}");
            cfg.record_pomodoro_focus_complete(&ymd, 25);
        }
        assert_eq!(cfg.pomodoro_history.len(), 7);
        assert_eq!(cfg.pomodoro_history[0].date, "2026-12-03");
        assert_eq!(cfg.pomodoro_history[6].date, "2026-12-09");

        // Clock rollback must NOT delete history
        let _ = cfg.sync_pomodoro_stats_date("2026-12-01");
        assert_eq!(cfg.pomodoro_history.len(), 7);

        // One-time migration from legacy today stats when pomodoro_history is empty
        let mut legacy_cfg = Config {
            pomodoro_stats_date: "2026-12-09".to_string(),
            pomodoro_completed_today: 3,
            pomodoro_focus_mins_today: 75,
            pomodoro_history: Vec::new(),
            ..Config::default()
        };
        assert!(legacy_cfg.sync_pomodoro_stats_date("2026-12-09"));
        assert_eq!(legacy_cfg.pomodoro_history.len(), 1);
        assert_eq!(legacy_cfg.pomodoro_history[0].sessions, 3);
        assert_eq!(legacy_cfg.pomodoro_history[0].focus_minutes, 75);
    }

    #[test]
    fn test_polish_config_defaults_and_migration() {
        let legacy = r#"
lang = "vi"
scale = 1.0
"#;
        let parsed_legacy = Config::from_toml_str(legacy).expect("parse legacy config");
        assert_eq!(parsed_legacy.schema_version, CONFIG_SCHEMA_VERSION);
        assert!(!parsed_legacy.mute_all_sounds);
        assert!(!parsed_legacy.first_run_seen);

        let mut zero_schema = Config {
            schema_version: 0,
            mute_all_sounds: true,
            first_run_seen: true,
            ..Config::default()
        };
        zero_schema.sanitize();
        assert_eq!(zero_schema.schema_version, CONFIG_SCHEMA_VERSION);

        let serialized = zero_schema.to_toml_string().expect("serialize polish cfg");
        let roundtrip = Config::from_toml_str(&serialized).expect("roundtrip polish cfg");
        assert_eq!(roundtrip.schema_version, CONFIG_SCHEMA_VERSION);
        assert!(roundtrip.mute_all_sounds);
        assert!(roundtrip.first_run_seen);
    }

    #[test]
    fn record_pomodoro_focus_complete_does_not_mutate_turbo_kpm_threshold() {
        let mut cfg = Config {
            turbo_typing_kpm_threshold: 42,
            ..Config::default()
        };
        cfg.record_pomodoro_focus_complete("2026-12-13", 25);
        assert_eq!(cfg.turbo_typing_kpm_threshold, 42);
    }

    #[test]
    fn validate_custom_skin_name_enforces_rules_and_limits() {
        let existing = vec!["Sakura".to_string(), "Mint".to_string()];

        assert_eq!(
            validate_custom_skin_name("   ", &existing),
            Err(SkinNameError::Empty)
        );
        assert_eq!(
            validate_custom_skin_name("_template", &existing),
            Err(SkinNameError::StartsWithUnderscore)
        );
        assert_eq!(
            validate_custom_skin_name("../evil", &existing),
            Err(SkinNameError::PathTraversal)
        );
        for bad in [
            "a/b", "a\\b", "a:b", "a*b", "a?b", "a\"b", "a<b", "a>b", "a|b", "bad.",
        ] {
            assert_eq!(
                validate_custom_skin_name(bad, &existing),
                Err(SkinNameError::InvalidChars),
                "expected InvalidChars for {bad}"
            );
        }
        for dev in ["CON", "nul", "com1", "Lpt9.toml"] {
            assert_eq!(
                validate_custom_skin_name(dev, &existing),
                Err(SkinNameError::ReservedDeviceName),
                "expected ReservedDeviceName for {dev}"
            );
        }
        assert_eq!(
            validate_custom_skin_name("sakura", &existing),
            Err(SkinNameError::DuplicateName)
        );
        assert_eq!(
            validate_custom_skin_name("Calico", &existing),
            Err(SkinNameError::DuplicateName)
        );
        assert_eq!(
            validate_custom_skin_name(&"a".repeat(33), &existing),
            Err(SkinNameError::TooLong)
        );

        let full: Vec<String> = (0..MAX_CUSTOM_SKINS).map(|i| format!("skin_{i}")).collect();
        assert_eq!(
            validate_custom_skin_name("brand_new", &full),
            Err(SkinNameError::TooManySkins)
        );

        assert_eq!(
            validate_custom_skin_name("  mocha_cat  ", &existing),
            Ok("mocha_cat".to_string())
        );
    }

    #[test]
    fn custom_palette_rgb_array_and_toml_roundtrip() {
        let mut pal = palette_for_skin(SkinId::Orange, None);
        assert_eq!(pal.as_rgb_array()[1], [194, 96, 36]);
        assert_eq!(pal.as_rgb_array()[6], [142, 232, 128]);
        pal.set_color_at(0, [1, 2, 3]);
        pal.set_color_at(6, [4, 5, 6]);
        pal.set_color_at(99, [9, 9, 9]);
        let toml_str = pal.to_toml_string().expect("serialize palette");
        let parsed = CustomPalette::from_toml_str(&toml_str).expect("roundtrip palette");
        assert_eq!(parsed, pal);
        assert_eq!(
            palette_for_skin(SkinId::Black, Some(&parsed)).eye_bright,
            [4, 5, 6]
        );
    }

    #[test]
    fn frame_pack_manifest_and_config_backward_compat() {
        let old_toml = r#"
lang = "en"
skin = "calico"
"#;
        let cfg = Config::from_toml_str(old_toml).expect("parse v1.1.0 config");
        assert_eq!(cfg.active_frame_pack, None);

        let manifest = FramePackManifest {
            id: "my_pack".to_string(),
            name: "My Pack".to_string(),
            has_desk: true,
            has_roam: false,
            has_desk_away: true,
            desk_smooth: false,
            desk_accessories: vec![FramePackAccessory {
                id: "glasses".to_string(),
                name: "Glasses".to_string(),
                file: "acc_glasses.png".to_string(),
                enabled: true,
            }],
            roam_accessories: Vec::new(),
        };
        assert_eq!(manifest.desk_rows(), DESK_PACK_ROWS);
        assert_eq!(manifest.desk_cells(), DESK_PACK_CELLS);
        let toml_str = manifest.to_toml_string().expect("serialize manifest");
        let parsed =
            FramePackManifest::from_toml_str("my_pack".to_string(), &toml_str).expect("roundtrip");
        assert_eq!(parsed, manifest);

        let prompt_std = frame_pack_prompt_spec(Some(FramePackMode::Desk), false);
        assert!(prompt_std.contains("750x360"));
        assert!(!prompt_std.contains("15 HALF-BLINK"));
        let prompt_smooth = frame_pack_prompt_spec(Some(FramePackMode::Desk), true);
        assert!(prompt_smooth.contains("750x480"));
        assert!(prompt_smooth.contains("15 HALF-BLINK"));
        assert!(prompt_smooth.contains("19 MUSIC-MID"));
        let prompt_all = frame_pack_prompt_spec(None, true);
        assert!(prompt_all.contains("504x384"));
        assert!(prompt_all.contains("750x480"));

        let (id, name) = validate_and_slugify_pack_name("Mèo Mướp!", &[], &[]).expect("slugify");
        assert!(!id.is_empty());
        assert!(is_safe_single_segment(&id));
        assert_eq!(name, "Mèo Mướp!");
    }
}
