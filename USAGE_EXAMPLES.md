# Usage Examples

## Contoh Penggunaan API

### 1. Health Check

```bash
curl http://localhost:3000/api/v1/health
```

Response:

```json
{
  "status": "ok",
  "service": "donation-blockchain-backend",
  "version": "1.0.0"
}
```

### 2. Get Statistics

```bash
curl http://localhost:3000/api/v1/statistics
```

Response:

```json
{
  "success": true,
  "data": [3, 10, 5],
  "message": null
}
```

Format: `[total_organizations, total_donations, total_fund_usages]`

### 3. List Organizations

```bash
curl "http://localhost:3000/api/v1/organizations?from_index=0&limit=10"
```

Response:

```json
{
  "success": true,
  "data": [
    {
      "id": "org1",
      "name": "Masjid Al-Ikhlas",
      "org_type": "Mosque",
      "description": "Masjid di Jakarta",
      "verified": true,
      "created_at": "1234567890000",
      "total_donations_received": "10000000000000000000000000"
    }
  ],
  "message": null
}
```

### 4. Get Organization Details

```bash
curl http://localhost:3000/api/v1/organizations/org1
```

### 5. Get Donation Details

```bash
curl http://localhost:3000/api/v1/donations/don1
```

Response:

```json
{
  "success": true,
  "data": {
    "id": "don1",
    "donor_id": "donor.testnet",
    "organization_id": "org1",
    "amount": "10000000000000000000000000",
    "description": "Donasi untuk renovasi masjid",
    "status": "Confirmed",
    "created_at": "1234567890000",
    "transaction_hash": "abc123...",
    "block_height": 12345
  },
  "message": null
}
```

### 6. Get Donation Tracking (with fund usage)

```bash
curl http://localhost:3000/api/v1/donations/don1/tracking
```

Response:

```json
{
  "success": true,
  "data": {
    "donation": {
      "id": "don1",
      "donor_id": "donor.testnet",
      "organization_id": "org1",
      "amount": "10000000000000000000000000",
      "status": "Confirmed",
      ...
    },
    "fund_usages": [
      {
        "id": "usage1",
        "donation_id": "don1",
        "organization_id": "org1",
        "amount": "5000000000000000000000000",
        "purpose": "Pembelian material",
        "description": "Membeli semen dan bata",
        "proof_type": "photo",
        "proof_data": "https://example.com/proof.jpg",
        ...
      }
    ],
    "statistics": {
      "total_amount": "10000000000000000000000000",
      "used_amount": "5000000000000000000000000",
      "remaining_amount": "5000000000000000000000000",
      "usage_percentage": 50.0
    }
  },
  "message": null
}
```

### 7. Get Donations by Organization

```bash
curl "http://localhost:3000/api/v1/organizations/org1/donations?from_index=0&limit=20"
```

### 8. Get Donations by Donor

```bash
curl "http://localhost:3000/api/v1/donors/donor.testnet/donations?from_index=0&limit=20"
```

### 9. Get Fund Usages by Donation

```bash
curl "http://localhost:3000/api/v1/donations/don1/fund-usages?from_index=0&limit=20"
```

## Contoh Penggunaan NEAR CLI

### Register Organization

```bash
near call donation.kevinnaserwan.testnet register_organization \
  '{
    "org_id": "masjid-al-ikhlas",
    "name": "Masjid Al-Ikhlas",
    "org_type": "Mosque",
    "description": "Masjid di Jakarta Pusat"
  }' \
  --accountId kevinnaserwan.testnet
```

### Verify Organization

```bash
near call donation.kevinnaserwan.testnet verify_organization \
  '{"org_id": "masjid-al-ikhlas"}' \
  --accountId kevinnaserwan.testnet
```

### Create Donation (with NEAR attached)

```bash
near call donation.kevinnaserwan.testnet create_donation \
  '{"donation_id": "don-001", "organization_id": "masjid-al-ikhlas", "description": "Donasi untuk renovasi masjid"}' \
  --use-account kevinnaserwan.testnet \
  --deposit 2
```

### Record Fund Usage

