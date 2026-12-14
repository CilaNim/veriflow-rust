use std::net::Ipv4Addr;

use serde::{Deserialize, Serialize};

pub const FEATURE_COUNT: usize = 8;

const HIGH_RISK_CATEGORIES: &[&str] = &[
    "crypto_exchange",
    "digital_goods",
    "electronics",
    "gaming",
];

const DISPOSABLE_EMAIL_DOMAINS: &[&str] = &[
    "tempmail.com",
    "10minutemail.com",
    "guerrillamail.com",
    "mailinator.com",
    "yopmail.com",
    "trashmail.com",
    "throwaway.email",
    "dispostable.com",
    "sharklasers.com",
    "getnada.com",
    "temp-mail.org",
    "maildrop.cc",
];

const RISKY_TLDS: &[&str] = &[".xyz", ".top", ".shop", ".click", ".icu", ".cfd", ".tk"];

const TYPOSQUAT_PATTERNS: &[&str] = &[
    "w1ldberries",
    "wildberr1es",
    "oz0n",
    "0zon",
    "kaspi-pay",
    "kasp1",
    "app1e",
    "al1express",
    "aliexpr3ss",
    "te1egram",
    "1nstagram",
    "av1to",
    "lalafo-pay",
];

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TransactionFeatures {
    pub amount_usd: f64,
    pub geo_mismatch: bool,
    pub is_new_device: bool,
    pub account_age_days: i32,
    pub transaction_hour: u8,
    pub merchant_category: String,
    pub velocity_10m: u32,
    pub user_email: String,
}

impl TransactionFeatures {
    pub fn to_vec(&self) -> [f64; FEATURE_COUNT] {
        let amount = if self.amount_usd.is_finite() {
            self.amount_usd.max(0.0)
        } else {
            0.0
        };
        let is_night = if self.transaction_hour <= 5 { 1.0 } else { 0.0 };
        let high_risk = if Self::is_high_risk_category(&self.merchant_category) {
            1.0
        } else {
            0.0
        };
        let disposable = if Self::is_disposable_email(&self.user_email) {
            1.0
        } else {
            0.0
        };

        [
            amount,
            self.geo_mismatch as u8 as f64,
            self.is_new_device as u8 as f64,
            self.account_age_days.max(0) as f64,
            is_night,
            high_risk,
            self.velocity_10m as f64,
            disposable,
        ]
    }

    pub fn is_high_risk_category(cat: &str) -> bool {
        let normalized = cat.trim().to_ascii_lowercase();
        HIGH_RISK_CATEGORIES.iter().any(|&c| c == normalized)
    }

    pub fn is_disposable_email(email: &str) -> bool {
        let Some((_, raw_domain)) = email.trim().rsplit_once('@') else {
            return false;
        };
        let domain = raw_domain.trim().to_ascii_lowercase();
        if domain.is_empty() {
            return false;
        }
        DISPOSABLE_EMAIL_DOMAINS
            .iter()
            .any(|&d| domain == d || domain.ends_with(&format!(".{d}")))
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BuyerFeatures {
    pub discount_percent: f64,
    pub account_age_days: i32,
    pub review_count: u32,
    pub rating: f64,
    pub requires_full_prepayment: bool,
    pub refuses_pickup: bool,
    pub community_complaints: u32,
    pub suspicious_signals: bool,
}

impl BuyerFeatures {
    pub fn to_vec(&self) -> [f64; FEATURE_COUNT] {
        let discount = if self.discount_percent.is_finite() {
            self.discount_percent.clamp(0.0, 100.0)
        } else {
            0.0
        };
        let rating = if self.rating.is_finite() {
            self.rating.clamp(0.0, 5.0)
        } else {
            0.0
        };

        [
            discount,
            self.account_age_days.max(0) as f64,
            self.review_count as f64,
            rating,
            self.requires_full_prepayment as u8 as f64,
            self.refuses_pickup as u8 as f64,
            self.community_complaints as f64,
            self.suspicious_signals as u8 as f64,
        ]
    }
}

pub fn normalize_seller_target(raw: &str) -> String {
    let mut s = raw.trim().to_ascii_lowercase();
    for prefix in ["https://", "http://", "//"] {
        if let Some(rest) = s.strip_prefix(prefix) {
            s = rest.to_string();
            break;
        }
    }
    if let Some(rest) = s.strip_prefix("www.") {
        s = rest.to_string();
    }
    if let Some(rest) = s.strip_prefix('@') {
        s = rest.to_string();
    }
    if let Some((before_q, _)) = s.split_once('?') {
        s = before_q.to_string();
    }
    if let Some((before_h, _)) = s.split_once('#') {
        s = before_h.to_string();
    }
    s.trim_end_matches('/').to_string()
}

pub fn has_suspicious_target_pattern(raw: &str) -> bool {
    let normalized = normalize_seller_target(raw);
    if normalized.is_empty() {
        return false;
    }

    if normalized.contains("xn--") {
        return true;
    }

    let host_and_port = normalized.split('/').next().unwrap_or(&normalized);
    let host = host_and_port.split(':').next().unwrap_or(host_and_port);

    if host.parse::<Ipv4Addr>().is_ok() {
        return true;
    }

    if RISKY_TLDS.iter().any(|tld| host.ends_with(tld)) {
        return true;
    }

    TYPOSQUAT_PATTERNS
        .iter()
        .any(|pat| normalized.contains(pat))
}

pub fn compute_discount_percent(seller_price: f64, market_price: f64) -> f64 {
    if !seller_price.is_finite()
        || !market_price.is_finite()
        || market_price <= 0.0
        || seller_price < 0.0
        || seller_price >= market_price
    {
        return 0.0;
    }
    ((market_price - seller_price) / market_price * 100.0).clamp(0.0, 100.0)
}
