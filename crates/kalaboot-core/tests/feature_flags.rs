//! Integration tests for feature flags (Group 5, Agent 6 — run 2).
//!
//! Covers the public API in `kalaboot_core::feature_flags`:
//! default values of all 8 flags, `KALABOOT_FEATURE_*` env
//! overrides (on / off / invalid), unknown-flag handling and the
//! kill-switch helpers. Env vars are process-global, so every test
//! that mutates the environment takes `ENV_LOCK` first — tests in
//! one binary run on parallel threads.

use kalaboot_core::feature_flags::{
    find_flag, kill_switch_active, kill_switch_env_active, parse_revoked_versions,
    version_is_revoked, FlagSet, ALL_FLAGS,
};
use std::sync::Mutex;

static ENV_LOCK: Mutex<()> = Mutex::new(());

/// (id, expected default) for every flag in `ALL_FLAGS` order.
const EXPECTED_DEFAULTS: [(&str, bool); 8] = [
    ("wue", false),
    ("persistence", false),
    ("badblocks", false),
    ("update_check", false),
    ("tutorial_v2", false),
    ("secureboot_helper", false),
    ("advanced_drive_props", true),
    ("white_mode", true),
];

#[test]
fn defaults_match_spec_for_all_eight_flags() {
    assert_eq!(ALL_FLAGS.len(), 8, "exactly 8 flags are defined");
    let set = FlagSet::default();
    for (id, expected) in EXPECTED_DEFAULTS {
        assert_eq!(
            set.is_enabled(id),
            expected,
            "default of flag {id} must be {expected}"
        );
        let flag = find_flag(id).unwrap_or_else(|| panic!("flag {id} must exist"));
        assert_eq!(flag.default_on, expected);
        assert!(!flag.name.is_empty() && !flag.description.is_empty());
    }
    // The flag list is unique and in a stable order.
    let mut ids: Vec<&str> = ALL_FLAGS.iter().map(|f| f.id).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), 8, "flag ids must be unique");
}

#[test]
fn env_override_turns_off_flag_on() {
    let _guard = ENV_LOCK.lock().unwrap();
    // `persistence` defaults OFF; `KALABOOT_FEATURE_PERSISTENCE=1` turns it on.
    std::env::set_var("KALABOOT_FEATURE_PERSISTENCE", "1");
    assert!(FlagSet::from_env().is_enabled("persistence"));
    // Accepted spellings for ON.
    for v in ["true", "on"] {
        std::env::set_var("KALABOOT_FEATURE_PERSISTENCE", v);
        assert!(
            FlagSet::from_env().is_enabled("persistence"),
            "env value {v:?} must enable the flag"
        );
    }
    std::env::remove_var("KALABOOT_FEATURE_PERSISTENCE");
    assert!(!FlagSet::from_env().is_enabled("persistence"));
}

#[test]
fn env_override_turns_on_flag_off() {
    let _guard = ENV_LOCK.lock().unwrap();
    // `white_mode` defaults ON; `...=0` turns it off.
    assert!(FlagSet::default().is_enabled("white_mode"));
    std::env::set_var("KALABOOT_FEATURE_WHITE_MODE", "0");
    assert!(!FlagSet::from_env().is_enabled("white_mode"));
    for v in ["false", "off"] {
        std::env::set_var("KALABOOT_FEATURE_WHITE_MODE", v);
        assert!(
            !FlagSet::from_env().is_enabled("white_mode"),
            "env value {v:?} must disable the flag"
        );
    }
    std::env::remove_var("KALABOOT_FEATURE_WHITE_MODE");
    assert!(FlagSet::from_env().is_enabled("white_mode"));
}

