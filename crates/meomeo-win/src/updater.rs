use std::env;
use std::fs;
use std::io::{Read, Write};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use meomeo_core::{t, Key, Lang};
use semver::Version;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use windows::core::PCWSTR;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    IsWindow, MessageBoxW, PostMessageW, IDYES, MB_ICONERROR, MB_ICONINFORMATION, MB_ICONQUESTION,
    MB_ICONWARNING, MB_OK, MB_TOPMOST, MB_YESNO, MESSAGEBOX_STYLE, WM_APP, WM_CLOSE,
};

pub const WM_APP_UPDATE_STATE_CHANGED: u32 = WM_APP + 0x20;

const OWNER: &str = "minhnguyenndtm";
const REPO: &str = "meomeo";
const ASSET: &str = "MeoMeo-Windows-x64.exe";

#[derive(Debug, Deserialize)]
struct ReleaseDto {
    tag_name: String,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    assets: Vec<AssetDto>,
}

#[derive(Debug, Deserialize)]
struct AssetDto {
    name: String,
    browser_download_url: String,
    digest: Option<String>,
}

#[derive(Debug, Clone)]
pub struct UpdateInfo {
    pub version: Version,
    pub download_url: String,
    pub expected_sha256: String,
    pub release_notes: Option<String>,
}

#[derive(Debug)]
enum InstallError {
    HashMismatch,
    Other(String),
}

pub fn today_epoch_days() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() / 86_400)
        .unwrap_or(0)
}

fn user_agent() -> String {
    format!("MeoMeo/{}", env!("CARGO_PKG_VERSION"))
}

static UPDATE_IN_FLIGHT: AtomicBool = AtomicBool::new(false);

pub fn is_update_check_in_progress() -> bool {
    UPDATE_IN_FLIGHT.load(Ordering::Acquire)
}

fn post_update_state_changed(hwnd_raw: isize) {
    if hwnd_raw == 0 {
        return;
    }
    let hwnd = HWND(hwnd_raw as *mut core::ffi::c_void);
    unsafe {
        if IsWindow(hwnd).as_bool() {
            let _ = PostMessageW(hwnd, WM_APP_UPDATE_STATE_CHANGED, WPARAM(0), LPARAM(0));
        }
    }
}

struct UpdateGuard {
    notify_hwnd: isize,
}

impl UpdateGuard {
    fn try_acquire(notify_hwnd: isize) -> Option<Self> {
        UPDATE_IN_FLIGHT
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .ok()
            .map(|_| Self { notify_hwnd })
    }
}

impl Drop for UpdateGuard {
    fn drop(&mut self) {
        UPDATE_IN_FLIGHT.store(false, Ordering::Release);
        post_update_state_changed(self.notify_hwnd);
    }
}

fn format_update_error(err: &str) -> String {
    let single_line: String = err
        .chars()
        .map(|c| if c == '\r' || c == '\n' { ' ' } else { c })
        .collect();
    let trimmed = single_line.trim();
    if trimmed.chars().count() > 160 {
        let mut out: String = trimmed.chars().take(157).collect();
        out.push_str("...");
        out
    } else {
        trimmed.to_string()
    }
}

fn http_agent(for_download: bool) -> ureq::Agent {
    let tls = ureq::tls::TlsConfig::builder()
        .provider(ureq::tls::TlsProvider::NativeTls)
        .build();
    let builder = ureq::Agent::config_builder().tls_config(tls);
    let cfg = if for_download {
        builder
            .timeout_connect(Some(Duration::from_secs(15)))
            .timeout_recv_response(Some(Duration::from_secs(30)))
            .timeout_per_read(Some(Duration::from_secs(30)))
            .timeout_global(Some(Duration::from_secs(180)))
            .build()
    } else {
        builder
            .timeout_connect(Some(Duration::from_secs(10)))
            .timeout_recv_response(Some(Duration::from_secs(15)))
            .timeout_global(Some(Duration::from_secs(20)))
            .build()
    };
    ureq::Agent::new_with_config(cfg)
}

