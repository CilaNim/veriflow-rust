use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::http::HeaderMap;
use serde::Deserialize;
use tokio::sync::RwLock;

use crate::models::NetworkIpResponse;

const IP_CACHE_TTL: Duration = Duration::from_secs(300);
const IPIFY_TIMEOUT: Duration = Duration::from_millis(1500);

#[derive(Clone, Debug)]
pub struct CachedPublicIp {
    pub ip: String,
    pub expires_at: Instant,
}

pub type IpCache = Arc<RwLock<Option<CachedPublicIp>>>;

pub fn new_ip_cache() -> IpCache {
    Arc::new(RwLock::new(None))
}

#[derive(Deserialize)]
struct IpifyResponse {
    ip: String,
}

pub async fn resolve_client_ip(
    headers: &HeaderMap,
    peer_addr: Option<SocketAddr>,
    http: &reqwest::Client,
    ip_cache: &IpCache,
) -> NetworkIpResponse {
    let cf_country = header_str(headers, "cf-ipcountry")
        .map(|s| s.trim().to_uppercase())
        .filter(|s| s.len() == 2 && s != "XX" && s != "T1");

    let candidate = extract_header_ip(headers).or_else(|| peer_addr.map(|s| s.ip()));

    match candidate {
        Some(ip) if !is_private_or_loopback(&ip) => {
            let ip_str = ip.to_string();
            let country_code = cf_country.unwrap_or_else(|| lookup_country_code(&ip));
            NetworkIpResponse {
                ip: ip_str,
                country_code,
                is_local: false,
            }
        }
        _ => {
            if let Some(public_ip) = fetch_cached_public_ip(http, ip_cache).await {
                let country_code = cf_country.unwrap_or_else(|| lookup_country_code(&public_ip));
                NetworkIpResponse {
                    ip: public_ip.to_string(),
                    country_code,
                    is_local: false,
                }
            } else {
                NetworkIpResponse {
                    ip: "127.0.0.1".to_string(),
                    country_code: "LOCAL".to_string(),
                    is_local: true,
                }
            }
        }
    }
}

fn extract_header_ip(headers: &HeaderMap) -> Option<IpAddr> {
    if let Some(val) = header_str(headers, "cf-connecting-ip") {
        if let Ok(ip) = val.trim().parse::<IpAddr>() {
            return Some(ip);
        }
    }

    if let Some(xff) = header_str(headers, "x-forwarded-for") {
        let mut fallback: Option<IpAddr> = None;
        for part in xff.split(',') {
            if let Ok(ip) = part.trim().parse::<IpAddr>() {
                if !is_private_or_loopback(&ip) {
                    return Some(ip);
                }
                if fallback.is_none() {
                    fallback = Some(ip);
                }
            }
        }
        if fallback.is_some() {
            return fallback;
        }
    }

    if let Some(val) = header_str(headers, "x-real-ip") {
        if let Ok(ip) = val.trim().parse::<IpAddr>() {
            return Some(ip);
        }
    }

    None
}

fn header_str<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    headers.get(name).and_then(|v| v.to_str().ok())
}

pub fn is_private_or_loopback(ip: &IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            v4.is_loopback()
                || v4.is_private()
                || v4.is_link_local()
                || v4.is_unspecified()
                || v4.is_broadcast()
                || is_cgnat_v4(v4)
        }
        IpAddr::V6(v6) => {
            if let Some(mapped) = v6.to_ipv4_mapped() {
                return is_private_or_loopback(&IpAddr::V4(mapped));
            }
            v6.is_loopback() || v6.is_unspecified() || is_unique_local_v6(v6.segments()[0])
        }
    }
}

fn is_cgnat_v4(v4: &Ipv4Addr) -> bool {
    let octets = v4.octets();
    octets[0] == 100 && (64..=127).contains(&octets[1])
}

fn is_unique_local_v6(first_segment: u16) -> bool {
    (first_segment & 0xfe00) == 0xfc00 || (first_segment & 0xffc0) == 0xfe80
}

