# Donation Blockchain - NEAR Protocol

Platform donasi berbasis blockchain dengan transparansi penuh menggunakan NEAR Protocol. Setiap transaksi donasi tercatat di blockchain, memungkinkan donatur untuk melacak penggunaan dana secara real-time.

## Fitur Utama

- ✅ **Transparansi Penuh**: Setiap donasi tercatat di blockchain NEAR
- ✅ **Tracking Dana**: Donatur dapat melacak penggunaan dana mereka secara real-time
- ✅ **Bukti Penggunaan Dana**: Organisasi dapat mencatat penggunaan dana dengan bukti (foto, dokumen, dll)
- ✅ **Multi-Organization**: Support untuk NGO, masjid, yayasan, dan organisasi sosial lainnya
- ✅ **Verification System**: Sistem verifikasi untuk memastikan organisasi terpercaya
- ✅ **REST API**: Backend API untuk berinteraksi dengan smart contract

## Struktur Proyek

```
donation-blockchain/
├── contract/          # NEAR Smart Contract (Rust)
│   ├── src/
│   │   └── lib.rs    # Smart contract implementation
│   └── Cargo.toml
├── backend/          # REST API Backend (Rust/Actix-web)
│   ├── src/
│   │   ├── main.rs
│   │   ├── handlers.rs
│   │   ├── routes.rs
│   │   ├── near_client.rs
│   │   └── models.rs
│   └── Cargo.toml
└── README.md
```

## Prerequisites

