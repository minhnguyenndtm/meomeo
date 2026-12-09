use std::env;
use std::fs;
use std::path::PathBuf;

use meomeo_core::{Config, CustomPalette, Lang};
use windows::core::{w, PCWSTR};
use windows::Win32::Globalization::GetUserDefaultUILanguage;
use windows::Win32::System::Registry::{
    RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW, HKEY,
    HKEY_CURRENT_USER, KEY_READ, KEY_WRITE, REG_SZ,
};

const RUN_SUBKEY: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const RUN_VALUE: PCWSTR = w!("MeoMeo");

pub fn app_data_dir() -> PathBuf {
    let base = env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| env::temp_dir().join("MeoMeo"));
    base.join("MeoMeo")
}

pub fn config_path() -> PathBuf {
    app_data_dir().join("config.toml")
}

pub fn crash_log_path() -> PathBuf {
    app_data_dir().join("crash.log")
}

pub fn skins_dir() -> PathBuf {
    app_data_dir().join("skins")
}

pub fn load_custom_skins() -> Vec<(String, CustomPalette)> {
    let dir = skins_dir();
    let Ok(entries) = fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for entry in entries.flatten() {
        if out.len() >= 16 {
            break;
        }
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("toml") {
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
    out
}

pub fn default_system_lang() -> Lang {
    let lang_id = unsafe { GetUserDefaultUILanguage() };
    if lang_id == 0x042A {
        Lang::Vi
    } else {
        Lang::En
    }
}

pub fn load_config() -> Config {
    let path = config_path();
    if let Ok(content) = fs::read_to_string(&path) {
        if let Ok(mut cfg) = Config::from_toml_str(&content) {
            cfg.launch_at_login = is_launch_at_login_enabled();
            return cfg;
        }
    }
    let mut cfg = Config {
        lang: default_system_lang(),
        ..Config::default()
    };
    cfg.launch_at_login = is_launch_at_login_enabled();
    cfg
}

pub fn save_config(cfg: &Config) {
    let path = config_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(text) = cfg.to_toml_string() {
        let _ = fs::write(&path, text);
    }
}

pub fn cleanup_old_exe() {
    if let Ok(exe) = env::current_exe() {
        let old = exe.with_extension("exe.old");
        if old.exists() {
            let _ = fs::remove_file(old);
        }
    }
}

pub fn is_launch_at_login_enabled() -> bool {
    unsafe {
        let mut hkey = HKEY::default();
        if RegOpenKeyExW(HKEY_CURRENT_USER, RUN_SUBKEY, 0, KEY_READ, &mut hkey).is_err() {
            return false;
        }
        let exists = RegQueryValueExW(hkey, RUN_VALUE, None, None, None, None).is_ok();
        let _ = RegCloseKey(hkey);
        exists
    }
}

pub fn set_launch_at_login(enabled: bool) -> bool {
    unsafe {
        let mut hkey = HKEY::default();
        if RegOpenKeyExW(HKEY_CURRENT_USER, RUN_SUBKEY, 0, KEY_WRITE, &mut hkey).is_err() {
            return false;
        }
        let ok = if enabled {
            if let Ok(exe) = env::current_exe() {
                let quoted = format!("\"{}\"", exe.display());
                let mut wide: Vec<u16> = quoted.encode_utf16().collect();
                wide.push(0);
                let bytes = std::slice::from_raw_parts(wide.as_ptr() as *const u8, wide.len() * 2);
                RegSetValueExW(hkey, RUN_VALUE, 0, REG_SZ, Some(bytes)).is_ok()
            } else {
                false
            }
        } else {
            RegDeleteValueW(hkey, RUN_VALUE).is_ok()
        };
        let _ = RegCloseKey(hkey);
        ok
    }
}
