use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::i18n::Lang;

pub const MAX_CUSTOM_SKINS: usize = 16;
const MAX_CUSTOM_SKIN_BYTES: u64 = 32 * 1024;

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
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum DeskProp {
    #[default]
    None,
    CoffeeMug,
    MiniPlant,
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
pub enum DeskIdleMode {
    #[default]
    MusicThenDoze,
    MusicOnly,
    DozeOnly,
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
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScreenPos {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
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
    pub rgb_keyboard_pulse: bool,
    pub head_accessory: HeadAccessory,
    pub desk_prop: DeskProp,
    pub roam_zone: RoamZone,
    pub sync_system_audio: bool,
    pub pomodoro_focus_mins: u32,
    pub pomodoro_break_mins: u32,
    pub custom_skin: Option<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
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
            rgb_keyboard_pulse: true,
            head_accessory: HeadAccessory::None,
            desk_prop: DeskProp::None,
            roam_zone: RoamZone::FullScreen,
            sync_system_audio: false,
            pomodoro_focus_mins: 25,
            pomodoro_break_mins: 5,
            custom_skin: None,
        }
    }
}

impl Config {
    pub fn sanitize(&mut self) {
        if !self.scale.is_finite() {
            self.scale = 1.0;
        }
        self.scale = self.scale.clamp(0.6, 1.5);
        if !self.opacity.is_finite() {
            self.opacity = 1.0;
        }
        self.opacity = self.opacity.clamp(0.4, 1.0);
        self.idle_minutes = self.idle_minutes.min(1440);
        self.pomodoro_focus_mins = self.pomodoro_focus_mins.clamp(1, 120);
        self.pomodoro_break_mins = self.pomodoro_break_mins.clamp(1, 60);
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
        assert!(cfg.rgb_keyboard_pulse);
        assert!(!cfg.sync_system_audio);
        assert_eq!(cfg.pomodoro_focus_mins, 25);
        assert_eq!(cfg.pomodoro_break_mins, 5);
        assert!(cfg.custom_skin.is_none());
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
            custom_skin: Some("../secret".to_string()),
            ..Config::default()
        };
        cfg.sanitize();
        assert!((cfg.scale - 1.0).abs() < f32::EPSILON);
        assert!((cfg.opacity - 0.4).abs() < f32::EPSILON);
        assert_eq!(cfg.idle_minutes, 1440);
        assert_eq!(cfg.pomodoro_focus_mins, 1);
        assert_eq!(cfg.pomodoro_break_mins, 60);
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
        for i in 0..20 {
            fs::write(dir.join(format!("skin_{i:02}.toml")), valid_toml).expect("write skin");
        }

        let loaded = load_custom_skins_from_dir(&dir);
        assert_eq!(loaded.len(), MAX_CUSTOM_SKINS);
        assert_eq!(loaded[0].0, "skin_00");
        assert_eq!(loaded[15].0, "skin_15");

        let _ = fs::remove_dir_all(&dir);
    }
}
