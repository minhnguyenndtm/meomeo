use std::env;
use std::fs;
use std::io::Write;
use std::path::PathBuf;

use meomeo_core::{load_custom_skins_from_dir, Config, CustomPalette, Lang};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::HWND;
use windows::Win32::Globalization::GetUserDefaultUILanguage;
use windows::Win32::System::Registry::{
    RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW, HKEY,
    HKEY_CURRENT_USER, KEY_READ, KEY_WRITE, REG_SZ,
};
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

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
    load_custom_skins_from_dir(&skins_dir())
}

pub fn open_skins_folder() {
    let dir = skins_dir();
    let _ = fs::create_dir_all(&dir);
    let mut wide: Vec<u16> = dir.to_string_lossy().encode_utf16().collect();
    wide.push(0);
    unsafe {
        let _ = ShellExecuteW(
            HWND::default(),
            w!("open"),
            PCWSTR(wide.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        );
    }
}

pub fn create_skin_template() -> std::io::Result<(PathBuf, bool)> {
    let dir = skins_dir();
    fs::create_dir_all(&dir)?;
    let path = dir.join("_template.toml");
    if path.exists() {
        return Ok((path, false));
    }
    let contents = r#"# MeoMeo Custom Skin Template
# 1. Rename this file from "_template.toml" to e.g. "sakura.toml"
#    (files starting with '_' are ignored so this template won't clutter menus).
# 2. Edit the [R, G, B] color values (0..=255) below.
# 3. Click "Reload skins" in MeoMeo Settings (or reopen the tray menu).

outline = [24, 16, 28]
fur_dark = [164, 96, 128]
fur_mid = [232, 162, 194]
fur_light = [252, 214, 232]
eye_dark = [32, 54, 96]
eye_mid = [74, 152, 224]
eye_bright = [156, 222, 255]
"#;
    fs::write(&path, contents)?;
    Ok((path, true))
}

pub fn local_date_yyyy_mm_dd() -> String {
    let st = unsafe { GetLocalTime() };
    format!("{:04}-{:02}-{:02}", st.wYear, st.wMonth, st.wDay)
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
    let Ok(text) = cfg.to_toml_string() else {
        return;
    };
    let tmp_path = path.with_extension("toml.tmp");
    let wrote = fs::File::create(&tmp_path).and_then(|mut f| {
        f.write_all(text.as_bytes())?;
        f.flush()
    });
    if wrote.is_err() {
        let _ = fs::remove_file(&tmp_path);
        return;
    }
    if fs::rename(&tmp_path, &path).is_err() {
        let _ = fs::copy(&tmp_path, &path);
        let _ = fs::remove_file(&tmp_path);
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
