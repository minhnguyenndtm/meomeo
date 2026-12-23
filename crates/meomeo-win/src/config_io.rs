use std::env;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use meomeo_core::{
    is_safe_single_segment, load_custom_skins_from_dir, validate_and_slugify_pack_name,
    validate_custom_skin_name, Config, CustomPalette, FramePackAccessory, FramePackManifest,
    FramePackMode, Lang, DESK_PACK_AWAY_CELL, DESK_PACK_CELLS, DESK_PACK_COLS, DESK_PACK_ROWS,
    DESK_PACK_SMOOTH_CELLS, DESK_PACK_SMOOTH_ROWS, MAX_FRAME_PACKS, MAX_PACK_ACCESSORIES,
    ROAM_PACK_CELLS, ROAM_PACK_COLS, ROAM_PACK_ROWS,
};
use meomeo_render::sprites::{DESK_CELL_H, DESK_CELL_W, ROAM_CELL_H, ROAM_CELL_W};
use meomeo_render::{
    cell_has_visible_pixels, compose_cells_into_sheet, cut_sheet_into_cells,
    decode_and_normalize_png, decode_png_rgba, decode_png_rgba_typed, detect_pack_source_scale,
    encode_rgba_png, premultiply_layer, scale_rgba_nearest, FramePackImportError, LoadedFrameLayer,
    LoadedFramePack, MAX_FRAME_PNG_BYTES,
};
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

pub fn save_custom_skin(
    paths: &DataPaths,
    name: &str,
    palette: &CustomPalette,
) -> Result<PathBuf, String> {
    let existing: Vec<String> = load_custom_skins_from_dir(&paths.skins_dir)
        .into_iter()
        .map(|(n, _)| n)
        .collect();
    let clean = validate_custom_skin_name(name, &existing)
        .map_err(|e| format!("invalid custom skin name: {e:?}"))?;

    fs::create_dir_all(&paths.skins_dir).map_err(|e| format!("create skins dir: {e}"))?;
    let target = paths.skins_dir.join(format!("{clean}.toml"));
    if target.parent() != Some(paths.skins_dir.as_path()) {
        return Err("target path escapes skins directory".to_string());
    }

    let text = palette
        .to_toml_string()
        .map_err(|e| format!("serialize palette: {e}"))?;
    CustomPalette::from_toml_str(&text).map_err(|e| format!("verify palette roundtrip: {e}"))?;

    let tmp_path = paths.skins_dir.join(format!("_{clean}.toml.tmp"));
    if let Err(e) = write_verified_temp(&tmp_path, &text) {
        let _ = fs::remove_file(&tmp_path);
        return Err(format!("write temp skin file: {e}"));
    }
    if !replace_file_atomic(&tmp_path, &target) {
        let _ = fs::remove_file(&tmp_path);
        return Err("atomic replace failed".to_string());
    }
    Ok(target)
}

pub fn delete_custom_skin(paths: &DataPaths, name: &str) -> Result<(), String> {
    let clean = name.trim();
    if clean.is_empty()
        || clean.starts_with('_')
        || clean.contains("..")
        || clean.ends_with('.')
        || clean.chars().any(|c| {
            matches!(c, '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|') || c.is_control()
        })
    {
        return Err("invalid skin name".to_string());
    }
    let file_name = format!("{clean}.toml");
    let target = paths.skins_dir.join(&file_name);
    if target.parent() != Some(paths.skins_dir.as_path())
        || target.file_name().and_then(|s| s.to_str()) != Some(file_name.as_str())
    {
        return Err("target path escapes skins directory".to_string());
    }
    if let (Ok(canon_dir), Ok(canon_target)) = (
        fs::canonicalize(&paths.skins_dir),
        fs::canonicalize(&target),
    ) {
        if !canon_target.starts_with(&canon_dir) {
            return Err("canonical target escapes skins directory".to_string());
        }
    }
    if !target.is_file() {
        return Err("custom skin file not found".to_string());
    }
    fs::remove_file(&target).map_err(|e| format!("remove skin file: {e}"))
}

pub fn frame_packs_dir(paths: &DataPaths) -> PathBuf {
    paths.skins_dir.join("packs")
}

