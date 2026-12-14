use axum::{extract::State, Json};
use chrono::{Duration, Utc};
use serde_json::json;
use tokio::task::JoinSet;
use uuid::Uuid;

use crate::{
    engine::scorer::{convert_to_usd, score_transaction},
    error::AppError,
    firebase::{
        auth::{sign_in_with_password, sign_up, AuthUser},
        firestore::{Filter, StructuredQuery},
    },
    handlers::settings::load_settings_or_default,
    ml::features::TransactionFeatures,
    models::{
        AuthResponse, LoginRequest, RegisterRequest, TransactionRecord, UserProfile, UserSettings,
    },
    AppState,
};

pub async fn register(
    State(state): State<AppState>,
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

    let fb = sign_up(
        &state.http,
        &state.config.firebase_web_api_key,
        &email,
        &req.password,
    )
    .await?;

    let profile = UserProfile {
        uid: fb.local_id.clone(),
        email: fb.email.clone(),
        full_name,
        role: "analyst".to_string(),
        created_at: Utc::now().to_rfc3339(),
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

    Ok(Json(AuthResponse {
        id_token: fb.id_token,
        refresh_token: fb.refresh_token,
        expires_in: fb.expires_in,
        user: profile,
    }))
}

pub async fn login(
    State(state): State<AppState>,
    Json(req): Json<LoginRequest>,
) -> Result<Json<AuthResponse>, AppError> {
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

    let profile = match state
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
            let created = UserProfile {
                uid: fb.local_id.clone(),
                email: fb.email.clone(),
                full_name: fallback_name,
                role: "analyst".to_string(),
                created_at: Utc::now().to_rfc3339(),
            };
            state
                .firestore
                .set_document("users", &created.uid, &created, &fb.id_token)
                .await?;
            created
        }
    };

    let settings = match state
        .firestore
        .get_document::<UserSettings>("settings", &profile.uid, &fb.id_token)
        .await?
    {
        Some(existing) => existing,
        None => {
            let default_settings = UserSettings::default();
            state
                .firestore
                .set_document("settings", &profile.uid, &default_settings, &fb.id_token)
                .await?;
            default_settings
        }
    };

    let existing_tx_query = StructuredQuery::collection("transactions")
        .with_filter(Filter::eq("owner_uid", json!(profile.uid)))
        .with_limit(1);
    let existing_txs: Vec<TransactionRecord> = state
        .firestore
        .run_query(existing_tx_query, &fb.id_token)
        .await?;

    if existing_txs.is_empty() {
        seed_demo_transactions(&state, &profile.uid, &fb.id_token, &settings).await?;
    }

    Ok(Json(AuthResponse {
        id_token: fb.id_token,
        refresh_token: fb.refresh_token,
        expires_in: fb.expires_in,
        user: profile,
    }))
}

pub async fn me(
    auth: AuthUser,
    State(state): State<AppState>,
) -> Result<Json<UserProfile>, AppError> {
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
            created_at: Utc::now().to_rfc3339(),
        });

    let _ = load_settings_or_default(&state, &auth.uid, &auth.id_token).await?;
    Ok(Json(profile))
}

struct SeedSpec {
    amount: f64,
    currency: &'static str,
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
            amount: 49.00,
            currency: "USD",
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
            minutes_ago: 340,
        },
        SeedSpec {
            amount: 129.50,
            currency: "EUR",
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
            minutes_ago: 310,
        },
        SeedSpec {
            amount: 2450.00,
            currency: "USD",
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
            minutes_ago: 285,
        },
        SeedSpec {
            amount: 18500.00,
            currency: "KZT",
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
            minutes_ago: 260,
        },
        SeedSpec {
            amount: 890.00,
            currency: "USD",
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
            minutes_ago: 235,
        },
        SeedSpec {
            amount: 19.99,
            currency: "USD",
            card_bin: "400012",
            card_last4: "1105",
            card_country: "US",
            ip_address: "104.24.18.77",
            ip_country: "US",
            device_id: "dev_and_5520",
            is_new_device: false,
            user_email: "s.miller@stripe-demo.com",
            account_age_days: 900,
            merchant_category: "gaming",
            merchant_name: "Steam Store",
            hour: 19,
            velocity_10m: 0,
            minutes_ago: 210,
        },
        SeedSpec {
            amount: 1650.00,
            currency: "EUR",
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
            minutes_ago: 190,
        },
        SeedSpec {
            amount: 340.00,
            currency: "GBP",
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
            minutes_ago: 165,
        },
        SeedSpec {
            amount: 95.00,
            currency: "USD",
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
            minutes_ago: 140,
        },
        SeedSpec {
            amount: 4200.00,
            currency: "KGS",
            card_bin: "416958",
            card_last4: "5512",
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
            minutes_ago: 120,
        },
        SeedSpec {
            amount: 1420.00,
            currency: "USD",
            card_bin: "552211",
            card_last4: "6430",
            card_country: "CA",
            ip_address: "70.48.99.12",
            ip_country: "CA",
            device_id: "dev_mac_ca90",
            is_new_device: false,
            user_email: "liam.g@shopify-merchant.ca",
            account_age_days: 410,
            merchant_category: "saas",
            merchant_name: "AWS Billing",
            hour: 13,
            velocity_10m: 0,
            minutes_ago: 95,
        },
        SeedSpec {
            amount: 58000.00,
            currency: "RUB",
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
            minutes_ago: 75,
        },
        SeedSpec {
            amount: 3100.00,
            currency: "USD",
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
            minutes_ago: 55,
        },
        SeedSpec {
            amount: 215.00,
            currency: "EUR",
            card_bin: "520082",
            card_last4: "3904",
            card_country: "NL",
            ip_address: "145.53.19.88",
            ip_country: "NL",
            device_id: "dev_mac_nl14",
            is_new_device: false,
            user_email: "sanne.v@adyen-ops.nl",
            account_age_days: 830,
            merchant_category: "travel",
            merchant_name: "KLM Royal Dutch",
            hour: 12,
            velocity_10m: 0,
            minutes_ago: 35,
        },
        SeedSpec {
            amount: 640.00,
            currency: "USD",
            card_bin: "438857",
            card_last4: "7123",
            card_country: "US",
            ip_address: "46.251.201.55",
            ip_country: "KG",
            device_id: "dev_and_travel7",
            is_new_device: true,
            user_email: "d.rodriguez@nomad.io",
            account_age_days: 95,
            merchant_category: "electronics",
            merchant_name: "B&H Photo",
            hour: 21,
            velocity_10m: 1,
            minutes_ago: 20,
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
            id: tx_id.clone(),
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
