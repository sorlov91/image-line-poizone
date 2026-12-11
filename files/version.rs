//! Static build info for Image Line Poizone.

pub const BUILD_VERSION: &str  = "v1.7.17";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "24b11104b7d9";
pub const BUILD_TIMESTAMP: u64 = 1729287225;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Image Line Poizone", BUILD_VERSION, BUILD_CHANNEL)
}
