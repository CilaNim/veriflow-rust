use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct RegisterRequest {
    pub email: String,
    pub password: String,
    pub full_name: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct UserProfile {
    pub uid: String,
    pub email: String,
    pub full_name: String,
    pub role: String,
    pub created_at: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct AuthResponse {
    pub id_token: String,
    pub refresh_token: String,
    pub expires_in: String,
    pub user: UserProfile,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct NetworkIpResponse {
    pub ip: String,
    pub country_code: String,
    pub is_local: bool,
}

impl Default for NetworkIpResponse {
    fn default() -> Self {
        Self {
            ip: "127.0.0.1".to_string(),
            country_code: "LOCAL".to_string(),
            is_local: true,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ReasonItem {
    pub code: String,
    pub source: String,
    pub impact: f64,
    pub title_ru: String,
    pub title_en: String,
    pub description_ru: String,
    pub description_en: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct AnalyzeTransactionRequest {
    pub amount: f64,
    pub currency: String,
    pub card_bin: String,
    pub card_last4: String,
    pub card_country: String,
    pub ip_address: String,
    pub ip_country: String,
    pub device_id: String,
    pub is_new_device: bool,
    pub user_email: String,
    pub account_age_days: i32,
    pub merchant_category: String,
    #[serde(default)]
    pub merchant_name: String,
    #[serde(default)]
    pub transaction_hour: Option<u8>,
    #[serde(default)]
    pub simulated_velocity_10m: Option<u32>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct TransactionRecord {
    pub id: String,
    pub owner_uid: String,
    pub amount: f64,
    pub currency: String,
    pub amount_usd: f64,
    pub card_bin: String,
    pub card_last4: String,
    pub card_country: String,
    pub ip_address: String,
    pub ip_country: String,
    pub geo_mismatch: bool,
    pub device_id: String,
    pub is_new_device: bool,
    pub user_email: String,
    pub account_age_days: i32,
    pub merchant_category: String,
    pub merchant_name: String,
    pub transaction_hour: u8,
    pub velocity_10m: u32,
    pub ml_score: f64,
    pub rule_score: f64,
    pub risk_score: f64,
    pub verdict: String,
    pub final_status: String,
    pub is_overridden: bool,
    pub override_note: Option<String>,
    pub overridden_by: Option<String>,
    pub reasons: Vec<ReasonItem>,
    pub latency_ms: f64,
    pub created_at: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct OverrideDecisionRequest {
    pub decision: String,
    pub note: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct MetricsResponse {
    pub total_checked: usize,
    pub approved_count: usize,
    pub review_count: usize,
    pub blocked_count: usize,
    pub prevented_loss_usd: f64,
    pub avg_risk_score: f64,
    pub avg_latency_ms: f64,
    pub ml_roc_auc: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct RuleConfig {
    pub code: String,
    pub enabled: bool,
    pub weight: f64,
    pub name_ru: String,
    pub name_en: String,
    pub desc_ru: String,
    pub desc_en: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct UserSettings {
    pub review_threshold: u8,
    pub block_threshold: u8,
    pub ml_weight: f64,
    pub rule_weight: f64,
    pub rules_config: Vec<RuleConfig>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct CreateActivityRequest {
    pub session_id: String,
    pub module: String,
    pub action: String,
    pub details: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ActivityLogRecord {
    pub id: String,
    pub uid: String,
    pub user_email: String,
    pub session_id: String,
    pub module: String,
    pub action: String,
    pub details: String,
    pub ip_address: String,
    pub ip_country: String,
    pub created_at: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ModuleUsageStat {
    pub module: String,
    pub count: usize,
    pub share_percent: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ActivityReportResponse {
    pub total_events: usize,
    pub module_stats: Vec<ModuleUsageStat>,
    pub known_ips: Vec<String>,
    pub logs: Vec<ActivityLogRecord>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct DeleteActivityResponse {
    pub deleted_count: usize,
}
