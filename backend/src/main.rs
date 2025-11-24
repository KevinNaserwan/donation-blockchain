use actix_web::{middleware, web, App, HttpServer};
use std::sync::Arc;
use dotenv::dotenv;
use near_primitives::types::AccountId;

mod handlers;
mod models;
mod near_client;
mod routes;

use near_client::NearClient;

#[derive(Clone)]
pub struct AppState {
    pub near_client: Arc<NearClient>,
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    dotenv().ok();
    env_logger::init_from_env(env_logger::Env::new().default_filter_or("info"));

    let rpc_url = std::env::var("NEAR_RPC_URL")
        .unwrap_or_else(|_| "https://rpc.testnet.near.org".to_string());
    let contract_id: AccountId = std::env::var("CONTRACT_ID")
        .expect("CONTRACT_ID must be set")
        .parse()
        .expect("Invalid CONTRACT_ID");
    
    log::info!("Connecting to NEAR RPC: {}", rpc_url);
    log::info!("Contract ID: {}", contract_id);
    
    let near_client = Arc::new(NearClient::new(rpc_url, contract_id));
    let app_state = AppState { near_client };

    log::info!("Starting donation backend server on port 3000");
    
    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(app_state.clone()))
            .wrap(middleware::Logger::default())
            .wrap(
                actix_cors::Cors::default()
                    .allow_any_origin()
                    .allow_any_method()
                    .allow_any_header()
                    .max_age(3600),
            )
            .service(
                web::scope("/api/v1")
                    .configure(routes::config)
            )
    })
    .bind("0.0.0.0:3000")?
    .run()
    .await
}

