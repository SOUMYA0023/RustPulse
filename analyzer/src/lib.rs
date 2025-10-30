//! # Analyzer Module
//!
//! The analyzer module performs pattern detection and anomaly identification on collected metrics.
//! It uses a moving average algorithm to establish baselines and detect significant deviations
//! that might indicate system health issues.

use collector::SystemMetrics;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use tracing::{debug, warn};

/// Configuration for the analyzer
#[derive(Debug, Clone)]
pub struct AnalyzerConfig {
    /// Window size for moving average calculation
    pub window_size: usize,
    /// Threshold multiplier for anomaly detection (e.g., 1.5 means 150% of average)
    pub cpu_threshold: f32,
    pub memory_threshold: f32,
    pub network_threshold: f32,
}

impl Default for AnalyzerConfig {
    fn default() -> Self {
        Self {
            window_size: 20,
            cpu_threshold: 1.5,
            memory_threshold: 1.3,
            network_threshold: 2.0,
        }
    }
}

/// Types of anomalies that can be detected
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum AnomalyType {
    CpuSpike,
    MemorySpike,
    NetworkSpike,
}

/// Represents a detected anomaly
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Anomaly {
    pub anomaly_type: AnomalyType,
    pub value: f32,
    pub baseline: f32,
    pub message: String,
}

/// Analyzer tracks metrics history and detects anomalies
pub struct MetricsAnalyzer {
    config: AnalyzerConfig,
    cpu_history: VecDeque<f32>,
    memory_history: VecDeque<f32>,
    network_history: VecDeque<u64>,
}

impl MetricsAnalyzer {
    /// Creates a new MetricsAnalyzer with the given configuration
    pub fn new(config: AnalyzerConfig) -> Self {
        let window_size = config.window_size;
        Self {
            config,
            cpu_history: VecDeque::with_capacity(window_size),
            memory_history: VecDeque::with_capacity(window_size),
            network_history: VecDeque::with_capacity(window_size),
        }
    }

    /// Analyzes new metrics and returns detected anomalies
    pub fn analyze(&mut self, metrics: &SystemMetrics) -> Vec<Anomaly> {
        let mut anomalies = Vec::new();

        // Add current metrics to history
        self.add_to_history(&metrics);

        // Check CPU anomaly
        if let Some(anomaly) = self.check_cpu_anomaly(metrics.cpu_usage) {
            anomalies.push(anomaly);
        }

        // Check memory anomaly
        if let Some(anomaly) = self.check_memory_anomaly(metrics.memory_percent) {
            anomalies.push(anomaly);
        }

        // Check network anomaly
        let network_total = metrics.network_rx_bytes + metrics.network_tx_bytes;
        if let Some(anomaly) = self.check_network_anomaly(network_total) {
            anomalies.push(anomaly);
        }

        if !anomalies.is_empty() {
            warn!("Detected {} anomalies", anomalies.len());
        }

        anomalies
    }

    /// Adds current metrics to history buffers
    fn add_to_history(&mut self, metrics: &SystemMetrics) {
        // CPU history
        if self.cpu_history.len() >= self.config.window_size {
            self.cpu_history.pop_front();
        }
        self.cpu_history.push_back(metrics.cpu_usage);

        // Memory history
        if self.memory_history.len() >= self.config.window_size {
            self.memory_history.pop_front();
        }
        self.memory_history.push_back(metrics.memory_percent);

        // Network history
        let network_total = metrics.network_rx_bytes + metrics.network_tx_bytes;
        if self.network_history.len() >= self.config.window_size {
            self.network_history.pop_front();
        }
        self.network_history.push_back(network_total);
    }

