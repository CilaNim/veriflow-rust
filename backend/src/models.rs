use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

fn default_role() -> String {
    "buyer".to_string()
}

fn default_items_count() -> u32 {
    1
}

fn default_true() -> bool {
    true
}

fn default_webhook_url() -> String {
    "https://api.myshop.kg/webhooks/antifraud".to_string()
}

pub fn default_merchant_api_key() -> String {
    format!("vf_live_{}", &Uuid::new_v4().simple().to_string()[..24])
}

pub fn default_webhook_secret() -> String {
    format!("whsec_{}", &Uuid::new_v4().simple().to_string()[..24])
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RegisterRequest {
    pub email: String,
    pub password: String,
    pub full_name: String,
    #[serde(default = "default_role")]
    pub preferred_role: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
    #[serde(default)]
    pub preferred_role: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UserProfile {
    pub uid: String,
    pub email: String,
    pub full_name: String,
    pub role: String,
    #[serde(default = "default_role")]
    pub preferred_role: String,
    #[serde(default)]
    pub registered_ip: String,
    #[serde(default)]
    pub last_ip: String,
    #[serde(default)]
    pub last_country: String,
    #[serde(default)]
    pub trusted_ips: Vec<String>,
    #[serde(default)]
    pub last_login_at: String,
    pub created_at: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AuthResponse {
    pub id_token: String,
    pub refresh_token: String,
    pub expires_in: String,
    pub user: UserProfile,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LoginResponse {
    pub status: String,
    pub id_token: Option<String>,
    pub refresh_token: Option<String>,
    pub expires_in: Option<String>,
    pub user: Option<UserProfile>,
    pub challenge_id: Option<String>,
    pub masked_email: Option<String>,
    pub detected_ip: Option<String>,
    pub detected_country: Option<String>,
    pub demo_hint_code: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct VerifyIpRequest {
    pub challenge_id: String,
    pub code: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TrustedIpsResponse {
    pub trusted_ips: Vec<String>,
    pub current_ip: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UpdateRoleRequest {
    pub preferred_role: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct IpChallengeRecord {
    pub challenge_id: String,
    pub uid: String,
    pub email: String,
    pub new_ip: String,
    pub new_country: String,
    pub verification_code: String,
    pub status: String,
    pub created_at: String,
    pub expires_at: String,
    #[serde(default)]
    pub verified_at: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NetworkIpResponse {
    pub ip: String,
    pub country_code: String,
    pub is_local: bool,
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

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct InspectedSiteData {
    pub normalized_url: String,
    pub final_url: String,
    pub registrable_domain: String,
    pub platform: String,
    pub fetch_status: String,
    pub http_status: Option<u16>,
    pub redirect_count: u8,
    pub is_https: bool,
    pub page_title: Option<String>,
    pub og_title: Option<String>,
    pub og_description: Option<String>,
    pub og_image: Option<String>,
    pub detected_price: Option<f64>,
    pub detected_currency: Option<String>,
    pub detected_rating: Option<f64>,
    pub detected_reviews: Option<u32>,
    pub detected_followers: Option<u64>,
    pub has_prepayment_signals: bool,
    pub has_buyer_protection_signals: bool,
    pub has_legal_entity_signals: bool,
    #[serde(default)]
    pub detected_phones: Vec<String>,
    #[serde(default)]
    pub detected_emails: Vec<String>,
    pub server_ip: Option<String>,
    pub server_country: Option<String>,
    pub domain_age_days: Option<i32>,
    pub rdap_registrar: Option<String>,
    #[serde(default)]
    pub extracted_signals: Vec<String>,
    #[serde(default)]
    pub seller_name: Option<String>,
    #[serde(default)]
    pub seller_id: Option<String>,
    #[serde(default)]
    pub seller_legal_id: Option<String>,
    #[serde(default)]
    pub data_confidence: String,
    #[serde(default)]
    pub threat_feed_match: bool,
    #[serde(default)]
    pub platform_verified: bool,
    #[serde(default)]
    pub platform_scam_flag: bool,
    #[serde(default)]
    pub handle_risk_signals: Vec<String>,
    #[serde(default)]
    pub ai_analysis_used: bool,
    #[serde(default)]
    pub ai_risk_score: Option<f64>,
    #[serde(default)]
    pub ai_summary_ru: Option<String>,
    #[serde(default)]
    pub ai_summary_en: Option<String>,
    #[serde(default)]
    pub ai_red_flags: Vec<String>,
    #[serde(default)]
    pub detected_market_price: Option<f64>,
    #[serde(default)]
    pub review_snippets: Vec<String>,
    #[serde(default)]
    pub reviews_negative_hits: u32,
    #[serde(default)]
    pub reviews_fake_burst_suspected: bool,
    #[serde(default)]
    pub reviews_summary_ru: Option<String>,
    #[serde(default)]
    pub reviews_summary_en: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct AnalyzeBuyerCheckRequest {
    pub target_input: String,
    #[serde(default)]
    pub platform: Option<String>,
    #[serde(default)]
    pub seller_price: Option<f64>,
    #[serde(default)]
    pub market_price: Option<f64>,
    #[serde(default)]
    pub currency: Option<String>,
    #[serde(default)]
    pub account_age_days: Option<i32>,
    #[serde(default)]
    pub review_count: Option<u32>,
    #[serde(default)]
    pub rating: Option<f64>,
    #[serde(default)]
    pub requires_full_prepayment: Option<bool>,
    #[serde(default)]
    pub refuses_pickup: Option<bool>,
    #[serde(default)]
    pub uses_personal_card_transfer: Option<bool>,
    #[serde(default)]
    pub stock_photos_suspected: Option<bool>,
    #[serde(default)]
    pub contact_email: Option<String>,
    #[serde(default)]
    pub evidence_text: Option<String>,
    #[serde(default)]
    pub screenshot_base64: Option<String>,
    #[serde(default)]
    pub screenshot_mime: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BuyerCheckRecord {
    pub id: String,
    pub owner_uid: String,
    pub target_input: String,
    pub normalized_seller: String,
    pub platform: String,
    pub seller_price: f64,
    pub market_price: f64,
    pub currency: String,
    pub discount_percent: f64,
    pub account_age_days: i32,
    pub review_count: u32,
    pub rating: f64,
    pub requires_full_prepayment: bool,
    pub refuses_pickup: bool,
    pub uses_personal_card_transfer: bool,
    pub stock_photos_suspected: bool,
    #[serde(default)]
    pub contact_email: String,
    pub community_complaints: u32,
    pub ml_score: f64,
    pub rule_score: f64,
    pub risk_score: f64,
    pub trust_score: u8,
    pub verdict: String,
    pub reasons: Vec<ReasonItem>,
    pub recommendations_ru: Vec<String>,
    pub recommendations_en: Vec<String>,
    pub user_feedback: Option<String>,
    pub latency_ms: f64,
    pub created_at: String,
    #[serde(default)]
    pub extracted_summary: InspectedSiteData,
    #[serde(default)]
    pub buyer_risks: Vec<ReasonItem>,
    #[serde(default)]
    pub seller_risks: Vec<ReasonItem>,
    #[serde(default)]
    pub buyer_risk_score: f64,
    #[serde(default)]
    pub seller_risk_score: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BuyerFeedbackRequest {
    pub feedback: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BuyerStatsResponse {
    pub total_checks: usize,
    pub safe_count: usize,
    pub caution_count: usize,
    pub scam_count: usize,
    pub reported_scams_count: usize,
    pub avg_trust_score: f64,
    pub avg_latency_ms: f64,
    pub ml_roc_auc: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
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
    #[serde(default)]
    pub order_number: String,
    #[serde(default = "default_items_count")]
    pub items_count: u32,
    #[serde(default)]
    pub delivery_city: String,
    #[serde(default)]
    pub payment_method: String,
    #[serde(default)]
    pub failed_attempts: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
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
    #[serde(default)]
    pub order_number: String,
    #[serde(default = "default_items_count")]
    pub items_count: u32,
    #[serde(default)]
    pub delivery_city: String,
    #[serde(default)]
    pub payment_method: String,
    #[serde(default)]
    pub failed_attempts: u32,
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

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OverrideDecisionRequest {
    pub decision: String,
    pub note: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DailyActivityPoint {
    pub label: String,
    pub approved: usize,
    pub review: usize,
    pub blocked: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MetricsResponse {
    pub total_checked: usize,
    pub approved_count: usize,
    pub review_count: usize,
    pub blocked_count: usize,
    #[serde(default)]
    pub needs_review_count: usize,
    pub prevented_loss_usd: f64,
    pub avg_risk_score: f64,
    pub avg_latency_ms: f64,
    pub ml_roc_auc: f64,
    #[serde(default)]
    pub daily_activity: Vec<DailyActivityPoint>,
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
    #[serde(default = "default_true")]
    pub check_all_orders: bool,
    #[serde(default = "default_true")]
    pub auto_block_high_risk: bool,
    #[serde(default = "default_true")]
    pub send_medium_to_review: bool,
    #[serde(default)]
    pub payment_provider_connected: bool,
    #[serde(default = "default_true")]
    pub webhook_connected: bool,
    #[serde(default = "default_webhook_url")]
    pub webhook_url: String,
    #[serde(default = "default_merchant_api_key")]
    pub merchant_api_key: String,
    #[serde(default = "default_webhook_secret")]
    pub webhook_secret: String,
}

impl Default for UserSettings {
    fn default() -> Self {
        Self {
            review_threshold: 40,
            block_threshold: 75,
            ml_weight: 0.55,
            rule_weight: 0.45,
            rules_config: crate::engine::rules::default_rules(),
            check_all_orders: true,
            auto_block_high_risk: true,
            send_medium_to_review: true,
            payment_provider_connected: false,
            webhook_connected: true,
            webhook_url: default_webhook_url(),
            merchant_api_key: default_merchant_api_key(),
            webhook_secret: default_webhook_secret(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CreateActivityRequest {
    pub session_id: String,
    pub module: String,
    pub action: String,
    pub details: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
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

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ModuleUsageStat {
    pub module: String,
    pub count: usize,
    pub share_percent: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ActivityReportResponse {
    pub total_events: usize,
    pub module_stats: Vec<ModuleUsageStat>,
    pub known_ips: Vec<String>,
    pub logs: Vec<ActivityLogRecord>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DeleteActivityResponse {
    pub deleted_count: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PublicReportRequest {
    pub target_input: String,
    #[serde(default)]
    pub normalized_seller: Option<String>,
    pub feedback: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PublicReportResponse {
    pub normalized_seller: String,
    pub community_complaints: u32,
    pub confirmations: u32,
    pub status: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PublicSellerAnalyzeRequest {
    #[serde(flatten)]
    pub transaction: AnalyzeTransactionRequest,
    #[serde(default)]
    pub block_threshold: Option<u8>,
    #[serde(default)]
    pub auto_block_high_risk: Option<bool>,
    #[serde(default)]
    pub send_medium_to_review: Option<bool>,
    #[serde(default)]
    pub rule_weights: Option<HashMap<String, f64>>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TestWebhookRequest {
    pub webhook_url: String,
    #[serde(default)]
    pub webhook_secret: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TestWebhookResponse {
    pub delivered: bool,
    pub status_code: Option<u16>,
    pub latency_ms: f64,
    pub message: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RotateApiKeyResponse {
    pub merchant_api_key: String,
    pub webhook_secret: String,
}
