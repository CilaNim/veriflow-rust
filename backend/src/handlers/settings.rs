use axum::{extract::State, Json};

use crate::{
    error::AppError,
    firebase::auth::AuthUser,
    models::UserSettings,
    AppState,
};

pub async fn load_settings_or_default(
    state: &AppState,
    uid: &str,
    id_token: &str,
) -> Result<UserSettings, AppError> {
    let existing: Option<UserSettings> = state
        .firestore
        .get_document("settings", uid, id_token)
        .await?;
    Ok(existing.unwrap_or_default())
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
    Json(payload): Json<UserSettings>,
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

    state
        .firestore
        .set_document("settings", &auth.uid, &payload, &auth.id_token)
        .await?;

    Ok(Json(payload))
}
