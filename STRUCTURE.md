# RustPulse Project Structure

```
RustPulse/
├── Cargo.toml                    # Workspace configuration
├── README.md                     # Project documentation
├── LICENSE                       # MIT License
├── .gitignore                    # Git ignore rules
├── config.toml.example           # Example configuration
├── run.sh                        # Quick start script
│
├── collector/                    # Metrics Collection Module
│   ├── Cargo.toml
│   └── src/
│       └── lib.rs               # System metrics collector (CPU, RAM, Network, Disk)
│
├── analyzer/                     # Pattern Analysis Module
│   ├── Cargo.toml
│   └── src/
│       └── lib.rs               # Moving average anomaly detection
│
├── notifier/                     # Alert Notification Module
│   ├── Cargo.toml
│   └── src/
│       └── lib.rs               # Local notifications + Discord webhooks
│
├── ui/                          # Terminal User Interface Module
│   ├── Cargo.toml
│   └── src/
│       └── lib.rs               # Ratatui-based dashboard
│
└── rustpulse/                   # Main Application
    ├── Cargo.toml
    └── src/
        ├── main.rs              # Application entry point & orchestration
        ├── config.rs            # Configuration parser (TOML)
        └── persistence.rs       # Metrics storage (JSON)
```

## Module Overview

### 📊 Collector
- **Purpose**: Gather real-time system metrics
- **Technology**: `sysinfo` crate
- **Metrics Tracked**:
  - CPU usage percentage (all cores)
  - Memory usage (used/total/percentage)
  - Network traffic (RX/TX bytes)
  - Disk I/O (placeholder for platform-specific implementations)

### 🔍 Analyzer
- **Purpose**: Detect anomalies using statistical analysis
- **Algorithm**: Moving average with configurable window size
- **Features**:
  - Baseline calculation for each metric type
  - Threshold-based anomaly detection
  - Configurable sensitivity (CPU, Memory, Network)
  - History tracking for pattern analysis

### 📢 Notifier
- **Purpose**: Deliver alerts through multiple channels
- **Channels**:
  - Local desktop notifications (platform-dependent)
  - Discord webhooks (HTTP POST)
- **Features**:
  - Async notification delivery
  - Formatted alert messages
  - Error handling for failed deliveries

### 🖥️ UI
- **Purpose**: Real-time visual dashboard
- **Framework**: `ratatui` + `crossterm`
- **Components**:
  - Header with app title
  - CPU gauge (color-coded)
  - Memory gauge with GB display
  - Network traffic stats
  - Scrolling alerts list
- **Controls**: 'q' or 'ESC' to quit

### 🔧 RustPulse (Main)
- **Purpose**: Orchestrate all modules
- **Responsibilities**:
  - Load configuration from TOML
  - Initialize all subsystems
  - Manage async task coordination
  - Handle TUI event loop
  - Persist metrics to JSON
- **Architecture**: Tokio-based async runtime

## Data Flow

```
System → Collector → Analyzer → {Notifier, UI, Persistence}
                        ↓
                   Anomaly Detection
                        ↓
              {Desktop Alert, Discord, TUI}
```

## Configuration Schema

See `config.toml.example` for full details:

- **General**: Polling interval, data file path, TUI toggle
- **Analyzer**: Window size, threshold multipliers
- **Alerts**: Local notifications, webhook URLs

## Dependencies

### Core Runtime
- `tokio`: Async/await runtime
- `tracing` / `tracing-subscriber`: Logging infrastructure

### System Monitoring
- `sysinfo`: Cross-platform system information

### Data Handling
- `serde` / `serde_json` / `toml`: Serialization
- `chrono`: Timestamps

### UI & Notifications
- `ratatui`: Terminal UI
- `crossterm`: Terminal control
- `notify-rust`: Desktop notifications (Linux/Windows)
- `reqwest`: HTTP client for webhooks

## Building & Running

### Development
```bash
cargo build
cargo run --bin rustpulse
```

### Release (Optimized)
```bash
cargo build --release
./target/release/rustpulse
```

### Testing
```bash
cargo test --workspace        # All tests
cargo test -p collector       # Specific module
```

### Using the Quick Start Script
```bash
./run.sh
```

## Future Enhancements (Phase 5+)

- [ ] **Web Dashboard**: Yew-based WASM frontend
- [ ] **Historical Charts**: Time-series visualization
- [ ] **Process Monitoring**: Per-process CPU/memory tracking
- [ ] **Email Alerts**: SMTP integration
- [ ] **Exporters**: Prometheus/Grafana integration
- [ ] **Advanced Anomaly Detection**: ML-based prediction
- [ ] **Multi-host Monitoring**: Centralized dashboard

## Performance Characteristics

- **CPU Usage**: ~0.5-1% (depends on poll interval)
- **Memory Footprint**: ~10-20 MB
- **Disk I/O**: Minimal (writes every 10 metrics)
- **Network**: Only when webhooks are triggered

## Platform Support

- ✅ **macOS**: Full support (notifications via AppleScript)
- ✅ **Linux**: Full support (via notify-rust)
- ✅ **Windows**: Full support (via notify-rust)

## License

MIT License - See LICENSE file
