use serde::{Deserialize, Serialize};

use crate::i18n::Lang;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum SkinId {
    #[default]
    Black,
    Orange,
    White,
    Grey,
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
        }
    }
}

impl Config {
    pub fn clamp(&mut self) {
        self.scale = self.scale.clamp(0.6, 1.5);
    }

    pub fn from_toml_str(s: &str) -> Result<Self, toml::de::Error> {
        let mut cfg: Self = toml::from_str(s)?;
        cfg.clamp();
        Ok(cfg)
    }

    pub fn to_toml_string(&self) -> Result<String, toml::ser::Error> {
        toml::to_string_pretty(self)
    }
}
