use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::i18n::Lang;
use crate::pomodoro::parse_ymd_to_days;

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

fn default_true() -> bool {
    true
}

fn default_turbo_kpm_threshold() -> u32 {
    200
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
            roam_window_perching: true,
            petting_enabled: true,
            petting_sound_enabled: false,
            turbo_typing_enabled: true,
            turbo_typing_kpm_threshold: 200,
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
        if self.sync_system_audio && self.audio_sync_mode == AudioSyncMode::Off {
            self.audio_sync_mode = AudioSyncMode::AnyAudio;
        }
        self.sync_system_audio = false;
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

    pub fn sync_pomodoro_stats_date(&mut self, today: &str) -> bool {
        let mut changed = false;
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
        self.turbo_typing_kpm_threshold = self.turbo_typing_kpm_threshold.clamp(100, 500);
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
        assert!(cfg.rgb_keyboard_pulse);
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
}
