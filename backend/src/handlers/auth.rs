use std::net::SocketAddr;

use axum::{
    extract::{ConnectInfo, Extension, Path, State},
    http::HeaderMap,
    Json,
};
use chrono::{Duration, Utc};
use serde_json::json;
use tokio::task::JoinSet;
use uuid::Uuid;

use crate::{
    engine::{
        dual_scorer::score_dual_url_check,
        scorer::{convert_to_usd, score_transaction},
    },
    error::AppError,
    firebase::{
        auth::{sign_in_with_password, sign_up, AuthUser},
        firestore::{Filter, StructuredQuery},
    },
    handlers::settings::load_settings_or_default,
    ml::features::{compute_discount_percent, normalize_seller_target, TransactionFeatures},
    models::{
        AnalyzeBuyerCheckRequest, AuthResponse, BuyerCheckRecord, InspectedSiteData,
        IpChallengeRecord, LoginRequest, LoginResponse, RegisterRequest, TransactionRecord,
        TrustedIpsResponse, UpdateRoleRequest, UserProfile, UserSettings, VerifyIpRequest,
    },
    services::{
        ip_service::{generate_6digit_code, is_ip_trusted, mask_email, resolve_client_ip},
        url_inspector::normalize_and_classify_url,
    },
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

    seed_demo_transactions(&state, &profile.uid, &fb.id_token, &default_settings).await?;
    if let Err(err) = seed_demo_buyer_checks(&state, &profile.uid, &fb.id_token).await {
        tracing::warn!(?err, "Could not seed demo buyer_checks");
    }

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

        ensure_user_seeded(&state, &profile.uid, &fb.id_token).await?;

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

    ensure_user_seeded(&state, &profile.uid, &challenge.id_token).await?;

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

async fn ensure_user_seeded(
    state: &AppState,
    uid: &str,
    id_token: &str,
) -> Result<(), AppError> {
    let settings = match state
        .firestore
        .get_document::<UserSettings>("settings", uid, id_token)
        .await?
    {
        Some(existing) => existing,
        None => {
            let default_settings = UserSettings::default();
            state
                .firestore
                .set_document("settings", uid, &default_settings, id_token)
                .await?;
            default_settings
        }
    };

    let existing_tx_query = StructuredQuery::collection("transactions")
        .with_filter(Filter::eq("owner_uid", json!(uid)))
        .with_limit(1);
    let existing_txs: Vec<TransactionRecord> =
        state.firestore.run_query(existing_tx_query, id_token).await?;

    if existing_txs.is_empty() {
        seed_demo_transactions(state, uid, id_token, &settings).await?;
    }

    let existing_buyer_query = StructuredQuery::collection("buyer_checks")
        .with_filter(Filter::eq("owner_uid", json!(uid)))
        .with_limit(1);
    let existing_buyer_checks = state
        .firestore
        .run_query::<BuyerCheckRecord>(existing_buyer_query, id_token)
        .await
        .unwrap_or_default();

    if existing_buyer_checks.is_empty() {
        if let Err(err) = seed_demo_buyer_checks(state, uid, id_token).await {
            tracing::warn!(?err, "Could not seed demo buyer_checks");
        }
    }

    Ok(())
}

struct SeedSpec {
    order_number: &'static str,
    amount: f64,
    currency: &'static str,
    items_count: u32,
    delivery_city: &'static str,
    payment_method: &'static str,
    failed_attempts: u32,
    card_bin: &'static str,
    card_last4: &'static str,
    card_country: &'static str,
    ip_address: &'static str,
    ip_country: &'static str,
    device_id: &'static str,
    is_new_device: bool,
    user_email: &'static str,
    account_age_days: i32,
    merchant_category: &'static str,
    merchant_name: &'static str,
    hour: u8,
    velocity_10m: u32,
    minutes_ago: i64,
}

async fn seed_demo_transactions(
    state: &AppState,
    owner_uid: &str,
    id_token: &str,
    settings: &UserSettings,
) -> Result<(), AppError> {
    let specs = [
        SeedSpec {
            order_number: "#10482",
            amount: 12900.0,
            currency: "KGS",
            items_count: 3,
            delivery_city: "г. Бишкек",
            payment_method: "Банковская карта",
            failed_attempts: 3,
            card_bin: "416958",
            card_last4: "4419",
            card_country: "KG",
            ip_address: "178.88.142.19",
            ip_country: "KZ",
            device_id: "dev_unk_kg82",
            is_new_device: true,
            user_email: "akyl@mail.com",
            account_age_days: 4,
            merchant_category: "electronics",
            merchant_name: "MyShop Bishkek",
            hour: 3,
            velocity_10m: 3,
            minutes_ago: 22,
        },
        SeedSpec {
            order_number: "#10470",
            amount: 7490.0,
            currency: "KGS",
            items_count: 1,
            delivery_city: "г. Бишкек",
            payment_method: "Банковская карта",
            failed_attempts: 2,
            card_bin: "440563",
            card_last4: "7021",
            card_country: "KG",
            ip_address: "95.108.213.44",
            ip_country: "RU",
            device_id: "dev_mob_701",
            is_new_device: true,
            user_email: "timur.s@inbox.kg",
            account_age_days: 5,
            merchant_category: "digital_goods",
            merchant_name: "MyShop Bishkek",
            hour: 2,
            velocity_10m: 2,
            minutes_ago: 75,
        },
        SeedSpec {
            order_number: "#10463",
            amount: 18200.0,
            currency: "KGS",
            items_count: 2,
            delivery_city: "г. Бишкек",
            payment_method: "Банковская карта",
            failed_attempts: 1,
            card_bin: "416958",
            card_last4: "5512",
            card_country: "KG",
            ip_address: "46.251.201.55",
            ip_country: "KG",
            device_id: "dev_and_463",
            is_new_device: true,
            user_email: "nurlan.b@mail.kg",
            account_age_days: 18,
            merchant_category: "electronics",
            merchant_name: "MyShop Bishkek",
            hour: 4,
            velocity_10m: 1,
            minutes_ago: 135,
        },
        SeedSpec {
            order_number: "#10459",
            amount: 4200.0,
            currency: "KGS",
            items_count: 1,
            delivery_city: "г. Бишкек",
            payment_method: "Банковская карта",
            failed_attempts: 0,
            card_bin: "416958",
            card_last4: "3308",
            card_country: "KG",
            ip_address: "212.42.104.33",
            ip_country: "KG",
            device_id: "dev_ios_kg02",
            is_new_device: false,
            user_email: "aibek.t@bishkek.kg",
            account_age_days: 275,
            merchant_category: "retail",
            merchant_name: "Globus Express",
            hour: 15,
            velocity_10m: 0,
            minutes_ago: 240,
        },
        SeedSpec {
            order_number: "#10451",
            amount: 49.00,
            currency: "USD",
            items_count: 1,
            delivery_city: "San Francisco",
            payment_method: "Corporate Card",
            failed_attempts: 0,
            card_bin: "424242",
            card_last4: "4242",
            card_country: "US",
            ip_address: "54.183.14.92",
            ip_country: "US",
            device_id: "dev_mac_a102",
            is_new_device: false,
            user_email: "a.chen@cloudscale.io",
            account_age_days: 640,
            merchant_category: "saas",
            merchant_name: "Linear Workspace",
            hour: 14,
            velocity_10m: 0,
            minutes_ago: 1440 + 180,
        },
        SeedSpec {
            order_number: "#10448",
            amount: 2450.00,
            currency: "USD",
            items_count: 2,
            delivery_city: "Amsterdam",
            payment_method: "Visa Checkout",
            failed_attempts: 3,
            card_bin: "453201",
            card_last4: "9012",
            card_country: "US",
            ip_address: "185.220.101.45",
            ip_country: "NL",
            device_id: "dev_unk_9981",
            is_new_device: true,
            user_email: "quickdrop99@tempmail.com",
            account_age_days: 2,
            merchant_category: "crypto_exchange",
            merchant_name: "RampX Digital",
            hour: 3,
            velocity_10m: 3,
            minutes_ago: 1440 + 300,
        },
        SeedSpec {
            order_number: "#10442",
            amount: 18500.00,
            currency: "KZT",
            items_count: 2,
            delivery_city: "г. Алматы",
            payment_method: "Банковская карта",
            failed_attempts: 0,
            card_bin: "440563",
            card_last4: "3314",
            card_country: "KZ",
            ip_address: "95.56.210.18",
            ip_country: "KZ",
            device_id: "dev_ios_kz11",
            is_new_device: false,
            user_email: "arman.nur@almaty.kz",
            account_age_days: 310,
            merchant_category: "retail",
            merchant_name: "Kaspi Market",
            hour: 16,
            velocity_10m: 0,
            minutes_ago: 1440 + 420,
        },
        SeedSpec {
            order_number: "#10435",
            amount: 890.00,
            currency: "USD",
            items_count: 1,
            delivery_city: "London",
            payment_method: "Mastercard",
            failed_attempts: 1,
            card_bin: "516874",
            card_last4: "6601",
            card_country: "GB",
            ip_address: "51.140.44.19",
            ip_country: "GB",
            device_id: "dev_mac_uk08",
            is_new_device: true,
            user_email: "oliver.k@fintech.co.uk",
            account_age_days: 15,
            merchant_category: "electronics",
            merchant_name: "Currys Digital",
            hour: 2,
            velocity_10m: 1,
            minutes_ago: 2880 + 120,
        },
        SeedSpec {
            order_number: "#10429",
            amount: 129.50,
            currency: "EUR",
            items_count: 2,
            delivery_city: "Berlin",
            payment_method: "SEPA Card",
            failed_attempts: 0,
            card_bin: "541275",
            card_last4: "8819",
            card_country: "DE",
            ip_address: "85.214.132.11",
            ip_country: "DE",
            device_id: "dev_win_d401",
            is_new_device: false,
            user_email: "m.weber@berlin-retail.de",
            account_age_days: 420,
            merchant_category: "retail",
            merchant_name: "Zalando SE",
            hour: 11,
            velocity_10m: 0,
            minutes_ago: 2880 + 360,
        },
        SeedSpec {
            order_number: "#10421",
            amount: 1650.00,
            currency: "EUR",
            items_count: 1,
            delivery_city: "Paris",
            payment_method: "Банковская карта",
            failed_attempts: 2,
            card_bin: "491633",
            card_last4: "7740",
            card_country: "FR",
            ip_address: "177.84.12.90",
            ip_country: "BR",
            device_id: "dev_lin_7721",
            is_new_device: true,
            user_email: "claire.dubois@orange.fr",
            account_age_days: 180,
            merchant_category: "electronics",
            merchant_name: "Fnac Online",
            hour: 4,
            velocity_10m: 2,
            minutes_ago: 4320 + 90,
        },
        SeedSpec {
            order_number: "#10415",
            amount: 340.00,
            currency: "GBP",
            items_count: 2,
            delivery_city: "London",
            payment_method: "Apple Pay",
            failed_attempts: 0,
            card_bin: "465901",
            card_last4: "2048",
            card_country: "GB",
            ip_address: "81.149.22.104",
            ip_country: "GB",
            device_id: "dev_ios_gb44",
            is_new_device: false,
            user_email: "emma.w@london-media.uk",
            account_age_days: 510,
            merchant_category: "travel",
            merchant_name: "Eurostar Tickets",
            hour: 10,
            velocity_10m: 0,
            minutes_ago: 4320 + 280,
        },
        SeedSpec {
            order_number: "#10408",
            amount: 95.00,
            currency: "USD",
            items_count: 4,
            delivery_city: "г. Бишкек",
            payment_method: "Банковская карта",
            failed_attempts: 5,
            card_bin: "411111",
            card_last4: "1111",
            card_country: "US",
            ip_address: "185.117.148.9",
            ip_country: "KG",
            device_id: "dev_bot_0094",
            is_new_device: true,
            user_email: "cardtest44@guerrillamail.com",
            account_age_days: 1,
            merchant_category: "digital_goods",
            merchant_name: "G2A GiftCards",
            hour: 2,
            velocity_10m: 5,
            minutes_ago: 4320 + 510,
        },
        SeedSpec {
            order_number: "#10399",
            amount: 58000.00,
            currency: "RUB",
            items_count: 1,
            delivery_city: "Москва",
            payment_method: "МИР / Карта",
            failed_attempts: 2,
            card_bin: "220220",
            card_last4: "0091",
            card_country: "RU",
            ip_address: "46.101.204.77",
            ip_country: "DE",
            device_id: "dev_win_proxy8",
            is_new_device: true,
            user_email: "ivan.p@yandex.ru",
            account_age_days: 6,
            merchant_category: "digital_goods",
            merchant_name: "CloudKey Store",
            hour: 1,
            velocity_10m: 2,
            minutes_ago: 5760 + 110,
        },
        SeedSpec {
            order_number: "#10391",
            amount: 3100.00,
            currency: "USD",
            items_count: 1,
            delivery_city: "Singapore",
            payment_method: "Visa",
            failed_attempts: 4,
            card_bin: "476173",
            card_last4: "8290",
            card_country: "US",
            ip_address: "103.21.244.14",
            ip_country: "SG",
            device_id: "dev_emu_3301",
            is_new_device: true,
            user_email: "anon882@yopmail.com",
            account_age_days: 0,
            merchant_category: "crypto_exchange",
            merchant_name: "BitVault OTC",
            hour: 4,
            velocity_10m: 4,
            minutes_ago: 5760 + 340,
        },
        SeedSpec {
            order_number: "#10384",
            amount: 5900.00,
            currency: "KGS",
            items_count: 2,
            delivery_city: "г. Ош",
            payment_method: "ЭЛКАРТ / Visa",
            failed_attempts: 0,
            card_bin: "416958",
            card_last4: "2190",
            card_country: "KG",
            ip_address: "212.112.104.22",
            ip_country: "KG",
            device_id: "dev_and_osh1",
            is_new_device: false,
            user_email: "bakyt.osh@gmail.com",
            account_age_days: 490,
            merchant_category: "retail",
            merchant_name: "MyShop Bishkek",
            hour: 13,
            velocity_10m: 0,
            minutes_ago: 5760 + 500,
        },
    ];

    let now = Utc::now();
    let mut join_set = JoinSet::new();

    for spec in specs {
        let amount_usd = convert_to_usd(spec.amount, spec.currency);
        let geo_mismatch = !spec.card_country.eq_ignore_ascii_case(spec.ip_country);
        let features = TransactionFeatures {
            amount_usd,
            geo_mismatch,
            is_new_device: spec.is_new_device,
            account_age_days: spec.account_age_days,
            transaction_hour: spec.hour,
            merchant_category: spec.merchant_category.to_string(),
            velocity_10m: spec.velocity_10m,
            user_email: spec.user_email.to_string(),
        };

        let scored = score_transaction(&state.model, &features, settings);
        let tx_id = format!(
            "TXN-{}",
            &Uuid::new_v4().simple().to_string()[..10].to_uppercase()
        );
        let created_at = (now - Duration::minutes(spec.minutes_ago)).to_rfc3339();

        let record = TransactionRecord {
            id: tx_id,
            owner_uid: owner_uid.to_string(),
            amount: spec.amount,
            currency: spec.currency.to_string(),
            amount_usd,
            card_bin: spec.card_bin.to_string(),
            card_last4: spec.card_last4.to_string(),
            card_country: spec.card_country.to_string(),
            ip_address: spec.ip_address.to_string(),
            ip_country: spec.ip_country.to_string(),
            geo_mismatch,
            device_id: spec.device_id.to_string(),
            is_new_device: spec.is_new_device,
            user_email: spec.user_email.to_string(),
            account_age_days: spec.account_age_days,
            merchant_category: spec.merchant_category.to_string(),
            merchant_name: spec.merchant_name.to_string(),
            transaction_hour: spec.hour,
            velocity_10m: spec.velocity_10m,
            order_number: spec.order_number.to_string(),
            items_count: spec.items_count,
            delivery_city: spec.delivery_city.to_string(),
            payment_method: spec.payment_method.to_string(),
            failed_attempts: spec.failed_attempts,
            ml_score: scored.ml_score,
            rule_score: scored.rule_score,
            risk_score: scored.risk_score,
            verdict: scored.verdict.clone(),
            final_status: scored.verdict,
            is_overridden: false,
            override_note: None,
            overridden_by: None,
            reasons: scored.reasons,
            latency_ms: scored.latency_ms,
            created_at,
        };

        let firestore = state.firestore.clone();
        let token = id_token.to_string();
        join_set.spawn(async move {
            firestore
                .set_document("transactions", &record.id, &record, &token)
                .await
        });
    }

    while let Some(res) = join_set.join_next().await {
        match res {
            Ok(Ok(())) => {}
            Ok(Err(e)) => return Err(e),
            Err(e) => return Err(AppError::Internal(format!("Seed task failed: {e}"))),
        }
    }

    Ok(())
}

struct BuyerSeedSpec {
    target_input: &'static str,
    platform: &'static str,
    seller_price: f64,
    market_price: f64,
    currency: &'static str,
    account_age_days: i32,
    review_count: u32,
    rating: f64,
    requires_full_prepayment: bool,
    refuses_pickup: bool,
    uses_personal_card_transfer: bool,
    stock_photos_suspected: bool,
    contact_email: &'static str,
    community_complaints: u32,
    user_feedback: Option<&'static str>,
    minutes_ago: i64,
}

async fn seed_demo_buyer_checks(
    state: &AppState,
    owner_uid: &str,
    id_token: &str,
) -> Result<(), AppError> {
    let specs = [
        BuyerSeedSpec {
            target_input: "shop.bags.kg",
            platform: "instagram",
            seller_price: 4500.0,
            market_price: 4800.0,
            currency: "KGS",
            account_age_days: 410,
            review_count: 148,
            rating: 4.9,
            requires_full_prepayment: false,
            refuses_pickup: false,
            uses_personal_card_transfer: false,
            stock_photos_suspected: false,
            contact_email: "hello@bags.kg",
            community_complaints: 0,
            user_feedback: Some("CONFIRM_SAFE"),
            minutes_ago: 15,
        },
        BuyerSeedSpec {
            target_input: "https://kaspi.kz/shop/p/apple-official-store",
            platform: "kaspi",
            seller_price: 1099.0,
            market_price: 1120.0,
            currency: "USD",
            account_age_days: 1460,
            review_count: 1240,
            rating: 4.9,
            requires_full_prepayment: false,
            refuses_pickup: false,
            uses_personal_card_transfer: false,
            stock_photos_suspected: false,
            contact_email: "support@istore-official.kz",
            community_complaints: 0,
            user_feedback: Some("CONFIRM_SAFE"),
            minutes_ago: 220,
        },
        BuyerSeedSpec {
            target_input: "https://ozon.ru/seller/anker-direct-global",
            platform: "ozon",
            seller_price: 78.0,
            market_price: 85.0,
            currency: "USD",
            account_age_days: 920,
            review_count: 580,
            rating: 4.8,
            requires_full_prepayment: false,
            refuses_pickup: false,
            uses_personal_card_transfer: false,
            stock_photos_suspected: false,
            contact_email: "orders@anker-global.com",
            community_complaints: 0,
            user_feedback: None,
            minutes_ago: 170,
        },
        BuyerSeedSpec {
            target_input: "@sneaker_drop_almaty",
            platform: "instagram",
            seller_price: 110.0,
            market_price: 165.0,
            currency: "USD",
            account_age_days: 42,
            review_count: 14,
            rating: 4.1,
            requires_full_prepayment: true,
            refuses_pickup: false,
            uses_personal_card_transfer: true,
            stock_photos_suspected: false,
            contact_email: "sneakerdrop.alm@gmail.com",
            community_complaints: 0,
            user_feedback: None,
            minutes_ago: 125,
        },
        BuyerSeedSpec {
            target_input: "https://t.me/steam_keys_discount_bot",
            platform: "telegram",
            seller_price: 29.0,
            market_price: 60.0,
            currency: "USD",
            account_age_days: 19,
            review_count: 6,
            rating: 3.5,
            requires_full_prepayment: true,
            refuses_pickup: true,
            uses_personal_card_transfer: false,
            stock_photos_suspected: true,
            contact_email: "keys@mailinator.com",
            community_complaints: 1,
            user_feedback: None,
            minutes_ago: 90,
        },
        BuyerSeedSpec {
            target_input: "https://w1ldberries-sale.xyz/iphone-16-pro",
            platform: "website",
            seller_price: 390.0,
            market_price: 1299.0,
            currency: "USD",
            account_age_days: 4,
            review_count: 1,
            rating: 2.1,
            requires_full_prepayment: true,
            refuses_pickup: true,
            uses_personal_card_transfer: true,
            stock_photos_suspected: true,
            contact_email: "promo@tempmail.com",
            community_complaints: 3,
            user_feedback: Some("REPORT_SCAM"),
            minutes_ago: 55,
        },
        BuyerSeedSpec {
            target_input: "@apple_optom_bishkek_99",
            platform: "instagram",
            seller_price: 420.0,
            market_price: 1150.0,
            currency: "USD",
            account_age_days: 6,
            review_count: 0,
            rating: 0.0,
            requires_full_prepayment: true,
            refuses_pickup: true,
            uses_personal_card_transfer: true,
            stock_photos_suspected: true,
            contact_email: "optom99@yopmail.com",
            community_complaints: 2,
            user_feedback: Some("REPORT_SCAM"),
            minutes_ago: 25,
        },
    ];

    let now = Utc::now();
    let mut join_set = JoinSet::new();

    for spec in specs {
        let req = AnalyzeBuyerCheckRequest {
            target_input: spec.target_input.to_string(),
            platform: Some(spec.platform.to_string()),
            seller_price: Some(spec.seller_price),
            market_price: Some(spec.market_price),
            currency: Some(spec.currency.to_string()),
            account_age_days: Some(spec.account_age_days),
            review_count: Some(spec.review_count),
            rating: Some(spec.rating),
            requires_full_prepayment: Some(spec.requires_full_prepayment),
            refuses_pickup: Some(spec.refuses_pickup),
            uses_personal_card_transfer: Some(spec.uses_personal_card_transfer),
            stock_photos_suspected: Some(spec.stock_photos_suspected),
            contact_email: Some(spec.contact_email.to_string()),
        };

        let (normalized_url, registrable_domain, detected_platform) =
            normalize_and_classify_url(spec.target_input);
        let normalized_seller = normalize_seller_target(spec.target_input);
        let discount_percent = compute_discount_percent(spec.seller_price, spec.market_price);

        let inspected = InspectedSiteData {
            normalized_url: normalized_url.clone(),
            final_url: normalized_url,
            registrable_domain,
            platform: detected_platform,
            fetch_status: "OK".to_string(),
            http_status: Some(200),
            redirect_count: 0,
            is_https: !spec.target_input.starts_with("http://"),
            page_title: Some(format!("{} — {}", spec.target_input, spec.platform)),
            og_title: Some(spec.target_input.to_string()),
            og_description: None,
            og_image: None,
            detected_price: Some(spec.seller_price),
            detected_currency: Some(spec.currency.to_string()),
            detected_rating: Some(spec.rating),
            detected_reviews: Some(spec.review_count),
            detected_followers: None,
            has_prepayment_signals: spec.requires_full_prepayment,
            has_buyer_protection_signals: !spec.refuses_pickup,
            has_legal_entity_signals: spec.account_age_days >= 180 && !spec.uses_personal_card_transfer,
            detected_phones: Vec::new(),
            detected_emails: vec![spec.contact_email.to_string()],
            server_ip: Some("185.117.148.10".to_string()),
            server_country: Some("KG".to_string()),
            domain_age_days: Some(spec.account_age_days),
            rdap_registrar: Some("VeriFlow Seeded Registry".to_string()),
            extracted_signals: vec!["https_active".to_string(), "seeded_demo".to_string()],
        };

        let scored = score_dual_url_check(
            &state.buyer_model,
            &inspected,
            &req,
            spec.community_complaints,
        );
        let id = format!(
            "CHK-{}",
            &Uuid::new_v4().simple().to_string()[..10].to_uppercase()
        );
        let created_at = (now - Duration::minutes(spec.minutes_ago)).to_rfc3339();

        let record = BuyerCheckRecord {
            id,
            owner_uid: owner_uid.to_string(),
            target_input: spec.target_input.to_string(),
            normalized_seller,
            platform: spec.platform.to_string(),
            seller_price: spec.seller_price,
            market_price: spec.market_price,
            currency: spec.currency.to_string(),
            discount_percent: (discount_percent * 10.0).round() / 10.0,
            account_age_days: spec.account_age_days,
            review_count: spec.review_count,
            rating: spec.rating,
            requires_full_prepayment: spec.requires_full_prepayment,
            refuses_pickup: spec.refuses_pickup,
            uses_personal_card_transfer: spec.uses_personal_card_transfer,
            stock_photos_suspected: spec.stock_photos_suspected,
            contact_email: spec.contact_email.to_string(),
            community_complaints: spec.community_complaints,
            ml_score: scored.ml_score,
            rule_score: scored.rule_score,
            risk_score: scored.risk_score,
            trust_score: scored.trust_score,
            verdict: scored.verdict,
            reasons: scored.reasons,
            recommendations_ru: scored.recommendations_ru,
            recommendations_en: scored.recommendations_en,
            user_feedback: spec.user_feedback.map(str::to_string),
            latency_ms: scored.latency_ms,
            created_at,
            extracted_summary: inspected,
            buyer_risks: scored.buyer_risks,
            seller_risks: scored.seller_risks,
            buyer_risk_score: scored.buyer_risk_score,
            seller_risk_score: scored.seller_risk_score,
        };

        let firestore = state.firestore.clone();
        let token = id_token.to_string();
        join_set.spawn(async move {
            firestore
                .set_document("buyer_checks", &record.id, &record, &token)
                .await
        });
    }

    while let Some(res) = join_set.join_next().await {
        match res {
            Ok(Ok(())) => {}
            Ok(Err(e)) => return Err(e),
            Err(e) => return Err(AppError::Internal(format!("Buyer seed task failed: {e}"))),
        }
    }

    Ok(())
}
