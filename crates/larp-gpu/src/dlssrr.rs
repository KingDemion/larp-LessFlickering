//! Opt-in configuration for NVIDIA DLSS Ray Reconstruction.
//!
//! This module deliberately does not claim that Ray Reconstruction is active.
//! It records the user's request only. The actual Streamline feature lifecycle
//! and per-frame resource tagging must be added once the title's required
//! noisy-lighting and guide buffers have been identified and validated.

use std::sync::OnceLock;

/// What the user asks Larp to do with DLSS Ray Reconstruction.
///
/// `Auto` is the default so a future implementation can enable RR only when
/// the runtime, adapter and complete input set are available. At present, no
/// variant enables an RR dispatch: this is configuration scaffolding only.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Request {
    /// Do not attempt Ray Reconstruction.
    Disabled,
    /// Enable it only when the complete integration is available.
    Auto,
    /// Explicitly request it; unsupported setups must still fall back safely.
    Enabled,
}

/// The process-wide `LARP_DLSS_RR` request.
///
/// Accepted values are `0`, `off`, `false`, `disabled`; `1`, `on`, `true`,
/// `enabled`; and `auto`. Missing or unrecognised values select `Auto`. This
/// setting is intentionally separate from whether RR is supported or running.
pub fn request() -> Request {
    static REQUEST: OnceLock<Request> = OnceLock::new();
    *REQUEST.get_or_init(|| parse_request(std::env::var("LARP_DLSS_RR").ok().as_deref()))
}

fn parse_request(value: Option<&str>) -> Request {
    match value.map(str::trim).map(str::to_ascii_lowercase).as_deref() {
        Some("0" | "off" | "false" | "disabled") => Request::Disabled,
        Some("1" | "on" | "true" | "enabled") => Request::Enabled,
        Some("auto") | None | Some("") => Request::Auto,
        // A typo must not force-enable an experimental renderer feature.
        Some(_) => Request::Auto,
    }
}

#[cfg(test)]
mod tests {
    use super::{Request, parse_request};

    #[test]
    fn parses_disabled_values() {
        for value in ["0", " off ", "FALSE", "disabled"] {
            assert_eq!(parse_request(Some(value)), Request::Disabled, "{value}");
        }
    }

    #[test]
    fn parses_enabled_values_as_a_request_only() {
        for value in ["1", "on", "TRUE", "enabled"] {
            assert_eq!(parse_request(Some(value)), Request::Enabled, "{value}");
        }
    }

    #[test]
    fn defaults_safely_to_auto() {
        for value in [None, Some(""), Some("auto"), Some("typo")] {
            assert_eq!(parse_request(value), Request::Auto, "{value:?}");
        }
    }
}
