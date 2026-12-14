pub mod config;
pub mod engine;
pub mod error;
pub mod firebase;
pub mod handlers;
pub mod ml;
pub mod models;
pub mod services;

use std::sync::Arc;

use config::Config;
use firebase::{auth::AuthCache, firestore::FirestoreClient};
use ml::model::FraudModel;
use services::ip_service::IpCache;

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<Config>,
    pub http: reqwest::Client,
    pub firestore: FirestoreClient,
    pub model: Arc<FraudModel>,
    pub auth_cache: AuthCache,
    pub ip_cache: IpCache,
}
