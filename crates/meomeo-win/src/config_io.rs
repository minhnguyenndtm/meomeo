use std::env;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use meomeo_core::{load_custom_skins_from_dir, Config, CustomPalette, Lang};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::HWND;
use windows::Win32::Globalization::GetUserDefaultUILanguage;
use windows::Win32::Storage::FileSystem::{
    MoveFileExW, MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH,
};
use windows::Win32::System::Registry::{
    RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW, HKEY,
    HKEY_CURRENT_USER, KEY_READ, KEY_WRITE, REG_EXPAND_SZ, REG_SZ, REG_VALUE_TYPE,
};
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

const RUN_SUBKEY: PCWSTR = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const RUN_VALUE: PCWSTR = w!("MeoMeo");

#[derive(Debug, Clone)]
pub struct DataPaths {
    pub config_path: PathBuf,
    pub skins_dir: PathBuf,
    pub crash_log_path: PathBuf,
    pub is_portable: bool,
    pub launched_with_portable_flag: bool,
    pub portable_fallback_used: bool,
}

static DATA_PATHS: OnceLock<DataPaths> = OnceLock::new();

fn default_appdata_dir_with(appdata: Option<PathBuf>, temp: PathBuf) -> PathBuf {
    appdata.unwrap_or(temp).join("MeoMeo")
}

fn default_appdata_dir() -> PathBuf {
    default_appdata_dir_with(env::var_os("APPDATA").map(PathBuf::from), env::temp_dir())
}

fn is_dir_writable(dir: &Path) -> bool {
    let probe = dir.join(".meomeo_write_test.tmp");
    let Ok(mut f) = fs::File::create(&probe) else {
        return false;
    };
    let ok = f.write_all(b"ok").is_ok();
    drop(f);
    let _ = fs::remove_file(&probe);
    ok
}

pub(crate) fn resolve_data_paths_with(
    has_cli_flag: bool,
    has_marker_file: bool,
    exe_dir_writable: bool,
    exe_dir: Option<PathBuf>,
    appdata_dir: PathBuf,
) -> DataPaths {
    let wants_portable = has_cli_flag || has_marker_file;
    let (data_dir, is_portable, portable_fallback_used) = if wants_portable {
        if let Some(dir) = exe_dir.filter(|_| exe_dir_writable) {
            (dir, true, false)
        } else {
            (appdata_dir, false, true)
        }
    } else {
        (appdata_dir, false, false)
    };

    DataPaths {
        config_path: data_dir.join("config.toml"),
        skins_dir: data_dir.join("skins"),
        crash_log_path: data_dir.join("crash.log"),
        is_portable,
        launched_with_portable_flag: has_cli_flag,
        portable_fallback_used,
    }
}

fn resolve_data_paths() -> DataPaths {
    let has_cli_flag = env::args().any(|a| a == "--portable");
    let exe_dir = env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf));
    let has_marker_file = exe_dir
        .as_ref()
        .is_some_and(|d| d.join("meomeo.portable").is_file());
    let exe_dir_writable = if has_cli_flag || has_marker_file {
        exe_dir.as_deref().is_some_and(is_dir_writable)
    } else {
        false
    };
    resolve_data_paths_with(
        has_cli_flag,
        has_marker_file,
        exe_dir_writable,
        exe_dir,
        default_appdata_dir(),
    )
}

pub fn init_data_paths() -> &'static DataPaths {
    DATA_PATHS.get_or_init(resolve_data_paths)
}

pub fn data_paths() -> &'static DataPaths {
    DATA_PATHS.get_or_init(resolve_data_paths)
}

pub fn config_path() -> PathBuf {
    data_paths().config_path.clone()
}

pub fn crash_log_path() -> PathBuf {
    data_paths().crash_log_path.clone()
}