#[test]
fn env_override_ignores_invalid_values() {
    let _guard = ENV_LOCK.lock().unwrap();
    // An unrecognised value must leave the default untouched, never
    // enable a flag by accident.
    for v in ["maybe", "2", "yes", "TRUE", ""] {
        std::env::set_var("KALABOOT_FEATURE_WUE", v);
        assert!(
            !FlagSet::from_env().is_enabled("wue"),
            "env value {v:?} must be ignored (wue stays OFF)"
        );
        std::env::set_var("KALABOOT_FEATURE_WHITE_MODE", v);
        assert!(
            FlagSet::from_env().is_enabled("white_mode"),
            "env value {v:?} must be ignored (white_mode stays ON)"
        );
    }
    std::env::remove_var("KALABOOT_FEATURE_WUE");
    std::env::remove_var("KALABOOT_FEATURE_WHITE_MODE");
}

#[test]
fn unknown_flag_is_always_off_and_cannot_be_set() {
    let mut set = FlagSet::default();
    assert!(find_flag("does_not_exist").is_none());
    assert!(find_flag("").is_none());
    assert!(!set.is_enabled("does_not_exist"));
    assert!(!set.is_enabled(""));
    // `set` silently ignores unknown ids — a stale settings file
    // cannot invent a flag.
    set.set("does_not_exist", true);
    set.set("", true);
    assert!(!set.is_enabled("does_not_exist"));
    assert_eq!(set.all_with_state().len(), 8);
}

#[test]
fn unknown_env_flag_is_ignored() {
    let _guard = ENV_LOCK.lock().unwrap();
    std::env::set_var("KALABOOT_FEATURE_BOGUS", "1");
    let set = FlagSet::from_env();
    assert!(!set.is_enabled("bogus"));
    assert_eq!(set.all_with_state().len(), 8);
    // A known flag is unaffected by the unknown one.
    assert!(!set.is_enabled("wue"));
    std::env::remove_var("KALABOOT_FEATURE_BOGUS");
}

#[test]
fn explicit_override_wins_over_default_in_both_directions() {
    let mut set = FlagSet::default();
    set.set("wue", true);
    set.set("white_mode", false);
    assert!(set.is_enabled("wue"));
    assert!(!set.is_enabled("white_mode"));
    // A later override replaces the earlier one.
    set.set("wue", false);
    set.set("white_mode", true);
    assert!(!set.is_enabled("wue"));
    assert!(set.is_enabled("white_mode"));
    // `all_with_state` lists every flag exactly once, in order.
    let rows = set.all_with_state();
    assert_eq!(rows.len(), ALL_FLAGS.len());
    for (i, (flag, on)) in rows.iter().enumerate() {
        assert_eq!(flag.id, ALL_FLAGS[i].id);
        assert_eq!(*on, set.is_enabled(flag.id));
    }
}

#[test]
fn kill_switch_revokes_only_listed_versions() {
    assert_eq!(
        parse_revoked_versions("{\"revoked\": [\"1.0.0\", \"1.0.1\"], \"reason\": \"bad\"}"),
        vec!["1.0.0".to_string(), "1.0.1".to_string()]
    );
    // Malformed input yields an empty list — a corrupt file must
    // not brick the app by itself.
    assert!(parse_revoked_versions("not json at all").is_empty());
    assert!(parse_revoked_versions("{\"revoked\": [\"1.0.0\"").is_empty());
    assert!(parse_revoked_versions("{\"revoked\": []}").is_empty());

    let revoked = vec!["1.0.0".to_string()];
    assert!(version_is_revoked("1.0.0", &revoked));
    assert!(!version_is_revoked("1.0.1", &revoked));
    assert!(!version_is_revoked("1.0.0", &[]));
    assert!(kill_switch_active("1.0.0", &revoked));
    assert!(!kill_switch_active("1.0.1", &revoked));
}

#[test]
fn kill_switch_env_brake_disables_start() {
    let _guard = ENV_LOCK.lock().unwrap();
    let revoked: Vec<String> = Vec::new();
    assert!(!kill_switch_env_active());
    assert!(!kill_switch_active("9.9.9", &revoked));
    std::env::set_var("KALABOOT_KILL_SWITCH", "1");
    assert!(kill_switch_env_active());
    assert!(kill_switch_active("9.9.9", &revoked));
    std::env::remove_var("KALABOOT_KILL_SWITCH");
    assert!(!kill_switch_active("9.9.9", &revoked));
}
