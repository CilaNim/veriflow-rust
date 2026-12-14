use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use axum::{
    http::{
        header::{AUTHORIZATION, CONTENT_TYPE},
        HeaderValue, Method,
    },
    routing::{get, patch, post},
    Json, Router,
};
use tower_http::cors::CorsLayer;

use veriflow_backend::{
    config::Config,
    firebase::{auth::new_auth_cache, firestore::FirestoreClient},
    handlers::{activity, auth, metrics, network, settings, transactions},
    ml::model::FraudModel,
    services::ip_service::new_ip_cache,
    AppState,
};

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let config = Config::from_env().expect("Failed to load configuration");
    let http = reqwest::Client::builder()
        .timeout(Duration::from_secs(15))
        .build()
        .expect("Failed to initialize reqwest client");

    let model = FraudModel::load_or_train(Path::new(&config.model_weights_path));
    tracing::info!(
        roc_auc = model.roc_auc(),
        weights_path = %config.model_weights_path,
        "FraudModel ready"
    );

    let firestore = FirestoreClient::new(http.clone(), config.firebase_project_id.clone());

    let state = AppState {
        config: Arc::new(config),
        http,
        firestore,
        model: Arc::new(model),
        auth_cache: new_auth_cache(),
        ip_cache: new_ip_cache(),
    };

    let allowed_origins: Vec<HeaderValue> = state
        .config
        .cors_origins
        .iter()
        .filter_map(|origin| origin.parse::<HeaderValue>().ok())
        .collect();

    let cors = CorsLayer::new()
        .allow_origin(allowed_origins)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([AUTHORIZATION, CONTENT_TYPE]);

    let api_routes = Router::new()
        .route("/health", get(health_check))
        .route("/network/ip", get(network::get_ip))
        .route("/auth/register", post(auth::register))
        .route("/auth/login", post(auth::login))
        .route("/auth/me", get(auth::me))
        .route("/transactions/analyze", post(transactions::analyze_transaction))
        .route("/transactions", get(transactions::list_transactions))
        .route("/transactions/export", get(transactions::export_transactions_csv))
        .route(
            "/transactions/:id/decision",
            patch(transactions::override_decision),
        )
        .route("/metrics", get(metrics::get_metrics))
        .route(
            "/settings",
            get(settings::get_settings).put(settings::update_settings),
        )
        .route(
            "/activity",
            post(activity::create_activity)
                .get(activity::get_activity_report)
                .delete(activity::delete_activity),
        );

    let app = Router::new()
        .nest("/api/v1", api_routes)
        .layer(cors)
        .with_state(state.clone());

    let bind_addr = format!("{}:{}", state.config.server_host, state.config.server_port);
    let listener = tokio::net::TcpListener::bind(&bind_addr)
        .await
        .expect("Failed to bind TCP listener");

    tracing::info!(address = %bind_addr, "VeriFlow backend listening");

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    .expect("Axum server error");
}

async fn health_check() -> Json<serde_json::Value> {
    Json(serde_json::json!({ "status": "ok" }))
}
