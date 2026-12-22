//! Static build info for Waves Chris Lord Alge Bundle.

pub const BUILD_VERSION: &str  = "v3.4.5";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "2a2205a2ee31";
pub const BUILD_TIMESTAMP: u64 = 1737206222;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Waves Chris Lord Alge Bundle", BUILD_VERSION, BUILD_CHANNEL)
}
