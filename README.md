# RustPulse: Real-Time System Health Visualizer & Notifier

![Rust](https://img.shields.io/badge/rust-stable-orange.svg)
![License](https://img.shields.io/badge/license-MIT-blue.svg)

RustPulse is a powerful, async-first system monitoring tool built in Rust. It tracks CPU, memory, disk, and network usage in real-time, detects anomalies using moving average analysis, and sends alerts through multiple channels.

## ✨ Features

- **Real-time Monitoring**: Track CPU, RAM, disk I/O, and network traffic
- **Anomaly Detection**: Moving average-based pattern detection with configurable thresholds
- **Beautiful TUI Dashboard**: Terminal UI built with ratatui showing live metrics and alerts
- **Multi-channel Alerts**: 
  - Local desktop notifications
  - Discord webhook integration
- **Data Persistence**: Save metrics to JSON for historical analysis
- **Async Architecture**: Built on Tokio for efficient concurrent operations
- **Modular Design**: Clean separation of concerns with dedicated crates
- **Comprehensive Logging**: Detailed tracing via the `tracing` crate

## 🏗️ Architecture

RustPulse uses a Cargo workspace with the following modules:

```
RustPulse/
├── collector/       # System metrics collection (sysinfo)
├── analyzer/        # Anomaly detection & pattern analysis
├── notifier/        # Alert delivery (notifications, webhooks)
├── ui/              # TUI dashboard (ratatui)
└── rustpulse/       # Main application orchestrator
```

## 🚀 Quick Start

### Prerequisites

- Rust stable (1.75+)
- Cargo

### Installation

1. Clone the repository:
```bash
git clone <repository-url>
cd RustPulse
```

2. Build the project:
```bash
cargo build --release
```

3. Copy the example configuration:
```bash
cp config.toml.example config.toml
```

4. Run RustPulse:
```bash
cargo run --release --bin rustpulse
```

Or run the compiled binary:
```bash
./target/release/rustpulse
```

## ⚙️ Configuration

Edit `config.toml` to customize RustPulse behavior:

```toml
[general]
poll_interval_secs = 2        # Metrics collection frequency
data_file = "data.json"       # Metrics storage file
enable_tui = true             # Enable/disable TUI dashboard

[analyzer]
window_size = 20              # Moving average window size
cpu_threshold = 1.5           # CPU anomaly threshold (150% of baseline)
memory_threshold = 1.3        # Memory anomaly threshold
network_threshold = 2.0       # Network anomaly threshold

[alerts]
enable_local = true           # Local notifications
webhook_url = "https://..."   # Discord webhook URL (optional)
```

### Discord Webhook Setup

To receive alerts in Discord:

1. Create a webhook in your Discord server:
   - Server Settings → Integrations → Webhooks → New Webhook
2. Copy the webhook URL
3. Add it to `config.toml`:
   ```toml
   webhook_url = "https://discord.com/api/webhooks/YOUR_WEBHOOK_ID/YOUR_TOKEN"
   ```

## 🖥️ TUI Dashboard

The terminal UI displays:

- **Header**: Application title
- **CPU Usage**: Real-time percentage with color-coded gauge
- **Memory Usage**: RAM usage in GB and percentage
- **Network Traffic**: Upload/download statistics
- **Active Alerts**: Recent anomaly detections with timestamps

### Controls

- `q` or `ESC`: Quit the application

## 📊 How It Works

### 1. Collection Phase
The `collector` module uses `sysinfo` to gather:
- CPU usage across all cores
- Memory statistics (used/total)
- Network interface traffic

### 2. Analysis Phase
The `analyzer` module:
- Maintains a rolling window of historical metrics
- Calculates moving averages for each metric type
- Detects anomalies when current values exceed threshold × baseline
- Only alerts on significant deviations (e.g., CPU > 70%)

### 3. Notification Phase
The `notifier` module:
- Sends local desktop notifications (platform-dependent)
- Posts to Discord webhooks with formatted JSON
- Runs asynchronously to avoid blocking metrics collection

### 4. Persistence
Metrics are saved to `data.json` every 10 collections for:
- Historical analysis
- Trend visualization
- Recovery after restarts

## 🧪 Testing

Run the test suite:

```bash
cargo test --workspace
```

Run tests for a specific module:

```bash
cargo test -p collector
cargo test -p analyzer
cargo test -p notifier
cargo test -p ui
```

## 📦 Dependencies

### Core
- `tokio`: Async runtime
- `sysinfo`: System metrics collection
- `serde` / `serde_json` / `toml`: Serialization

### UI
- `ratatui`: Terminal UI framework
- `crossterm`: Terminal control

### Notifications
- `notify-rust`: Desktop notifications (Linux/Windows)
- `reqwest`: HTTP client for webhooks

### Logging
- `tracing`: Structured logging
- `tracing-subscriber`: Log formatting

## 🔧 Development Phases

- ✅ **Phase 1**: Core collector + display loop (CPU, RAM, Disk)
- ✅ **Phase 2**: Analyzer (baseline tracking)
- ✅ **Phase 3**: Alerts + persistence
- ✅ **Phase 4**: TUI dashboard with ratatui
- ⏳ **Phase 5** (Optional): WASM web dashboard with Yew

## 🛠️ Building Without TUI

For headless servers, disable the TUI:

```toml
[general]
enable_tui = false
```

RustPulse will run in logging mode, printing metrics to stdout.

## 🐛 Troubleshooting

### macOS Notifications
On macOS, `notify-rust` has limited support. RustPulse falls back to:
- Console logging with alert prefix
- AppleScript-based notifications (via `osascript`)

### Permission Issues
On Linux, network interface monitoring may require elevated permissions:
```bash
sudo ./target/release/rustpulse
```

### High CPU Usage
If RustPulse itself causes high CPU:
- Increase `poll_interval_secs` in config.toml
- Reduce `window_size` for less historical tracking

## 📝 License

MIT License - See LICENSE file for details

## 🤝 Contributing

Contributions welcome! Areas for improvement:
- [ ] Disk I/O monitoring (platform-specific APIs)
- [ ] Process-level metrics
- [ ] Email notifications
- [ ] Web dashboard (Yew + WebAssembly)
- [ ] Configurable chart visualizations
- [ ] Export metrics to Prometheus/Grafana

## 🙏 Acknowledgments

Built with:
- [sysinfo](https://github.com/GuillaumeGomez/sysinfo) - System information library
- [ratatui](https://github.com/ratatui-org/ratatui) - Terminal UI framework
- [tokio](https://tokio.rs/) - Async runtime

---

**Made with ❤️ and 🦀 Rust**
