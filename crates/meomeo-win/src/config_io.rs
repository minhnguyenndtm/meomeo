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
    decode_and_normalize_png, decode_png_rgba, encode_rgba_png, premultiply_layer,
    LoadedFrameLayer, LoadedFramePack, MAX_FRAME_PNG_BYTES,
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

fn load_pack_sheet_layer(
    path: &Path,
    expected_w: u32,
    expected_h: u32,
    hash: &mut u64,
) -> Option<(LoadedFrameLayer, Vec<u8>)> {
    let bytes = read_png_bytes_guarded(path)?;
    fnv1a_extend(hash, &bytes);
    let rgba = decode_and_normalize_png(&bytes, expected_w, expected_h).ok()?;
    let layer = premultiply_layer(&rgba, expected_w, expected_h);
    Some((layer, rgba))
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

    let desk_w = DESK_CELL_W * DESK_PACK_COLS;
    let (desk, has_desk_away) = if let Some(bytes) = read_png_bytes_guarded(&dir.join("desk.png")) {
        let actual_rows = decode_png_rgba(&bytes)
            .ok()
            .filter(|(w, h, _)| *w == desk_w && *h == DESK_CELL_H * DESK_PACK_SMOOTH_ROWS)
            .map(|_| DESK_PACK_SMOOTH_ROWS)
            .unwrap_or(DESK_PACK_ROWS);
        let desk_h = DESK_CELL_H * actual_rows;
        fnv1a_extend(&mut hash, &bytes);
        if let Ok(rgba) = decode_and_normalize_png(&bytes, desk_w, desk_h) {
            let layer = premultiply_layer(&rgba, desk_w, desk_h);
            let away_col = (DESK_PACK_AWAY_CELL as u32) % DESK_PACK_COLS;
            let away_row = (DESK_PACK_AWAY_CELL as u32) / DESK_PACK_COLS;
            let has_away = cell_has_visible_pixels(
                &rgba,
                desk_w,
                away_col,
                away_row,
                DESK_CELL_W,
                DESK_CELL_H,
            );
            (Some(layer), has_away)
        } else {
            (None, false)
        }
    } else {
        (None, false)
    };
    fnv1a_extend(&mut hash, &[u8::from(manifest.desk_smooth)]);

    let roam_w = ROAM_CELL_W * ROAM_PACK_COLS;
    let roam_h = ROAM_CELL_H * ROAM_PACK_ROWS;
    let roam = load_pack_sheet_layer(&dir.join("roam.png"), roam_w, roam_h, &mut hash)
        .map(|(layer, _)| layer);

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
) -> Result<FramePackManifest, String> {
    let dir = pack_dir_safe(paths, pack_id)?;
    let mut manifest = load_pack_manifest(&dir, pack_id).ok_or("frame pack not found")?;
    let (cols, rows, cw, ch, _, file_name) = pack_grid_dims(mode, manifest.desk_smooth);
    let (sw, sh, raw_rgba) = decode_png_rgba(png_bytes)?;
    let cells = cut_sheet_into_cells(&raw_rgba, sw, sh, cols, rows, cw, ch);
    let sheet_rgba = compose_cells_into_sheet(&cells, cols, rows, cw, ch);
    let out_png = encode_rgba_png(&sheet_rgba, cols * cw, rows * ch)?;
    write_bytes_atomic(&dir.join(file_name), &out_png)?;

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
    save_pack_manifest(&dir, &manifest)?;
    Ok(manifest)
}

