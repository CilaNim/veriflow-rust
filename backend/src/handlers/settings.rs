use axum::{extract::State, Json};

use crate::{
    error::AppError,
    firebase::auth::AuthUser,
    models::{default_merchant_api_key, default_webhook_secret, UserSettings},
    AppState, MerchantKeyRecord,
};

async fn register_merchant_key(state: &AppState, uid: &str, settings: &UserSettings) {
    if settings.merchant_api_key.trim().is_empty() {
        return;
    }
    let mut keys = state.merchant_keys.write().await;
    keys.insert(
        settings.merchant_api_key.clone(),
        MerchantKeyRecord {
            uid: uid.to_string(),
            settings: settings.clone(),
        },
    );
}

pub async fn load_settings_or_default(
    state: &AppState,
    uid: &str,
    id_token: &str,
) -> Result<UserSettings, AppError> {
    let existing: Option<UserSettings> = state
        .firestore
        .get_document("settings", uid, id_token)
        .await?;
    let mut cfg = existing.unwrap_or_default();
    let mut backfilled = false;
    if cfg.merchant_api_key.trim().is_empty() {
        cfg.merchant_api_key = default_merchant_api_key();
        backfilled = true;
    }
    if cfg.webhook_secret.trim().is_empty() {
        cfg.webhook_secret = default_webhook_secret();
        backfilled = true;
    }
    if backfilled {
        let _ = state
            .firestore
            .set_document("settings", uid, &cfg, id_token)
            .await;
    }
    register_merchant_key(state, uid, &cfg).await;
    Ok(cfg)
}

pub async fn get_settings(
    auth: AuthUser,
    State(state): State<AppState>,
) -> Result<Json<UserSettings>, AppError> {
    let settings = load_settings_or_default(&state, &auth.uid, &auth.id_token).await?;
    Ok(Json(settings))
}

pub async fn update_settings(
    auth: AuthUser,
    State(state): State<AppState>,
    Json(mut payload): Json<UserSettings>,
) -> Result<Json<UserSettings>, AppError> {
    if payload.block_threshold > 100 || payload.review_threshold >= payload.block_threshold {
        return Err(AppError::BadRequest(
            "review_threshold must be strictly less than block_threshold (<= 100)".into(),
        ));
    }
    if payload.ml_weight < 0.0 || payload.rule_weight < 0.0 {
        return Err(AppError::BadRequest(
            "ml_weight and rule_weight must be non-negative".into(),
        ));
    }
    if (payload.ml_weight + payload.rule_weight) <= f64::EPSILON {
        return Err(AppError::BadRequest(
            "ml_weight + rule_weight must be greater than zero".into(),
        ));
    }
    if payload.merchant_api_key.trim().is_empty() {
        payload.merchant_api_key = default_merchant_api_key();
    }
    if payload.webhook_secret.trim().is_empty() {
        payload.webhook_secret = default_webhook_secret();
    }

    state
        .firestore
        .set_document("settings", &auth.uid, &payload, &auth.id_token)
        .await?;

    register_merchant_key(&state, &auth.uid, &payload).await;

    Ok(Json(payload))
}