pub fn skins_dir() -> PathBuf {
    data_paths().skins_dir.clone()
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

pub fn local_date_and_hour() -> (String, u8) {
    let st = unsafe { GetLocalTime() };
    (
        format!("{:04}-{:02}-{:02}", st.wYear, st.wMonth, st.wDay),
        (st.wHour as u8).min(23),
    )
}

pub fn default_system_lang() -> Lang {
    let lang_id = unsafe { GetUserDefaultUILanguage() };
    if lang_id == 0x042A {
        Lang::Vi
    } else {
        Lang::En
    }
}

#[derive(Debug, Clone)]
pub struct LoadedConfig {
    pub cfg: Config,
    pub is_first_run: bool,
    pub recovered_from_backup: bool,
}

pub(crate) fn backup_path_for(path: &Path) -> PathBuf {
    path.with_extension("toml.bak")
}

pub(crate) fn load_config_from_path(path: &Path, default_lang: Lang) -> LoadedConfig {
    if let Ok(content) = fs::read_to_string(path) {
        if let Ok(mut cfg) = Config::from_toml_str(&content) {
            if !content.contains("first_run_seen") {
                cfg.first_run_seen = true;
            }
            return LoadedConfig {
                is_first_run: !cfg.first_run_seen,
                cfg,
                recovered_from_backup: false,
            };
        }
    }

    let bak_path = backup_path_for(path);
    if let Ok(bak_content) = fs::read_to_string(&bak_path) {
        if let Ok(mut cfg) = Config::from_toml_str(&bak_content) {
            cfg.first_run_seen = true;
            save_config_to_path(&cfg, path);
            return LoadedConfig {
                cfg,
                is_first_run: false,
                recovered_from_backup: true,
            };
        }
    }

    let existed = path.exists() || bak_path.exists();
    let cfg = Config {
        lang: default_lang,
        first_run_seen: existed,
        ..Config::default()
    };
    LoadedConfig {
        cfg,
        is_first_run: !existed,
        recovered_from_backup: false,
    }
}

pub fn load_config_with_status() -> LoadedConfig {
    let mut loaded = load_config_from_path(&config_path(), default_system_lang());
    loaded.cfg.launch_at_login = is_launch_at_login_enabled();
    loaded
}

pub fn save_config(cfg: &Config) -> bool {
    let path = config_path();
    let ok = save_config_to_path(cfg, &path);
    if !ok {
        eprintln!("meomeo: failed to save config at {}", path.display());
    }
    ok
}

fn write_verified_temp(path: &Path, contents: &str) -> std::io::Result<()> {
    let mut file = fs::File::create(path)?;
    file.write_all(contents.as_bytes())?;
    file.flush()?;
    file.sync_all()
}

fn to_wide_path(p: &Path) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    let mut w: Vec<u16> = p.as_os_str().encode_wide().collect();
    w.push(0);
    w
}

fn replace_file_atomic(src: &Path, dst: &Path) -> bool {
    let src_w = to_wide_path(src);
    let dst_w = to_wide_path(dst);
    for attempt in 0..3 {
        let moved = unsafe {
            MoveFileExW(
                PCWSTR(src_w.as_ptr()),
                PCWSTR(dst_w.as_ptr()),
                MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
            )
        };
        if moved.is_ok() {
            return true;
        }
        if attempt < 2 {
            std::thread::sleep(std::time::Duration::from_millis(15));
        }
    }
    if fs::rename(src, dst).is_ok() {
        return true;
    }
    let copied = fs::copy(src, dst).is_ok();
    let _ = fs::remove_file(src);
    copied
}

pub(crate) fn save_config_to_path(cfg: &Config, path: &Path) -> bool {
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let Ok(text) = cfg.to_toml_string() else {
        return false;
    };
    if Config::from_toml_str(&text).is_err() {
        return false;
    }

    let tmp_path = path.with_extension("toml.tmp");
    if write_verified_temp(&tmp_path, &text).is_err() {
        let _ = fs::remove_file(&tmp_path);
        return false;
    }

    if path.is_file() {
        if let Ok(old_text) = fs::read_to_string(path) {
            if Config::from_toml_str(&old_text).is_ok() {
                let bak_path = backup_path_for(path);
                let bak_tmp = path.with_extension("toml.bak.tmp");
                if write_verified_temp(&bak_tmp, &old_text).is_ok() {
                    let _ = replace_file_atomic(&bak_tmp, &bak_path);
                } else {
                    let _ = fs::remove_file(&bak_tmp);
                }
            }
        }
    }

    replace_file_atomic(&tmp_path, path)
}

pub fn cleanup_old_exe() {
    if let Ok(exe) = env::current_exe() {
        let old = exe.with_extension("exe.old");
        if old.exists() {
            let _ = fs::remove_file(old);
        }
    }
}

pub(crate) fn extract_exe_from_run_cmd(raw: &str) -> &str {
    let s = raw.trim();
    if let Some(rest) = s.strip_prefix('"') {
        return rest.split('"').next().unwrap_or("").trim();
    }
    if let Some(idx) = s.to_ascii_lowercase().find(".exe") {
        let end = idx + 4;
        if s.len() == end || s[end..].starts_with(char::is_whitespace) {
            return &s[..end];
        }
    }
    s
}

pub(crate) fn run_value_matches_exe(reg_value: &str, current_exe: &Path) -> bool {
    let reg_exe = extract_exe_from_run_cmd(reg_value);
    if reg_exe.is_empty() {
        return false;
    }
    let cur = current_exe.to_string_lossy();
    reg_exe.eq_ignore_ascii_case(&cur)
}

