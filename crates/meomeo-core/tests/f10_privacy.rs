//! F10 - Privacy guarantees that must stay true as the app grows.
//!
//! MeoMeo advertises itself as a fully offline pet: it must never open a socket,
//! never store machine identity, and keep the pomodoro history limited to the
//! aggregate counters the settings screen displays.

use meomeo_core::config::PomodoroDayRecord;
use meomeo_core::Config;

/// Every source file of the OS-independent crate, compiled into the test binary
/// so the audit cannot go stale when a module is added.
const CORE_SOURCES: &[(&str, &str)] = &[
    ("lib.rs", include_str!("../src/lib.rs")),
    ("audio.rs", include_str!("../src/audio.rs")),
    ("brain/mod.rs", include_str!("../src/brain/mod.rs")),
    ("brain/perch.rs", include_str!("../src/brain/perch.rs")),
    ("brain/desk.rs", include_str!("../src/brain/desk.rs")),
    ("brain/roam.rs", include_str!("../src/brain/roam.rs")),
    ("config.rs", include_str!("../src/config.rs")),
    ("i18n.rs", include_str!("../src/i18n.rs")),
    ("input.rs", include_str!("../src/input.rs")),
    ("math.rs", include_str!("../src/math.rs")),
    ("pomodoro.rs", include_str!("../src/pomodoro.rs")),
    ("pose.rs", include_str!("../src/pose.rs")),
];

/// Tokens that would indicate network or tracking code inside the core crate.
/// The strings are built at runtime so this audit never flags itself.
fn forbidden_network_tokens() -> Vec<String> {
    let scheme = ["h", "t", "t", "p"].concat();
    vec![
        format!("{scheme}://"),
        format!("{scheme}s://"),
        ["tcp", "stream"].concat(),
        ["udp", "socket"].concat(),
        ["ure", "q::"].concat(),
        ["re", "qwest::"].concat(),
        ["win", "http"].concat(),
        ["get", "addrinfo"].concat(),
        ["ip", "_address"].concat(),
        ["mac", "_address"].concat(),
    ]
}

#[test]
fn core_crate_contains_no_network_or_tracking_code() {
    let tokens = forbidden_network_tokens();
    for (file, source) in CORE_SOURCES {
        let lower = source.to_ascii_lowercase();
        for token in &tokens {
            assert!(
                !lower.contains(token.as_str()),
                "{file} contains {token:?}, but meomeo-core must stay offline"
            );
        }
    }
    // Guard against the audit silently shrinking to nothing.
    let total: usize = CORE_SOURCES.iter().map(|(_, src)| src.len()).sum();
    assert!(
        total > 100_000,
        "core sources were not embedded: {total} bytes"
    );
}

fn walk_toml_keys(value: &toml::Value, out: &mut Vec<String>) {
    match value {
        toml::Value::Table(table) => {
            for (key, child) in table {
                out.push(key.clone());
                walk_toml_keys(child, out);
            }
        }
        toml::Value::Array(items) => {
            for child in items {
                walk_toml_keys(child, out);
            }
        }
        _ => {}
    }
}

#[test]
fn default_config_never_stores_machine_identity() {
    let toml_text = Config::default()
        .to_toml_string()
        .expect("default config must serialize");
    let lower = toml_text.to_ascii_lowercase();

    let mut identities = vec![
        std::env::var("USERNAME").unwrap_or_default(),
        std::env::var("USERPROFILE").unwrap_or_default(),
        std::env::var("COMPUTERNAME").unwrap_or_default(),
        std::env::var("HOSTNAME").unwrap_or_default(),
        std::env::var("LOCALAPPDATA").unwrap_or_default(),
        std::env::var("APPDATA").unwrap_or_default(),
    ];
    identities.retain(|value| value.trim().len() >= 3);
    for identity in identities {
        assert!(
            !lower.contains(&identity.to_ascii_lowercase()),
            "the config file leaks machine identity {identity:?}"
        );
    }

    assert!(
        !lower.contains(":\\"),
        "no absolute Windows path may be persisted"
    );
    assert!(
        !lower.contains("/home/"),
        "no absolute POSIX path may be persisted"
    );
    assert!(
        !lower.contains("/users/"),
        "no user directory may be persisted"
    );
}

