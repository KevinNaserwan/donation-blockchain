# Deployment Guide

## Deployment Smart Contract ke NEAR Testnet

### 1. Install NEAR CLI

```bash
npm install -g near-cli
```

### 2. Buat NEAR Account

```bash
# Login ke NEAR
near login

# Atau buat account baru di https://wallet.testnet.near.org
```

### 3. Buat Sub-account untuk Contract

```bash
# Buat sub-account untuk contract
near create-account donation-contract.testnet --masterAccount your-account.testnet --initialBalance 10
```

### 4. Build Contract

```bash
cd contract
RUSTFLAGS='-C link-arg=-s' cargo build --target wasm32-unknown-unknown --release
```

### 5. Deploy Contract

```bash
near deploy \
  --wasmFile target/wasm32-unknown-unknown/release/donation_contract.wasm \
  --accountId donation-contract.testnet \
  --initFunction new \
  --initArgs '{"owner_id":"your-account.testnet"}' \
  --networkId testnet
```

### 6. Verify Deployment

```bash
# Check contract state
near view donation-contract.testnet get_statistics

# Test register organization
near call donation-contract.testnet register_organization \
  '{"org_id":"test-org","name":"Test NGO","org_type":"NGO","description":"Test"}' \
  --accountId your-account.testnet
```

## Deployment Backend

### 1. Setup Environment

Buat file `.env`:
```env
PORT=3000
NEAR_RPC_URL=https://rpc.testnet.near.org
CONTRACT_ID=donation-contract.testnet
```

### 2. Build Backend

```bash
cd backend
cargo build --release
```

### 3. Run Backend

```bash
# Development
cargo run

# Production
./target/release/donation-backend
```

### 4. Deploy ke Server (dengan systemd)

Buat file `/etc/systemd/system/donation-backend.service`:

```ini
[Unit]
Description=Donation Blockchain Backend
After=network.target

[Service]
Type=simple
User=www-data
WorkingDirectory=/path/to/donation-blockchain/backend
ExecStart=/path/to/donation-blockchain/backend/target/release/donation-backend
Restart=always
Environment="RUST_LOG=info"
EnvironmentFile=/path/to/donation-blockchain/backend/.env

[Install]
WantedBy=multi-user.target
```

Start service:
```bash
sudo systemctl daemon-reload
sudo systemctl enable donation-backend
sudo systemctl start donation-backend
sudo systemctl status donation-backend
```

## Deployment ke Mainnet

### 1. Update Contract untuk Mainnet

```bash
# Build release version
cd contract
RUSTFLAGS='-C link-arg=-s' cargo build --target wasm32-unknown-unknown --release

# Deploy ke mainnet
near deploy \
  --wasmFile target/wasm32-unknown-unknown/release/donation_contract.wasm \
  --accountId donation-contract.near \
  --initFunction new \
  --initArgs '{"owner_id":"your-account.near"}' \
  --networkId mainnet
```

### 2. Update Backend untuk Mainnet

Update `.env`:
```env
NEAR_RPC_URL=https://rpc.mainnet.near.org
CONTRACT_ID=donation-contract.near
```

## Monitoring

### Check Contract Status

```bash
near view donation-contract.testnet get_statistics
```

### Check Backend Health

```bash
curl http://localhost:3000/api/v1/health
```

### View Contract Logs

```bash
near logs donation-contract.testnet
```

