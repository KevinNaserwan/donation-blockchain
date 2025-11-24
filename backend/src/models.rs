use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub message: Option<String>,
}

impl<T> ApiResponse<T> {
    pub fn success(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            message: None,
        }
    }

    pub fn error(message: String) -> Self {
        Self {
            success: false,
            data: None,
            message: Some(message),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DonationCreateRequest {
    pub donation_id: String,
    pub organization_id: String,
    pub description: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FundUsageCreateRequest {
    pub usage_id: String,
    pub donation_id: String,
    pub purpose: String,
    pub amount: String, // Amount in NEAR (as string to avoid precision issues)
    pub description: Option<String>,
    pub proof_type: Option<String>,
    pub proof_data: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct OrganizationRegisterRequest {
    pub org_id: String,
    pub name: String,
    pub org_type: String, // "NGO", "Mosque", "Foundation", "SocialOrganization", "Other"
    pub description: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PaginationParams {
    pub from_index: Option<u64>,
    pub limit: Option<u64>,
}

