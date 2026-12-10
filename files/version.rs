//! Static build info for Vir2 Syncussion Sy 1.

pub const BUILD_VERSION: &str  = "v3.0.17";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "d66ec529191c";
pub const BUILD_TIMESTAMP: u64 = 1753088881;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Vir2 Syncussion Sy 1", BUILD_VERSION, BUILD_CHANNEL)
}
