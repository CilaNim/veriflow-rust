use std::net::SocketAddr;

use axum::{
    extract::{ConnectInfo, Extension, Path, State},
    http::HeaderMap,
    Json,
};
use chrono::{Duration, Utc};
use uuid::Uuid;

use crate::{
    error::AppError,
    firebase::auth::{sign_in_with_password, sign_up, AuthUser},
    handlers::settings::load_settings_or_default,
    models::{
        AuthResponse, IpChallengeRecord, LoginRequest, LoginResponse, RegisterRequest,
        TrustedIpsResponse, UpdateRoleRequest, UserProfile, UserSettings, VerifyIpRequest,
    },
    services::ip_service::{generate_6digit_code, is_ip_trusted, mask_email, resolve_client_ip},
    AppState, PendingIpChallenge,
};

fn normalize_role(raw: &str) -> String {
    if raw.trim().eq_ignore_ascii_case("seller") {
        "seller".to_string()
    } else {
        "buyer".to_string()
    }
}

pub async fn register(
    State(state): State<AppState>,
    headers: HeaderMap,
    peer_addr: Option<Extension<ConnectInfo<SocketAddr>>>,
    Json(req): Json<RegisterRequest>,
) -> Result<Json<AuthResponse>, AppError> {
    let email = req.email.trim().to_lowercase();
    let full_name = req.full_name.trim().to_string();

    if email.is_empty() || !email.contains('@') {
        return Err(AppError::BadRequest("Valid email address is required".into()));
    }
    if req.password.len() < 6 {
        return Err(AppError::BadRequest(
            "Password must be at least 6 characters".into(),
        ));
    }
    if full_name.is_empty() {
        return Err(AppError::BadRequest("Full name is required".into()));
    }

    let addr = peer_addr.map(|Extension(ConnectInfo(a))| a);
    let client_ip = resolve_client_ip(&headers, addr, &state.http, &state.ip_cache).await;
    let preferred_role = normalize_role(&req.preferred_role);

    let fb = sign_up(
        &state.http,
        &state.config.firebase_web_api_key,
        &email,
        &req.password,
    )
    .await?;

    let now = Utc::now().to_rfc3339();
    let profile = UserProfile {
        uid: fb.local_id.clone(),
        email: fb.email.clone(),
        full_name,
        role: "analyst".to_string(),
        preferred_role,
        registered_ip: client_ip.ip.clone(),
        last_ip: client_ip.ip.clone(),
        last_country: client_ip.country_code,
        trusted_ips: vec![client_ip.ip],
        last_login_at: now.clone(),
        created_at: now,
    };

    state
        .firestore
        .set_document("users", &profile.uid, &profile, &fb.id_token)
        .await?;

    let default_settings = UserSettings::default();
    state
        .firestore
        .set_document("settings", &profile.uid, &default_settings, &fb.id_token)
        .await?;

    Ok(Json(AuthResponse {
        id_token: fb.id_token,
        refresh_token: fb.refresh_token,
        expires_in: fb.expires_in,
        user: profile,
    }))
}

