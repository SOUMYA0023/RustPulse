#!/bin/bash

# RustPulse Quick Start Script

echo "🦀 RustPulse - Real-Time System Health Monitor"
echo "=============================================="
echo ""

# Check if config exists
if [ ! -f "config.toml" ]; then
    echo "📋 Creating default config.toml..."
    cp config.toml.example config.toml
fi

# Build the project
echo "🔨 Building RustPulse (release mode)..."
cargo build --release

if [ $? -ne 0 ]; then
    echo "❌ Build failed!"
    exit 1
fi

echo ""
echo "✅ Build successful!"
echo ""
echo "To run RustPulse:"
echo "  ./target/release/rustpulse"
echo ""
echo "Or use: cargo run --release --bin rustpulse"
echo ""
echo "Controls:"
echo "  - Press 'q' or 'ESC' to quit"
echo "  - Metrics are saved to data.json"
echo ""
echo "To disable TUI and run in logging mode:"
echo "  Edit config.toml and set: enable_tui = false"
echo ""
