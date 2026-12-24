//! Feature flags (Group 5, Agent 6) — safe rollout of unfinished or
//! risky features without a new build.
//!
//! Rules:
//! * Every flag has a stable string id and defaults to OFF, except
//!   flags explicitly marked `stable` (shipped behaviour).
//! * A flag is enabled only by an explicit, local opt-in: the
//!   environment variable `KALABOOT_FEATURE_<ID>=1` (for testing /
//!   power users) or an in-memory override set by the Settings dialog.
//!   There is NO remote flag service — KalaBoot must not phone home
//!   (budget 0, no network by default).
//! * Flags never bypass a safety gate: `is_safe_target`, ISO SHA-256
//!   verification and the elevation pre-check cannot be flagged off.
//!   A flag only gates *new* behaviour, never safety.
//! * Flag changes are written to the audit trail (see [`crate::audit`]).

/// One feature flag. `id` is the stable string used in env vars and
/// in the settings file; it never changes once shipped.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FeatureFlag {
    /// Stable id, e.g. `"wue"` → env `KALABOOT_FEATURE_WUE`.
    pub id: &'static str,
    /// Human-readable name.
    pub name: &'static str,
    /// What it gates, in one line.
    pub description: &'static str,
    /// Default state when nothing overrides it.
    pub default_on: bool,
}

/// All flags. Add a row here (and only here) to add a flag.
pub const ALL_FLAGS: &[FeatureFlag] = &[
    FeatureFlag {
        id: "wue",
        name: "Windows To Go (WUE)",
        description: "Windows-To-Go image option in Boot selection.",
        default_on: false,
    },
    FeatureFlag {
        id: "persistence",
        name: "Linux persistence slider",
        description: "Persistent partition for Linux live USBs.",
        default_on: false,
    },
    FeatureFlag {
        id: "badblocks",
        name: "Bad-block check UI",
        description: "Expose 'Check device for bad blocks' in the UI.",
        default_on: false,
    },
    FeatureFlag {
        id: "update_check",
        name: "Update check",
        description: "Check for a new KalaBoot release on startup (network).",
        default_on: false,
    },
    FeatureFlag {
        id: "tutorial_v2",
        name: "Interactive tutorial v2",
        description: "Guided first-run tutorial overlay.",
        default_on: false,
    },
    FeatureFlag {
        id: "secureboot_helper",
        name: "Secure Boot helper",
        description: "Guidance for Secure Boot / MOK enrolment.",
        default_on: false,
    },
    FeatureFlag {
        id: "advanced_drive_props",
        name: "Advanced drive properties",
        description: "'Show advanced drive properties' section.",
        default_on: true, // already-shipped Rufus behaviour
    },
    FeatureFlag {
        id: "white_mode",
        name: "White (light) mode",
        description: "Light theme alongside the black theme.",
        default_on: true, // approved by the user 2026-12-24
    },
];

/// Look a flag up by id. Returns `None` for unknown ids — callers
/// must treat unknown as OFF, never as ON.
pub fn find_flag(id: &str) -> Option<&'static FeatureFlag> {
    ALL_FLAGS.iter().find(|f| f.id == id)
}

/// In-memory flag state: defaults + explicit overrides. The GUI owns
/// one of these; the CLI builds one from the environment.
#[derive(Debug, Clone)]
pub struct FlagSet {
    overrides: Vec<(&'static str, bool)>,
}

impl Default for FlagSet {
    fn default() -> Self {
        FlagSet {
            overrides: Vec::new(),
        }
    }
}

impl FlagSet {
    /// Build from the environment (`KALABOOT_FEATURE_<ID>=1/0`).
    /// Unknown ids in the environment are ignored.
    pub fn from_env() -> Self {
        let mut set = FlagSet::default();
        for flag in ALL_FLAGS {
            let var = format!("KALABOOT_FEATURE_{}", flag.id.to_ascii_uppercase());
            if let Ok(v) = std::env::var(&var) {
                match v.as_str() {
                    "1" | "true" | "on" => set.set(flag.id, true),
                    "0" | "false" | "off" => set.set(flag.id, false),
                    _ => {}
                }
            }
        }
        set
    }

    /// Explicitly set one flag (Settings dialog / tests). Unknown ids
    /// are ignored so a stale settings file cannot invent a flag.
    pub fn set(&mut self, id: &str, enabled: bool) {
        if find_flag(id).is_none() {
            return;
        }
        // `id` must be the 'static id from ALL_FLAGS, not the caller's
        // borrowed string, so look it up first.
        let static_id = find_flag(id).unwrap().id;
        if let Some(slot) = self.overrides.iter_mut().find(|(i, _)| *i == static_id) {
            slot.1 = enabled;
        } else {
            self.overrides.push((static_id, enabled));
        }
    }

    /// Is this flag enabled? Override wins, else the flag's default,
    /// else OFF for unknown ids.
    pub fn is_enabled(&self, id: &str) -> bool {
        if let Some(flag) = find_flag(id) {
            if let Some((_, v)) = self.overrides.iter().find(|(i, _)| *i == id) {
                return *v;
            }
            return flag.default_on;
        }
        false
    }

