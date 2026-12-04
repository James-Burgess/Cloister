//! User agent strings for services that reject the default engine.

#[cfg(target_os = "macos")]
use std::sync::OnceLock;

use crate::services::UserAgentPreset;

const CHROME: &str =
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/142.0.0.0 Safari/537.36";
const FIREFOX: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:144.0) Gecko/20100101 Firefox/144.0";

/// Returns the user agent override for a preset, or `None` to keep the engine default.
pub fn for_preset(preset: UserAgentPreset) -> Option<String> {
    match preset {
        UserAgentPreset::Default => None,
        UserAgentPreset::Chrome => Some(CHROME.to_string()),
        UserAgentPreset::Firefox => Some(FIREFOX.to_string()),
        UserAgentPreset::Safari => safari_ua(),
    }
}

/// Safari's UA for a given Safari version.
///
/// WebKit freezes the `AppleWebKit/605.1.15` and `Safari/605.1.15` tokens, so
/// only `Version/` follows the installed Safari. WKWebView's own UA stops
/// short of those tokens, which is why sites such as WhatsApp refuse it.
#[cfg(any(target_os = "macos", test))]
fn safari_ua_for(version: &str) -> String {
    format!(
        "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/{version} Safari/605.1.15"
    )
}

/// Safari only exists on macOS; elsewhere this preset is the engine default.
#[cfg(not(target_os = "macos"))]
fn safari_ua() -> Option<String> {
    None
}

#[cfg(target_os = "macos")]
fn safari_ua() -> Option<String> {
    static UA: OnceLock<Option<String>> = OnceLock::new();
    UA.get_or_init(|| safari_version().map(|version| safari_ua_for(&version))).clone()
}

/// Reads the version of the Safari installed on this Mac, so the UA follows
/// Safari updates instead of pinning a number that goes stale.
#[cfg(target_os = "macos")]
fn safari_version() -> Option<String> {
    for bundle in ["/Applications/Safari.app", "/System/Applications/Safari.app"] {
        let plist = format!("{bundle}/Contents/Info.plist");
        let Ok(output) = std::process::Command::new("/usr/bin/defaults")
            .args(["read", &plist, "CFBundleShortVersionString"])
            .output()
        else {
            continue;
        };
        if output.status.success() {
            let version = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if !version.is_empty() {
                return Some(version);
            }
        }
    }
    log::warn!("could not read the installed Safari version; keeping the engine user agent");
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safari_ua_has_the_tokens_sites_look_for() {
        let ua = safari_ua_for("18.6");
        assert!(ua.contains("Version/18.6"));
        assert!(ua.contains("Safari/605.1.15"));
        assert!(ua.contains("AppleWebKit/605.1.15"));
        assert!(!ua.contains("Chrome/"));
    }

    #[test]
    fn static_presets_return_the_expected_engine() {
        assert_eq!(for_preset(UserAgentPreset::Default), None);
        assert!(for_preset(UserAgentPreset::Chrome).unwrap().contains("Chrome/"));
        assert!(for_preset(UserAgentPreset::Firefox).unwrap().contains("Firefox/"));
    }

    #[cfg(not(target_os = "macos"))]
    #[test]
    fn safari_falls_back_to_the_engine_off_macos() {
        assert_eq!(for_preset(UserAgentPreset::Safari), None);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn safari_reads_the_installed_version() {
        let ua = for_preset(UserAgentPreset::Safari).expect("Safari is installed on macOS");
        assert!(ua.contains("Version/"));
        assert!(ua.contains("Safari/605.1.15"));
    }
}
