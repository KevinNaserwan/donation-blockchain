use anyhow::Result;
use near_jsonrpc_client::JsonRpcClient;
use near_jsonrpc_client::methods::query::RpcQueryRequest;
use near_jsonrpc_primitives::types::query::{RpcQueryResponse, QueryResponseKind};
use near_primitives::types::{AccountId, BlockReference, Finality, FunctionArgs};
use near_primitives::views::QueryRequest;
use serde_json::json;
use std::sync::Arc;

pub struct NearClient {
    client: Arc<JsonRpcClient>,
    contract_id: AccountId,
}

impl NearClient {
    pub fn new(rpc_url: String, contract_id: AccountId) -> Self {
        let client = Arc::new(JsonRpcClient::connect(&rpc_url));
        Self {
            client,
            contract_id,
        }
    }

    /// Call a view function on the contract
    pub async fn view(&self, method: &str, args: serde_json::Value) -> Result<serde_json::Value> {
        let request = RpcQueryRequest {
            block_reference: BlockReference::Finality(Finality::Final),
            request: QueryRequest::CallFunction {
                account_id: self.contract_id.clone(),
                method_name: method.to_string(),
                args: FunctionArgs::from(args.to_string().into_bytes()),
            },
        };

        let response = self.client.call(request).await.map_err(|e| {
            // Extract the actual error message from the RPC error
            if let Some(handler_error) = e.handler_error() {
                anyhow::anyhow!("handler error: {}", handler_error)
            } else {
                anyhow::anyhow!("RPC error: {}", e)
            }
        })?;

        match response.kind {
            QueryResponseKind::CallResult(result) => {
                let json_value: serde_json::Value = serde_json::from_slice(&result.result)?;
                Ok(json_value)
            }
            _ => Err(anyhow::anyhow!("Unexpected query response")),
        }
    }

    /// Get organization details
    pub async fn get_organization(&self, org_id: String) -> Result<serde_json::Value> {
        let args = json!({ "org_id": org_id });
        self.view("get_organization", args).await
    }

    /// List organizations
    pub async fn list_organizations(
        &self,
        from_index: Option<u64>,
        limit: Option<u64>,
    ) -> Result<serde_json::Value> {
        let mut args = serde_json::Map::new();
        if let Some(idx) = from_index {
            args.insert("from_index".to_string(), json!(idx));
        }
        if let Some(l) = limit {
            args.insert("limit".to_string(), json!(l));
        }
        self.view("list_organizations", json!(args)).await
    }

    /// Get donation details
    pub async fn get_donation(&self, donation_id: String) -> Result<serde_json::Value> {
        let args = json!({ "donation_id": donation_id });
        self.view("get_donation", args).await
    }

    /// Get donations by organization
    pub async fn get_donations_by_organization(
        &self,
        organization_id: String,
        from_index: Option<u64>,
        limit: Option<u64>,
    ) -> Result<serde_json::Value> {
        let mut args = serde_json::Map::new();
        args.insert("organization_id".to_string(), json!(organization_id));
        if let Some(idx) = from_index {
            args.insert("from_index".to_string(), json!(idx));
        }
        if let Some(l) = limit {
            args.insert("limit".to_string(), json!(l));
        }
        self.view("get_donations_by_organization", json!(args)).await
    }

    /// Get donations by donor
    pub async fn get_donations_by_donor(
        &self,
        donor_id: String,
        from_index: Option<u64>,
        limit: Option<u64>,
    ) -> Result<serde_json::Value> {
        let mut args = serde_json::Map::new();
        args.insert("donor_id".to_string(), json!(donor_id));
        if let Some(idx) = from_index {
            args.insert("from_index".to_string(), json!(idx));
        }
        if let Some(l) = limit {
            args.insert("limit".to_string(), json!(l));
        }
        self.view("get_donations_by_donor", json!(args)).await
    }

    /// Get fund usages by donation
    pub async fn get_fund_usages_by_donation(
        &self,
        donation_id: String,
        from_index: Option<u64>,
        limit: Option<u64>,
    ) -> Result<serde_json::Value> {
        let mut args = serde_json::Map::new();
        args.insert("donation_id".to_string(), json!(donation_id));
        if let Some(idx) = from_index {
            args.insert("from_index".to_string(), json!(idx));
        }
        if let Some(l) = limit {
            args.insert("limit".to_string(), json!(l));
        }
        self.view("get_fund_usages_by_donation", json!(args)).await
    }

    /// Get contract statistics
    pub async fn get_statistics(&self) -> Result<serde_json::Value> {
        let args = json!({});
        self.view("get_statistics", args).await
    }

    pub fn get_contract_id(&self) -> &AccountId {
        &self.contract_id
    }
}

