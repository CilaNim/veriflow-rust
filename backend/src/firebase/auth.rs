use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::{
    extract::{FromRef, FromRequestParts},
    http::{header::AUTHORIZATION, request::Parts},
};
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

use crate::{error::AppError, AppState};

const CACHE_TTL: Duration = Duration::from_secs(60);

#[derive(Clone, Debug)]
pub struct CachedAuthUser {
    pub uid: String,
    pub email: String,
    pub expires_at: Instant,
}

pub type AuthCache = Arc<RwLock<HashMap<String, CachedAuthUser>>>;

pub fn new_auth_cache() -> AuthCache {
    Arc::new(RwLock::new(HashMap::new()))
}

#[derive(Clone, Debug)]
pub struct AuthUser {
    pub uid: String,
    pub email: String,
    pub id_token: String,
}

#[derive(Clone, Debug)]
pub struct FirebaseAuthResponse {
    pub id_token: String,
    pub refresh_token: String,
    pub expires_in: String,
    pub local_id: String,
    pub email: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AuthPayload<'a> {
    email: &'a str,
    password: &'a str,
    return_secure_token: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FirebaseIdentityResponse {
    id_token: String,
    refresh_token: String,
    expires_in: String,
    local_id: String,
    email: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LookupPayload<'a> {
    id_token: &'a str,
}

#[derive(Deserialize)]
struct LookupResponse {
    users: Option<Vec<LookupUser>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LookupUser {
    local_id: String,
    email: Option<String>,
}

#[derive(Deserialize)]
struct FirebaseErrorEnvelope {
    error: Option<FirebaseErrorDetail>,
}

#[derive(Deserialize)]
struct FirebaseErrorDetail {
    message: Option<String>,
}

pub async fn sign_up(
    http: &reqwest::Client,
    api_key: &str,
    email: &str,
    password: &str,
) -> Result<FirebaseAuthResponse, AppError> {
    let url = format!(
        "https://identitytoolkit.googleapis.com/v1/accounts:signUp?key={api_key}"
    );
    send_identity_request(http, &url, email, password).await
}

pub async fn sign_in_with_password(
    http: &reqwest::Client,
    api_key: &str,
    email: &str,
    password: &str,
) -> Result<FirebaseAuthResponse, AppError> {
    let url = format!(
        "https://identitytoolkit.googleapis.com/v1/accounts:signInWithPassword?key={api_key}"
    );
    send_identity_request(http, &url, email, password).await
}

async fn send_identity_request(
    http: &reqwest::Client,
    url: &str,
    email: &str,
    password: &str,
) -> Result<FirebaseAuthResponse, AppError> {
    let resp = http
        .post(url)
        .json(&AuthPayload {
            email,
            password,
            return_secure_token: true,
        })
        .send()
        .await
        .map_err(|e| AppError::Upstream(format!("Firebase Auth request failed: {e}")))?;

    let status = resp.status();
    if !status.is_success() {
        let body_text = resp.text().await.unwrap_or_default();
        return Err(map_firebase_auth_error(status.as_u16(), &body_text));
    }

    let parsed: FirebaseIdentityResponse = resp
        .json()
        .await
        .map_err(|e| AppError::Upstream(format!("Invalid Firebase Auth response: {e}")))?;

    Ok(FirebaseAuthResponse {
        id_token: parsed.id_token,
        refresh_token: parsed.refresh_token,
        expires_in: parsed.expires_in,
        local_id: parsed.local_id,
        email: parsed.email,
    })
}

pub async fn lookup_user(
    http: &reqwest::Client,
    api_key: &str,
    id_token: &str,
) -> Result<(String, String), AppError> {
    let url = format!(
        "https://identitytoolkit.googleapis.com/v1/accounts:lookup?key={api_key}"
    );
    let resp = http
        .post(&url)
        .json(&LookupPayload { id_token })
        .send()
        .await
        .map_err(|e| AppError::Upstream(format!("Firebase token lookup failed: {e}")))?;

    let status = resp.status();
    if !status.is_success() {
        let body_text = resp.text().await.unwrap_or_default();
        return Err(map_firebase_auth_error(status.as_u16(), &body_text));
    }

    let parsed: LookupResponse = resp
        .json()
        .await
        .map_err(|e| AppError::Upstream(format!("Invalid Firebase lookup response: {e}")))?;

    let user = parsed
        .users
        .and_then(|mut u| u.drain(..).next())
        .ok_or_else(|| AppError::Unauthorized("Invalid or expired Firebase ID token".into()))?;

    Ok((user.local_id, user.email.unwrap_or_default()))
}

fn map_firebase_auth_error(status: u16, body: &str) -> AppError {
    let msg = serde_json::from_str::<FirebaseErrorEnvelope>(body)
        .ok()
        .and_then(|e| e.error)
        .and_then(|d| d.message)
        .unwrap_or_else(|| format!("Firebase Auth error ({status})"));

    let upper = msg.to_uppercase();
    if upper.contains("EMAIL_NOT_FOUND")
        || upper.contains("INVALID_PASSWORD")
        || upper.contains("INVALID_LOGIN_CREDENTIALS")
        || upper.contains("INVALID_ID_TOKEN")
        || upper.contains("TOKEN_EXPIRED")
        || upper.contains("USER_DISABLED")
        || upper.contains("USER_NOT_FOUND")
    {
        return AppError::Unauthorized(msg);
    }

    if status >= 500 {
        AppError::Upstream(msg)
    } else {
        AppError::BadRequest(msg)
    }
}

#[axum::async_trait]
impl<S> FromRequestParts<S> for AuthUser
where
    AppState: FromRef<S>,
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let app_state = AppState::from_ref(state);
        let auth_header = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .ok_or_else(|| AppError::Unauthorized("Missing Authorization header".into()))?;

        let token = auth_header
            .strip_prefix("Bearer ")
            .or_else(|| auth_header.strip_prefix("bearer "))
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .ok_or_else(|| AppError::Unauthorized("Expected Bearer token".into()))?
            .to_string();

        let now = Instant::now();
        {
            let cache = app_state.auth_cache.read().await;
            if let Some(entry) = cache.get(&token) {
                if now < entry.expires_at {
                    return Ok(AuthUser {
                        uid: entry.uid.clone(),
                        email: entry.email.clone(),
                        id_token: token,
                    });
                }
            }
        }

        let (uid, email) = lookup_user(
            &app_state.http,
            &app_state.config.firebase_web_api_key,
            &token,
        )
        .await?;

        {
            let mut cache = app_state.auth_cache.write().await;
            if cache.len() > 1024 {
                cache.retain(|_, v| v.expires_at > now);
            }
            cache.insert(
                token.clone(),
                CachedAuthUser {
                    uid: uid.clone(),
                    email: email.clone(),
                    expires_at: now + CACHE_TTL,
                },
            );
        }

        Ok(AuthUser {
            uid,
            email,
            id_token: token,
        })
    }
}
