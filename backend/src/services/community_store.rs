use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use chrono::Utc;
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

use crate::ml::features::normalize_seller_target;

const RATE_WINDOW_SECS: i64 = 60;
const MAX_REPORTS_PER_WINDOW: usize = 10;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct SellerReputationEntry {
    pub complaints: u32,
    pub confirmations: u32,
    pub last_updated: String,
}

#[derive(Default)]
struct CommunityInner {
    entries: HashMap<String, SellerReputationEntry>,
    ip_hits: HashMap<String, Vec<i64>>,
    path: String,
}

#[derive(Clone)]
pub struct CommunityStore {
    inner: Arc<RwLock<CommunityInner>>,
}

impl CommunityStore {
    pub fn load(path: &str) -> Self {
        let mut entries = HashMap::new();
        if let Ok(raw) = std::fs::read_to_string(Path::new(path)) {
            if let Ok(parsed) = serde_json::from_str::<HashMap<String, SellerReputationEntry>>(&raw)
            {
                entries = parsed;
            }
        }
        Self {
            inner: Arc::new(RwLock::new(CommunityInner {
                entries,
                ip_hits: HashMap::new(),
                path: path.to_string(),
            })),
        }
    }

    pub async fn get_complaints(&self, key: &str) -> u32 {
        let clean = key.trim().to_ascii_lowercase();
        if clean.is_empty() {
            return 0;
        }
        let guard = self.inner.read().await;
        guard
            .entries
            .get(&clean)
            .map(|e| e.complaints)
            .unwrap_or(0)
    }

    pub async fn record_feedback(
        &self,
        key: &str,
        client_ip: &str,
        feedback: &str,
    ) -> Result<(u32, u32), String> {
        let clean = key.trim().to_ascii_lowercase();
        if clean.is_empty() {
            return Err("Seller identifier is required".to_string());
        }

        let now_ts = Utc::now().timestamp();
        let now_iso = Utc::now().to_rfc3339();
        let ip_key = if client_ip.trim().is_empty() {
            "unknown".to_string()
        } else {
            client_ip.trim().to_string()
        };

        let snapshot: HashMap<String, SellerReputationEntry>;
        let persist_path: String;
        let result: (u32, u32);

        {
            let mut guard = self.inner.write().await;
            let hits = guard.ip_hits.entry(ip_key).or_default();
            hits.retain(|&ts| now_ts - ts < RATE_WINDOW_SECS);
            if hits.len() >= MAX_REPORTS_PER_WINDOW {
                return Err("Too many reports from your IP. Please wait a minute.".to_string());
            }
            hits.push(now_ts);

            let entry = guard.entries.entry(clean).or_default();
            match feedback {
                "REPORT_SCAM" => entry.complaints = entry.complaints.saturating_add(1),
                "CONFIRM_SAFE" => entry.confirmations = entry.confirmations.saturating_add(1),
                _ => return Err("feedback must be REPORT_SCAM or CONFIRM_SAFE".to_string()),
            }
            entry.last_updated = now_iso;
            result = (entry.complaints, entry.confirmations);

            persist_path = guard.path.clone();
            snapshot = guard.entries.clone();
        }

        if let Ok(json) = serde_json::to_string_pretty(&snapshot) {
            if let Err(err) = std::fs::write(&persist_path, json) {
                tracing::warn!(error = %err, path = %persist_path, "Failed to persist community store");
            }
        }

        Ok(result)
    }
}

pub fn canonical_seller_key(
    platform: &str,
    seller_id: Option<&str>,
    normalized_url: &str,
    registrable_domain: &str,
) -> String {
    if let Some(sid) = seller_id {
        let clean = sid.trim().to_ascii_lowercase();
        if !clean.is_empty() {
            return clean;
        }
    }

    let normalized_full = normalize_seller_target(normalized_url);
    if matches!(
        platform,
        "instagram" | "telegram" | "tiktok" | "whatsapp" | "wildberries" | "ozon" | "kaspi" | "lalafo"
    ) && !normalized_full.is_empty()
    {
        return normalized_full;
    }

    let clean_dom = registrable_domain.trim().to_ascii_lowercase();
    if !clean_dom.is_empty() {
        clean_dom
    } else {
        normalized_full
    }
}
