use std::collections::HashSet;
use std::sync::Arc;
use std::time::{Duration, Instant};

use tokio::sync::RwLock;
use url::Url;

const OPENPHISH_FEED_URL: &str = "https://openphish.com/feed.txt";
const FEED_TTL: Duration = Duration::from_secs(30 * 60);
const FEED_TIMEOUT: Duration = Duration::from_secs(4);

#[derive(Default)]
struct ThreatIntelState {
    urls: HashSet<String>,
    hosts: HashSet<String>,
    updated_at: Option<Instant>,
}

#[derive(Clone, Default)]
pub struct ThreatIntelCache {
    inner: Arc<RwLock<ThreatIntelState>>,
}

pub fn new_threat_intel_cache() -> ThreatIntelCache {
    ThreatIntelCache::default()
}

pub fn parse_openphish_feed(body: &str) -> (HashSet<String>, HashSet<String>) {
    let mut urls = HashSet::new();
    let mut hosts = HashSet::new();

    for line in body.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let lower = trimmed.to_ascii_lowercase();
        let clean_url = lower.trim_end_matches('/').to_string();
        if !clean_url.is_empty() {
            urls.insert(clean_url);
        }
        if let Ok(parsed) = Url::parse(trimmed) {
            if let Some(host) = parsed.host_str() {
                let clean_host = host
                    .trim_end_matches('.')
                    .trim_start_matches("www.")
                    .to_ascii_lowercase();
                if !clean_host.is_empty() {
                    hosts.insert(clean_host);
                }
            }
        }
    }

    (urls, hosts)
}

impl ThreatIntelCache {
    pub async fn is_known_phishing(
        &self,
        http: &reqwest::Client,
        normalized_url: &str,
        host: &str,
    ) -> bool {
        let needs_refresh = {
            let guard = self.inner.read().await;
            match guard.updated_at {
                None => true,
                Some(ts) => ts.elapsed() >= FEED_TTL,
            }
        };

        if needs_refresh {
            if let Ok(resp) = http.get(OPENPHISH_FEED_URL).timeout(FEED_TIMEOUT).send().await {
                if resp.status().is_success() {
                    if let Ok(body) = resp.text().await {
                        let (urls, hosts) = parse_openphish_feed(&body);
                        if !urls.is_empty() || !hosts.is_empty() {
                            let mut guard = self.inner.write().await;
                            guard.urls = urls;
                            guard.hosts = hosts;
                            guard.updated_at = Some(Instant::now());
                        }
                    }
                }
            }
        }

        let clean_url = normalized_url.trim().trim_end_matches('/').to_ascii_lowercase();
        let clean_host = host
            .trim()
            .trim_end_matches('.')
            .trim_start_matches("www.")
            .to_ascii_lowercase();

        let guard = self.inner.read().await;
        if !clean_url.is_empty() && guard.urls.contains(&clean_url) {
            return true;
        }
        if !clean_host.is_empty() && guard.hosts.contains(&clean_host) {
            return true;
        }
        false
    }
}
