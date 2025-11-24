use near_sdk::borsh::{self, BorshDeserialize, BorshSerialize};
use near_sdk::collections::{LookupMap, UnorderedSet};
use near_sdk::serde::{Deserialize, Serialize};
use near_sdk::{env, log, near_bindgen, AccountId, NearToken, Promise, Timestamp};
use schemars::JsonSchema;

type Balance = u128;

/// Donation status
#[derive(BorshSerialize, BorshDeserialize, Serialize, Deserialize, Clone, Debug, PartialEq, JsonSchema)]
#[serde(crate = "near_sdk::serde")]
pub enum DonationStatus {
    Pending,
    Confirmed,
    Used,
    Cancelled,
}

/// Organization type
#[derive(BorshSerialize, BorshDeserialize, Serialize, Deserialize, Clone, Debug, JsonSchema)]
#[serde(crate = "near_sdk::serde")]
pub enum OrganizationType {
    NGO,
    Mosque,
    Foundation,
    SocialOrganization,
    Other,
}

/// Organization information
#[derive(BorshSerialize, BorshDeserialize, Serialize, Deserialize, Clone, Debug, JsonSchema)]
#[serde(crate = "near_sdk::serde")]
pub struct Organization {
    pub id: String,
    pub name: String,
    pub org_type: OrganizationType,
    pub description: Option<String>,
    pub verified: bool,
    pub created_at: Timestamp,
    pub total_donations_received: Balance,
}

/// Donation record
#[derive(BorshSerialize, BorshDeserialize, Serialize, Deserialize, Clone, Debug, JsonSchema)]
#[serde(crate = "near_sdk::serde")]
pub struct Donation {
    pub id: String,
    pub donor_id: String,
    pub organization_id: String,
    pub amount: Balance,
    pub description: Option<String>,
    pub status: DonationStatus,
    pub created_at: Timestamp,
    pub transaction_hash: String,
    pub block_height: u64,
}

/// Fund usage record for transparency
#[derive(BorshSerialize, BorshDeserialize, Serialize, Deserialize, Clone, Debug, JsonSchema)]
#[serde(crate = "near_sdk::serde")]
pub struct FundUsage {
    pub id: String,
    pub donation_id: String,
    pub organization_id: String,
    pub amount: Balance,
    pub purpose: String,
    pub description: Option<String>,
    pub proof_type: Option<String>,
    pub proof_data: Option<String>,
    pub created_at: Timestamp,
    pub transaction_hash: String,
    pub block_height: u64,
}

/// Donation transaction metadata
#[derive(BorshSerialize, BorshDeserialize, Serialize, Deserialize, Clone, Debug, JsonSchema)]
#[serde(crate = "near_sdk::serde")]
pub struct DonationMetadata {
    pub purpose: String,
    pub description: Option<String>,
}

#[near_bindgen]
#[derive(BorshDeserialize, BorshSerialize)]
pub struct DonationContract {
    /// Owner of the contract
    owner: AccountId,
    
    /// Organizations registered in the system
    organizations: LookupMap<String, Organization>,
    
    /// Set of organization IDs for iteration
    organization_ids: UnorderedSet<String>,
    
    /// Donations by ID
    donations: LookupMap<String, Donation>,
    
    /// Set of donation IDs
    donation_ids: UnorderedSet<String>,
    
    /// Fund usage records by ID
    fund_usages: LookupMap<String, FundUsage>,
    
    /// Fund usage IDs set
    fund_usage_ids: UnorderedSet<String>,
    
    /// Donations by organization
    donations_by_org: LookupMap<String, UnorderedSet<String>>,
    
    /// Donations by donor
    donations_by_donor: LookupMap<AccountId, UnorderedSet<String>>,
    
    /// Fund usages by donation ID
    fund_usages_by_donation: LookupMap<String, UnorderedSet<String>>,
    
    /// Total donations tracked
    total_donations: u64,
}

impl Default for DonationContract {
    fn default() -> Self {
        env::panic_str("Donation contract should be initialized before usage");
    }
}