1. **Rust & Cargo**: Install dari [rustup.rs](https://rustup.rs/)
2. **NEAR CLI**: Install dengan `npm install -g near-cli`
3. **NEAR Account**: Buat account di [NEAR Wallet](https://wallet.testnet.near.org/) (untuk testnet)

## Setup & Installation

### 1. Install Dependencies

```bash
# Install Rust jika belum
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Install NEAR CLI
npm install -g near-cli

# Login ke NEAR
near login
```

### 2. Setup Environment Variables

Buat file `.env` di root project:

```env
# Backend
PORT=3000
NEAR_RPC_URL=https://rpc.testnet.near.org
CONTRACT_ID=donation-contract.testnet

# NEAR Account (untuk deployment)
NEAR_ACCOUNT_ID=your-account.testnet
```

### 3. Build Smart Contract

```bash
cd contract
chmod +x build.sh
./build.sh
```

Atau manual:

```bash
cd contract
RUSTFLAGS='-C link-arg=-s' cargo build --target wasm32-unknown-unknown --release
```

### 4. Deploy Smart Contract

```bash
# Pastikan sudah login ke NEAR
near login

# Deploy contract
cd contract
near deploy --wasmFile target/wasm32-unknown-unknown/release/donation_contract.wasm \
  --accountId your-contract.testnet \
  --initFunction new \
  --initArgs '{"owner_id":"your-account.testnet"}'
```

### 5. Build & Run Backend

```bash
cd backend

# Build
cargo build --release

# Run
cargo run
```

Backend akan berjalan di `http://localhost:3000`

## Smart Contract API

### Organization Management

#### Register Organization
```rust
pub fn register_organization(
    &mut self,
    org_id: String,
    name: String,
    org_type: OrganizationType,
    description: Option<String>,
)
```

#### Verify Organization
```rust
pub fn verify_organization(&mut self, org_id: String)
```

#### Get Organization
```rust
pub fn get_organization(&self, org_id: String) -> Option<Organization>
```

### Donations

#### Create Donation
Panggil function ini dengan mengirim NEAR tokens:
```rust
#[payable]
pub fn create_donation(
    &mut self,
    donation_id: String,
    organization_id: String,
    description: Option<String>,
) -> Donation
```

> Catatan: Mulai NEAR SDK 5, fungsi `env::transaction_hash()` tidak tersedia. Kontrak ini
> menyimpan hash referensi deterministik yang dicetak dari kombinasi block height,
> timestamp, dan ID entitas sehingga data donasi tetap bisa direferensikan kembali.

#### Get Donation
```rust
pub fn get_donation(&self, donation_id: String) -> Option<Donation>
```

#### Get Donations by Organization
```rust
pub fn get_donations_by_organization(
    &self,
    organization_id: String,
    from_index: Option<u64>,
    limit: Option<u64>,
) -> Vec<Donation>
```

#### Get Donations by Donor
```rust
pub fn get_donations_by_donor(
    &self,
    donor_id: AccountId,
    from_index: Option<u64>,
    limit: Option<u64>,
) -> Vec<Donation>
```

### Fund Usage Tracking

#### Record Fund Usage
```rust
pub fn record_fund_usage(
    &mut self,
    usage_id: String,
    donation_id: String,
    purpose: String,
    amount: Balance,
    description: Option<String>,
    proof_type: Option<String>,
    proof_data: Option<String>,
) -> FundUsage
```

#### Get Fund Usages by Donation
```rust
pub fn get_fund_usages_by_donation(
    &self,
    donation_id: String,
    from_index: Option<u64>,
    limit: Option<u64>,
) -> Vec<FundUsage>
```

## REST API Endpoints

### Health Check
```
GET /api/v1/health
```

### Statistics
```
GET /api/v1/statistics
```

### Organizations

#### List Organizations
```
GET /api/v1/organizations?from_index=0&limit=50
```

#### Get Organization
```
GET /api/v1/organizations/{org_id}
```

### Donations

#### Get Donation
```
GET /api/v1/donations/{donation_id}
```

#### Get Donation Tracking (with fund usage)
```
GET /api/v1/donations/{donation_id}/tracking
```

#### Get Donations by Organization
```
GET /api/v1/organizations/{organization_id}/donations?from_index=0&limit=50
```

#### Get Donations by Donor
```
GET /api/v1/donors/{donor_id}/donations?from_index=0&limit=50
```

### Fund Usage

#### Get Fund Usages by Donation
```
GET /api/v1/donations/{donation_id}/fund-usages?from_index=0&limit=50
```

## Contoh Penggunaan

### 1. Register Organization

```bash
near call donation-contract.testnet register_organization \
  '{"org_id":"org1","name":"Masjid Al-Ikhlas","org_type":"Mosque","description":"Masjid di Jakarta"}' \
  --accountId owner-account.testnet
```

### 2. Verify Organization

```bash
near call donation-contract.testnet verify_organization \
  '{"org_id":"org1"}' \
  --accountId owner-account.testnet
```

### 3. Create Donation (via NEAR transfer)

```bash
near call donation-contract.testnet create_donation \
  '{"donation_id":"don1","organization_id":"org1","description":"Donasi untuk renovasi"}' \
  --accountId donor-account.testnet \
  --amount 10NEAR
```

### 4. Record Fund Usage

```bash
near call donation-contract.testnet record_fund_usage \
  '{
    "usage_id":"usage1",
    "donation_id":"don1",
    "purpose":"Pembelian material bangunan",
    "amount":"5000000000000000000000000",
    "description":"Membeli semen dan bata",
    "proof_type":"photo",
    "proof_data":"https://example.com/proof.jpg"
  }' \
  --accountId org-account.testnet
```

### 5. Query via REST API

```bash
# Get donation tracking
curl http://localhost:3000/api/v1/donations/don1/tracking

# Get donations by organization
curl http://localhost:3000/api/v1/organizations/org1/donations

# Get fund usages
curl http://localhost:3000/api/v1/donations/don1/fund-usages
```

## Workflow Transparansi

1. **Registration**: Organisasi mendaftar dan diverifikasi oleh owner
2. **Donation**: Donatur mengirim NEAR ke contract dengan metadata
3. **Tracking**: Setiap donasi tercatat di blockchain dengan hash
4. **Usage Recording**: Organisasi mencatat penggunaan dana dengan bukti
5. **Transparency**: Donatur dapat melihat semua penggunaan dana secara real-time

## Testing

### Test Smart Contract

```bash
cd contract
cargo test
```

### Test Backend

```bash
cd backend
cargo test
```

## Deployment ke Mainnet

1. Update RPC URL ke mainnet: `https://rpc.mainnet.near.org`
2. Pastikan account sudah memiliki cukup balance
3. Deploy dengan command yang sama, pastikan menggunakan mainnet account

```bash
near deploy --wasmFile target/wasm32-unknown-unknown/release/donation_contract.wasm \
  --accountId your-contract.near \
  --networkId mainnet
```

## Security Considerations

- ✅ Hanya owner yang bisa register dan verify organizations
- ✅ Hanya organization yang bisa record fund usage untuk donasi mereka
- ✅ Semua transaksi tercatat immutable di blockchain
- ✅ Verification system untuk mencegah fake organizations

## License

MIT

## Kontribusi

Pull requests are welcome! Untuk perubahan besar, silakan buat issue terlebih dahulu.

## Support

Untuk pertanyaan atau issues, silakan buat issue di repository ini.

