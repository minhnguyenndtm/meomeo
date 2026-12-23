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
Art style: <e.g. crisp 2D pixel art (1x native, Nearest-Neighbor, no anti-aliasing) or clean chibi illustration>
Cross-sheet consistency lock: Keep the EXACT same color palette, outline thickness, and head-to-body proportions across both Desk and Roam sheets.
Native resolution (1x): Desk 5x3 = 750x360 px (Smooth 5x4 = 750x480 px, cell 150x120 px); Roam 6x4 = 504x384 px (cell 84x96 px). Exact 2x/4x sheets (<= 4096x4096 px) preserve source resolution and downscale smoothly when displayed smaller; 1x keeps Nearest-Neighbor.
";

const PROMPT_AI_RULES: &str = "\
[MANDATORY AI & RENDERING RULES]
- NO text, NO numbers, NO cell labels, NO borders/frames, NO grid lines in final image.
- NO fake checkerboard pattern (use a real transparent background or a solid flat chroma backdrop).
- Lighting & outlines: flat top-down studio lighting, crisp hard outline, NO colored rim light, NO ambient color bounce.
- Do NOT draw key popups, KPM text, detached bubbles (heart/Zzz/music notes), or Pomodoro bar — the app overlays those automatically.";

const PROMPT_AI_WORKFLOW_AND_CHROMA: &str = "\
[AI GENERATION WORKFLOW (CHUNKED)]
- Step 1: Generate a single clean 00 IDLE reference frame first to lock face, palette, outline, and proportions.
- Step 2: Generate remaining poses in small 3x2 or 2x2 clusters using 00 IDLE as image reference (avoid generating 15–24 cells at once to prevent cell collapse).
- Step 3: Crop each sprite tightly, re-center X, align ground anchor Y (keeping DRAG/JUMP exceptions), then pack onto the final grid.

[CHROMA KEY BACKDROP GUIDE]
- Default solid flat backdrop: pure green #00FF00 (switch to #FF00FF magenta or #0000FF blue if the character contains green).
- Keep the backdrop completely flat and unshaded — NO gradients, NO cast shadows, NO floor reflections.
- After keying, run a 1 px defringe/erode pass to remove color spill and faint ghost alpha.";

fn desk_prompt_section(desk_smooth: bool) -> String {
    let (header_tag, rows, total_cells, sheet_h, smooth_note, smooth_cells) = if desk_smooth {
        (
            "5x4 SMOOTH MODE",
            4,
            20,
            480,
            "- IMPORTANT: Draw ALL 5 intermediate cells 15..19! Leaving any cell 15..19 blank makes that transition snap or stutter unevenly.\n",
            "\n  Row 3 (15..19 — Smooth intermediate frames, ALL REQUIRED in 5x4):\n\
  15 HALF-BLINK: Eyes half-closed transitioning into/out of blink, both paws raised.\n\
  16 L-MID: Left paw hovering halfway down toward keys, right paw raised.\n\
  17 R-MID: Right paw hovering halfway down toward keys, left paw raised.\n\
  18 BOTH-MID: Both paws hovering halfway above keyboard.\n\
  19 MUSIC-MID: Upright/center music pose between MUSIC-L and MUSIC-R, desk & keyboard locked.",
        )
    } else {
        ("5x3 GRID", 3, 15, 360, "", "")
    };
    format!(
        "\
[DESK SPRITE SHEET — {header_tag} = {total_cells} CELLS]
- Sheet size: 750x{sheet_h} px PNG, strictly divided into {cols} columns x {rows} rows (each cell = 150x120 px, transparent background, NO grid lines in final image).
- Full-scene rule & proportions: Draw the character + desk + keyboard TOGETHER cleanly in every Desk cell — NEVER draw an extra floating keyboard or desk on top of the character.
- Alignment per 150x120 cell: Character centered around X=75, head/upper body above Y=68, desk surface & horizontal keyboard anchored across the lower half (around Y=68..112) in the EXACT SAME pixel position in every cell for zero jitter. Leave ~20 px headroom at top for HUD/bubbles; keep every pose strictly inside each cell, zero clipping.
- Paws direction: Viewer-left paw rests above/strikes left side of keyboard; viewer-right paw rests above/strikes right side of keyboard. Keep front-facing view unless specified below.
{smooth_note}- Cells (left-to-right, top-to-bottom):
  Row 0 (00..04):
  00 IDLE: Neutral alert eyes open, BOTH paws raised above keyboard.
  01 BLINK: Eyes closed, BOTH paws raised above keyboard.
  02 L-PAW: Left paw pressing down on left keys, right paw raised.
  03 R-PAW: Right paw pressing down on right keys, left paw raised.
  04 BOTH: BOTH paws pressing down on keyboard together.
  Row 1 (05..09):
  05 MUSIC-L: Wearing headphones/vibing, head tilted/bobbing slightly LEFT, paws raised/relaxed; desk & keyboard LOCKED in exact same position as 00 IDLE.
  06 MUSIC-R: Wearing headphones/vibing, head tilted/bobbing slightly RIGHT, paws raised/relaxed; desk & keyboard LOCKED in exact same position as 00 IDLE.
  07 DOZE: Sleepy/dozing head slumped lightly, eyes closed, paws resting/raised softly.
  08 HUNT-L: Alert curious/hunting expression looking/leaning toward LEFT, both paws raised/tensed above keyboard.
  09 HUNT-R: Alert curious/hunting expression looking/leaning toward RIGHT, both paws raised/tensed above keyboard.
  Row 2 (10..14):
  10 PET: Happy ^ ^ squinting eyes + rosy cheeks (being petted), paws raised.
  11 STRETCH: Morning stretch, arms/paws stretched upward cleanly with happy expression — strictly inside each cell, zero clipping at top edge.
  12 YAWN: Wide yawn pose, mouth open, eyes squinted.
  13 TURBO: Intense focused eyes + energetic typing motion (small local speed-lines/sweat drop attached near character allowed; NO detached speech bubbles, KPM text, or HUD).
  14 AWAY (Optional): Empty desk + keyboard ONLY, NO character (shown when pet leaves desk to roam; leave cell 14 completely transparent to auto-hide the desk window instead).{smooth_cells}",
        cols = DESK_PACK_COLS
    )
}

