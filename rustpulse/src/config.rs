//! # Configuration Module
//!
//! Handles loading and parsing of the config.toml file

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

/// Main configuration structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// General application settings
    pub general: GeneralConfig,
    /// Analyzer settings
    pub analyzer: AnalyzerSettings,
    /// Alert settings
    pub alerts: AlertSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneralConfig {
    /// How often to poll metrics (in seconds)
    pub poll_interval_secs: u64,
    /// Path to save metrics data
    pub data_file: String,
    /// Enable TUI dashboard
    pub enable_tui: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalyzerSettings {
    /// Window size for moving average
    pub window_size: usize,
    /// CPU threshold multiplier
    pub cpu_threshold: f32,
    /// Memory threshold multiplier
    pub memory_threshold: f32,
    /// Network threshold multiplier
    pub network_threshold: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertSettings {
    /// Enable local notifications
    pub enable_local: bool,
    /// Discord webhook URL (optional)
    pub webhook_url: Option<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            general: GeneralConfig {
                poll_interval_secs: 2,
                data_file: "data.json".to_string(),
                enable_tui: true,
            },
            analyzer: AnalyzerSettings {
                window_size: 20,
                cpu_threshold: 1.5,
                memory_threshold: 1.3,
                network_threshold: 2.0,
            },
            alerts: AlertSettings {
                enable_local: true,
                webhook_url: None,
            },
        }
    }
}

impl Config {
    /// Loads configuration from a TOML file
    pub fn from_file<P: AsRef<Path>>(path: P) -> anyhow::Result<Self> {
        let content = fs::read_to_string(path)?;
        let config: Config = toml::from_str(&content)?;
        Ok(config)
    }

    /// Saves the current configuration to a TOML file
    pub fn save_to_file<P: AsRef<Path>>(&self, path: P) -> anyhow::Result<()> {
        let content = toml::to_string_pretty(self)?;
        fs::write(path, content)?;
        Ok(())
    }
}
