//! # Persistence Module
//!
//! Handles saving and loading metrics data to/from JSON files

use collector::SystemMetrics;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;
use tracing::{debug, warn};

/// Maximum number of metrics to keep in memory/file
const MAX_STORED_METRICS: usize = 1000;

/// Container for stored metrics
#[derive(Debug, Serialize, Deserialize)]
pub struct MetricsStore {
    pub metrics: Vec<SystemMetrics>,
}

impl MetricsStore {
    pub fn new() -> Self {
        Self {
            metrics: Vec::new(),
        }
    }

    /// Adds a new metric, maintaining the maximum size
    pub fn add(&mut self, metric: SystemMetrics) {
        self.metrics.push(metric);
        if self.metrics.len() > MAX_STORED_METRICS {
            self.metrics.remove(0);
        }
    }

    /// Loads metrics from a JSON file
    pub fn load_from_file<P: AsRef<Path>>(path: P) -> anyhow::Result<Self> {
        let content = fs::read_to_string(path)?;
        let store: MetricsStore = serde_json::from_str(&content)?;
        debug!("Loaded {} metrics from file", store.metrics.len());
        Ok(store)
    }

    /// Saves metrics to a JSON file
    pub fn save_to_file<P: AsRef<Path>>(&self, path: P) -> anyhow::Result<()> {
        let content = serde_json::to_string_pretty(self)?;
        fs::write(path, content)?;
        debug!("Saved {} metrics to file", self.metrics.len());
        Ok(())
    }
}

impl Default for MetricsStore {
    fn default() -> Self {
        Self::new()
    }
}

/// Periodically saves metrics to disk
pub async fn save_metrics_periodically<P: AsRef<Path>>(
    path: P,
    mut receiver: tokio::sync::mpsc::Receiver<SystemMetrics>,
) {
    let mut store = MetricsStore::load_from_file(&path).unwrap_or_default();

    while let Some(metric) = receiver.recv().await {
        store.add(metric);

        // Save every 10 metrics to reduce I/O
        if store.metrics.len() % 10 == 0 {
            if let Err(e) = store.save_to_file(&path) {
                warn!("Failed to save metrics: {}", e);
            }
        }
    }

    // Final save on shutdown
    let _ = store.save_to_file(&path);
}