fn show_msg(lang: Lang, title_key: Key, body: &str, style: MESSAGEBOX_STYLE) -> i32 {
    let mut title_w: Vec<u16> = t(lang, title_key).encode_utf16().collect();
    title_w.push(0);
    let mut body_w: Vec<u16> = body.encode_utf16().collect();
    body_w.push(0);
    unsafe {
        MessageBoxW(
            HWND::default(),
            PCWSTR(body_w.as_ptr()),
            PCWSTR(title_w.as_ptr()),
            style | MB_TOPMOST,
        )
        .0
    }
}

fn fetch_sha256_asset(agent: &ureq::Agent, url: &str) -> Result<String, String> {
    let mut resp = agent
        .get(url)
        .header("User-Agent", &user_agent())
        .call()
        .map_err(|e| e.to_string())?;
    let text = resp
        .body_mut()
        .read_to_string()
        .map_err(|e| e.to_string())?;
    let hex = text
        .split_whitespace()
        .next()
        .ok_or_else(|| "empty sha256 file".to_string())?;
    if hex.len() != 64 || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err("invalid sha256 format".to_string());
    }
    Ok(hex.to_ascii_lowercase())
}

pub fn check_latest() -> Result<Option<UpdateInfo>, String> {
    let agent = http_agent(false);
    let url = format!("https://api.github.com/repos/{OWNER}/{REPO}/releases/latest");
    let resp = agent
        .get(&url)
        .header("User-Agent", &user_agent())
        .header("Accept", "application/vnd.github+json")
        .call();

    let mut resp = match resp {
        Ok(r) => r,
        Err(ureq::Error::StatusCode(404)) => return Ok(None),
        Err(e) => return Err(e.to_string()),
    };

    let body = resp
        .body_mut()
        .read_to_string()
        .map_err(|e| e.to_string())?;
    let release: ReleaseDto = serde_json::from_str(&body).map_err(|e| e.to_string())?;

    let ver_str = release
        .tag_name
        .strip_prefix('v')
        .unwrap_or(&release.tag_name);
    let remote_ver = Version::parse(ver_str).map_err(|e| e.to_string())?;
    let current_ver = Version::parse(env!("CARGO_PKG_VERSION")).map_err(|e| e.to_string())?;

    if remote_ver <= current_ver {
        return Ok(None);
    }

    let exe_asset = release
        .assets
        .iter()
        .find(|a| a.name == ASSET)
        .ok_or_else(|| format!("missing asset {ASSET}"))?;

    let expected_sha256 = if let Some(hex) = exe_asset
        .digest
        .as_deref()
        .and_then(|d| d.strip_prefix("sha256:"))
    {
        hex.to_ascii_lowercase()
    } else {
        let sha_name = format!("{ASSET}.sha256");
        let sha_asset = release
            .assets
            .iter()
            .find(|a| a.name == sha_name)
            .ok_or_else(|| format!("missing checksum for {ASSET}"))?;
        fetch_sha256_asset(&agent, &sha_asset.browser_download_url)?
    };

    if expected_sha256.len() != 64 || !expected_sha256.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err("invalid checksum digest".to_string());
    }

    let release_notes = release.body.as_deref().and_then(|raw| {
        let mut lines = Vec::new();
        for line in raw.lines() {
            let trimmed = line.trim().trim_start_matches('#').trim();
            if trimmed.is_empty() {
                continue;
            }
            lines.push(trimmed);
            if lines.len() >= 6 {
                break;
            }
        }
        if lines.is_empty() {
            None
        } else {
            let joined = lines.join("\n");
            let truncated: String = joined.chars().take(420).collect();
            Some(truncated)
        }
    });

    Ok(Some(UpdateInfo {
        version: remote_ver,
        download_url: exe_asset.browser_download_url.clone(),
        expected_sha256,
        release_notes,
    }))
}

