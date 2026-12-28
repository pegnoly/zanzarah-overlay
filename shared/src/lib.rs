//! Shared data structures used by both the CLI and the Tauri desktop app.

mod models;
pub mod error;
pub mod prelude;

use serde::{Deserialize, Serialize};
use crate::prelude::MagicElementType;

/// Runtime configuration for the overlay.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OverlayConfig {
    pub enabled: bool,
    pub opacity: f32,
    pub hotkey: String,
}

impl Default for OverlayConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            opacity: 0.85,
            hotkey: "Ctrl+Shift+O".to_owned(),
        }
    }
}

impl OverlayConfig {
    /// Human-readable one-line summary of the configuration.
    pub fn summary(&self) -> String {
        let state = if self.enabled { "enabled" } else { "disabled" };
        format!(
            "overlay {state} (opacity {:.0}%, hotkey {})",
            self.opacity * 100.0,
            self.hotkey
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_is_serializable() {
        let config = OverlayConfig::default();
        let json = serde_json::to_string(&config).expect("serialize config");
        let parsed: OverlayConfig = serde_json::from_str(&json).expect("deserialize config");
        assert_eq!(parsed, config);
    }

    #[test]
    fn summary_reports_state() {
        let config = OverlayConfig::default();
        assert_eq!(
            config.summary(),
            "overlay enabled (opacity 85%, hotkey Ctrl+Shift+O)"
        );
    }
}
