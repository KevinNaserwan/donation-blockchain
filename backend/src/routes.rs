use crate::handlers;
use actix_web::web;

pub fn config(cfg: &mut web::ServiceConfig) {
    cfg.service(
        web::scope("")
            // Health check
            .route("/health", web::get().to(handlers::health_check))
            
            // Statistics
            .route("/statistics", web::get().to(handlers::get_statistics))
            
            // Organizations
            .route("/organizations", web::get().to(handlers::list_organizations))
            .route("/organizations/{org_id}", web::get().to(handlers::get_organization))
            
            // Donations
            .route("/donations/{donation_id}", web::get().to(handlers::get_donation))
            .route(
                "/donations/{donation_id}/tracking",
                web::get().to(handlers::get_donation_tracking),
            )
            .route(
                "/organizations/{organization_id}/donations",
                web::get().to(handlers::get_donations_by_organization),
            )
            .route(
                "/donors/{donor_id}/donations",
                web::get().to(handlers::get_donations_by_donor),
            )
            
            // Fund usage
            .route(
                "/donations/{donation_id}/fund-usages",
                web::get().to(handlers::get_fund_usages_by_donation),
            ),
    );
}

