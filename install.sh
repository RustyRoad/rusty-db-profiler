#!/bin/bash
# PostgreSQL Live Query Monitor - One-Command Build and Install

set -e

echo "Building PostgreSQL Live Query Monitor..."
cargo build --release

echo ""
echo "Installation complete!"
echo ""
echo "Executable location: target/release/rusty-db-profiler.exe"
echo ""
echo "To run:"
echo "  1. Create rustyroad.toml in your project directory (see rustyroad.toml for example)"
echo "  2. Run: ./target/release/rusty-db-profiler.exe"
echo ""
