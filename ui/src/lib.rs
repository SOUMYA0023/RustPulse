//! # UI Module
//!
//! The UI module provides a terminal-based dashboard using ratatui.
//! It displays real-time system metrics and active alerts in a clean, organized layout.

use analyzer::{Anomaly, AnomalyType};
use chrono::{DateTime, Utc};
use collector::SystemMetrics;
use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Gauge, List, ListItem, Paragraph},
    Frame, Terminal,
};
use std::collections::VecDeque;
use std::io;

const MAX_ALERTS: usize = 10;
const MAX_HISTORY: usize = 60;

/// Holds the application state for the TUI
pub struct AppState {
    pub current_metrics: Option<SystemMetrics>,
    pub alerts: VecDeque<(DateTime<Utc>, Anomaly)>,
    pub cpu_history: VecDeque<f32>,
    pub memory_history: VecDeque<f32>,
    pub should_quit: bool,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            current_metrics: None,
            alerts: VecDeque::with_capacity(MAX_ALERTS),
            cpu_history: VecDeque::with_capacity(MAX_HISTORY),
            memory_history: VecDeque::with_capacity(MAX_HISTORY),
            should_quit: false,
        }
    }

    /// Updates the state with new metrics
    pub fn update_metrics(&mut self, metrics: SystemMetrics) {
        // Update history
        if self.cpu_history.len() >= MAX_HISTORY {
            self.cpu_history.pop_front();
        }
        self.cpu_history.push_back(metrics.cpu_usage);

        if self.memory_history.len() >= MAX_HISTORY {
            self.memory_history.pop_front();
        }
        self.memory_history.push_back(metrics.memory_percent);

        self.current_metrics = Some(metrics);
    }

    /// Adds a new alert to the list
    pub fn add_alert(&mut self, anomaly: Anomaly) {
        if self.alerts.len() >= MAX_ALERTS {
            self.alerts.pop_front();
        }
        self.alerts.push_back((Utc::now(), anomaly));
    }

    /// Adds multiple alerts
    pub fn add_alerts(&mut self, anomalies: Vec<Anomaly>) {
        for anomaly in anomalies {
            self.add_alert(anomaly);
        }
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

/// Dashboard manages the TUI rendering
pub struct Dashboard {
    terminal: Terminal<CrosstermBackend<io::Stdout>>,
}

impl Dashboard {
    /// Creates a new Dashboard and initializes the terminal
    pub fn new() -> anyhow::Result<Self> {
        enable_raw_mode()?;
        let mut stdout = io::stdout();
        execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
        let backend = CrosstermBackend::new(stdout);
        let terminal = Terminal::new(backend)?;

        Ok(Self { terminal })
    }

    /// Renders the dashboard UI
    pub fn draw(&mut self, state: &AppState) -> anyhow::Result<()> {
        self.terminal.draw(|f| {
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(3),  // Header
                    Constraint::Length(5),  // CPU
                    Constraint::Length(5),  // Memory
                    Constraint::Length(5),  // Network
                    Constraint::Min(10),    // Alerts
                ])
                .split(f.size());

            render_header(f, chunks[0]);

            if let Some(metrics) = &state.current_metrics {
                render_cpu_gauge(f, chunks[1], metrics);
                render_memory_gauge(f, chunks[2], metrics);
                render_network_info(f, chunks[3], metrics);
            }

            render_alerts(f, chunks[4], &state.alerts);
        })?;

        Ok(())
    }

    /// Checks for user input (e.g., quit command)
    pub fn handle_events(&self) -> anyhow::Result<bool> {
        if event::poll(std::time::Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                if key.code == KeyCode::Char('q') || key.code == KeyCode::Esc {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// Restores the terminal to its original state
    pub fn cleanup(&mut self) -> anyhow::Result<()> {
        disable_raw_mode()?;
        execute!(
            self.terminal.backend_mut(),
            LeaveAlternateScreen,
            DisableMouseCapture
        )?;
        self.terminal.show_cursor()?;
        Ok(())
    }
}

fn render_header(f: &mut Frame, area: Rect) {
    let title = Paragraph::new("RustPulse - Real-Time System Health Monitor")
        .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
        .block(Block::default().borders(Borders::ALL));
    f.render_widget(title, area);
}

fn render_cpu_gauge(f: &mut Frame, area: Rect, metrics: &SystemMetrics) {
    let cpu_percent = metrics.cpu_usage as u16;
    let color = if cpu_percent > 80 {
        Color::Red
    } else if cpu_percent > 60 {
        Color::Yellow
    } else {
        Color::Green
    };

    let gauge = Gauge::default()
        .block(Block::default().title("CPU Usage").borders(Borders::ALL))
        .gauge_style(Style::default().fg(color))
        .percent(cpu_percent)
        .label(format!("{:.1}%", metrics.cpu_usage));

    f.render_widget(gauge, area);
}

fn render_memory_gauge(f: &mut Frame, area: Rect, metrics: &SystemMetrics) {
    let mem_percent = metrics.memory_percent as u16;
    let color = if mem_percent > 85 {
        Color::Red
    } else if mem_percent > 70 {
        Color::Yellow
    } else {
        Color::Green
    };

    let mem_gb = metrics.memory_used as f64 / 1_000_000_000.0;
    let total_gb = metrics.memory_total as f64 / 1_000_000_000.0;

    let gauge = Gauge::default()
        .block(Block::default().title("Memory Usage").borders(Borders::ALL))
        .gauge_style(Style::default().fg(color))
        .percent(mem_percent)
        .label(format!("{:.1} GB / {:.1} GB ({:.1}%)", mem_gb, total_gb, metrics.memory_percent));

    f.render_widget(gauge, area);
}

fn render_network_info(f: &mut Frame, area: Rect, metrics: &SystemMetrics) {
    let rx_mb = metrics.network_rx_bytes as f64 / 1_000_000.0;
    let tx_mb = metrics.network_tx_bytes as f64 / 1_000_000.0;

    let text = vec![
        Line::from(vec![
            Span::styled("RX: ", Style::default().fg(Color::Cyan)),
            Span::raw(format!("{:.2} MB", rx_mb)),
        ]),
        Line::from(vec![
            Span::styled("TX: ", Style::default().fg(Color::Magenta)),
            Span::raw(format!("{:.2} MB", tx_mb)),
        ]),
    ];

    let paragraph = Paragraph::new(text)
        .block(Block::default().title("Network Traffic").borders(Borders::ALL));

    f.render_widget(paragraph, area);
}

fn render_alerts(f: &mut Frame, area: Rect, alerts: &VecDeque<(DateTime<Utc>, Anomaly)>) {
    let items: Vec<ListItem> = alerts
        .iter()
        .rev()
        .map(|(timestamp, anomaly)| {
            let color = match anomaly.anomaly_type {
                AnomalyType::CpuSpike => Color::Red,
                AnomalyType::MemorySpike => Color::Yellow,
                AnomalyType::NetworkSpike => Color::Magenta,
            };

            let time_str = timestamp.format("%H:%M:%S").to_string();
            let content = format!("[{}] {}", time_str, anomaly.message);

            ListItem::new(content).style(Style::default().fg(color))
        })
        .collect();

    let list = List::new(items)
        .block(Block::default().title("Active Alerts").borders(Borders::ALL))
        .style(Style::default().fg(Color::White));

    f.render_widget(list, area);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_app_state_creation() {
        let state = AppState::new();
        assert!(state.current_metrics.is_none());
        assert_eq!(state.alerts.len(), 0);
    }

    #[test]
    fn test_alert_management() {
        let mut state = AppState::new();
        let anomaly = Anomaly {
            anomaly_type: AnomalyType::CpuSpike,
            value: 95.0,
            baseline: 30.0,
            message: "Test alert".to_string(),
        };

        state.add_alert(anomaly);
        assert_eq!(state.alerts.len(), 1);
    }
}
