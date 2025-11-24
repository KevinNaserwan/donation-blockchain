use crate::models::*;
use crate::AppState;
use actix_web::{web, HttpResponse, Result};
use serde_json::json;

pub async fn get_organization(
    state: web::Data<AppState>,
    path: web::Path<String>,
) -> Result<HttpResponse> {
    let org_id = path.into_inner();

    match state.near_client.get_organization(org_id.clone()).await {
        Ok(data) => {
            if data.is_null() {
                Ok(HttpResponse::NotFound().json(ApiResponse::<()>::error(
                    format!("Organization {} not found", org_id),
                )))
            } else {
                Ok(HttpResponse::Ok().json(ApiResponse::success(data)))
            }
        }
        Err(e) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(
            format!("Error fetching organization: {}", e),
        ))),
    }
}

pub async fn list_organizations(
    state: web::Data<AppState>,
    query: web::Query<PaginationParams>,
) -> Result<HttpResponse> {
    match state
        .near_client
        .list_organizations(query.from_index, query.limit)
        .await
    {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(
            format!("Error listing organizations: {}", e),
        ))),
    }
}

pub async fn get_donation(
    state: web::Data<AppState>,
    path: web::Path<String>,
) -> Result<HttpResponse> {
    let donation_id = path.into_inner();

    match state.near_client.get_donation(donation_id.clone()).await {
        Ok(data) => {
            if data.is_null() {
                Ok(HttpResponse::NotFound().json(ApiResponse::<()>::error(
                    format!("Donation {} not found", donation_id),
                )))
            } else {
                Ok(HttpResponse::Ok().json(ApiResponse::success(data)))
            }
        }
        Err(e) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(
            format!("Error fetching donation: {}", e),
        ))),
    }
}

pub async fn get_donations_by_organization(
    state: web::Data<AppState>,
    path: web::Path<String>,
    query: web::Query<PaginationParams>,
) -> Result<HttpResponse> {
    let organization_id = path.into_inner();

    match state
        .near_client
        .get_donations_by_organization(organization_id, query.from_index, query.limit)
        .await
    {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(
            format!("Error fetching donations: {}", e),
        ))),
    }
}

pub async fn get_donations_by_donor(
    state: web::Data<AppState>,
    path: web::Path<String>,
    query: web::Query<PaginationParams>,
) -> Result<HttpResponse> {
    let donor_id = path.into_inner();

    match state
        .near_client
        .get_donations_by_donor(donor_id, query.from_index, query.limit)
        .await
    {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(
            format!("Error fetching donations: {}", e),
        ))),
    }
}

pub async fn get_fund_usages_by_donation(
    state: web::Data<AppState>,
    path: web::Path<String>,
    query: web::Query<PaginationParams>,
) -> Result<HttpResponse> {
    let donation_id = path.into_inner();

    match state
        .near_client
        .get_fund_usages_by_donation(donation_id, query.from_index, query.limit)
        .await
    {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(
            format!("Error fetching fund usages: {}", e),
        ))),
    }
}

pub async fn get_donation_tracking(
    state: web::Data<AppState>,
    path: web::Path<String>,
) -> Result<HttpResponse> {
    let donation_id = path.into_inner();

    // Get donation details
    let donation_result = state.near_client.get_donation(donation_id.clone()).await;
    
    if donation_result.is_err() {
        return Ok(HttpResponse::NotFound().json(ApiResponse::<()>::error(
            format!("Donation {} not found", donation_id),
        )));
    }

    let donation = donation_result.unwrap();
    
    // Get fund usages for this donation
    let fund_usages_result = state
        .near_client
        .get_fund_usages_by_donation(donation_id.clone(), None, None)
        .await;

    let fund_usages = fund_usages_result.unwrap_or(json!([]));

    // Calculate used amount
    let used_amount: u128 = if fund_usages.is_array() {
        fund_usages
            .as_array()
            .unwrap()
            .iter()
            .map(|usage| {
                usage["amount"]
                    .as_str()
                    .and_then(|s| s.parse::<u128>().ok())
                    .unwrap_or(0)
            })
            .sum()
    } else {
        0
    };

    let donation_amount = donation["amount"]
        .as_str()
        .and_then(|s| s.parse::<u128>().ok())
        .unwrap_or(0);

    let tracking_data = json!({
        "donation": donation,
        "fund_usages": fund_usages,
        "statistics": {
            "total_amount": donation_amount.to_string(),
            "used_amount": used_amount.to_string(),
            "remaining_amount": (donation_amount - used_amount).to_string(),
            "usage_percentage": if donation_amount > 0 {
                (used_amount * 100 / donation_amount) as f64
            } else {
                0.0
            },
        },
    });

    Ok(HttpResponse::Ok().json(ApiResponse::success(tracking_data)))
}

pub async fn get_statistics(state: web::Data<AppState>) -> Result<HttpResponse> {
    match state.near_client.get_statistics().await {
        Ok(data) => Ok(HttpResponse::Ok().json(ApiResponse::success(data))),
        Err(e) => Ok(HttpResponse::InternalServerError().json(ApiResponse::<()>::error(
            format!("Error fetching statistics: {}", e),
        ))),
    }
}

pub async fn health_check() -> Result<HttpResponse> {
    Ok(HttpResponse::Ok().json(json!({
        "status": "ok",
        "service": "donation-blockchain-backend",
        "version": "1.0.0"
    })))
}