#[test]
fn config_keys_are_user_facing_settings_only() {
    let toml_text = Config::default()
        .to_toml_string()
        .expect("default config must serialize");
    let parsed: toml::Value = toml::from_str(&toml_text).expect("default config must parse");
    let mut keys = Vec::new();
    walk_toml_keys(&parsed, &mut keys);
    assert!(
        keys.len() >= 40,
        "expected the full settings surface, saw {} keys",
        keys.len()
    );

    let forbidden = [
        "username",
        "hostname",
        "computername",
        "machine",
        "uuid",
        "email",
        "account",
        "telemetry",
        "analytics",
        "endpoint",
        "password",
        "api_key",
        "token",
        "fingerprint",
    ];
    for key in &keys {
        let lower = key.to_ascii_lowercase();
        for token in forbidden {
            assert!(
                !lower.contains(token),
                "config key {key:?} looks like collected personal data"
            );
        }
    }
}

#[test]
fn hostile_paths_never_reach_the_serialized_config() {
    let mut cfg = Config {
        custom_skin: Some("..\\..\\Windows\\System32".to_string()),
        active_frame_pack: Some("C:/Windows/System32/shell32".to_string()),
        ..Config::default()
    };
    cfg.sanitize();

    let toml_text = cfg.to_toml_string().expect("config must serialize");
    assert!(
        !toml_text.contains('\\'),
        "sanitized config must not keep path separators:\n{toml_text}"
    );
    assert!(
        !toml_text.contains('/'),
        "sanitized config must not keep path separators:\n{toml_text}"
    );
    assert!(
        !toml_text.contains(".."),
        "no traversal segments may survive"
    );
    let reparsed = Config::from_toml_str(&toml_text).expect("sanitized config must reload");
    assert_eq!(reparsed.custom_skin, None);
    assert_eq!(reparsed.active_frame_pack, None);
}

#[test]
fn pomodoro_history_stores_only_dates_and_counts() {
    let cfg = Config {
        pomodoro_history: vec![
            PomodoroDayRecord {
                date: "2026-12-13".to_string(),
                sessions: 4,
                focus_minutes: 100,
            },
            PomodoroDayRecord {
                date: "2026-12-14".to_string(),
                sessions: 2,
                focus_minutes: 50,
            },
        ],
        ..Config::default()
    };

    let toml_text = cfg.to_toml_string().expect("config must serialize");
    let parsed: toml::Value = toml::from_str(&toml_text).expect("config must parse");
    let history = parsed
        .get("pomodoro_history")
        .and_then(|value| value.as_array())
        .expect("history must be an array of tables");
    assert_eq!(history.len(), 2);
    for entry in history {
        let table = entry.as_table().expect("each record must be a table");
        let mut keys: Vec<&String> = table.keys().collect();
        keys.sort();
        assert_eq!(
            keys,
            vec!["date", "focus_minutes", "sessions"],
            "pomodoro history may only aggregate per-day counters"
        );
        // Values are limited to a day stamp and two counters: no window titles,
        // app names or free-form notes can hide in an existing field either.
        for (key, value) in table {
            match key.as_str() {
                "date" => {
                    let date = value.as_str().expect("date must be a string");
                    assert_eq!(date.len(), 10, "date must be YYYY-MM-DD: {date}");
                    assert!(date.as_bytes()[4] == b'-' && date.as_bytes()[7] == b'-');
                }
                "sessions" | "focus_minutes" => {
                    assert!(value.as_integer().is_some(), "{key} must be an integer");
                }
                other => panic!("unexpected history field {other:?}"),
            }
        }
    }
}