pub async fn login(
    State(state): State<AppState>,
    headers: HeaderMap,
    peer_addr: Option<Extension<ConnectInfo<SocketAddr>>>,
    Json(req): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, AppError> {
    let email = req.email.trim().to_lowercase();
    if email.is_empty() || req.password.is_empty() {
        return Err(AppError::BadRequest(
            "Email and password are required".into(),
        ));
    }

    let fb = sign_in_with_password(
        &state.http,
        &state.config.firebase_web_api_key,
        &email,
        &req.password,
    )
    .await?;

    let addr = peer_addr.map(|Extension(ConnectInfo(a))| a);
    let client_ip = resolve_client_ip(&headers, addr, &state.http, &state.ip_cache).await;
    let now = Utc::now().to_rfc3339();

    let mut profile = match state
        .firestore
        .get_document::<UserProfile>("users", &fb.local_id, &fb.id_token)
        .await?
    {
        Some(existing) => existing,
        None => {
            let fallback_name = fb
                .email
                .split('@')
                .next()
                .unwrap_or("Analyst")
                .to_string();
            let role_pref = req
                .preferred_role
                .as_deref()
                .map(normalize_role)
                .unwrap_or_else(|| "buyer".to_string());
            UserProfile {
                uid: fb.local_id.clone(),
                email: fb.email.clone(),
                full_name: fallback_name,
                role: "analyst".to_string(),
                preferred_role: role_pref,
                registered_ip: client_ip.ip.clone(),
                last_ip: client_ip.ip.clone(),
                last_country: client_ip.country_code.clone(),
                trusted_ips: vec![client_ip.ip.clone()],
                last_login_at: now.clone(),
                created_at: now.clone(),
            }
        }
    };

    let is_trusted =
        profile.trusted_ips.is_empty() || is_ip_trusted(&profile.trusted_ips, &client_ip.ip);

    if is_trusted {
        if profile.trusted_ips.is_empty() {
            profile.trusted_ips.push(client_ip.ip.clone());
        }
        if profile.registered_ip.is_empty() {
            profile.registered_ip = client_ip.ip.clone();
        }
        profile.last_ip = client_ip.ip;
        profile.last_country = client_ip.country_code;
        profile.last_login_at = now;
        if let Some(ref role_raw) = req.preferred_role {
            profile.preferred_role = normalize_role(role_raw);
        }

        state
            .firestore
            .set_document("users", &profile.uid, &profile, &fb.id_token)
            .await?;

        let _ = load_settings_or_default(&state, &profile.uid, &fb.id_token).await?;

        return Ok(Json(LoginResponse {
            status: "AUTHENTICATED".to_string(),
            id_token: Some(fb.id_token),
            refresh_token: Some(fb.refresh_token),
            expires_in: Some(fb.expires_in),
            user: Some(profile),
            challenge_id: None,
            masked_email: None,
            detected_ip: None,
            detected_country: None,
            demo_hint_code: None,
        }));
    }

    let challenge_id = format!(
        "CHG-{}",
        &Uuid::new_v4().simple().to_string()[..12].to_uppercase()
    );
    let verification_code = generate_6digit_code();
    let expires_dt = Utc::now() + Duration::minutes(10);
    let expires_at = expires_dt.timestamp();
    let expires_at_iso = expires_dt.to_rfc3339();

    let challenge_record = IpChallengeRecord {
        challenge_id: challenge_id.clone(),
        uid: profile.uid.clone(),
        email: profile.email.clone(),
        new_ip: client_ip.ip.clone(),
        new_country: client_ip.country_code.clone(),
        verification_code: verification_code.clone(),
        status: "PENDING".to_string(),
        created_at: now.clone(),
        expires_at: expires_at_iso.clone(),
        verified_at: None,
    };

    if let Err(err) = state
        .firestore
        .set_document("ip_challenges", &challenge_id, &challenge_record, &fb.id_token)
        .await
    {
        tracing::warn!(?err, "Could not persist ip_challenge to Firestore");
    }

    let pending = PendingIpChallenge {
        challenge_id: challenge_id.clone(),
        uid: profile.uid.clone(),
        email: profile.email.clone(),
        new_ip: client_ip.ip.clone(),
        new_country: client_ip.country_code.clone(),
        verification_code: verification_code.clone(),
        id_token: fb.id_token,
        refresh_token: fb.refresh_token,
        expires_in: fb.expires_in,
        preferred_role: req.preferred_role.map(|r| normalize_role(&r)),
        created_at: now,
        expires_at_iso,
        expires_at,
    };

    {
        let now_ts = Utc::now().timestamp();
        let mut cache = state.ip_challenges.write().await;
        if cache.len() > 512 {
            cache.retain(|_, v| v.expires_at > now_ts);
        }
        cache.insert(challenge_id.clone(), pending);
    }

    Ok(Json(LoginResponse {
        status: "IP_CONFIRMATION_REQUIRED".to_string(),
        id_token: None,
        refresh_token: None,
        expires_in: None,
        user: None,
        challenge_id: Some(challenge_id),
        masked_email: Some(mask_email(&profile.email)),
        detected_ip: Some(client_ip.ip),
        detected_country: Some(client_ip.country_code),
        demo_hint_code: Some(verification_code),
    }))
}

pub async fn verify_ip(
    State(state): State<AppState>,
    Json(req): Json<VerifyIpRequest>,
) -> Result<Json<AuthResponse>, AppError> {
    let challenge_id = req.challenge_id.trim();
    let code = req.code.trim();
    if challenge_id.is_empty() || code.is_empty() {
        return Err(AppError::BadRequest(
            "challenge_id and code are required".into(),
        ));
    }

    let now_ts = Utc::now().timestamp();
    let challenge = {
        let cache = state.ip_challenges.read().await;
        cache.get(challenge_id).cloned()
    }
    .ok_or_else(|| {
        AppError::NotFound("IP verification challenge not found or already used".into())
    })?;

    if now_ts > challenge.expires_at {
        let mut cache = state.ip_challenges.write().await;
        cache.remove(challenge_id);
        return Err(AppError::Unauthorized(
            "Verification code expired. Please sign in again.".into(),
        ));
    }

    if challenge.verification_code != code {
        return Err(AppError::Unauthorized(
            "Invalid 6-digit verification code".into(),
        ));
    }

    {
        let mut cache = state.ip_challenges.write().await;
        cache.remove(challenge_id);
    }

    let now_iso = Utc::now().to_rfc3339();
    let verified_record = IpChallengeRecord {
        challenge_id: challenge.challenge_id.clone(),
        uid: challenge.uid.clone(),
        email: challenge.email.clone(),
        new_ip: challenge.new_ip.clone(),
        new_country: challenge.new_country.clone(),
        verification_code: challenge.verification_code.clone(),
        status: "VERIFIED".to_string(),
        created_at: challenge.created_at.clone(),
        expires_at: challenge.expires_at_iso.clone(),
        verified_at: Some(now_iso.clone()),
    };
    if let Err(err) = state
        .firestore
        .set_document(
            "ip_challenges",
            challenge_id,
            &verified_record,
            &challenge.id_token,
        )
        .await
    {
        tracing::warn!(?err, "Could not update ip_challenge status in Firestore");
    }

    let mut profile = state
        .firestore
        .get_document::<UserProfile>("users", &challenge.uid, &challenge.id_token)
        .await?
        .unwrap_or_else(|| UserProfile {
            uid: challenge.uid.clone(),
            email: challenge.email.clone(),
            full_name: challenge
                .email
                .split('@')
                .next()
                .unwrap_or("Analyst")
                .to_string(),
            role: "analyst".to_string(),
            preferred_role: "buyer".to_string(),
            registered_ip: challenge.new_ip.clone(),
            last_ip: challenge.new_ip.clone(),
            last_country: challenge.new_country.clone(),
            trusted_ips: Vec::new(),
            last_login_at: now_iso.clone(),
            created_at: now_iso.clone(),
        });

    if !is_ip_trusted(&profile.trusted_ips, &challenge.new_ip) {
        profile.trusted_ips.push(challenge.new_ip.clone());
    }
    if profile.registered_ip.is_empty() {
        profile.registered_ip = challenge.new_ip.clone();
    }
    profile.last_ip = challenge.new_ip;
    profile.last_country = challenge.new_country;
    profile.last_login_at = now_iso;
    if let Some(ref role_pref) = challenge.preferred_role {
        profile.preferred_role = role_pref.clone();
    }

    state
        .firestore
        .set_document("users", &profile.uid, &profile, &challenge.id_token)
        .await?;

    let _ = load_settings_or_default(&state, &profile.uid, &challenge.id_token).await?;

    Ok(Json(AuthResponse {
        id_token: challenge.id_token,
        refresh_token: challenge.refresh_token,
        expires_in: challenge.expires_in,
        user: profile,
    }))
}

pub async fn me(
    auth: AuthUser,
    State(state): State<AppState>,
) -> Result<Json<UserProfile>, AppError> {
    let now = Utc::now().to_rfc3339();
    let profile = state
        .firestore
        .get_document::<UserProfile>("users", &auth.uid, &auth.id_token)
        .await?
        .unwrap_or_else(|| UserProfile {
            uid: auth.uid.clone(),
            email: auth.email.clone(),
            full_name: auth
                .email
                .split('@')
                .next()
                .unwrap_or("Analyst")
                .to_string(),
            role: "analyst".to_string(),
            preferred_role: "buyer".to_string(),
            registered_ip: String::new(),
            last_ip: String::new(),
            last_country: String::new(),
            trusted_ips: Vec::new(),
            last_login_at: now.clone(),
            created_at: now,
        });

    let _ = load_settings_or_default(&state, &auth.uid, &auth.id_token).await?;
    Ok(Json(profile))
}

pub async fn update_role(
    auth: AuthUser,
    State(state): State<AppState>,
    Json(req): Json<UpdateRoleRequest>,
) -> Result<Json<UserProfile>, AppError> {
    let role_norm = req.preferred_role.trim().to_lowercase();
    if !matches!(role_norm.as_str(), "buyer" | "seller") {
        return Err(AppError::BadRequest(
            "preferred_role must be 'buyer' or 'seller'".into(),
        ));
    }

    let now = Utc::now().to_rfc3339();
    let mut profile = state
        .firestore
        .get_document::<UserProfile>("users", &auth.uid, &auth.id_token)
        .await?
        .unwrap_or_else(|| UserProfile {
            uid: auth.uid.clone(),
            email: auth.email.clone(),
            full_name: auth
                .email
                .split('@')
                .next()
                .unwrap_or("Analyst")
                .to_string(),
            role: "analyst".to_string(),
            preferred_role: role_norm.clone(),
            registered_ip: String::new(),
            last_ip: String::new(),
            last_country: String::new(),
            trusted_ips: Vec::new(),
            last_login_at: now.clone(),
            created_at: now,
        });

    profile.preferred_role = role_norm;
    state
        .firestore
        .set_document("users", &auth.uid, &profile, &auth.id_token)
        .await?;

    Ok(Json(profile))
}

pub async fn get_trusted_ips(
    auth: AuthUser,
    State(state): State<AppState>,
    headers: HeaderMap,
    peer_addr: Option<Extension<ConnectInfo<SocketAddr>>>,
) -> Result<Json<TrustedIpsResponse>, AppError> {
    let addr = peer_addr.map(|Extension(ConnectInfo(a))| a);
    let client_ip = resolve_client_ip(&headers, addr, &state.http, &state.ip_cache).await;

    let profile = state
        .firestore
        .get_document::<UserProfile>("users", &auth.uid, &auth.id_token)
        .await?;

    let trusted_ips = profile.map(|p| p.trusted_ips).unwrap_or_default();

    Ok(Json(TrustedIpsResponse {
        trusted_ips,
        current_ip: client_ip.ip,
    }))
}

pub async fn revoke_trusted_ip(
    auth: AuthUser,
    State(state): State<AppState>,
    headers: HeaderMap,
    peer_addr: Option<Extension<ConnectInfo<SocketAddr>>>,
    Path(target_ip): Path<String>,
) -> Result<Json<TrustedIpsResponse>, AppError> {
    let target = target_ip.trim();
    if target.is_empty() {
        return Err(AppError::BadRequest("IP address is required".into()));
    }

    let mut profile = state
        .firestore
        .get_document::<UserProfile>("users", &auth.uid, &auth.id_token)
        .await?
        .ok_or_else(|| AppError::NotFound("User profile not found".into()))?;

    if !profile.trusted_ips.iter().any(|ip| ip.trim() == target) {
        return Err(AppError::NotFound(format!(
            "Trusted IP {target} not found"
        )));
    }

    if profile.trusted_ips.len() <= 1 {
        return Err(AppError::BadRequest(
            "Cannot revoke the last remaining trusted IP address".into(),
        ));
    }

    profile.trusted_ips.retain(|ip| ip.trim() != target);
    state
        .firestore
        .set_document("users", &auth.uid, &profile, &auth.id_token)
        .await?;

    let addr = peer_addr.map(|Extension(ConnectInfo(a))| a);
    let client_ip = resolve_client_ip(&headers, addr, &state.http, &state.ip_cache).await;

    Ok(Json(TrustedIpsResponse {
        trusted_ips: profile.trusted_ips,
        current_ip: client_ip.ip,
    }))
}
