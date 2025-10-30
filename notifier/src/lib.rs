//! # Notifier Module
//!
//! The notifier module handles alert delivery through multiple channels:
//! - Local desktop notifications (via notify-rust on supported platforms)
//! - Discord webhooks (via HTTP POST)
//!
//! Notifications are sent when anomalies are detected by the analyzer.

use analyzer::Anomaly;
use serde::{Deserialize, Serialize};
use tracing::{error, info, warn};

/// Configuration for the notifier
#[derive(Debug, Clone)]
pub struct NotifierConfig {
    /// Enable local desktop notifications
    pub enable_local: bool,
    /// Discord webhook URL (optional)
    pub webhook_url: Option<String>,
}

impl Default for NotifierConfig {
    fn default() -> Self {
        Self {
            enable_local: true,
            webhook_url: None,
        }
    }
}

/// Discord webhook payload structure
#[derive(Debug, Serialize, Deserialize)]
struct DiscordWebhook {
    content: String,
    username: Option<String>,
}

/// Notifier handles sending alerts through configured channels
pub struct Notifier {
    config: NotifierConfig,
    client: reqwest::Client,
}

impl Notifier {
    /// Creates a new Notifier with the given configuration
    pub fn new(config: NotifierConfig) -> Self {
        Self {
            config,
            client: reqwest::Client::new(),
        }
    }

    /// Sends notifications for detected anomalies
    pub async fn notify(&self, anomalies: &[Anomaly]) {
        for anomaly in anomalies {
            // Send local notification
            if self.config.enable_local {
                self.send_local_notification(anomaly);
            }

            // Send webhook notification
            if let Some(webhook_url) = &self.config.webhook_url {
                if let Err(e) = self.send_webhook_notification(webhook_url, anomaly).await {
                    error!("Failed to send webhook notification: {}", e);
                }
            }
        }
    }

    /// Sends a local desktop notification
    #[cfg(not(target_os = "macos"))]
    fn send_local_notification(&self, anomaly: &Anomaly) {
        use notify_rust::Notification;

        let summary = match anomaly.anomaly_type {
            analyzer::AnomalyType::CpuSpike => "CPU Spike Alert",
            analyzer::AnomalyType::MemorySpike => "Memory Spike Alert",
            analyzer::AnomalyType::NetworkSpike => "Network Spike Alert",
        };

        match Notification::new()
            .summary(summary)
            .body(&anomaly.message)
            .timeout(5000)
            .show()
        {
            Ok(_) => info!("Local notification sent: {}", anomaly.message),
            Err(e) => warn!("Failed to send local notification: {}", e),
        }
    }

    /// Sends a local desktop notification (macOS fallback - logs only)
    #[cfg(target_os = "macos")]
    fn send_local_notification(&self, anomaly: &Anomaly) {
        // On macOS, notify-rust has compatibility issues, so we'll just log
        info!("⚠️  ALERT: {}", anomaly.message);
        
        // You could use macOS-specific notification APIs here via system commands
        // For now, we'll keep it simple with logging
        let _ = std::process::Command::new("osascript")
            .arg("-e")
            .arg(format!(
                "display notification \"{}\" with title \"RustPulse Alert\"",
                anomaly.message
            ))
            .output();
    }

    /// Sends a webhook notification to Discord
    async fn send_webhook_notification(
        &self,
        webhook_url: &str,
        anomaly: &Anomaly,
    ) -> anyhow::Result<()> {
        let payload = DiscordWebhook {
            content: format!("🚨 **RustPulse Alert**\n{}", anomaly.message),
            username: Some("RustPulse Monitor".to_string()),
        };

        let response = self
            .client
            .post(webhook_url)
            .json(&payload)
            .send()
            .await?;

        if response.status().is_success() {
            info!("Webhook notification sent successfully");
        } else {
            warn!("Webhook returned status: {}", response.status());
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_notifier_creation() {
        let config = NotifierConfig {
            enable_local: true,
            webhook_url: Some("https://discord.com/api/webhooks/test".to_string()),
        };
        let notifier = Notifier::new(config);
        assert!(notifier.config.enable_local);
    }
}
