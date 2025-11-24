#!/bin/bash
set -e

echo "Building NEAR donation contract..."

RUSTFLAGS='-C link-arg=-s' cargo build --target wasm32-unknown-unknown --release

echo "Build complete! WASM file location:"
echo "target/wasm32-unknown-unknown/release/donation_contract.wasm"

