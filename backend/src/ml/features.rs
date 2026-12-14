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