fn roam_prompt_section() -> &'static str {
    "\
[ROAM SPRITE SHEET — 6x4 GRID = 24 CELLS]
- Sheet size: 504x384 px PNG, strictly divided into 6 columns x 4 rows (each cell = 84x96 px, transparent background, NO grid lines in final image).
- Orientation & mirror safety: ALL 24 frames MUST face RIGHT (viewer's right) — the app mirrors horizontally when walking left. Use flat top-down studio lighting and avoid strong asymmetric markings/text so mirroring looks natural.
- Grounding rule & physics exceptions: Keep horizontally centered around X=42 with strictly inside each cell, zero clipping. Anchor feet/bottom near Y=84 ONLY for grounded frames (00..15, 18, 20, 21..23). Exceptions: 19 JUMP1 is mid-air (feet lifted clearly above Y=84); 16..17 DRAG0..DRAG1 are dangling picked-up poses (NOT standing on Y=84).
- IMPORTANT: Do NOT draw a desk or keyboard in any Roam cell.
- Cells (left-to-right, top-to-bottom):
  00..05 WALK0..WALK5 (6-frame loop facing right):
    Biped 3-3 cycle: Left contact -> Down -> Passing -> Right contact -> Down -> Passing.
    Quadruped diagonal-pair cycle: Pair-A extended -> Push down -> Passing gathered -> Pair-B extended -> Push down -> Passing gathered.
  06..09 GROOM0..GROOM3 (4-frame sitting groom cycle facing right):
    06 raise paw -> 07 lick paw -> 08 wipe face/ear -> 09 lower paw back to sit.
  10..11 SIT0..SIT1: 2-frame sitting idle (subtle breathing/tail/ear motion, bottom near Y=84).
  12..13 LOAF0..LOAF1: 2-frame loaf/lying relaxed pose (bottom near Y=84).
  14..15 SLEEP0..SLEEP1: 2-frame curled up sleeping pose (eyes closed, bottom near Y=84).
  16..17 DRAG0..DRAG1: 2-frame dangling/picked-up pose held by cursor (legs hanging freely, subtle sway; keep scruff area steadily near X=42, Y=20 ± 4 px for consistent motion — note: the app auto-snaps the cursor to this scruff point on drag start).
  18..20 JUMP0..JUMP2: 3-frame jump arc (18 takeoff crouch on Y=84, 19 mid-air lifted above Y=84, 20 landing compress on Y=84).
  21..23 POUNCE0..POUNCE2: 3-frame right-facing pounce (21 low crouch coil -> 22 forward lunge right -> 23 landing pounce impact on Y=84)."
}

fn app_notes_section(mode: Option<FramePackMode>, desk_smooth: bool) -> String {
    let smooth_tip = if mode != Some(FramePackMode::Roam) && !desk_smooth {
        "- Smooth 5x4 Tip: Enable 'Smooth 5x4' in Settings to unlock Row 3 (cells 15..19: half-blink, mid-air paws, music-mid).\n"
    } else {
        ""
    };
    format!(
        "\
=== APP NOTES (DO NOT PASTE TO AI) ===
{smooth_tip}- Custom Accessories: Optional overlay PNG matching 1 single cell (150x120 Desk / 84x96 Roam) or the full sheet grid. Leave character areas transparent.
- PNG requirements: standard .png (RGBA/RGB with alpha background), max file size 8 MiB, max dimensions 4096x4096 px (<= 16,777,216 pixels).
- Current loader behavior: exact 2x/4x sheets (within 4096x4096 px, 16,777,216 px, 8 MiB) preserve source resolution and downscale smoothly when displayed smaller while 1x keeps Nearest-Neighbor; leave cell 14 AWAY completely clean (alpha 0) to trigger desk auto-hide during Roam."
    )
}

/// Generates a standardized technical English art prompt & spec for AI generators or artists.
pub fn frame_pack_prompt_spec(mode: Option<FramePackMode>, desk_smooth: bool) -> String {
    let notes = app_notes_section(mode, desk_smooth);
    match mode {
        Some(FramePackMode::Desk) => format!(
            "{PROMPT_HEADER}\n{PROMPT_AI_RULES}\n\n{}\n\n{PROMPT_AI_WORKFLOW_AND_CHROMA}\n\n{notes}",
            desk_prompt_section(desk_smooth)
        ),
        Some(FramePackMode::Roam) => format!(
            "{PROMPT_HEADER}\n{PROMPT_AI_RULES}\n\n{}\n\n{PROMPT_AI_WORKFLOW_AND_CHROMA}\n\n{notes}",
            roam_prompt_section()
        ),
        None => format!(
            "{PROMPT_HEADER}\n{PROMPT_AI_RULES}\n\n{}\n\n{}\n\n{PROMPT_AI_WORKFLOW_AND_CHROMA}\n\n{notes}",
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
#[path = "../tests/unit/config.rs"]
mod tests;
