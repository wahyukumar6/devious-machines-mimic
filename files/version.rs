//! Static build info for Devious Machines Mimic.

pub const BUILD_VERSION: &str  = "v3.6.20";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "1e60325f9b28";
pub const BUILD_TIMESTAMP: u64 = 1763515604;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Devious Machines Mimic", BUILD_VERSION, BUILD_CHANNEL)
}
