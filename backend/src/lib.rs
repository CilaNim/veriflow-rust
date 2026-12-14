pub mod config;
pub mod engine;
pub mod error;
pub mod firebase;
pub mod handlers;
pub mod ml;
pub mod models;
pub mod services;

use std::collections::HashMap;
use std::sync::Arc;

use tokio::sync::RwLock;

use config::Config;
use firebase::{auth::AuthCache, firestore::FirestoreClient};
use ml::model::{BuyerFraudModel, FraudModel};
use services::ip_service::IpCache;

#[derive(Clone, Debug)]
pub struct PendingIpChallenge {
    pub challenge_id: String,
    pub uid: String,
    pub email: String,
    pub new_ip: String,
    pub new_country: String,
    pub verification_code: String,
    pub id_token: String,
    pub refresh_token: String,
    pub expires_in: String,
    pub preferred_role: Option<String>,
    pub created_at: String,
    pub expires_at_iso: String,
    pub expires_at: i64,
}

pub type PendingChallengeCache = Arc<RwLock<HashMap<String, PendingIpChallenge>>>;

pub fn new_pending_challenge_cache() -> PendingChallengeCache {
    Arc::new(RwLock::new(HashMap::new()))
}

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<Config>,
    pub http: reqwest::Client,
    pub firestore: FirestoreClient,
    pub model: Arc<FraudModel>,
    pub buyer_model: Arc<BuyerFraudModel>,
    pub auth_cache: AuthCache,
    pub ip_cache: IpCache,
    pub ip_challenges: PendingChallengeCache,
}
