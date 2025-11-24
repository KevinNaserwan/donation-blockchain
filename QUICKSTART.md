# Quick Start Guide

## Instalasi Cepat

### 1. Install Dependencies

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env

# Install NEAR CLI
npm install -g near-cli

# Install cargo-near helper (for ABI build/deploy tooling)
cargo install cargo-near

# Install wasm32 target untuk Rust
rustup target add wasm32-unknown-unknown
```

### 2. Setup Project

```bash
# Clone/download project ini

# Buat file .env di root
cat > .env << EOF
PORT=3000
NEAR_RPC_URL=https://rpc.testnet.near.org
CONTRACT_ID=donation-contract.testnet
NEAR_ACCOUNT_ID=your-account.testnet
EOF
```

### 3. Build Smart Contract

```bash
cd contract

# Build dengan ABI (membutuhkan cargo-near)
cargo near build --features abi

# atau build standar WASM saja
./build.sh
# yang setara dengan:
# RUSTFLAGS='-C link-arg=-s' cargo build --target wasm32-unknown-unknown --release
```

### 4. Deploy Smart Contract

```bash
# Login ke NEAR
near login

# Buat sub-account untuk contract (opsional)
near create-account donation-contract.testnet \
  --masterAccount your-account.testnet \
  --initialBalance 10

# Deploy
near deploy \
  --wasmFile target/wasm32-unknown-unknown/release/donation_contract.wasm \
  --accountId donation-contract.testnet \
  --initFunction new \
  --initArgs '{"owner_id":"your-account.testnet"}'
```

### 5. Build & Run Backend

```bash
cd ../backend

# Build
cargo build

# Run
cargo run
```

Backend akan berjalan di `http://localhost:3000`

### 6. Test API

```bash
# Health check
curl http://localhost:3000/api/v1/health

# Statistics
curl http://localhost:3000/api/v1/statistics
```

## Next Steps

1. Baca [README.md](README.md) untuk dokumentasi lengkap
2. Lihat [USAGE_EXAMPLES.md](USAGE_EXAMPLES.md) untuk contoh penggunaan
3. Lihat [DEPLOYMENT.md](DEPLOYMENT.md) untuk panduan deployment

## Troubleshooting

### Error: Contract not found
- Pastikan contract sudah di-deploy
- Cek CONTRACT_ID di .env sesuai dengan account yang digunakan

### Error: Connection refused
- Pastikan backend sudah running
- Cek PORT di .env

### Error: Build failed
- Pastikan Rust dan wasm32 target sudah terinstall
- Pastikan semua dependencies sudah terinstall dengan `cargo build`

