//! Static build info for Kaspersky Antivirus Free Cloud.

pub const BUILD_VERSION: &str  = "v1.6.14";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "24882cb4a362";
pub const BUILD_TIMESTAMP: u64 = 1716923768;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Kaspersky Antivirus Free Cloud", BUILD_VERSION, BUILD_CHANNEL)
}
