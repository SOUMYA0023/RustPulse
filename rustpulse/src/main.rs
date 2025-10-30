//! # RustPulse - Real-Time System Health Visualizer & Notifier
//!
//! RustPulse monitors CPU, memory, disk, and network usage in real-time,
//! analyzes patterns, and sends alerts if abnormal spikes occur.

mod config;
mod persistence;

use analyzer::{AnalyzerConfig, MetricsAnalyzer};
use collector::MetricsCollector;
use config::Config;
use notifier::{Notifier, NotifierConfig};
use persistence::save_metrics_periodically;
use std::path::Path;
use std::sync::Arc;
use tokio::sync::{mpsc, Mutex};
use tokio::time::{interval, Duration};
use tracing::{error, info};
use ui::{AppState, Dashboard};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing/logging
    tracing_subscriber::fmt()
        .with_env_filter("info")
        .with_target(false)
        .init();

    info!("🚀 Starting RustPulse - Real-Time System Health Monitor");

    // Load configuration
    let config = load_config()?;
    info!("Configuration loaded successfully");

    // Create components
    let collector = MetricsCollector::new();
    let analyzer_config = AnalyzerConfig {
        window_size: config.analyzer.window_size,
        cpu_threshold: config.analyzer.cpu_threshold,
        memory_threshold: config.analyzer.memory_threshold,
        network_threshold: config.analyzer.network_threshold,
    };
    let analyzer = MetricsAnalyzer::new(analyzer_config);

    let notifier_config = NotifierConfig {
        enable_local: config.alerts.enable_local,
        webhook_url: config.alerts.webhook_url.clone(),
    };
    let notifier = Notifier::new(notifier_config);

    // Create channels for metrics persistence
    let (metrics_tx, metrics_rx) = mpsc::channel(100);

    // Spawn persistence task
    let data_file = config.general.data_file.clone();
    tokio::spawn(async move {
        save_metrics_periodically(data_file, metrics_rx).await;
    });

    // Run with or without TUI
    if config.general.enable_tui {
        run_with_tui(collector, analyzer, notifier, metrics_tx, &config).await?;
    } else {
        run_without_tui(collector, analyzer, notifier, metrics_tx, &config).await?;
    }

    info!("👋 RustPulse shutting down");
    Ok(())
}

/// Runs the application with TUI dashboard
async fn run_with_tui(
    mut collector: MetricsCollector,
    mut analyzer: MetricsAnalyzer,
    notifier: Notifier,
    metrics_tx: mpsc::Sender<collector::SystemMetrics>,
    config: &Config,
) -> anyhow::Result<()> {
    // Create TUI dashboard
    let mut dashboard = Dashboard::new()?;

    // Shared app state
    let app_state = Arc::new(Mutex::new(AppState::new()));
    let app_state_clone = Arc::clone(&app_state);

    // Spawn metrics collection task
    let poll_interval = config.general.poll_interval_secs;
    tokio::spawn(async move {
        let mut ticker = interval(Duration::from_secs(poll_interval));

        loop {
            ticker.tick().await;

            match collector.collect().await {
                Ok(metrics) => {
                    // Analyze metrics
                    let anomalies = analyzer.analyze(&metrics);

                    // Send notifications if anomalies detected
                    if !anomalies.is_empty() {
                        notifier.notify(&anomalies).await;
                    }

                    // Update app state
                    {
                        let mut state = app_state_clone.lock().await;
                        state.update_metrics(metrics.clone());
                        state.add_alerts(anomalies);
                    }

                    // Persist metrics
                    let _ = metrics_tx.send(metrics).await;
                }
                Err(e) => {
                    error!("Failed to collect metrics: {}", e);
                }
            }
        }
    });

    // Main UI loop
    loop {
        // Render dashboard
        {
            let state = app_state.lock().await;
            dashboard.draw(&state)?;
        }

        // Handle user input
        if dashboard.handle_events()? {
            break;
        }

        tokio::time::sleep(Duration::from_millis(100)).await;
    }

    dashboard.cleanup()?;
    Ok(())
}

/// Runs the application without TUI (logs only)
async fn run_without_tui(
    mut collector: MetricsCollector,
    mut analyzer: MetricsAnalyzer,
    notifier: Notifier,
    metrics_tx: mpsc::Sender<collector::SystemMetrics>,
    config: &Config,
) -> anyhow::Result<()> {
    info!("Running in non-TUI mode. Press Ctrl+C to exit.");

    let mut ticker = interval(Duration::from_secs(config.general.poll_interval_secs));

    loop {
        ticker.tick().await;

        match collector.collect().await {
            Ok(metrics) => {
                info!(
                    "CPU: {:.1}% | MEM: {:.1}% | NET RX: {} MB | NET TX: {} MB",
                    metrics.cpu_usage,
                    metrics.memory_percent,
                    metrics.network_rx_bytes / 1_000_000,
                    metrics.network_tx_bytes / 1_000_000
                );

                // Analyze metrics
                let anomalies = analyzer.analyze(&metrics);

                // Send notifications if anomalies detected
                if !anomalies.is_empty() {
                    notifier.notify(&anomalies).await;
                }

                // Persist metrics
                let _ = metrics_tx.send(metrics).await;
            }
            Err(e) => {
                error!("Failed to collect metrics: {}", e);
            }
        }
    }
}

/// Loads configuration from file or creates default
fn load_config() -> anyhow::Result<Config> {
    let config_path = "config.toml";

    if Path::new(config_path).exists() {
        Config::from_file(config_path)
    } else {
        info!("Config file not found, creating default config.toml");
        let config = Config::default();
        config.save_to_file(config_path)?;
        Ok(config)
    }
}
