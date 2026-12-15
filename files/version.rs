//! Static build info for Prodad Heroglyph V4.

pub const BUILD_VERSION: &str  = "v4.3.22";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "e3cb708ed2b1";
pub const BUILD_TIMESTAMP: u64 = 1737809186;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Prodad Heroglyph V4", BUILD_VERSION, BUILD_CHANNEL)
}