    /// Every flag with its current state, in `ALL_FLAGS` order. The
    /// Settings dialog renders this list (advanced / power-user
    /// section); changing a row calls [`FlagSet::set`] and writes a
    /// `flag_changed` audit event (see [`crate::audit`]).
    pub fn all_with_state(&self) -> Vec<(&'static FeatureFlag, bool)> {
        ALL_FLAGS
            .iter()
            .map(|f| (f, self.is_enabled(f.id)))
            .collect()
    }
}

/// Kill switch (Group 5 design, level 2 + local brake).
///
/// A bad release is revoked by publishing `KALABOOT-KILL-SWITCH.txt`
/// with the release assets: `{"revoked": ["1.0.0"], "reason": "..."}`.
/// When `update_check` is ON, startup fetches that file; if the
/// running version is in `revoked`, the app warns and disables START.
/// The functions below are the pure, testable core of that check —
/// fetching/parsing the file and disabling START in the GUI is still
/// unwired (see `docs/100-agents-run/group-3/07-kill-switch.md`).
///
/// There is also a local emergency brake: setting the environment
/// variable `KALABOOT_KILL_SWITCH=1` disables START immediately,
/// with no network involved. Either condition revokes the build.

/// Parse the `revoked` version list out of a kill-switch file.
/// Hand-rolled (no serde): finds `"revoked"`, then the quoted
/// strings inside the following `[ ... ]`. Malformed input yields
/// an empty list — a corrupt file must not brick the app by itself;
/// the env brake above is the fail-closed path.
pub fn parse_revoked_versions(text: &str) -> Vec<String> {
    let Some(key) = text.find("\"revoked\"") else {
        return Vec::new();
    };
    let rest = &text[key + "\"revoked\"".len()..];
    let Some(open) = rest.find('[') else {
        return Vec::new();
    };
    let rest = &rest[open + 1..];
    let Some(close) = rest.find(']') else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut chars = rest[..close].chars().peekable();
    while let Some(c) = chars.next() {
        if c == '"' {
            let mut s = String::new();
            for c2 in chars.by_ref() {
                if c2 == '"' {
                    break;
                }
                s.push(c2);
            }
            if !s.is_empty() {
                out.push(s);
            }
        }
    }
    out
}

/// Is the running version in the revoked list?
pub fn version_is_revoked(current_version: &str, revoked: &[String]) -> bool {
    revoked.iter().any(|v| v == current_version)
}

/// Is the local emergency brake set (`KALABOOT_KILL_SWITCH=1`)?
pub fn kill_switch_env_active() -> bool {
    matches!(
        std::env::var("KALABOOT_KILL_SWITCH").as_deref(),
        Ok("1") | Ok("true") | Ok("on")
    )
}

/// Is this build killed — env brake set, or its version revoked?
/// Callers disable START and log `kill_switch_activated` in the
/// audit trail when this returns `true`.
pub fn kill_switch_active(current_version: &str, revoked: &[String]) -> bool {
    kill_switch_env_active() || version_is_revoked(current_version, revoked)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_flag_is_off() {
        let set = FlagSet::default();
        assert!(!set.is_enabled("does_not_exist"));
        assert!(!set.is_enabled(""));
    }

    #[test]
    fn defaults_match_spec() {
        let set = FlagSet::default();
        assert!(!set.is_enabled("wue"));
        assert!(!set.is_enabled("update_check"));
        assert!(set.is_enabled("white_mode"));
        assert!(set.is_enabled("advanced_drive_props"));
    }

    #[test]
    fn override_wins_over_default_and_unknown_ignored() {
        let mut set = FlagSet::default();
        set.set("wue", true);
        set.set("white_mode", false);
        set.set("bogus", true);
        assert!(set.is_enabled("wue"));
        assert!(!set.is_enabled("white_mode"));
        assert!(!set.is_enabled("bogus"));
    }

    #[test]
    fn env_override_is_read() {
        // SAFETY: single-threaded test binary; env is process-global.
        std::env::set_var("KALABOOT_FEATURE_PERSISTENCE", "1");
        let set = FlagSet::from_env();
        assert!(set.is_enabled("persistence"));
        std::env::remove_var("KALABOOT_FEATURE_PERSISTENCE");
        assert!(!FlagSet::from_env().is_enabled("persistence"));
    }

    #[test]
    fn all_with_state_lists_every_flag_once() {
        let mut set = FlagSet::default();
        set.set("wue", true);
        let rows = set.all_with_state();
        assert_eq!(rows.len(), ALL_FLAGS.len());
        assert!(rows.iter().any(|(f, on)| f.id == "wue" && *on));
        assert!(rows.iter().any(|(f, on)| f.id == "white_mode" && *on));
        assert!(rows.iter().any(|(f, on)| f.id == "update_check" && !*on));
    }

    #[test]
    fn kill_switch_parses_revoked_list() {
        let text = "{\"revoked\": [\"1.0.0\", \"1.0.1\"], \"reason\": \"bad write\"}";
        assert_eq!(
            parse_revoked_versions(text),
            vec!["1.0.0".to_string(), "1.0.1".to_string()]
        );
        assert!(parse_revoked_versions("{\"revoked\": []}").is_empty());
        assert!(parse_revoked_versions("not json at all").is_empty());
        assert!(parse_revoked_versions("{\"revoked\": [\"1.0.0\"").is_empty());
    }

    #[test]
    fn kill_switch_revokes_listed_version_only() {
        let revoked = vec!["1.0.0".to_string()];
        assert!(version_is_revoked("1.0.0", &revoked));
        assert!(!version_is_revoked("1.0.1", &revoked));
        assert!(!version_is_revoked("1.0.0", &[]));
    }

    #[test]
    fn kill_switch_env_brake_works() {
        let revoked: Vec<String> = Vec::new();
        assert!(!kill_switch_active("1.0.1", &revoked));
        std::env::set_var("KALABOOT_KILL_SWITCH", "1");
        assert!(kill_switch_env_active());
        assert!(kill_switch_active("1.0.1", &revoked));
        std::env::remove_var("KALABOOT_KILL_SWITCH");
        assert!(!kill_switch_active("1.0.1", &revoked));
        // Revoked version also kills, without the env brake.
        assert!(kill_switch_active("1.0.0", &["1.0.0".to_string()]));
    }
}