```bash
near call donation-contract.testnet record_fund_usage \
  '{
    "usage_id": "usage-001",
    "donation_id": "don-001",
    "purpose": "Pembelian material bangunan",
    "amount": "5000000000000000000000000",
    "description": "Membeli semen 50 sak dan bata merah 5000 biji",
    "proof_type": "photo",
    "proof_data": "https://example.com/receipt.jpg"
  }' \
  --accountId masjid-al-ikhlas.testnet
```

### View Functions

```bash
# Get organization
near view donation-contract.testnet get_organization \
  '{"org_id": "masjid-al-ikhlas"}'

# Get donation
near view donation-contract.testnet get_donation \
  '{"donation_id": "don-001"}'

# Get donations by organization
near view donation-contract.testnet get_donations_by_organization \
  '{"organization_id": "masjid-al-ikhlas", "from_index": 0, "limit": 10}'

# Get donations by donor
near view donation-contract.testnet get_donations_by_donor \
  '{"donor_id": "donor.testnet", "from_index": 0, "limit": 10}'

# Get fund usages
near view donation-contract.testnet get_fund_usages_by_donation \
  '{"donation_id": "don-001", "from_index": 0, "limit": 10}'

# Get statistics
near view donation-contract.testnet get_statistics
```

## Contoh Workflow Lengkap

### 1. Setup Organization (Owner)

```bash
# Register organization
near call donation-contract.testnet register_organization \
  '{"org_id": "yayasan-berbagi", "name": "Yayasan Berbagi Kasih", "org_type": "Foundation", "description": "Yayasan sosial untuk membantu masyarakat"}' \
  --accountId owner.testnet

# Verify organization
near call donation-contract.testnet verify_organization \
  '{"org_id": "yayasan-berbagi"}' \
  --accountId owner.testnet
```

### 2. Donate (Donor)

```bash
# Donatur membuat donasi
near call donation-contract.testnet create_donation \
  '{"donation_id": "don-ybk-001", "organization_id": "yayasan-berbagi", "description": "Donasi untuk program beasiswa"}' \
  --accountId donatur1.testnet \
  --amount 50NEAR
```

### 3. Track Donation (Donor)

```bash
# Donatur bisa track donasi mereka
curl http://localhost:3000/api/v1/donations/don-ybk-001/tracking
```

### 4. Record Usage (Organization)

```bash
# Organisasi mencatat penggunaan dana
near call donation-contract.testnet record_fund_usage \
  '{
    "usage_id": "usage-ybk-001",
    "donation_id": "don-ybk-001",
    "purpose": "Pembayaran beasiswa",
    "amount": "30000000000000000000000000",
    "description": "Beasiswa untuk 3 mahasiswa semester 1",
    "proof_type": "document",
    "proof_data": "https://example.com/beasiswa-proof.pdf"
  }' \
  --accountId yayasan-berbagi.testnet
```

### 5. Verify Transparency (Anyone)

```bash
# Siapa saja bisa melihat transparansi dana
curl http://localhost:3000/api/v1/donations/don-ybk-001/tracking

# Response akan menunjukkan:
# - Total donasi
# - Penggunaan dana yang sudah dicatat
# - Sisa dana
# - Bukti penggunaan
```

## Contoh dengan Multiple Donations

```bash
# Donatur 1
near call donation-contract.testnet create_donation \
  '{"donation_id": "don-001", "organization_id": "yayasan-berbagi", "description": "Donasi bulanan Januari"}' \
  --accountId donatur1.testnet \
  --amount 20NEAR

# Donatur 2
near call donation-contract.testnet create_donation \
  '{"donation_id": "don-002", "organization_id": "yayasan-berbagi", "description": "Donasi bulanan Januari"}' \
  --accountId donatur2.testnet \
  --amount 30NEAR

# Organisasi menggunakan dana dari donasi 1
near call donation-contract.testnet record_fund_usage \
  '{"usage_id": "usage-001", "donation_id": "don-001", "purpose": "Makanan untuk dhuafa", "amount": "10000000000000000000000000", "description": "Paket sembako 50 keluarga"}' \
  --accountId yayasan-berbagi.testnet

# Lihat semua donasi organisasi
curl "http://localhost:3000/api/v1/organizations/yayasan-berbagi/donations"
```