fn hex_lower(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        use std::fmt::Write;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

pub(crate) fn relaunch_args(launched_with_portable_flag: bool) -> Vec<&'static str> {
    if launched_with_portable_flag {
        vec!["--updated", "--portable"]
    } else {
        vec!["--updated"]
    }
}

fn download_and_install(info: &UpdateInfo) -> Result<(), InstallError> {
    let temp_path = env::temp_dir().join("MeoMeo-update.exe");
    let _ = fs::remove_file(&temp_path);

    let agent = http_agent(true);
    let mut resp = agent
        .get(&info.download_url)
        .header("User-Agent", &user_agent())
        .call()
        .map_err(|e| InstallError::Other(e.to_string()))?;

    let mut hasher = Sha256::new();
    {
        let mut reader = resp.body_mut().as_reader();
        let mut file =
            fs::File::create(&temp_path).map_err(|e| InstallError::Other(e.to_string()))?;
        let mut buf = [0u8; 64 * 1024];
        loop {
            let n = reader
                .read(&mut buf)
                .map_err(|e| InstallError::Other(e.to_string()))?;
            if n == 0 {
                break;
            }
            hasher.update(&buf[..n]);
            file.write_all(&buf[..n])
                .map_err(|e| InstallError::Other(e.to_string()))?;
        }
        file.flush()
            .map_err(|e| InstallError::Other(e.to_string()))?;
    }

    let actual_hex = hex_lower(&hasher.finalize());
    if !actual_hex.eq_ignore_ascii_case(&info.expected_sha256) {
        let _ = fs::remove_file(&temp_path);
        return Err(InstallError::HashMismatch);
    }

    let current_exe = env::current_exe().map_err(|e| InstallError::Other(e.to_string()))?;
    let old_exe = current_exe.with_extension("exe.old");
    let _ = fs::remove_file(&old_exe);

    fs::rename(&current_exe, &old_exe).map_err(|e| InstallError::Other(e.to_string()))?;

    // Prefer rename if same volume, otherwise copy + delete temp
    let place_res = fs::rename(&temp_path, &current_exe).or_else(|_| {
        fs::copy(&temp_path, &current_exe)?;
        let _ = fs::remove_file(&temp_path);
        Ok::<(), std::io::Error>(())
    });

    if let Err(e) = place_res {
        let _ = fs::rename(&old_exe, &current_exe);
        return Err(InstallError::Other(e.to_string()));
    }

    let mut cmd = Command::new(&current_exe);
    cmd.args(relaunch_args(
        crate::config_io::data_paths().launched_with_portable_flag,
    ));
    cmd.spawn()
        .map_err(|e| InstallError::Other(e.to_string()))?;

    Ok(())
}