pub fn is_launch_at_login_enabled() -> bool {
    let Ok(cur_exe) = env::current_exe() else {
        return false;
    };
    unsafe {
        let mut hkey = HKEY::default();
        if RegOpenKeyExW(HKEY_CURRENT_USER, RUN_SUBKEY, 0, KEY_READ, &mut hkey).is_err() {
            return false;
        }
        let mut byte_len = 0u32;
        let mut val_type = REG_VALUE_TYPE::default();
        let query_ok = RegQueryValueExW(
            hkey,
            RUN_VALUE,
            None,
            Some(&mut val_type),
            None,
            Some(&mut byte_len),
        )
        .is_ok();
        let matched = if query_ok
            && (val_type == REG_SZ || val_type == REG_EXPAND_SZ)
            && (2..=8192).contains(&byte_len)
        {
            let mut buf = vec![0u8; byte_len as usize];
            if RegQueryValueExW(
                hkey,
                RUN_VALUE,
                None,
                Some(&mut val_type),
                Some(buf.as_mut_ptr()),
                Some(&mut byte_len),
            )
            .is_ok()
            {
                let wide: Vec<u16> = buf[..byte_len as usize]
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .map(|&c| u16::from_le_bytes(c))
                    .take_while(|&u| u != 0)
                    .collect();
                let val_str = String::from_utf16_lossy(&wide);
                run_value_matches_exe(&val_str, &cur_exe)
            } else {
                false
            }
        } else {
            false
        };
        let _ = RegCloseKey(hkey);
        matched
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
                let cmd_line = if data_paths().launched_with_portable_flag {
                    format!("\"{}\" --portable", exe.display())
                } else {
                    format!("\"{}\"", exe.display())
                };
                let mut wide: Vec<u16> = cmd_line.encode_utf16().collect();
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

#[cfg(test)]
mod tests {
    use super::*;
    use meomeo_core::{KeyboardTheme, RgbLedMode};

    #[test]
    fn test_data_paths_precedence_order() {
        let exe_dir = PathBuf::from(r"C:\Portable\MeoMeo");
        let appdata = PathBuf::from(r"C:\Users\Test\AppData\Roaming\MeoMeo");

        // 1. Default -> AppData
        let p_default =
            resolve_data_paths_with(false, false, true, Some(exe_dir.clone()), appdata.clone());
        assert!(!p_default.is_portable);
        assert!(!p_default.launched_with_portable_flag);
        assert!(!p_default.portable_fallback_used);
        assert_eq!(p_default.config_path, appdata.join("config.toml"));

        // 2. Marker file -> Portable
        let p_marker =
            resolve_data_paths_with(false, true, true, Some(exe_dir.clone()), appdata.clone());
        assert!(p_marker.is_portable);
        assert!(!p_marker.launched_with_portable_flag);
        assert!(!p_marker.portable_fallback_used);
        assert_eq!(p_marker.config_path, exe_dir.join("config.toml"));

        // 3. CLI flag -> Portable with flag
        let p_cli =
            resolve_data_paths_with(true, false, true, Some(exe_dir.clone()), appdata.clone());
        assert!(p_cli.is_portable);
        assert!(p_cli.launched_with_portable_flag);
        assert!(!p_cli.portable_fallback_used);
        assert_eq!(p_cli.config_path, exe_dir.join("config.toml"));

        // 4. Unwritable exe_dir -> fallback to AppData with flag
        let p_ro = resolve_data_paths_with(false, true, false, Some(exe_dir), appdata.clone());
        assert!(!p_ro.is_portable);
        assert!(p_ro.portable_fallback_used);
        assert_eq!(p_ro.config_path, appdata.join("config.toml"));
    }

    #[test]
    fn test_portable_atomic_config_save_and_reload() {
        let uniq = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(1);
        let dir = std::env::temp_dir().join(format!("meomeo_portable_cfg_{uniq}"));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp portable dir");

        let paths = resolve_data_paths_with(
            false,
            true,
            true,
            Some(dir.clone()),
            PathBuf::from(r"C:\Unused"),
        );
        fs::create_dir_all(&paths.skins_dir).expect("create skins dir");
        assert!(paths.skins_dir.is_dir());

        let cfg = Config {
            keyboard_theme: KeyboardTheme::Pastel,
            rgb_led_mode: RgbLedMode::ReactiveFlash,
            desk_flip_horizontal: true,
            ..Config::default()
        };
        save_config_to_path(&cfg, &paths.config_path);
        assert!(paths.config_path.is_file());
        assert!(!paths.config_path.with_extension("toml.tmp").exists());

        let raw = fs::read_to_string(&paths.config_path).expect("read saved config");
        let reloaded = Config::from_toml_str(&raw).expect("reload saved config");
        assert_eq!(reloaded.keyboard_theme, KeyboardTheme::Pastel);
        assert_eq!(reloaded.rgb_led_mode, RgbLedMode::ReactiveFlash);
        assert!(reloaded.desk_flip_horizontal);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_config_backup_and_recovery_from_corrupt_primary() {
        let uniq = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(1);
        let dir = std::env::temp_dir().join(format!("meomeo_bak_recover_{uniq}"));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp dir");
        let path = dir.join("config.toml");

        let v1 = Config {
            skin: meomeo_core::SkinId::Orange,
            mute_all_sounds: true,
            first_run_seen: true,
            ..Config::default()
        };
        assert!(save_config_to_path(&v1, &path));

        let v2 = Config {
            skin: meomeo_core::SkinId::Calico,
            mute_all_sounds: false,
            first_run_seen: true,
            ..Config::default()
        };
        assert!(save_config_to_path(&v2, &path));
        assert!(backup_path_for(&path).is_file());

        // Corrupt primary file
        fs::write(&path, "not valid toml = [[[").expect("corrupt primary");

        let loaded = load_config_from_path(&path, Lang::En);
        assert!(loaded.recovered_from_backup);
        assert!(!loaded.is_first_run);
        assert_eq!(loaded.cfg.skin, meomeo_core::SkinId::Orange);
        assert!(loaded.cfg.mute_all_sounds);

        // Primary should now be repaired
        let repaired_raw = fs::read_to_string(&path).expect("read repaired primary");
        let repaired = Config::from_toml_str(&repaired_raw).expect("parse repaired primary");
        assert_eq!(repaired.skin, meomeo_core::SkinId::Orange);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_corrupt_primary_does_not_clobber_healthy_backup() {
        let uniq = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(2);
        let dir = std::env::temp_dir().join(format!("meomeo_bak_noclobber_{uniq}"));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp dir");
        let path = dir.join("config.toml");
        let bak_path = backup_path_for(&path);

        let v1 = Config {
            skin: meomeo_core::SkinId::Tuxedo,
            first_run_seen: true,
            ..Config::default()
        };
        assert!(save_config_to_path(&v1, &path));
        let v2 = Config {
            skin: meomeo_core::SkinId::Siamese,
            first_run_seen: true,
            ..Config::default()
        };
        assert!(save_config_to_path(&v2, &path));

        // Corrupt primary while healthy backup (v1) exists
        fs::write(&path, "corrupted = ===").expect("corrupt primary");

        let v3 = Config {
            skin: meomeo_core::SkinId::White,
            first_run_seen: true,
            ..Config::default()
        };
        assert!(save_config_to_path(&v3, &path));

        let bak_raw = fs::read_to_string(&bak_path).expect("read backup");
        let bak_cfg = Config::from_toml_str(&bak_raw).expect("backup must stay valid TOML");
        assert_eq!(bak_cfg.skin, meomeo_core::SkinId::Tuxedo);

        let cur_raw = fs::read_to_string(&path).expect("read primary");
        let cur_cfg = Config::from_toml_str(&cur_raw).expect("primary must have v3");
        assert_eq!(cur_cfg.skin, meomeo_core::SkinId::White);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn test_first_run_vs_legacy_upgrade() {
        let uniq = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(3);
        let dir = std::env::temp_dir().join(format!("meomeo_first_run_{uniq}"));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp dir");
        let path = dir.join("config.toml");

        let fresh = load_config_from_path(&path, Lang::En);
        assert!(fresh.is_first_run);
        assert!(!fresh.recovered_from_backup);
        assert_eq!(fresh.cfg.lang, Lang::En);

        fs::write(&path, "lang = \"vi\"\nscale = 1.0\n").expect("write legacy");
        let upgraded = load_config_from_path(&path, Lang::En);
        assert!(!upgraded.is_first_run);
        assert!(upgraded.cfg.first_run_seen);
        assert_eq!(upgraded.cfg.lang, Lang::Vi);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn default_appdata_fallback_does_not_double_meomeo_dir() {
        let temp = PathBuf::from(r"C:\Temp");
        assert_eq!(
            default_appdata_dir_with(None, temp),
            PathBuf::from(r"C:\Temp\MeoMeo")
        );
        assert_eq!(
            default_appdata_dir_with(
                Some(PathBuf::from(r"C:\Users\Test\AppData\Roaming")),
                PathBuf::from(r"C:\Temp"),
            ),
            PathBuf::from(r"C:\Users\Test\AppData\Roaming\MeoMeo")
        );
    }

    #[test]
    fn launch_at_login_matches_only_current_exe_path() {
        let cur = Path::new(r"C:\Tools\MeoMeo\meomeo.exe");
        assert!(run_value_matches_exe(
            r#""C:\Tools\MeoMeo\meomeo.exe" --portable"#,
            cur
        ));
        assert!(run_value_matches_exe(r#"c:\tools\meomeo\meomeo.exe"#, cur));
        assert!(!run_value_matches_exe(
            r#""D:\Other\meomeo.exe" --portable"#,
            cur
        ));
        assert!(!run_value_matches_exe("", cur));
    }
}
