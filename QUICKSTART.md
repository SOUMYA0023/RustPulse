# RustPulse Quick Start Guide

## 🚀 Getting Started in 3 Steps

### Step 1: Build the Project

```bash
cargo build --release
```

Or use the included script:
```bash
./run.sh
```

### Step 2: Configure (Optional)

RustPulse will auto-generate `config.toml` on first run. To customize:

```bash
cp config.toml.example config.toml
nano config.toml  # or your preferred editor
```

**Key Settings:**
- `poll_interval_secs`: How often to collect metrics (default: 2 seconds)
- `enable_tui`: Show dashboard or run in background (default: true)
- `cpu_threshold`: Sensitivity for CPU alerts (default: 1.5 = 150% of baseline)

### Step 3: Run RustPulse

```bash
./target/release/rustpulse
```

Or:
```bash
cargo run --release --bin rustpulse
```

## 🎮 Using the Dashboard

### Terminal UI Controls
- **q** or **ESC**: Quit the application
- The dashboard auto-refreshes based on your poll interval

### Dashboard Layout
```
┌─────────────────────────────────────────┐
│ RustPulse - System Health Monitor       │
├─────────────────────────────────────────┤
│ CPU Usage         ███████░░░ 65.3%      │
├─────────────────────────────────────────┤
│ Memory Usage      ████████░ 8.2GB/16GB  │
├─────────────────────────────────────────┤
│ Network Traffic                         │
│  RX: 1.2 MB   TX: 0.8 MB               │
├─────────────────────────────────────────┤
│ Active Alerts                           │
│ [14:32:01] CPU spike: 95.1% (base: 30%) │
│ [14:31:45] Memory spike: 87% (base: 60%)│
└─────────────────────────────────────────┘
```

## 🔔 Setting Up Alerts

### Local Desktop Notifications
Enabled by default! Alerts appear automatically when anomalies are detected.

**macOS users**: Notifications use AppleScript integration
**Linux/Windows**: Uses native notification system

### Discord Webhook Setup

1. **Create a Discord Webhook:**
   - Open your Discord server
   - Go to Server Settings → Integrations → Webhooks
   - Click "New Webhook"
   - Copy the Webhook URL

2. **Add to config.toml:**
   ```toml
   [alerts]
   enable_local = true
   webhook_url = "https://discord.com/api/webhooks/YOUR_ID/YOUR_TOKEN"
   ```

3. **Test it:**
   Run RustPulse and wait for an anomaly or manually stress your CPU

## 📊 Understanding Anomaly Detection

RustPulse uses **moving average analysis**:

1. **Baseline Calculation**: Tracks last N metrics (window_size)
2. **Average Computation**: Calculates mean for each metric type
3. **Threshold Check**: Alerts if current > (average × threshold)

**Example:**
- Window size: 20 samples
- CPU threshold: 1.5x
- Recent CPU average: 30%
- Current CPU: 75%
- 75% > (30% × 1.5 = 45%) → **ALERT!**

**Tuning Sensitivity:**
```toml
[analyzer]
window_size = 20        # More samples = smoother baseline
cpu_threshold = 1.5     # Lower = more sensitive
memory_threshold = 1.3
network_threshold = 2.0
```

## 📁 Data Persistence

Metrics are automatically saved to `data.json` every 10 collections.

**View recent metrics:**
```bash
cat data.json | jq '.metrics[-5:]'  # Last 5 entries (requires jq)
```

**Data structure:**
```json
{
  "metrics": [
    {
      "timestamp": "2024-01-15T14:30:00Z",
      "cpu_usage": 45.2,
      "memory_percent": 62.8,
      "network_rx_bytes": 1024000,
      "network_tx_bytes": 512000
    }
  ]
}
```

## 🛠️ Running Without TUI

For servers or background monitoring:

1. **Edit config.toml:**
   ```toml
   [general]
   enable_tui = false
   ```

2. **Run in background:**
   ```bash
   ./target/release/rustpulse > rustpulse.log 2>&1 &
   ```

3. **View logs:**
   ```bash
   tail -f rustpulse.log
   ```

## 🧪 Testing the System

### Run All Tests
```bash
cargo test --workspace
```

### Test Specific Module
```bash
cargo test -p collector   # System metrics
cargo test -p analyzer    # Anomaly detection
cargo test -p notifier    # Alerts
cargo test -p ui          # Dashboard
```

### Simulate CPU Spike (for testing alerts)
```bash
# macOS/Linux
yes > /dev/null &
PID=$!
sleep 5
kill $PID
```

## 🐛 Troubleshooting

### "Permission denied" on macOS
```bash
chmod +x target/release/rustpulse
```

### Notifications not working on macOS
RustPulse uses AppleScript fallback. Check System Preferences → Notifications.

### High CPU usage from RustPulse itself
Increase poll interval:
```toml
[general]
poll_interval_secs = 5  # Slower polling
```

### Discord webhook not working
- Verify webhook URL is correct
- Check internet connection
- Look for errors in logs: `RUST_LOG=debug cargo run`

### Build errors
```bash
cargo clean
cargo update
cargo build --release
```

## 📈 Performance Tips

1. **Adjust polling interval**: Higher = less CPU usage
2. **Reduce window size**: Smaller = less memory
3. **Disable TUI**: Background mode is lighter
4. **Limit data retention**: Clear `data.json` periodically

## 🔍 Advanced Usage

### Custom Logging Levels
```bash
RUST_LOG=debug cargo run  # Verbose output
RUST_LOG=info cargo run   # Normal (default)
RUST_LOG=warn cargo run   # Warnings only
```

### Running as a Service (Linux systemd)
```bash
# Create service file
sudo nano /etc/systemd/system/rustpulse.service
```

```ini
[Unit]
Description=RustPulse System Monitor
After=network.target

[Service]
Type=simple
User=youruser
WorkingDirectory=/path/to/RustPulse
ExecStart=/path/to/RustPulse/target/release/rustpulse
Restart=always

[Install]
WantedBy=multi-user.target
```

```bash
sudo systemctl enable rustpulse
sudo systemctl start rustpulse
sudo systemctl status rustpulse
```

## 🎯 Next Steps

- [ ] Customize thresholds for your system
- [ ] Set up Discord webhook
- [ ] Run for 24 hours to establish baselines
- [ ] Analyze historical data in `data.json`
- [ ] Consider Phase 5: Web dashboard with Yew

## 📚 Learn More

- Full documentation: [README.md](README.md)
- Project structure: [STRUCTURE.md](STRUCTURE.md)
- Source code: Browse the `collector/`, `analyzer/`, `notifier/`, `ui/` directories

---

**Need help?** Check the [README](README.md) or review module docstrings in the source code.
