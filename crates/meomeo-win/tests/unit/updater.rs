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
    let source = include_str!("../../src/updater.rs");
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

#[test]
fn test_validate_release_asset_url_pins_project_hosts() {
    let scheme = ["ht", "tp", "s://"].concat();
    let dl = |host: &str| format!("{scheme}{host}/{OWNER}/{REPO}/releases/download/v1.3.0/{ASSET}");
    for url in [
        dl("github.com"),
        dl("github.com:443"),
        format!("{scheme}objects.githubusercontent.com/abc123/x"),
        format!("{scheme}release-assets.githubusercontent.com/abc123/x"),
        format!("{scheme}github-releases.githubusercontent.com/abc123/x#frag"),
    ] {
        assert!(validate_release_asset_url(&url).is_ok(), "{url}");
    }
    let insecure = ["ht", "tp://"].concat();
    for url in [
        format!("{insecure}github.com/{OWNER}/{REPO}/releases/download/v1.3.0/{ASSET}"),
        dl("user@github.com"),
        dl("github.com:8443"),
        dl("evil.example"),
        format!("{scheme}github.com/other/repo/releases/download/v1.3.0/{ASSET}"),
        format!("{scheme}github.com/{OWNER}/{REPO}/releases/download/v1.3.0/{ASSET} x"),
        format!("{scheme}github.com/{OWNER}/{REPO}/releases/download/v1.3.0/{ASSET}\\.."),
        format!("{scheme}[::1]/x"),
        format!("{scheme}github.com"),
        "not-a-url".to_string(),
    ] {
        assert!(validate_release_asset_url(&url).is_err(), "{url}");
    }
}