pub fn import_pack_single_cell(
    paths: &DataPaths,
    pack_id: &str,
    mode: FramePackMode,
    cell_idx: usize,
    png_bytes: &[u8],
) -> Result<FramePackManifest, String> {
    let dir = pack_dir_safe(paths, pack_id)?;
    let mut manifest = load_pack_manifest(&dir, pack_id).ok_or("frame pack not found")?;
    let (cols, rows, cw, ch, max_cells, file_name) = pack_grid_dims(mode, manifest.desk_smooth);
    if cell_idx >= max_cells {
        return Err("cell index out of range".to_string());
    }

    let cell_rgba = decode_and_normalize_png(png_bytes, cw, ch)?;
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
    let out_png = encode_rgba_png(&sheet_rgba, cols * cw, rows * ch)?;
    write_bytes_atomic(&sheet_path, &out_png)?;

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
    save_pack_manifest(&dir, &manifest)?;
    Ok(manifest)
}

pub fn import_pack_accessory(
    paths: &DataPaths,
    pack_id: &str,
    mode: FramePackMode,
    raw_name: &str,
    png_bytes: &[u8],
) -> Result<FramePackManifest, String> {
    let dir = pack_dir_safe(paths, pack_id)?;
    let mut manifest = load_pack_manifest(&dir, pack_id).ok_or("frame pack not found")?;
    if manifest.accessories(mode).len() >= MAX_PACK_ACCESSORIES {
        return Err("maximum accessories reached".to_string());
    }
    let (cols, rows, cw, ch, _, _) = pack_grid_dims(mode, manifest.desk_smooth);
    let (sw, sh, _) = decode_png_rgba(png_bytes)?;
    let (tw, th) = if sw >= cw * 2 && sh >= ch * 2 {
        (cw * cols, ch * rows)
    } else {
        (cw, ch)
    };
    let norm_rgba = decode_and_normalize_png(png_bytes, tw, th)?;
    let out_png = encode_rgba_png(&norm_rgba, tw, th)?;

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
        return Err("accessory path escapes pack dir".to_string());
    }
    write_bytes_atomic(&dst, &out_png)?;

    manifest.accessories_mut(mode).push(FramePackAccessory {
        id: acc_id,
        name: acc_name,
        file: file_name,
        enabled: true,
    });
    save_pack_manifest(&dir, &manifest)?;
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

    #[test]
    fn save_and_delete_custom_skin_atomic_and_safe() {
        let uniq = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(99);
        let dir = std::env::temp_dir().join(format!("meomeo_custom_skin_io_{uniq}"));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp dir");
        let paths = resolve_data_paths_with(
            false,
            true,
            true,
            Some(dir.clone()),
            PathBuf::from(r"C:\Unused"),
        );

        let pal = meomeo_core::palette_for_skin(meomeo_core::SkinId::Orange, None);
        let saved = save_custom_skin(&paths, "pastel_fox", &pal).expect("save custom skin");
        assert!(saved.is_file());
        assert!(!paths.skins_dir.join("_pastel_fox.toml.tmp").exists());

        // Reject duplicate save & traversal delete
        assert!(save_custom_skin(&paths, "Pastel_Fox", &pal).is_err());
        assert!(delete_custom_skin(&paths, "../config").is_err());
        assert!(delete_custom_skin(&paths, "_template").is_err());

        let loaded = load_custom_skins_from_dir(&paths.skins_dir);
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].0, "pastel_fox");
        assert_eq!(loaded[0].1, pal);

        delete_custom_skin(&paths, "pastel_fox").expect("delete custom skin");
        assert!(!saved.exists());
        assert!(load_custom_skins_from_dir(&paths.skins_dir).is_empty());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn frame_pack_crud_import_accessory_and_delete_roundtrip() {
        let uniq = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(101);
        let dir = std::env::temp_dir().join(format!("meomeo_frame_pack_io_{uniq}"));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp dir");
        let paths = resolve_data_paths_with(
            false,
            true,
            true,
            Some(dir.clone()),
            PathBuf::from(r"C:\Unused"),
        );

        let m = create_frame_pack(&paths, "Pixel Kitty").expect("create pack");
        assert_eq!(list_frame_packs(&paths).len(), 1);

        // Import single cell at Idle (0) and Away (14)
        let mut cell_rgba = vec![0u8; (DESK_CELL_W * DESK_CELL_H * 4) as usize];
        cell_rgba[0..4].copy_from_slice(&[255, 80, 80, 255]);
        let cell_png = encode_rgba_png(&cell_rgba, DESK_CELL_W, DESK_CELL_H).expect("cell png");
        let m2 = import_pack_single_cell(&paths, &m.id, FramePackMode::Desk, 0, &cell_png)
            .expect("import idle");
        assert!(m2.has_desk);
        assert!(!m2.has_desk_away);

        let m3 = import_pack_single_cell(&paths, &m.id, FramePackMode::Desk, 14, &cell_png)
            .expect("import away");
        assert!(m3.has_desk_away);

        // Toggle 5x4 smooth mode & import intermediate cell 19 (preserves 0 & 14)
        let m3_smooth =
            set_frame_pack_desk_smooth(&paths, &m.id, true).expect("enable desk_smooth");
        assert!(m3_smooth.desk_smooth);
        let m3_mid = import_pack_single_cell(&paths, &m.id, FramePackMode::Desk, 19, &cell_png)
            .expect("import cell 19");
        assert!(m3_mid.has_desk_away);
        let loaded_smooth = load_frame_pack_assets(&paths, &m.id).expect("load 5x4");
        assert!(loaded_smooth.desk_smooth);
        assert_eq!(
            loaded_smooth.desk.as_ref().map(|d| (d.width, d.height)),
            Some((
                DESK_CELL_W * DESK_PACK_COLS,
                DESK_CELL_H * DESK_PACK_SMOOTH_ROWS
            ))
        );

        // Import accessory, toggle off, load assets, toggle on, delete accessory
        let m4 = import_pack_accessory(&paths, &m.id, FramePackMode::Desk, "Glasses", &cell_png)
            .expect("import acc");
        assert_eq!(m4.desk_accessories.len(), 1);
        let acc_id = m4.desk_accessories[0].id.clone();

        let loaded_on = load_frame_pack_assets(&paths, &m.id).expect("load assets on");
        assert_eq!(loaded_on.desk_accessories.len(), 1);
        assert!(loaded_on.has_desk_away);
        assert!(loaded_on.roam.is_none());

        let m5 =
            toggle_pack_accessory(&paths, &m.id, FramePackMode::Desk, &acc_id).expect("toggle off");
        assert!(!m5.desk_accessories[0].enabled);
        let loaded_off = load_frame_pack_assets(&paths, &m.id).expect("load assets off");
        assert_eq!(loaded_off.desk_accessories.len(), 0);
        assert_ne!(loaded_on.state_hash, loaded_off.state_hash);

        let m6 =
            delete_pack_accessory(&paths, &m.id, FramePackMode::Desk, &acc_id).expect("delete acc");
        assert!(m6.desk_accessories.is_empty());

        delete_frame_pack(&paths, &m.id).expect("delete pack");
        assert!(list_frame_packs(&paths).is_empty());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn run_value_matches_exe_real_path_and_lookalike_edges() {
        let exe = env::current_exe().expect("current exe");
        let exe_str = exe.to_string_lossy().into_owned();

        // The live binary path is accepted in every common Run-value shape.
        assert!(run_value_matches_exe(&format!("\"{exe_str}\""), &exe));
        assert!(run_value_matches_exe(
            &format!("\"{exe_str}\" --portable"),
            &exe
        ));
        assert!(run_value_matches_exe(
            &format!("{exe_str} --portable"),
            &exe
        ));
        assert!(run_value_matches_exe(&format!("\t{exe_str}\t"), &exe));
        assert!(run_value_matches_exe(&format!("\"{exe_str}"), &exe));
        assert!(run_value_matches_exe(&exe_str.to_ascii_uppercase(), &exe));

        // Lookalike, prefix-trap, and different-root values must not match.
        let fake = Path::new(r"C:\Tools\MeoMeo\meomeo.exe");
        assert!(run_value_matches_exe(
            r#""C:\Tools\MeoMeo\meomeo.exe""#,
            fake
        ));
        assert!(run_value_matches_exe(
            r#""C:\Tools\MeoMeo\meomeo.exe" --portable"#,
            fake
        ));
        assert!(run_value_matches_exe(
            r"C:\Tools\MeoMeo\meomeo.EXE --portable",
            fake
        ));
        assert!(!run_value_matches_exe(r"C:\Tools\MeoMeo\meomeo2.exe", fake));
        assert!(!run_value_matches_exe(
            r"C:\Tools\MeoMeo\meomeo.exe.bak",
            fake
        ));
        assert!(!run_value_matches_exe(
            r"C:\Tools\MeoMeo\meomeo.exe2 --portable",
            fake
        ));
        assert!(!run_value_matches_exe(
            r"C:\Tools\MeoMeo\my.exe.bak\meomeo.exe",
            fake
        ));
        assert!(!run_value_matches_exe(r"D:\Tools\MeoMeo\meomeo.exe", fake));
        assert!(!run_value_matches_exe("   ", fake));
        assert!(!run_value_matches_exe("meomeo.exe", fake));
        assert!(!run_value_matches_exe("", fake));

        // extract_exe_from_run_cmd trims, unwraps quotes, and cuts trailing args.
        assert_eq!(extract_exe_from_run_cmd("   "), "");
        assert_eq!(
            extract_exe_from_run_cmd(r#"  "C:\A\b.exe" --flag  "#),
            r"C:\A\b.exe"
        );
        assert_eq!(
            extract_exe_from_run_cmd(r"C:\A\b.exe --flag"),
            r"C:\A\b.exe"
        );
        assert_eq!(
            extract_exe_from_run_cmd(r"C:\A\b.exe.bak"),
            r"C:\A\b.exe.bak"
        );
    }

    #[test]
    fn custom_skin_save_delete_rejects_unsafe_names_without_side_effects() {
        let uniq = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(201);
        let dir = std::env::temp_dir().join(format!(
            "meomeo_skin_name_edges_{}_{uniq}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp dir");
        let paths = resolve_data_paths_with(
            false,
            true,
            true,
            Some(dir.clone()),
            PathBuf::from(r"C:\Unused"),
        );

        let listed = || {
            let mut names: Vec<String> = fs::read_dir(&paths.skins_dir)
                .map(|rd| {
                    rd.flatten()
                        .map(|e| e.file_name().to_string_lossy().into_owned())
                        .collect()
                })
                .unwrap_or_default();
            names.sort();
            names
        };
        assert!(listed().is_empty());

        let pal = meomeo_core::palette_for_skin(meomeo_core::SkinId::Grey, None);
        let valid = save_custom_skin(&paths, "mint_fox", &pal).expect("save valid skin");
        assert_eq!(listed(), vec!["mint_fox.toml".to_string()]);
        let valid_bytes = fs::read(&valid).expect("read saved skin");
        assert!(!valid_bytes.is_empty());

        let long_name = "s".repeat(meomeo_core::MAX_CUSTOM_SKIN_NAME_LEN + 1);
        let cases: Vec<(String, &str)> = vec![
            (String::new(), "Empty"),
            ("   ".to_string(), "Empty"),
            (long_name, "TooLong"),
            ("_template".to_string(), "StartsWithUnderscore"),
            ("../escape".to_string(), "PathTraversal"),
            (r"nested\skin".to_string(), "InvalidChars"),
            ("skin:one".to_string(), "InvalidChars"),
            ("trailing.".to_string(), "InvalidChars"),
            ("CON".to_string(), "ReservedDeviceName"),
            ("MINT_FOX".to_string(), "DuplicateName"),
        ];
        for (name, expected) in cases {
            let err = save_custom_skin(&paths, &name, &pal)
                .expect_err(&format!("name {name:?} must be rejected"));
            assert_eq!(
                err,
                format!("invalid custom skin name: {expected}"),
                "unexpected rejection reason for {name:?}"
            );
            assert_eq!(
                listed(),
                vec!["mint_fox.toml".to_string()],
                "rejected name {name:?} left files behind"
            );
            assert!(!paths.skins_dir.join("_mint_fox.toml.tmp").exists());
        }
        assert_eq!(fs::read(&valid).expect("re-read saved skin"), valid_bytes);

        // Deleting an absent skin fails cleanly; unsafe deletes never touch disk.
        assert_eq!(
            delete_custom_skin(&paths, "ghost_skin").expect_err("missing skin delete"),
            "custom skin file not found"
        );
        for bad in ["../config", r"nested\skin", "mint_fox.", "_template", ""] {
            assert_eq!(
                delete_custom_skin(&paths, bad).expect_err(&format!("delete {bad:?}")),
                "invalid skin name"
            );
        }
        assert_eq!(listed(), vec!["mint_fox.toml".to_string()]);
        assert_eq!(fs::read(&valid).expect("valid skin survived"), valid_bytes);

        delete_custom_skin(&paths, "mint_fox").expect("delete valid skin");
        assert!(listed().is_empty());
        assert!(!valid.exists());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn frame_pack_import_rejects_bad_png_and_unsafe_ids_preserving_pack() {
        let uniq = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(202);
        let dir = std::env::temp_dir().join(format!(
            "meomeo_pack_import_safety_{}_{uniq}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp dir");
        let paths = resolve_data_paths_with(
            false,
            true,
            true,
            Some(dir.clone()),
            PathBuf::from(r"C:\Unused"),
        );

        let m = create_frame_pack(&paths, "Safety Pack").expect("create pack");
        assert_eq!(m.id, "safety-pack");
        assert_eq!(m.name, "Safety Pack");
        let pack_dir = frame_packs_dir(&paths).join(&m.id);
        assert!(pack_dir.is_dir());

        // Import a valid Roam sheet first; later failures must preserve it.
        let roam_png = {
            let w = ROAM_CELL_W * ROAM_PACK_COLS;
            let h = ROAM_CELL_H * ROAM_PACK_ROWS;
            let mut rgba = vec![0u8; (w * h * 4) as usize];
            rgba[0..4].copy_from_slice(&[10, 200, 30, 255]);
            encode_rgba_png(&rgba, w, h).expect("roam sheet png")
        };
        let m_roam =
            import_pack_sheet(&paths, &m.id, FramePackMode::Roam, &roam_png).expect("import roam");
        assert!(m_roam.has_roam);
        assert!(!m_roam.has_desk);
        let roam_path = pack_dir.join("roam.png");
        let roam_bytes = fs::read(&roam_path).expect("read roam sheet");
        let (rw, rh, _) = decode_png_rgba(&roam_bytes).expect("decode roam sheet");
        assert_eq!((rw, rh), (504, 384));
        let manifest_bytes = fs::read(pack_dir.join("pack.toml")).expect("read manifest");
        let desk_path = pack_dir.join("desk.png");

        for (label, bad) in [
            ("garbage", b"not a png".to_vec()),
            ("empty", Vec::new()),
            ("oversized", vec![0u8; MAX_FRAME_PNG_BYTES + 1]),
        ] {
            let err = import_pack_sheet(&paths, &m.id, FramePackMode::Desk, &bad)
                .expect_err(&format!("{label} png must be rejected"));
            assert!(err.contains("png"), "unexpected error for {label}: {err}");
            assert!(
                !desk_path.exists(),
                "{label} payload created a desk sheet file"
            );
            assert_eq!(
                fs::read(pack_dir.join("pack.toml")).expect("manifest after failure"),
                manifest_bytes,
                "{label} payload rewrote pack.toml"
            );
            assert_eq!(
                fs::read(&roam_path).expect("roam after failure"),
                roam_bytes,
                "{label} payload damaged the existing roam sheet"
            );
        }
        let after_failures = load_pack_manifest(&pack_dir, &m.id).expect("manifest still parses");
        assert!(!after_failures.has_desk);
        assert!(after_failures.has_roam);

        // Unsafe pack ids are rejected before any path is touched.
        let desk_png = {
            let w = DESK_CELL_W * DESK_PACK_COLS;
            let h = DESK_CELL_H * DESK_PACK_ROWS;
            let mut rgba = vec![0u8; (w * h * 4) as usize];
            rgba[0..4].copy_from_slice(&[255, 120, 0, 255]);
            encode_rgba_png(&rgba, w, h).expect("desk sheet png")
        };
        for bad_id in ["../escape", "_hidden", "nested/pack", r"nested\pack", ""] {
            assert_eq!(
                import_pack_sheet(&paths, bad_id, FramePackMode::Desk, &desk_png)
                    .expect_err(&format!("id {bad_id:?} must be rejected")),
                "invalid frame pack id"
            );
        }
        assert_eq!(list_frame_packs(&paths).len(), 1);
        assert!(!dir.join("escape").exists());

        // Importing Desk afterwards keeps Roam, metadata, and away state intact.
        let m_desk =
            import_pack_sheet(&paths, &m.id, FramePackMode::Desk, &desk_png).expect("import desk");
        assert!(m_desk.has_desk);
        assert!(!m_desk.has_desk_away);
        assert_eq!(m_desk.name, "Safety Pack");
        assert_eq!(m_desk.id, "safety-pack");
        assert_eq!(
            fs::read(&roam_path).expect("roam after desk import"),
            roam_bytes
        );
        let loaded = load_frame_pack_assets(&paths, &m.id).expect("load pack assets");
        assert!(loaded.roam.is_some());
        assert!(loaded.desk.is_some());
        let packs = list_frame_packs(&paths);
        assert_eq!(packs.len(), 1);
        assert_eq!(packs[0].name, "Safety Pack");
        assert!(packs[0].has_desk && packs[0].has_roam);

        delete_frame_pack(&paths, &m.id).expect("delete pack");
        assert!(list_frame_packs(&paths).is_empty());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn export_frame_pack_templates_writes_decodable_pngs_with_expected_dims() {
        let uniq = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(203);
        let dir = std::env::temp_dir().join(format!(
            "meomeo_pack_template_export_{}_{uniq}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp dir");

        let cases: [(FramePackMode, bool, &str, u32, u32); 3] = [
            (FramePackMode::Desk, false, "desk_5x3.png", 750, 360),
            (FramePackMode::Desk, true, "desk_smooth_5x4.png", 750, 480),
            (FramePackMode::Roam, false, "roam_6x4.png", 504, 384),
        ];
        for (mode, desk_smooth, file, w, h) in cases {
            let path = dir.join(file);
            export_frame_template(&path, mode, desk_smooth).expect("export template");
            let bytes = fs::read(&path).expect("read template");
            assert!(
                bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]),
                "{file} lacks a PNG signature"
            );
            let (dw, dh, rgba) = decode_png_rgba(&bytes).expect("decode template");
            assert_eq!((dw, dh), (w, h), "unexpected dimensions for {file}");
            assert_eq!(
                rgba.len(),
                (w * h * 4) as usize,
                "unexpected RGBA buffer size for {file}"
            );
            let opaque = (0..rgba.len())
                .step_by(4)
                .filter(|&i| rgba[i + 3] == 255)
                .count();
            assert!(opaque > 0, "{file} template is fully transparent");
            assert!(
                !path.with_extension("tmp").exists(),
                "{file} left a temp file behind"
            );
        }
        assert_eq!(fs::read_dir(&dir).expect("list exports").count(), 3);

        let _ = fs::remove_dir_all(&dir);
    }
}