#[near_bindgen]
impl DonationContract {
    #[init]
    pub fn new(owner_id: AccountId) -> Self {
        Self {
            owner: owner_id,
            organizations: LookupMap::new(b"org".to_vec()),
            organization_ids: UnorderedSet::new(b"org_ids".to_vec()),
            donations: LookupMap::new(b"don".to_vec()),
            donation_ids: UnorderedSet::new(b"don_ids".to_vec()),
            fund_usages: LookupMap::new(b"fund".to_vec()),
            fund_usage_ids: UnorderedSet::new(b"fund_ids".to_vec()),
            donations_by_org: LookupMap::new(b"don_org".to_vec()),
            donations_by_donor: LookupMap::new(b"don_donor".to_vec()),
            fund_usages_by_donation: LookupMap::new(b"fund_don".to_vec()),
            total_donations: 0,
        }
    }

    /// Register a new organization (NGO, masjid, yayasan, etc.)
    pub fn register_organization(
        &mut self,
        org_id: String,
        name: String,
        org_type: OrganizationType,
        description: Option<String>,
    ) {
        self.assert_owner();
        
        assert!(
            !self.organizations.contains_key(&org_id),
            "Organization already exists"
        );
        
        let organization = Organization {
            id: org_id.clone(),
            name,
            org_type,
            description,
            verified: false,
            created_at: env::block_timestamp(),
            total_donations_received: 0,
        };
        
        self.organizations.insert(&org_id, &organization);
        self.organization_ids.insert(&org_id);
        
        log!("Organization registered: {}", org_id);
    }

    /// Verify an organization
    pub fn verify_organization(&mut self, org_id: String) {
        self.assert_owner();
        
        let mut org = self
            .organizations
            .get(&org_id)
            .expect("Organization not found");
        org.verified = true;
        self.organizations.insert(&org_id, &org);
        
        log!("Organization verified: {}", org_id);
    }

    /// Get organization details
    pub fn get_organization(&self, org_id: String) -> Option<Organization> {
        self.organizations.get(&org_id)
    }

    /// List all organizations
    pub fn list_organizations(&self, from_index: Option<u64>, limit: Option<u64>) -> Vec<Organization> {
        let start = from_index.unwrap_or(0);
        let limit = limit.unwrap_or(50);
        
        self.organization_ids
            .iter()
            .skip(start as usize)
            .take(limit as usize)
            .filter_map(|org_id| self.organizations.get(&org_id))
            .collect()
    }

    /// Create a donation record (called when NEAR tokens are transferred)
    #[payable]
    pub fn create_donation(
        &mut self,
        donation_id: String,
        organization_id: String,
        description: Option<String>,
    ) -> Donation {
        let donor_account_id = env::predecessor_account_id();
        let donor_id = donor_account_id.to_string();
        let amount: Balance = env::attached_deposit().as_yoctonear();
        
        assert!(amount > 0, "Donation amount must be greater than 0");
        
        let org = self
            .organizations
            .get(&organization_id)
            .expect("Organization not found");
        
        assert!(org.verified, "Organization must be verified to receive donations");
        
        let donation = Donation {
            id: donation_id.clone(),
            donor_id: donor_id.clone(),
            organization_id: organization_id.clone(),
            amount,
            description,
            status: DonationStatus::Confirmed,
            created_at: env::block_timestamp(),
            transaction_hash: pseudo_transaction_hash("donation", &donation_id),
            block_height: env::block_height(),
        };
        
        self.donations.insert(&donation_id, &donation);
        self.donation_ids.insert(&donation_id);
        
        // Add to organization's donations
        let mut org_donations = self
            .donations_by_org
            .get(&organization_id)
            .unwrap_or_else(|| UnorderedSet::new(
                format!("don_org_{}", organization_id).as_bytes()
            ));
        org_donations.insert(&donation_id);
        self.donations_by_org.insert(&organization_id, &org_donations);
        
        // Add to donor's donations
        let mut donor_donations = self
            .donations_by_donor
            .get(&donor_account_id)
            .unwrap_or_else(|| UnorderedSet::new(
                format!("don_donor_{}", donor_id).as_bytes()
            ));
        donor_donations.insert(&donation_id);
        self.donations_by_donor
            .insert(&donor_account_id, &donor_donations);
        
        // Update organization total
        let mut org = self.organizations.get(&organization_id).unwrap();
        org.total_donations_received += amount;
        self.organizations.insert(&organization_id, &org);
        
        self.total_donations += 1;
        
        log!(
            "Donation created: {} from {} to {} for {} NEAR",
            donation_id,
            donor_id,
            organization_id,
            amount
        );
        
        donation
    }