async fn fetch_cached_public_ip(http: &reqwest::Client, ip_cache: &IpCache) -> Option<IpAddr> {
    let now = Instant::now();
    {
        let guard = ip_cache.read().await;
        if let Some(cached) = guard.as_ref() {
            if now < cached.expires_at {
                if let Ok(ip) = cached.ip.parse::<IpAddr>() {
                    return Some(ip);
                }
            }
        }
    }

    let resp = tokio::time::timeout(
        IPIFY_TIMEOUT,
        http.get("https://api.ipify.org?format=json").send(),
    )
    .await
    .ok()?
    .ok()?;

    if !resp.status().is_success() {
        return None;
    }

    let body: IpifyResponse = resp.json().await.ok()?;
    let ip: IpAddr = body.ip.trim().parse().ok()?;
    if is_private_or_loopback(&ip) {
        return None;
    }

    {
        let mut guard = ip_cache.write().await;
        *guard = Some(CachedPublicIp {
            ip: ip.to_string(),
            expires_at: Instant::now() + IP_CACHE_TTL,
        });
    }

    Some(ip)
}

pub fn lookup_country_code(ip: &IpAddr) -> String {
    if is_private_or_loopback(ip) {
        return "LOCAL".to_string();
    }

    let v4 = match ip {
        IpAddr::V4(v4) => *v4,
        IpAddr::V6(v6) => match v6.to_ipv4_mapped() {
            Some(mapped) => mapped,
            None => return "UN".to_string(),
        },
    };

    let [a, b, ..] = v4.octets();
    match (a, b) {
        (2, 72..=79) | (95, 56..=59) | (178, 88..=91) | (82, 200) => "KZ",
        (46, 251) | (158, 181) | (185, 117) | (212, 42) | (212, 112) => "KG",
        (5, 8) | (5, 228) | (77, 88) | (87, 250) | (95, 108) | (178, 154) | (213, 180) => "RU",
        (51, 68..=95) => "FR",
        (142, 112..=127) => "CA",
        (185, 199) => "GB",
        (138, 201) | (176, 9) => "DE",
        (8, 8) | (172, 217) => "US",
        (13, _) | (18, _) | (23, _) | (34, _) | (35, _) | (44, _) | (52, _) | (54, _)
        | (64, _) | (66, _) | (99, _) | (104, _) | (107, _) | (142, _) | (192, _) => "US",
        (51, _) | (81, _) | (86, _) => "GB",
        (46, _) | (78, _) | (85, _) | (88, _) => "DE",
        (31, _) | (37, _) | (145, _) | (185, _) => "NL",
        (62, _) | (80, _) => "FR",
        (103, _) | (118, _) | (119, _) | (202, _) => "SG",
        (106, _) | (126, _) | (133, _) | (210, _) => "JP",
        (177, _) | (179, _) | (187, _) | (189, _) => "BR",
        (24, _) | (70, _) => "CA",
        (1, _) | (27, _) | (49, _) | (101, _) => "AU",
        _ => "UN",
    }
    .to_string()
}

pub fn mask_email(email: &str) -> String {
    let trimmed = email.trim();
    let Some((local, domain)) = trimmed.split_once('@') else {
        return "***".to_string();
    };
    let mut chars = local.chars();
    let prefix: String = chars.by_ref().take(2).collect();
    if prefix.is_empty() {
        format!("***@{domain}")
    } else {
        format!("{prefix}***@{domain}")
    }
}

pub fn generate_6digit_code() -> String {
    let n = (uuid::Uuid::new_v4().as_u128() % 1_000_000) as u32;
    format!("{n:06}")
}

pub fn is_ip_trusted(trusted: &[String], ip: &str) -> bool {
    let norm = ip.trim();
    if norm.is_empty() {
        return false;
    }
    trusted.iter().any(|item| item.trim() == norm)
}