fn pack_dir_safe(paths: &DataPaths, pack_id: &str) -> Result<PathBuf, String> {
    if !is_safe_single_segment(pack_id) {
        return Err("invalid frame pack id".to_string());
    }
    let root = frame_packs_dir(paths);
    let dir = root.join(pack_id);
    if dir.parent() != Some(root.as_path()) {
        return Err("frame pack path escapes packs directory".to_string());
    }
    Ok(dir)
}

fn write_bytes_verified_temp(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut file = fs::File::create(path)?;
    file.write_all(bytes)?;
    file.flush()?;
    file.sync_all()
}

fn write_bytes_atomic(dst: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("create parent dir: {e}"))?;
    }
    let tmp = dst.with_extension("tmp");
    if let Err(e) = write_bytes_verified_temp(&tmp, bytes) {
        let _ = fs::remove_file(&tmp);
        return Err(format!("write temp file: {e}"));
    }
    if !replace_file_atomic(&tmp, dst) {
        let _ = fs::remove_file(&tmp);
        return Err("atomic file replace failed".to_string());
    }
    Ok(())
}

fn save_pack_manifest(dir: &Path, manifest: &FramePackManifest) -> Result<(), String> {
    let text = manifest
        .to_toml_string()
        .map_err(|e| format!("serialize pack.toml: {e}"))?;
    FramePackManifest::from_toml_str(manifest.id.clone(), &text)
        .map_err(|e| format!("verify pack.toml: {e}"))?;
    write_bytes_atomic(&dir.join("pack.toml"), text.as_bytes())
}

fn load_pack_manifest(dir: &Path, id: &str) -> Option<FramePackManifest> {
    let raw = fs::read_to_string(dir.join("pack.toml")).ok()?;
    let mut m = FramePackManifest::from_toml_str(id.to_string(), &raw).ok()?;
    m.has_desk = dir.join("desk.png").is_file();
    m.has_roam = dir.join("roam.png").is_file();
    Some(m)
}

pub fn list_frame_packs(paths: &DataPaths) -> Vec<FramePackManifest> {
    let root = frame_packs_dir(paths);
    let Ok(entries) = fs::read_dir(&root) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let Some(id) = path.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        if !is_safe_single_segment(id) {
            continue;
        }
        if let Some(m) = load_pack_manifest(&path, id) {
            out.push(m);
        }
    }
    out.sort_by_key(|a| a.name.to_lowercase());
    out.truncate(MAX_FRAME_PACKS);
    out
}