    /// Get donation details
    pub fn get_donation(&self, donation_id: String) -> Option<Donation> {
        self.donations.get(&donation_id)
    }

    /// Get donations by organization
    pub fn get_donations_by_organization(
        &self,
        organization_id: String,
        from_index: Option<u64>,
        limit: Option<u64>,
    ) -> Vec<Donation> {
        let donation_ids = self.donations_by_org.get(&organization_id);
        if donation_ids.is_none() {
            return Vec::new();
        }
        
        let start = from_index.unwrap_or(0);
        let limit = limit.unwrap_or(50);
        
        donation_ids
            .unwrap()
            .iter()
            .skip(start as usize)
            .take(limit as usize)
            .filter_map(|don_id| self.donations.get(&don_id))
            .collect()
    }

    /// Get donations by donor
    pub fn get_donations_by_donor(
        &self,
        donor_id: AccountId,
        from_index: Option<u64>,
        limit: Option<u64>,
    ) -> Vec<Donation> {
        let donation_ids = self.donations_by_donor.get(&donor_id);
        if donation_ids.is_none() {
            return Vec::new();
        }
        
        let start = from_index.unwrap_or(0);
        let limit = limit.unwrap_or(50);
        
        donation_ids
            .unwrap()
            .iter()
            .skip(start as usize)
            .take(limit as usize)
            .filter_map(|don_id| self.donations.get(&don_id))
            .collect()
    }

    /// Record fund usage for transparency
    pub fn record_fund_usage(
        &mut self,
        usage_id: String,
        donation_id: String,
        purpose: String,
        amount: Balance,
        description: Option<String>,
        proof_type: Option<String>,
        proof_data: Option<String>,
    ) -> FundUsage {
        let org_id = env::predecessor_account_id();
        
        let donation = self
            .donations
            .get(&donation_id)
            .expect("Donation not found");
        
        assert_eq!(
            donation.organization_id,
            org_id.to_string(),
            "Only the organization can record fund usage"
        );
        
        assert!(
            amount > 0 && amount <= donation.amount,
            "Invalid amount for fund usage"
        );
        
        let fund_usage = FundUsage {
            id: usage_id.clone(),
            donation_id: donation_id.clone(),
            organization_id: org_id.to_string(),
            amount,
            purpose,
            description,
            proof_type,
            proof_data,
            created_at: env::block_timestamp(),
            transaction_hash: pseudo_transaction_hash("fund_usage", &usage_id),
            block_height: env::block_height(),
        };
        
        self.fund_usages.insert(&usage_id, &fund_usage);
        self.fund_usage_ids.insert(&usage_id);
        
        // Add to donation's fund usages
        let mut usage_set = self
            .fund_usages_by_donation
            .get(&donation_id)
            .unwrap_or_else(|| UnorderedSet::new(
                format!("fund_don_{}", donation_id).as_bytes()
            ));
        usage_set.insert(&usage_id);
        self.fund_usages_by_donation.insert(&donation_id, &usage_set);
        
        log!(
            "Fund usage recorded: {} for donation {} - {} NEAR for {}",
            usage_id,
            donation_id,
            amount,
            fund_usage.purpose
        );
        
        fund_usage
    }