pub fn spawn_update_check(hwnd_raw: isize, lang: Lang, manual: bool) {
    // Acquire synchronously for manual triggers so Settings UI disables Check Updates immediately.
    let pre_guard = if manual {
        UpdateGuard::try_acquire(hwnd_raw)
    } else {
        None
    };
    std::thread::spawn(move || {
        let _guard = if manual {
            let Some(guard) = pre_guard else {
                show_msg(
                    lang,
                    Key::AppTitle,
                    t(lang, Key::UpdateAlreadyChecking),
                    MB_OK | MB_ICONINFORMATION,
                );
                return;
            };
            guard
        } else {
            std::thread::sleep(std::time::Duration::from_secs(15));
            let hwnd = HWND(hwnd_raw as *mut core::ffi::c_void);
            if hwnd.0.is_null() || !unsafe { IsWindow(hwnd).as_bool() } {
                return;
            }
            let Some(guard) = UpdateGuard::try_acquire(hwnd_raw) else {
                return;
            };
            post_update_state_changed(hwnd_raw);
            guard
        };
        let _ =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || match check_latest() {
                Ok(None) => {
                    if manual {
                        show_msg(
                            lang,
                            Key::AppTitle,
                            t(lang, Key::UpdateUpToDate),
                            MB_OK | MB_ICONINFORMATION,
                        );
                    }
                }
                Ok(Some(info)) => {
                    let mut prompt =
                        format!("{}\n(v{})", t(lang, Key::UpdateAvailableBody), info.version);
                    if let Some(notes) = &info.release_notes {
                        prompt.push_str("\n\n");
                        prompt.push_str(notes);
                    }
                    let res = show_msg(
                        lang,
                        Key::UpdateAvailableTitle,
                        &prompt,
                        MB_YESNO | MB_ICONQUESTION,
                    );
                    if res == IDYES.0 {
                        match download_and_install(&info) {
                            Ok(()) => unsafe {
                                let hwnd = HWND(hwnd_raw as *mut core::ffi::c_void);
                                if !hwnd.0.is_null() && IsWindow(hwnd).as_bool() {
                                    let _ = PostMessageW(hwnd, WM_CLOSE, WPARAM(0), LPARAM(0));
                                }
                            },
                            Err(InstallError::HashMismatch) => {
                                show_msg(
                                    lang,
                                    Key::AppTitle,
                                    t(lang, Key::UpdateHashMismatch),
                                    MB_OK | MB_ICONWARNING,
                                );
                            }
                            Err(InstallError::Other(msg)) => {
                                let detail = format!("{}\n({msg})", t(lang, Key::UpdateFailed));
                                show_msg(lang, Key::AppTitle, &detail, MB_OK | MB_ICONERROR);
                            }
                        }
                    }
                }
                Err(err) => {
                    if manual {
                        let detail = format_update_error(&err);
                        let msg = if detail.is_empty() {
                            t(lang, Key::UpdateFailed).to_string()
                        } else {
                            format!("{}\n({detail})", t(lang, Key::UpdateFailed))
                        };
                        show_msg(lang, Key::AppTitle, &msg, MB_OK | MB_ICONERROR);
                    }
                }
            }));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_updater_preserves_portable_arg() {
        let args_portable = relaunch_args(true);
        assert!(args_portable.contains(&"--updated"));
        assert!(args_portable.contains(&"--portable"));

        let args_default = relaunch_args(false);
        assert_eq!(args_default, vec!["--updated"]);
    }

    static GUARD_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    #[test]
    fn test_update_guard_in_progress_flag() {
        let _lock = GUARD_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        assert!(!is_update_check_in_progress());
        {
            let guard = UpdateGuard::try_acquire(0).expect("acquire UpdateGuard");
            assert!(is_update_check_in_progress());
            assert!(UpdateGuard::try_acquire(0).is_none());
            drop(guard);
        }
        assert!(!is_update_check_in_progress());
    }

    #[test]
    fn update_guard_prevents_concurrent_runs_and_releases_on_panic() {
        let _lock = GUARD_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        {
            let g1 = UpdateGuard::try_acquire(0);
            assert!(g1.is_some());
            assert!(UpdateGuard::try_acquire(0).is_none());
            drop(g1);
        }
        let _ = std::panic::catch_unwind(|| {
            let _g = UpdateGuard::try_acquire(0).expect("acquire before panic");
            assert!(is_update_check_in_progress());
            panic!("simulated panic");
        });
        assert!(!is_update_check_in_progress());
        assert!(UpdateGuard::try_acquire(0).is_some());
        assert!(!is_update_check_in_progress());
    }

    #[test]
    fn format_update_error_sanitizes_and_truncates() {
        assert_eq!(
            format_update_error("timeout\nreading body"),
            "timeout reading body"
        );
        let long = "x".repeat(200);
        let formatted = format_update_error(&long);
        assert!(formatted.chars().count() <= 160);
        assert!(formatted.ends_with("..."));
    }

    // -----------------------------------------------------------------------
    // F09 - Updater: hash formatting and relaunch plumbing
    // -----------------------------------------------------------------------

    #[test]
    fn test_hex_lower_formats_like_a_sha256_digest() {
        assert_eq!(hex_lower(&[]), "");
        assert_eq!(hex_lower(&[0x00, 0x0F, 0xA5, 0xFF]), "000fa5ff");
        // Published SHA-256 of the empty input; guards the digest/hex pipeline.
        assert_eq!(
            hex_lower(&Sha256::digest(b"")),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        let digest = hex_lower(&Sha256::digest(b"meomeo"));
        assert_eq!(digest.len(), 64);
        assert!(digest
            .chars()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()));
    }

    #[test]
    fn test_update_download_asset_name_is_the_windows_build() {
        assert_eq!(ASSET, "MeoMeo-Windows-x64.exe");
        assert!(ASSET.ends_with(".exe"));
        assert_eq!(OWNER, "minhnguyenndtm");
        assert_eq!(REPO, "meomeo");
        // Only the release API is pinned; the exe URL is taken from its response.
        let scheme = ["ht", "tp", "s://"].concat();
        let pinned = format!("{scheme}api.github.com/repos/{OWNER}/{REPO}/releases/latest");
        assert!(pinned.starts_with(&format!("{scheme}api.github.com/repos/")));
        assert!(pinned.ends_with("/releases/latest"));
        assert!(!pinned.contains("?"));
    }

    // -----------------------------------------------------------------------
    // F10 - Privacy: no machine identity leaves the box
    // -----------------------------------------------------------------------

    /// The user agent is the only header MeoMeo sends; it must identify the app
    /// and version, never the user, host or install path.
    #[test]
    fn test_user_agent_never_leaks_machine_identity() {
        let ua = user_agent();
        assert_eq!(ua, format!("MeoMeo/{}", env!("CARGO_PKG_VERSION")));
        assert!(
            ua.chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '/' | '_' | '+')),
            "user agent must stay ASCII and header-safe: {ua}"
        );
        let mut secrets = vec![
            std::env::var("USERNAME").unwrap_or_default(),
            std::env::var("USERPROFILE").unwrap_or_default(),
            std::env::var("COMPUTERNAME").unwrap_or_default(),
            std::env::var("HOSTNAME").unwrap_or_default(),
            std::env::var("LOCALAPPDATA").unwrap_or_default(),
            std::env::var("APPDATA").unwrap_or_default(),
        ];
        secrets.retain(|s| s.trim().len() >= 3);
        for secret in secrets {
            assert!(
                !ua.to_ascii_lowercase()
                    .contains(&secret.to_ascii_lowercase()),
                "user agent leaks machine identity {secret:?}"
            );
        }
    }

    /// The updater talks to exactly one pinned endpoint; the binary URL is only
    /// ever taken from that API response, so no third-party host is contacted.
    #[test]
    fn test_updater_contacts_only_the_project_release_api() {
        let source = include_str!("updater.rs");
        let scheme = ["ht", "tp", "s://"].concat();
        let mut endpoints = Vec::new();
        for (idx, _) in source.match_indices(&scheme) {
            let tail: String = source[idx..]
                .chars()
                .take_while(|c| !c.is_whitespace() && *c != '"' && *c != '\'')
                .collect();
            endpoints.push(tail);
        }
        assert_eq!(
            endpoints.len(),
            1,
            "the updater must hard-code exactly one endpoint, found {endpoints:?}"
        );
        let expected = format!("{scheme}api.github.com/repos/{{OWNER}}/{{REPO}}/releases/latest");
        assert_eq!(endpoints[0], expected);
        // Any other scheme in this module would be a privacy regression.
        assert!(
            !source.contains(&["ht", "tp://"].concat()),
            "the updater must not fall back to plain HTTP"
        );
    }

    /// `today_epoch_days` must be a sane Unix day count; it gates the daily
    /// update check and never carries a timestamp finer than a day.
    #[test]
    fn test_today_epoch_days_is_a_plausible_day_counter() {
        let days = today_epoch_days();
        // 2024-01-01 == 19723, 2100-01-01 == 47482.
        assert!((19_000..=48_000).contains(&days), "implausible day {days}");
        let recomputed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() / 86_400)
            .unwrap_or(0);
        assert!(days <= recomputed + 1 && recomputed <= days + 1);
    }
}
