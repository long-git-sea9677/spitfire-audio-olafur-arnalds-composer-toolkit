//! Static build info for Spitfire Audio Olafur Arnalds Composer Toolkit.

pub const BUILD_VERSION: &str  = "v1.2.26";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "9452ec7ba9a9";
pub const BUILD_TIMESTAMP: u64 = 1713110228;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Spitfire Audio Olafur Arnalds Composer Toolkit", BUILD_VERSION, BUILD_CHANNEL)
}
