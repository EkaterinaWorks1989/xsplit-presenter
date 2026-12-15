//! Static build info for Xsplit Presenter.

pub const BUILD_VERSION: &str  = "v2.7.18";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "69e33044585d";
pub const BUILD_TIMESTAMP: u64 = 1754571180;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Xsplit Presenter", BUILD_VERSION, BUILD_CHANNEL)
}
