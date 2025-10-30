//! # Collector Module
//!
//! The collector module is responsible for gathering real-time system metrics including:
//! - CPU usage percentage
//! - Memory (RAM) usage
//! - Disk I/O statistics
//! - Network traffic (upload/download)
//!
//! All metrics are collected asynchronously using tokio and the sysinfo crate.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sysinfo::{Networks, System};
use tracing::{debug, info};

/// Represents a complete snapshot of system metrics at a specific point in time
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemMetrics {
    /// Timestamp when metrics were collected
    pub timestamp: DateTime<Utc>,
    /// CPU usage percentage (0.0 - 100.0)
    pub cpu_usage: f32,
    /// Memory usage in bytes
    pub memory_used: u64,
    /// Total memory available in bytes
    pub memory_total: u64,
    /// Memory usage percentage (0.0 - 100.0)
    pub memory_percent: f32,
    /// Disk read bytes per second
    pub disk_read_bytes: u64,
    /// Disk write bytes per second
    pub disk_write_bytes: u64,
    /// Network bytes received
    pub network_rx_bytes: u64,
    /// Network bytes transmitted
    pub network_tx_bytes: u64,
}

/// MetricsCollector handles the collection of system metrics
pub struct MetricsCollector {
    system: System,
    networks: Networks,
    last_network_rx: u64,
    last_network_tx: u64,
}

impl MetricsCollector {
    /// Creates a new MetricsCollector instance
    pub fn new() -> Self {
        info!("Initializing MetricsCollector");
        let mut system = System::new_all();
        system.refresh_all();
        
        let networks = Networks::new_with_refreshed_list();
        
        Self {
            system,
            networks,
            last_network_rx: 0,
            last_network_tx: 0,
        }
    }

    /// Collects current system metrics
    ///
    /// This method refreshes all system information and returns a SystemMetrics snapshot.
    /// It should be called periodically based on the configured polling interval.
    pub async fn collect(&mut self) -> anyhow::Result<SystemMetrics> {
        debug!("Collecting system metrics");

        // Refresh system information
        self.system.refresh_cpu();
        self.system.refresh_memory();
        
        // Give CPU time to calculate usage
        tokio::time::sleep(tokio::time::Duration::from_millis(200)).await;
        self.system.refresh_cpu();

        // Calculate CPU usage (average across all cores)
        let cpu_usage = self.system.global_cpu_info().cpu_usage();

        // Memory metrics
        let memory_used = self.system.used_memory();
        let memory_total = self.system.total_memory();
        let memory_percent = (memory_used as f64 / memory_total as f64 * 100.0) as f32;

        // Disk I/O metrics (simplified - reading from system stats)
        let disk_read_bytes = 0; // Placeholder - sysinfo doesn't provide real-time disk I/O easily
        let disk_write_bytes = 0; // In production, you might use platform-specific APIs

        // Network metrics
        self.networks.refresh();
        let mut total_rx = 0u64;
        let mut total_tx = 0u64;

        for (_interface_name, network) in self.networks.iter() {
            total_rx += network.total_received();
            total_tx += network.total_transmitted();
        }

        // Calculate delta for this collection cycle
        let network_rx_bytes = total_rx.saturating_sub(self.last_network_rx);
        let network_tx_bytes = total_tx.saturating_sub(self.last_network_tx);

        self.last_network_rx = total_rx;
        self.last_network_tx = total_tx;

        let metrics = SystemMetrics {
            timestamp: Utc::now(),
            cpu_usage,
            memory_used,
            memory_total,
            memory_percent,
            disk_read_bytes,
            disk_write_bytes,
            network_rx_bytes,
            network_tx_bytes,
        };

        debug!("Metrics collected: CPU={:.2}%, MEM={:.2}%", cpu_usage, memory_percent);

        Ok(metrics)
    }

    /// Returns the current number of CPU cores
    pub fn cpu_count(&self) -> usize {
        self.system.cpus().len()
    }
}

impl Default for MetricsCollector {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_metrics_collection() {
        let mut collector = MetricsCollector::new();
        let metrics = collector.collect().await.unwrap();

        assert!(metrics.cpu_usage >= 0.0 && metrics.cpu_usage <= 100.0);
        assert!(metrics.memory_total > 0);
        assert!(metrics.memory_percent >= 0.0 && metrics.memory_percent <= 100.0);
    }

    #[test]
    fn test_cpu_count() {
        let collector = MetricsCollector::new();
        assert!(collector.cpu_count() > 0);
    }
}