fn fnv1a_extend(hash: &mut u64, bytes: &[u8]) {
    for &b in bytes {
        *hash ^= u64::from(b);
        *hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
}

fn read_png_bytes_guarded(path: &Path) -> Option<Vec<u8>> {
    let meta = fs::metadata(path).ok()?;
    if !meta.is_file() || meta.len() > MAX_FRAME_PNG_BYTES as u64 {
        return None;
    }
    fs::read(path).ok()
}

fn load_pack_accessories_layers(
    pack_dir: &Path,
    accs: &[FramePackAccessory],
    cell_w: u32,
    cell_h: u32,
    cols: u32,
    rows: u32,
    hash: &mut u64,
) -> Vec<LoadedFrameLayer> {
    let mut out = Vec::new();
    for acc in accs.iter().filter(|a| a.enabled) {
        if !is_safe_single_segment(&acc.file) {
            continue;
        }
        let path = pack_dir.join(&acc.file);
        if path.parent() != Some(pack_dir) {
            continue;
        }
        let Some(bytes) = read_png_bytes_guarded(&path) else {
            continue;
        };
        let Ok((w, h, _)) = decode_png_rgba(&bytes) else {
            continue;
        };
        let (tw, th) = if w >= cell_w * 2 && h >= cell_h * 2 {
            (cell_w * cols, cell_h * rows)
        } else {
            (cell_w, cell_h)
        };
        let Ok(rgba) = decode_and_normalize_png(&bytes, tw, th) else {
            continue;
        };
        fnv1a_extend(hash, acc.id.as_bytes());
        fnv1a_extend(hash, &bytes);
        out.push(premultiply_layer(&rgba, tw, th));
    }
    out
}

pub fn load_frame_pack_assets(paths: &DataPaths, pack_id: &str) -> Option<LoadedFramePack> {
    let dir = pack_dir_safe(paths, pack_id).ok()?;
    let manifest = load_pack_manifest(&dir, pack_id)?;
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    fnv1a_extend(&mut hash, pack_id.as_bytes());

    let (desk, has_desk_away, desk_scale) =
        if let Some(bytes) = read_png_bytes_guarded(&dir.join("desk.png")) {
            fnv1a_extend(&mut hash, &bytes);
            if let Ok((sw, sh, raw_rgba)) = decode_png_rgba(&bytes) {
                let s4 = detect_pack_source_scale(
                    sw,
                    sh,
                    DESK_PACK_COLS,
                    DESK_PACK_SMOOTH_ROWS,
                    DESK_CELL_W,
                    DESK_CELL_H,
                );
                let s3 = detect_pack_source_scale(
                    sw,
                    sh,
                    DESK_PACK_COLS,
                    DESK_PACK_ROWS,
                    DESK_CELL_W,
                    DESK_CELL_H,
                );
                let is_smooth_sheet = s4 > 1
                    || (sw == DESK_CELL_W * DESK_PACK_COLS
                        && sh == DESK_CELL_H * DESK_PACK_SMOOTH_ROWS);
                let (scale, actual_rows) = if is_smooth_sheet {
                    (s4, DESK_PACK_SMOOTH_ROWS)
                } else {
                    (s3, DESK_PACK_ROWS)
                };
                let cw = DESK_CELL_W * u32::from(scale);
                let ch = DESK_CELL_H * u32::from(scale);
                let desk_w = cw * DESK_PACK_COLS;
                let desk_h = ch * actual_rows;
                let rgba = if sw == desk_w && sh == desk_h {
                    raw_rgba
                } else {
                    scale_rgba_nearest(&raw_rgba, sw, sh, desk_w, desk_h)
                };
                let layer = premultiply_layer(&rgba, desk_w, desk_h);
                let away_col = (DESK_PACK_AWAY_CELL as u32) % DESK_PACK_COLS;
                let away_row = (DESK_PACK_AWAY_CELL as u32) / DESK_PACK_COLS;
                let has_away = cell_has_visible_pixels(&rgba, desk_w, away_col, away_row, cw, ch);
                (Some(layer), has_away, scale)
            } else {
                (None, false, 1)
            }
        } else {
            (None, false, 1)
        };
    fnv1a_extend(&mut hash, &[u8::from(manifest.desk_smooth)]);

    let (roam, roam_scale) = if let Some(bytes) = read_png_bytes_guarded(&dir.join("roam.png")) {
        fnv1a_extend(&mut hash, &bytes);
        if let Ok((sw, sh, raw_rgba)) = decode_png_rgba(&bytes) {
            let scale = detect_pack_source_scale(
                sw,
                sh,
                ROAM_PACK_COLS,
                ROAM_PACK_ROWS,
                ROAM_CELL_W,
                ROAM_CELL_H,
            );
            let roam_w = ROAM_CELL_W * ROAM_PACK_COLS * u32::from(scale);
            let roam_h = ROAM_CELL_H * ROAM_PACK_ROWS * u32::from(scale);
            let rgba = if sw == roam_w && sh == roam_h {
                raw_rgba
            } else {
                scale_rgba_nearest(&raw_rgba, sw, sh, roam_w, roam_h)
            };
            (Some(premultiply_layer(&rgba, roam_w, roam_h)), scale)
        } else {
            (None, 1)
        }
    } else {
        (None, 1)
    };

    let desk_acc_rows = manifest.desk_rows();
    let desk_accessories = load_pack_accessories_layers(
        &dir,
        &manifest.desk_accessories,
        DESK_CELL_W,
        DESK_CELL_H,
        DESK_PACK_COLS,
        desk_acc_rows,
        &mut hash,
    );
    let roam_accessories = load_pack_accessories_layers(
        &dir,
        &manifest.roam_accessories,
        ROAM_CELL_W,
        ROAM_CELL_H,
        ROAM_PACK_COLS,
        ROAM_PACK_ROWS,
        &mut hash,
    );

    if hash == 0 {
        hash = 1;
    }

    Some(LoadedFramePack {
        id: manifest.id,
        desk,
        has_desk_away,
        desk_smooth: manifest.desk_smooth,
        roam,
        desk_accessories,
        roam_accessories,
        state_hash: hash,
        source_scale: desk_scale.max(roam_scale),
    })
}

pub fn create_frame_pack(paths: &DataPaths, raw_name: &str) -> Result<FramePackManifest, String> {
    let existing = list_frame_packs(paths);
    let ids: Vec<String> = existing.iter().map(|m| m.id.clone()).collect();
    let names: Vec<String> = existing.iter().map(|m| m.name.clone()).collect();
    let (id, name) = validate_and_slugify_pack_name(raw_name, &ids, &names)
        .map_err(|e| format!("invalid frame pack name: {e:?}"))?;
    let dir = pack_dir_safe(paths, &id)?;
    fs::create_dir_all(&dir).map_err(|e| format!("create pack dir: {e}"))?;
    let manifest = FramePackManifest {
        id,
        name,
        has_desk: false,
        has_roam: false,
        has_desk_away: false,
        desk_smooth: false,
        desk_accessories: Vec::new(),
        roam_accessories: Vec::new(),
    };
    save_pack_manifest(&dir, &manifest)?;
    Ok(manifest)
}

pub fn rename_frame_pack(
    paths: &DataPaths,
    pack_id: &str,
    raw_new_name: &str,
) -> Result<FramePackManifest, String> {
    let dir = pack_dir_safe(paths, pack_id)?;
    let mut manifest = load_pack_manifest(&dir, pack_id).ok_or("frame pack not found")?;
    let existing = list_frame_packs(paths);
    let other_ids: Vec<String> = existing
        .iter()
        .filter(|m| m.id != pack_id)
        .map(|m| m.id.clone())
        .collect();
    let other_names: Vec<String> = existing
        .iter()
        .filter(|m| m.id != pack_id)
        .map(|m| m.name.clone())
        .collect();
    let (_, clean_name) = validate_and_slugify_pack_name(raw_new_name, &other_ids, &other_names)
        .map_err(|e| format!("invalid frame pack name: {e:?}"))?;
    // Keep pack_id stable so config.toml references and Windows directory handles stay intact.
    manifest.name = clean_name;
    save_pack_manifest(&dir, &manifest)?;
    Ok(manifest)
}

pub fn duplicate_frame_pack(
    paths: &DataPaths,
    pack_id: &str,
    raw_new_name: &str,
) -> Result<FramePackManifest, String> {
    let src_dir = pack_dir_safe(paths, pack_id)?;
    let src_manifest = load_pack_manifest(&src_dir, pack_id).ok_or("frame pack not found")?;
    let existing = list_frame_packs(paths);
    let ids: Vec<String> = existing.iter().map(|m| m.id.clone()).collect();
    let names: Vec<String> = existing.iter().map(|m| m.name.clone()).collect();
    let (new_id, clean_name) = validate_and_slugify_pack_name(raw_new_name, &ids, &names)
        .map_err(|e| format!("invalid frame pack name: {e:?}"))?;
    let dst_dir = pack_dir_safe(paths, &new_id)?;
    if dst_dir.exists() {
        return Err("frame pack directory already exists".to_string());
    }
    let tmp_dir = frame_packs_dir(paths).join(format!("_dup_{new_id}.tmp"));
    if tmp_dir.exists() {
        let _ = fs::remove_dir_all(&tmp_dir);
    }
    let res = (|| -> Result<FramePackManifest, String> {
        fs::create_dir_all(&tmp_dir).map_err(|e| format!("create temp pack dir: {e}"))?;
        let entries = fs::read_dir(&src_dir).map_err(|e| format!("read source pack dir: {e}"))?;
        for entry in entries {
            let entry = entry.map_err(|e| format!("read pack entry: {e}"))?;
            let ft = entry
                .file_type()
                .map_err(|e| format!("stat pack entry: {e}"))?;
            if !ft.is_file() {
                continue;
            }
            let file_name = entry.file_name();
            fs::copy(entry.path(), tmp_dir.join(file_name))
                .map_err(|e| format!("copy pack file: {e}"))?;
        }
        let manifest = FramePackManifest {
            id: new_id.clone(),
            name: clean_name,
            ..src_manifest
        };
        save_pack_manifest(&tmp_dir, &manifest)?;
        fs::rename(&tmp_dir, &dst_dir).map_err(|e| format!("commit duplicated pack: {e}"))?;
        Ok(manifest)
    })();
    if res.is_err() {
        let _ = fs::remove_dir_all(&tmp_dir);
    }
    res
}

pub fn set_frame_pack_desk_smooth(
    paths: &DataPaths,
    pack_id: &str,
    smooth: bool,
) -> Result<FramePackManifest, String> {
    let dir = pack_dir_safe(paths, pack_id)?;
    let mut manifest = load_pack_manifest(&dir, pack_id).ok_or("frame pack not found")?;
    manifest.desk_smooth = smooth;
    save_pack_manifest(&dir, &manifest)?;
    Ok(manifest)
}

pub fn delete_frame_pack(paths: &DataPaths, pack_id: &str) -> Result<(), String> {
    let dir = pack_dir_safe(paths, pack_id)?;
    let root = frame_packs_dir(paths);
    if let (Ok(canon_root), Ok(canon_dir)) = (fs::canonicalize(&root), fs::canonicalize(&dir)) {
        if !canon_dir.starts_with(&canon_root) || canon_dir == canon_root {
            return Err("canonical pack dir escapes root".to_string());
        }
    }
    if !dir.is_dir() {
        return Err("frame pack directory not found".to_string());
    }
    fs::remove_dir_all(&dir).map_err(|e| format!("remove frame pack: {e}"))
}

fn pack_grid_dims(
    mode: FramePackMode,
    desk_smooth: bool,
) -> (u32, u32, u32, u32, usize, &'static str) {
    match mode {
        FramePackMode::Desk => (
            DESK_PACK_COLS,
            if desk_smooth {
                DESK_PACK_SMOOTH_ROWS
            } else {
                DESK_PACK_ROWS
            },
            DESK_CELL_W,
            DESK_CELL_H,
            if desk_smooth {
                DESK_PACK_SMOOTH_CELLS
            } else {
                DESK_PACK_CELLS
            },
            "desk.png",
        ),
        FramePackMode::Roam => (
            ROAM_PACK_COLS,
            ROAM_PACK_ROWS,
            ROAM_CELL_W,
            ROAM_CELL_H,
            ROAM_PACK_CELLS,
            "roam.png",
        ),
    }
}

pub fn import_pack_sheet(
    paths: &DataPaths,
    pack_id: &str,
    mode: FramePackMode,
    png_bytes: &[u8],
) -> Result<FramePackManifest, FramePackImportError> {
    let dir = pack_dir_safe(paths, pack_id).map_err(|_| FramePackImportError::InvalidPackName)?;
    let mut manifest = load_pack_manifest(&dir, pack_id).ok_or(FramePackImportError::IoError)?;
    let (cols, rows, cw, ch, _, file_name) = pack_grid_dims(mode, manifest.desk_smooth);
    let (sw, sh, raw_rgba) = decode_png_rgba_typed(png_bytes)?;
    let s = u32::from(detect_pack_source_scale(sw, sh, cols, rows, cw, ch));
    let (scw, sch) = (cw * s, ch * s);
    let cells = cut_sheet_into_cells(&raw_rgba, sw, sh, cols, rows, scw, sch);
    let sheet_rgba = compose_cells_into_sheet(&cells, cols, rows, scw, sch);
    let out_png = encode_rgba_png(&sheet_rgba, cols * scw, rows * sch)
        .map_err(|_| FramePackImportError::InvalidPng)?;
    write_bytes_atomic(&dir.join(file_name), &out_png)
        .map_err(|_| FramePackImportError::IoError)?;

    match mode {
        FramePackMode::Desk => {
            manifest.has_desk = true;
            let ac = (DESK_PACK_AWAY_CELL as u32) % DESK_PACK_COLS;
            let ar = (DESK_PACK_AWAY_CELL as u32) / DESK_PACK_COLS;
            manifest.has_desk_away =
                cell_has_visible_pixels(&sheet_rgba, cols * scw, ac, ar, scw, sch);
        }
        FramePackMode::Roam => manifest.has_roam = true,
    }
    save_pack_manifest(&dir, &manifest).map_err(|_| FramePackImportError::IoError)?;
    Ok(manifest)
}

pub fn import_pack_single_cell(
    paths: &DataPaths,
    pack_id: &str,
    mode: FramePackMode,
    cell_idx: usize,
    png_bytes: &[u8],
) -> Result<FramePackManifest, FramePackImportError> {
    let dir = pack_dir_safe(paths, pack_id).map_err(|_| FramePackImportError::InvalidPackName)?;
    let mut manifest = load_pack_manifest(&dir, pack_id).ok_or(FramePackImportError::IoError)?;
    let (cols, rows, cw, ch, max_cells, file_name) = pack_grid_dims(mode, manifest.desk_smooth);
    if cell_idx >= max_cells {
        return Err(FramePackImportError::InvalidCellSize);
    }

    let (cw_src, ch_src, raw_cell) = decode_png_rgba_typed(png_bytes)?;
    let cell_rgba = scale_rgba_nearest(&raw_cell, cw_src, ch_src, cw, ch);
    let sheet_path = dir.join(file_name);
    let mut cells = if let Some(existing_bytes) = read_png_bytes_guarded(&sheet_path) {
        if let Ok((ew, eh, ergba)) = decode_png_rgba(&existing_bytes) {
            let cut_rows = if mode == FramePackMode::Desk && ew == cols * cw {
                if eh == DESK_CELL_H * DESK_PACK_SMOOTH_ROWS {
                    DESK_PACK_SMOOTH_ROWS
                } else if eh == DESK_CELL_H * DESK_PACK_ROWS {
                    DESK_PACK_ROWS
                } else {
                    rows
                }
            } else {
                rows
            };
            cut_sheet_into_cells(&ergba, ew, eh, cols, cut_rows, cw, ch)
        } else {
            vec![vec![0u8; (cw * ch * 4) as usize]; max_cells]
        }
    } else {
        vec![vec![0u8; (cw * ch * 4) as usize]; max_cells]
    };
    if cells.len() < max_cells {
        cells.resize_with(max_cells, || vec![0u8; (cw * ch * 4) as usize]);
    }
    cells.truncate(max_cells);
    cells[cell_idx] = cell_rgba;

    let sheet_rgba = compose_cells_into_sheet(&cells, cols, rows, cw, ch);
    let out_png = encode_rgba_png(&sheet_rgba, cols * cw, rows * ch)
        .map_err(|_| FramePackImportError::InvalidPng)?;
    write_bytes_atomic(&sheet_path, &out_png).map_err(|_| FramePackImportError::IoError)?;

    match mode {
        FramePackMode::Desk => {
            manifest.has_desk = true;
            let ac = (DESK_PACK_AWAY_CELL as u32) % DESK_PACK_COLS;
            let ar = (DESK_PACK_AWAY_CELL as u32) / DESK_PACK_COLS;
            manifest.has_desk_away =
                cell_has_visible_pixels(&sheet_rgba, cols * cw, ac, ar, cw, ch);
        }
        FramePackMode::Roam => manifest.has_roam = true,
    }
    save_pack_manifest(&dir, &manifest).map_err(|_| FramePackImportError::IoError)?;
    Ok(manifest)
}

pub fn import_pack_accessory(
    paths: &DataPaths,
    pack_id: &str,
    mode: FramePackMode,
    raw_name: &str,
    png_bytes: &[u8],
) -> Result<FramePackManifest, FramePackImportError> {
    let dir = pack_dir_safe(paths, pack_id).map_err(|_| FramePackImportError::InvalidPackName)?;
    let mut manifest = load_pack_manifest(&dir, pack_id).ok_or(FramePackImportError::IoError)?;
    if manifest.accessories(mode).len() >= MAX_PACK_ACCESSORIES {
        return Err(FramePackImportError::IoError);
    }
    let (cols, rows, cw, ch, _, _) = pack_grid_dims(mode, manifest.desk_smooth);
    let (sw, sh, raw_rgba) = decode_png_rgba_typed(png_bytes)?;
    let (tw, th) = if sw >= cw * 2 && sh >= ch * 2 {
        (cw * cols, ch * rows)
    } else {
        (cw, ch)
    };
    let norm_rgba = scale_rgba_nearest(&raw_rgba, sw, sh, tw, th);
    let out_png =
        encode_rgba_png(&norm_rgba, tw, th).map_err(|_| FramePackImportError::InvalidPng)?;

    let existing_ids: Vec<String> = manifest
        .accessories(mode)
        .iter()
        .map(|a| a.id.clone())
        .collect();
    let existing_names: Vec<String> = manifest
        .accessories(mode)
        .iter()
        .map(|a| a.name.clone())
        .collect();
    let fallback_name = if raw_name.trim().is_empty() {
        format!("acc_{}", existing_ids.len() + 1)
    } else {
        raw_name.trim().to_string()
    };
    let (acc_id, acc_name) =
        validate_and_slugify_pack_name(&fallback_name, &existing_ids, &existing_names)
            .unwrap_or_else(|_| {
                let mut n = existing_ids.len() + 1;
                while existing_ids.iter().any(|x| x == &format!("acc-{n}")) {
                    n += 1;
                }
                (format!("acc-{n}"), format!("Accessory {n}"))
            });
    let prefix = match mode {
        FramePackMode::Desk => "desk",
        FramePackMode::Roam => "roam",
    };
    let file_name = format!("acc_{prefix}_{acc_id}.png");
    let dst = dir.join(&file_name);
    if dst.parent() != Some(dir.as_path()) {
        return Err(FramePackImportError::InvalidPackName);
    }
    write_bytes_atomic(&dst, &out_png).map_err(|_| FramePackImportError::IoError)?;

    manifest.accessories_mut(mode).push(FramePackAccessory {
        id: acc_id,
        name: acc_name,
        file: file_name,
        enabled: true,
    });
    save_pack_manifest(&dir, &manifest).map_err(|_| FramePackImportError::IoError)?;
    Ok(manifest)
}

pub fn toggle_pack_accessory(
    paths: &DataPaths,
    pack_id: &str,
    mode: FramePackMode,
    acc_id: &str,
) -> Result<FramePackManifest, String> {
    let dir = pack_dir_safe(paths, pack_id)?;
    let mut manifest = load_pack_manifest(&dir, pack_id).ok_or("frame pack not found")?;
    let acc = manifest
        .accessories_mut(mode)
        .iter_mut()
        .find(|a| a.id == acc_id)
        .ok_or("accessory not found")?;
    acc.enabled = !acc.enabled;
    save_pack_manifest(&dir, &manifest)?;
    Ok(manifest)
}

pub fn delete_pack_accessory(
    paths: &DataPaths,
    pack_id: &str,
    mode: FramePackMode,
    acc_id: &str,
) -> Result<FramePackManifest, String> {
    let dir = pack_dir_safe(paths, pack_id)?;
    let mut manifest = load_pack_manifest(&dir, pack_id).ok_or("frame pack not found")?;
    let list = manifest.accessories_mut(mode);
    let idx = list
        .iter()
        .position(|a| a.id == acc_id)
        .ok_or("accessory not found")?;
    let removed = list.remove(idx);
    if is_safe_single_segment(&removed.file) {
        let p = dir.join(&removed.file);
        if p.parent() == Some(dir.as_path()) && p.is_file() {
            let _ = fs::remove_file(&p);
        }
    }
    save_pack_manifest(&dir, &manifest)?;
    Ok(manifest)
}

pub fn export_frame_template(
    path: &Path,
    mode: FramePackMode,
    desk_smooth: bool,
) -> Result<(), String> {
    let bytes = meomeo_render::generate_template_grid_png(mode, desk_smooth);
    if bytes.is_empty() {
        return Err("failed to encode template png".to_string());
    }
    write_bytes_atomic(path, &bytes)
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
#[path = "../tests/unit/config_io.rs"]
mod tests;