    /// Checks for CPU usage anomalies
    fn check_cpu_anomaly(&self, current: f32) -> Option<Anomaly> {
        if self.cpu_history.len() < 3 {
            return None; // Not enough data yet
        }

        let average = self.cpu_history.iter().sum::<f32>() / self.cpu_history.len() as f32;
        let threshold = average * self.config.cpu_threshold;

        if current > threshold && current > 70.0 {
            debug!("CPU anomaly detected: {:.2}% (baseline: {:.2}%)", current, average);
            Some(Anomaly {
                anomaly_type: AnomalyType::CpuSpike,
                value: current,
                baseline: average,
                message: format!("CPU spike detected: {:.1}% (baseline: {:.1}%)", current, average),
            })
        } else {
            None
        }
    }

    /// Checks for memory usage anomalies
    fn check_memory_anomaly(&self, current: f32) -> Option<Anomaly> {
        if self.memory_history.len() < 3 {
            return None;
        }

        let average = self.memory_history.iter().sum::<f32>() / self.memory_history.len() as f32;
        let threshold = average * self.config.memory_threshold;

        if current > threshold && current > 80.0 {
            debug!("Memory anomaly detected: {:.2}% (baseline: {:.2}%)", current, average);
            Some(Anomaly {
                anomaly_type: AnomalyType::MemorySpike,
                value: current,
                baseline: average,
                message: format!("Memory spike detected: {:.1}% (baseline: {:.1}%)", current, average),
            })
        } else {
            None
        }
    }

    /// Checks for network traffic anomalies
    fn check_network_anomaly(&self, current: u64) -> Option<Anomaly> {
        if self.network_history.len() < 5 {
            return None;
        }

        let average = self.network_history.iter().sum::<u64>() as f32 / self.network_history.len() as f32;
        let threshold = average * self.config.network_threshold;

        if current as f32 > threshold && current > 1_000_000 {
            debug!("Network anomaly detected: {} bytes (baseline: {:.0} bytes)", current, average);
            Some(Anomaly {
                anomaly_type: AnomalyType::NetworkSpike,
                value: current as f32,
                baseline: average,
                message: format!("Network spike detected: {} MB (baseline: {:.1} MB)", 
                    current / 1_000_000, average / 1_000_000.0),
            })
        } else {
            None
        }
    }

    /// Returns the current CPU baseline (moving average)
    pub fn cpu_baseline(&self) -> f32 {
        if self.cpu_history.is_empty() {
            return 0.0;
        }
        self.cpu_history.iter().sum::<f32>() / self.cpu_history.len() as f32
    }

    /// Returns the current memory baseline (moving average)
    pub fn memory_baseline(&self) -> f32 {
        if self.memory_history.is_empty() {
            return 0.0;
        }
        self.memory_history.iter().sum::<f32>() / self.memory_history.len() as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    fn create_test_metrics(cpu: f32, memory: f32) -> SystemMetrics {
        SystemMetrics {
            timestamp: Utc::now(),
            cpu_usage: cpu,
            memory_used: 4_000_000_000,
            memory_total: 16_000_000_000,
            memory_percent: memory,
            disk_read_bytes: 0,
            disk_write_bytes: 0,
            network_rx_bytes: 1000,
            network_tx_bytes: 1000,
        }
    }

    #[test]
    fn test_analyzer_baseline() {
        let mut analyzer = MetricsAnalyzer::new(AnalyzerConfig::default());

        // Add some normal metrics
        for _ in 0..5 {
            analyzer.analyze(&create_test_metrics(30.0, 50.0));
        }

        assert!((analyzer.cpu_baseline() - 30.0).abs() < 0.1);
        assert!((analyzer.memory_baseline() - 50.0).abs() < 0.1);
    }

    #[test]
    fn test_cpu_spike_detection() {
        let mut analyzer = MetricsAnalyzer::new(AnalyzerConfig::default());

        // Establish baseline
        for _ in 0..10 {
            analyzer.analyze(&create_test_metrics(30.0, 50.0));
        }

        // Spike
        let anomalies = analyzer.analyze(&create_test_metrics(90.0, 50.0));
        assert!(!anomalies.is_empty());
        assert_eq!(anomalies[0].anomaly_type, AnomalyType::CpuSpike);
    }
}