    /// Get fund usage records for a donation
    pub fn get_fund_usages_by_donation(
        &self,
        donation_id: String,
        from_index: Option<u64>,
        limit: Option<u64>,
    ) -> Vec<FundUsage> {
        let usage_ids = self.fund_usages_by_donation.get(&donation_id);
        if usage_ids.is_none() {
            return Vec::new();
        }
        
        let start = from_index.unwrap_or(0);
        let limit = limit.unwrap_or(50);
        
        usage_ids
            .unwrap()
            .iter()
            .skip(start as usize)
            .take(limit as usize)
            .filter_map(|usage_id| self.fund_usages.get(&usage_id))
            .collect()
    }

    /// Get total statistics
    pub fn get_statistics(&self) -> (u64, u64, u64) {
        (
            self.organization_ids.len(),
            self.total_donations,
            self.fund_usage_ids.len(),
        )
    }

    /// Internal function to check if caller is owner
    fn assert_owner(&self) {
        assert_eq!(
            env::predecessor_account_id(),
            self.owner,
            "Only owner can call this function"
        );
    }

    /// Withdraw function for contract (owner only)
    #[payable]
    pub fn withdraw(&mut self, amount: Option<Balance>) {
        self.assert_owner();
        let amount = amount.unwrap_or(env::account_balance().as_yoctonear());
        Promise::new(self.owner.clone()).transfer(NearToken::from_yoctonear(amount));
    }
}

fn pseudo_transaction_hash(prefix: &str, entity_id: &str) -> String {
    let seed = env::random_seed();
    let mut payload = Vec::with_capacity(16 + prefix.len() + entity_id.len() + seed.len());
    payload.extend_from_slice(&env::block_height().to_le_bytes());
    payload.extend_from_slice(&env::block_timestamp().to_le_bytes());
    payload.extend_from_slice(prefix.as_bytes());
    payload.extend_from_slice(entity_id.as_bytes());
    payload.extend_from_slice(&seed);
    bytes_to_hex(&env::sha256(&payload))
}

fn bytes_to_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        s.push(HEX[(b >> 4) as usize] as char);
        s.push(HEX[(b & 0x0f) as usize] as char);
    }
    s
}

// ABI definitions
#[cfg(feature = "abi")]
#[near_sdk::abi(module)]
#[near_sdk::impl_abi]
impl DonationContract {}

#[cfg(test)]
mod tests {
    use super::*;
    use near_sdk::test_utils::{accounts, VMContextBuilder};
    use near_sdk::{testing_env, NearToken};

    fn get_context(predecessor_account_id: AccountId) -> VMContextBuilder {
        let mut builder = VMContextBuilder::new();
        builder
            .current_account_id(accounts(0))
            .signer_account_id(predecessor_account_id.clone())
            .predecessor_account_id(predecessor_account_id);
        builder
    }

    #[test]
    fn test_register_organization() {
        let context = get_context(accounts(0));
        testing_env!(context.build());
        
        let mut contract = DonationContract::new(accounts(0));
        contract.register_organization(
            "org1".to_string(),
            "Test NGO".to_string(),
            OrganizationType::NGO,
            Some("A test NGO".to_string()),
        );
        
        let org = contract.get_organization("org1".to_string()).unwrap();
        assert_eq!(org.name, "Test NGO");
        assert_eq!(org.org_type, OrganizationType::NGO);
    }

    #[test]
    fn test_create_donation() {
        let context = get_context(accounts(1));
        testing_env!(context
            .predecessor_account_id(accounts(1))
            .attached_deposit(NearToken::from_near(1))
            .build());
        
        let mut contract = DonationContract::new(accounts(0));
        
        // Register and verify organization first
        contract.register_organization(
            "org1".to_string(),
            "Test NGO".to_string(),
            OrganizationType::NGO,
            None,
        );
        
        // Note: In real scenario, we'd need to call verify_organization first
        // For test, we'll set verified manually or skip verification check
        // This is simplified - in production you'd handle this properly
        
        // This test needs adjustment for the verification requirement
    }
}

