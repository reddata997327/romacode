// Ported from `egress/egress.go` (the governor; live subset: Profile struct,
// built-in noise profiles, ProfileByName / ProfileFromEnv; the token bucket
// transport itself lives in pace.rs).
//! Egress governor profiles (noise levels) for platform-owned requests.

use std::time::Duration;

/// Profile is one noise level. The zero Profile is off (Go: Profile).
#[derive(Debug, Clone, Default)]
pub struct Profile {
    pub name: String,
    pub rps: f64,          // token refill per host, requests per second; 0 = off
    pub burst: i64,        // bucket size per host
    pub max_per_host: i64, // requests in flight per host
    pub max_global: i64,   // requests in flight across all hosts
    pub jitter: f64,
    pub cache_ttl_secs: u64, // per-task cache of identical GETs; 0 = coalescing only
    pub max_retries: i64,  // retries after a 429/503
    pub base_delay_ms: u64,
    pub max_delay_ms: u64,
    pub user_agent: String,
}

/// MaxJitter caps the jitter of one send (Go: 250ms).
pub const MAX_JITTER_MS: u64 = 250;

/// Built-in profiles besides off (Go: Profiles map).
pub fn builtin_profiles() -> Vec<Profile> {
    vec![
        Profile {
            name: "quiet".into(), rps: 2.0, burst: 4, max_per_host: 1, max_global: 8,
            jitter: 0.5, cache_ttl_secs: 60, max_retries: 3,
            base_delay_ms: 2000, max_delay_ms: 60000, user_agent: String::new(),
        },
        Profile {
            name: "balanced".into(), rps: 5.0, burst: 10, max_per_host: 2, max_global: 16,
            jitter: 0.2, cache_ttl_secs: 30, max_retries: 3,
            base_delay_ms: 1000, max_delay_ms: 30000, user_agent: String::new(),
        },
        Profile {
            name: "aggressive".into(), rps: 20.0, burst: 40, max_per_host: 4, max_global: 32,
            jitter: 0.1, cache_ttl_secs: 10, max_retries: 2,
            base_delay_ms: 500, max_delay_ms: 10000, user_agent: String::new(),
        },
    ]
}

/// ProfileByName returns (off, quiet, balanced or aggressive, any case);
/// ok is false for any other name.
pub fn profile_by_name(name: &str) -> (Profile, bool) {
    let name = name.trim().to_lowercase();
    if name == "off" {
        return (Profile { name: "off".into(), ..Default::default() }, true);
    }
    let mut p = match builtin_profiles().into_iter().find(|p| p.name == name) {
        Some(p) => p,
        None => return (Profile { name: "off".into(), ..Default::default() }, false),
    };
    match std::env::var("Roma_TARGET_USER_AGENT") {
        Ok(ua) if !ua.trim().is_empty() && !ua.chars().any(|c| c.is_control()) => {
            p.user_agent = ua;
        }
        Ok(ua) if ua.chars().any(|c| c.is_control()) => {
            // Go logs a warning and ignores the value
        }
        _ => {}
    }
    (p, true)
}

/// ProfileFromEnv returns the profile Roma_NOISE_PROFILE names.
pub fn profile_from_env() -> Profile {
    let name = std::env::var("Roma_NOISE_PROFILE").unwrap_or_default();
    let name = name.trim().to_string();
    let (p, ok) = profile_by_name(&name);
    if !ok && !name.is_empty() {
        eprintln!("[egress] unknown noise profile {name:?}, using off");
    }
    p
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn profile_lookup() {
        let (p, ok) = profile_by_name("quiet");
        assert!(ok && p.rps == 2.0);
        let (p2, ok2) = profile_by_name("AGGRESSIVE");
        assert!(ok2 && p2.rps == 20.0);
        let (_, ok3) = profile_by_name("bogus");
        assert!(!ok3);
        let (_, ok5) = profile_by_name("off");
        assert!(ok5);
    }
}
