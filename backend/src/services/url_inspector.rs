use std::collections::BTreeSet;
use std::net::IpAddr;
use std::time::Duration;

use chrono::{DateTime, NaiveDate, Utc};
use reqwest::header::{ACCEPT_LANGUAGE, USER_AGENT};
use scraper::{Html, Selector};
use serde_json::Value;
use url::Url;

use crate::models::InspectedSiteData;
use crate::services::ip_service;
use crate::services::platform_adapters;
use crate::services::reviews_analyzer::{analyze_reviews, ReviewSample};
use crate::services::threat_intel::ThreatIntelCache;

const HTTP_FETCH_TIMEOUT: Duration = Duration::from_secs(6);
const DNS_TIMEOUT: Duration = Duration::from_secs(2);
const RDAP_TIMEOUT: Duration = Duration::from_millis(2500);
const MAX_HTML_BYTES: usize = 512 * 1024;

const MULTI_PART_TLDS: &[&str] = &[
    "co.uk", "org.uk", "com.kz", "org.kz", "com.ru", "com.kg", "co.jp", "com.tr", "com.br",
    "com.au", "com.ua",
];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ParsedHtmlFacts {
    pub page_title: Option<String>,
    pub og_title: Option<String>,
    pub og_description: Option<String>,
    pub og_image: Option<String>,
    pub detected_price: Option<f64>,
    pub detected_currency: Option<String>,
    pub detected_rating: Option<f64>,
    pub detected_reviews: Option<u32>,
    pub detected_followers: Option<u64>,
    pub has_prepayment_signals: bool,
    pub has_buyer_protection_signals: bool,
    pub has_legal_entity_signals: bool,
    pub detected_phones: Vec<String>,
    pub detected_emails: Vec<String>,
    pub extracted_signals: Vec<String>,
    pub review_snippets: Vec<String>,
    pub reviews_negative_hits: u32,
    pub reviews_fake_burst_suspected: bool,
    pub reviews_summary_ru: Option<String>,
    pub reviews_summary_en: Option<String>,
}

pub fn normalize_and_classify_url(raw: &str) -> (String, String, String) {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return (String::new(), String::new(), "website".to_string());
    }

    if let Some(handle_raw) = trimmed.strip_prefix('@') {
        let handle = handle_raw
            .trim()
            .split(['/', '?', '#'])
            .next()
            .unwrap_or("")
            .trim();
        let normalized_url = if handle.is_empty() {
            "https://www.instagram.com/".to_string()
        } else {
            format!("https://www.instagram.com/{handle}/")
        };
        return (
            normalized_url,
            "instagram.com".to_string(),
            "instagram".to_string(),
        );
    }

    let candidate = if trimmed.contains("://") {
        trimmed.to_string()
    } else if let Some(rest) = trimmed.strip_prefix("//") {
        format!("https://{rest}")
    } else {
        format!("https://{trimmed}")
    };

    let parsed = match Url::parse(&candidate) {
        Ok(u) => u,
        Err(_) => {
            return (candidate, String::new(), "website".to_string());
        }
    };

    let host = parsed
        .host_str()
        .unwrap_or("")
        .trim_end_matches('.')
        .to_ascii_lowercase();
    let registrable = extract_registrable_domain(&host);
    let platform = classify_platform(&host, &registrable);

    (parsed.to_string(), registrable, platform)
}

fn extract_registrable_domain(host: &str) -> String {
    if host.is_empty() {
        return String::new();
    }
    if host.parse::<IpAddr>().is_ok() {
        return host.to_string();
    }
    let clean = host.strip_prefix("www.").unwrap_or(host);
    let parts: Vec<&str> = clean.split('.').filter(|p| !p.is_empty()).collect();
    if parts.len() <= 2 {
        return clean.to_string();
    }
    let tail_two = format!("{}.{}", parts[parts.len() - 2], parts[parts.len() - 1]);
    if MULTI_PART_TLDS.iter().any(|&s| s == tail_two) && parts.len() >= 3 {
        format!(
            "{}.{}.{}",
            parts[parts.len() - 3],
            parts[parts.len() - 2],
            parts[parts.len() - 1]
        )
    } else {
        tail_two
    }
}

fn classify_platform(host: &str, registrable: &str) -> String {
    let check = if registrable.is_empty() {
        host
    } else {
        registrable
    };
    if check == "instagram.com" || check == "instagr.am" || host.ends_with(".instagram.com") {
        "instagram".to_string()
    } else if check == "t.me"
        || check == "telegram.me"
        || check == "telegram.org"
        || host.ends_with(".t.me")
    {
        "telegram".to_string()
    } else if check.starts_with("wildberries.") || check == "wb.ru" {
        "wildberries".to_string()
    } else if check.starts_with("ozon.") {
        "ozon".to_string()
    } else if check.starts_with("aliexpress.") {
        "aliexpress".to_string()
    } else if check.starts_with("lalafo.") {
        "lalafo".to_string()
    } else if check == "kaspi.kz" || host.ends_with(".kaspi.kz") {
        "kaspi".to_string()
    } else if check == "tiktok.com" || host.ends_with(".tiktok.com") {
        "tiktok".to_string()
    } else if check == "wa.me" || check == "whatsapp.com" || host.ends_with(".whatsapp.com") {
        "whatsapp".to_string()
    } else {
        "website".to_string()
    }
}

pub async fn inspect_url(http: &reqwest::Client, raw_url: &str) -> InspectedSiteData {
    inspect_url_enriched(http, raw_url, None).await
}

pub async fn inspect_url_enriched(
    http: &reqwest::Client,
    raw_url: &str,
    threat_cache: Option<&ThreatIntelCache>,
) -> InspectedSiteData {
    let (normalized_url, registrable_domain, platform) = normalize_and_classify_url(raw_url);
    if normalized_url.is_empty() {
        return InspectedSiteData {
            fetch_status: "UNREACHABLE".to_string(),
            data_confidence: "LOW".to_string(),
            platform,
            ..Default::default()
        };
    }

    let parsed_url = Url::parse(&normalized_url).ok();
    let host_for_dns = parsed_url
        .as_ref()
        .and_then(|u| u.host_str())
        .unwrap_or("")
        .to_string();
    let is_https = parsed_url
        .as_ref()
        .map(|u| u.scheme() == "https")
        .unwrap_or(false);

    let mut data = InspectedSiteData {
        normalized_url: normalized_url.clone(),
        final_url: normalized_url.clone(),
        registrable_domain: registrable_domain.clone(),
        platform: platform.clone(),
        fetch_status: "OK".to_string(),
        is_https,
        data_confidence: "MEDIUM".to_string(),
        ..Default::default()
    };

    let threat_fut = async {
        if let Some(cache) = threat_cache {
            cache
                .is_known_phishing(http, &normalized_url, &host_for_dns)
                .await
        } else {
            false
        }
    };

    if platform == "wildberries" {
        let (wb_ok, dns_res, is_phish) = tokio::join!(
            platform_adapters::inspect_wildberries(http, &normalized_url, &mut data),
            resolve_host_ip(&host_for_dns),
            threat_fut,
        );
        data.server_ip = dns_res.as_ref().map(|(ip, _)| ip.clone());
        data.server_country = dns_res.map(|(_, country)| country);
        data.threat_feed_match = is_phish;
        if !wb_ok {
            data.fetch_status = "LIMITED_BY_PLATFORM".to_string();
            data.data_confidence = "LIMITED_BY_PLATFORM".to_string();
            data.domain_age_days = None;
            push_unique(&mut data.extracted_signals, "limited_by_platform");
        }
    } else if platform == "telegram" {
        let (_tg_ok, dns_res, is_phish) = tokio::join!(
            platform_adapters::inspect_telegram(http, &normalized_url, &mut data),
            resolve_host_ip(&host_for_dns),
            threat_fut,
        );
        data.server_ip = dns_res.as_ref().map(|(ip, _)| ip.clone());
        data.server_country = dns_res.map(|(_, country)| country);
        data.threat_feed_match = is_phish;
    } else if matches!(platform.as_str(), "instagram" | "tiktok" | "whatsapp") {
        let (dns_res, is_phish) = tokio::join!(resolve_host_ip(&host_for_dns), threat_fut);
        data.server_ip = dns_res.as_ref().map(|(ip, _)| ip.clone());
        data.server_country = dns_res.map(|(_, country)| country);
        data.threat_feed_match = is_phish;
        platform_adapters::apply_closed_social_profile_metadata(&platform, &mut data);
    } else {
        let (http_res, dns_res, rdap_res, is_phish) = tokio::join!(
            fetch_html_snapshot(http, &normalized_url),
            resolve_host_ip(&host_for_dns),
            fetch_rdap_info(http, &registrable_domain),
            threat_fut,
        );

        data.final_url = http_res
            .final_url
            .clone()
            .unwrap_or_else(|| normalized_url.clone());
        data.fetch_status = http_res.fetch_status;
        data.http_status = http_res.http_status;
        data.redirect_count = http_res.redirect_count;
        data.is_https = http_res
            .final_url
            .as_deref()
            .map(|u| u.starts_with("https://"))
            .unwrap_or(is_https);
        data.server_ip = dns_res.as_ref().map(|(ip, _)| ip.clone());
        data.server_country = dns_res.map(|(_, country)| country);
        data.domain_age_days = rdap_res.0;
        data.rdap_registrar = rdap_res.1;
        data.threat_feed_match = is_phish;

        if let Some(html) = http_res.html {
            let facts = parse_html_metadata(&html, &data.final_url, &platform);
            data.page_title = facts.page_title;
            data.og_title = facts.og_title;
            data.og_description = facts.og_description;
            data.og_image = facts.og_image;
            data.detected_price = facts.detected_price;
            data.detected_currency = facts.detected_currency;
            data.detected_rating = facts.detected_rating;
            data.detected_reviews = facts.detected_reviews;
            data.detected_followers = facts.detected_followers;
            data.has_prepayment_signals = facts.has_prepayment_signals;
            data.has_buyer_protection_signals = facts.has_buyer_protection_signals;
            data.has_legal_entity_signals = facts.has_legal_entity_signals;
            data.detected_phones = facts.detected_phones;
            data.detected_emails = facts.detected_emails;
            data.extracted_signals = facts.extracted_signals;
            data.review_snippets = facts.review_snippets;
            data.reviews_negative_hits = facts.reviews_negative_hits;
            data.reviews_fake_burst_suspected = facts.reviews_fake_burst_suspected;
            data.reviews_summary_ru = facts.reviews_summary_ru;
            data.reviews_summary_en = facts.reviews_summary_en;
            platform_adapters::extract_next_data_facts(&html, &mut data);
        }

        if matches!(platform.as_str(), "ozon" | "kaspi" | "aliexpress")
            && data.fetch_status != "OK"
        {
            data.fetch_status = "LIMITED_BY_PLATFORM".to_string();
            data.data_confidence = "LIMITED_BY_PLATFORM".to_string();
            data.domain_age_days = None;
            push_unique(&mut data.extracted_signals, "limited_by_platform");
        } else if data.fetch_status == "OK" {
            let has_rich = data.detected_price.is_some()
                || data.detected_rating.is_some()
                || data.has_legal_entity_signals
                || data.seller_name.is_some();
            data.data_confidence = if has_rich {
                "HIGH".to_string()
            } else {
                "MEDIUM".to_string()
            };
        } else {
            data.data_confidence = "LOW".to_string();
        }
    }

    if data.threat_feed_match {
        push_unique(&mut data.extracted_signals, "openphish_match");
    }
    if data.is_https {
        push_unique(&mut data.extracted_signals, "https_active");
    } else {
        push_unique(&mut data.extracted_signals, "http_insecure");
    }
    if data.server_ip.is_some() {
        push_unique(&mut data.extracted_signals, "dns_resolved");
    }
    if data.domain_age_days.is_some() {
        push_unique(&mut data.extracted_signals, "rdap_verified");
    }
    if data.fetch_status == "RESTRICTED_BY_SITE" {
        push_unique(&mut data.extracted_signals, "restricted_by_site");
    } else if data.fetch_status == "UNREACHABLE" {
        push_unique(&mut data.extracted_signals, "unreachable_host");
    }

    data
}

struct HttpFetchSnapshot {
    fetch_status: String,
    http_status: Option<u16>,
    final_url: Option<String>,
    redirect_count: u8,
    html: Option<String>,
}

async fn fetch_html_snapshot(http: &reqwest::Client, url: &str) -> HttpFetchSnapshot {
    let req = http
        .get(url)
        .timeout(HTTP_FETCH_TIMEOUT)
        .header(
            USER_AGENT,
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0.0.0 Safari/537.36",
        )
        .header(ACCEPT_LANGUAGE, "ru-RU,ru;q=0.9,en-US;q=0.8,en;q=0.7");

    let resp = match req.send().await {
        Ok(r) => r,
        Err(_) => {
            return HttpFetchSnapshot {
                fetch_status: "UNREACHABLE".to_string(),
                http_status: None,
                final_url: None,
                redirect_count: 0,
                html: None,
            };
        }
    };

    let status_u16 = resp.status().as_u16();
    let final_url = resp.url().to_string();
    let redirect_count = if final_url != url { 1 } else { 0 };

    let fetch_status = if resp.status().is_success() {
        "OK".to_string()
    } else if matches!(status_u16, 401 | 403 | 405 | 406 | 429 | 503) {
        "RESTRICTED_BY_SITE".to_string()
    } else {
        "UNREACHABLE".to_string()
    };

    let html = match resp.text().await {
        Ok(text) if !text.is_empty() => {
            if text.len() > MAX_HTML_BYTES {
                let mut end = MAX_HTML_BYTES;
                while !text.is_char_boundary(end) && end > 0 {
                    end -= 1;
                }
                Some(text[..end].to_string())
            } else {
                Some(text)
            }
        }
        _ => None,
    };

    HttpFetchSnapshot {
        fetch_status,
        http_status: Some(status_u16),
        final_url: Some(final_url),
        redirect_count,
        html,
    }
}

async fn resolve_host_ip(host: &str) -> Option<(String, String)> {
    if host.is_empty() {
        return None;
    }
    if let Ok(ip) = host.parse::<IpAddr>() {
        let cc = ip_service::lookup_country_code(&ip);
        return Some((ip.to_string(), cc));
    }

    let addrs = tokio::time::timeout(DNS_TIMEOUT, tokio::net::lookup_host((host, 443)))
        .await
        .ok()?
        .ok()?;

    for sock in addrs {
        let ip = sock.ip();
        let cc = ip_service::lookup_country_code(&ip);
        return Some((ip.to_string(), cc));
    }
    None
}

async fn fetch_rdap_info(
    http: &reqwest::Client,
    registrable_domain: &str,
) -> (Option<i32>, Option<String>) {
    if registrable_domain.is_empty() || registrable_domain.parse::<IpAddr>().is_ok() {
        return (None, None);
    }

    let url = format!("https://rdap.org/domain/{registrable_domain}");
    let resp = match http.get(&url).timeout(RDAP_TIMEOUT).send().await {
        Ok(r) if r.status().is_success() => r,
        _ => return (None, None),
    };

    let json: Value = match resp.json().await {
        Ok(v) => v,
        Err(_) => return (None, None),
    };

    let age_days = extract_rdap_age_days(&json);
    let registrar = extract_rdap_registrar(&json);
    (age_days, registrar)
}

fn extract_rdap_age_days(json: &Value) -> Option<i32> {
    let events = json.get("events")?.as_array()?;
    for ev in events {
        let action = ev
            .get("eventAction")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        if action.eq_ignore_ascii_case("registration") {
            if let Some(date_str) = ev.get("eventDate").and_then(|v| v.as_str()) {
                if let Ok(dt) = DateTime::parse_from_rfc3339(date_str) {
                    let days = (Utc::now() - dt.with_timezone(&Utc)).num_days();
                    return Some(days.max(0) as i32);
                }
                if date_str.len() >= 10 {
                    if let Ok(naive) = NaiveDate::parse_from_str(&date_str[..10], "%Y-%m-%d") {
                        let days = (Utc::now().date_naive() - naive).num_days();
                        return Some(days.max(0) as i32);
                    }
                }
            }
        }
    }
    None
}

fn extract_rdap_registrar(json: &Value) -> Option<String> {
    let entities = json.get("entities")?.as_array()?;
    for entity in entities {
        let is_registrar = entity
            .get("roles")
            .and_then(|r| r.as_array())
            .map(|roles| {
                roles
                    .iter()
                    .any(|role| role.as_str() == Some("registrar"))
            })
            .unwrap_or(false);
        if !is_registrar {
            continue;
        }
        if let Some(vcard) = entity.get("vcardArray").and_then(|v| v.as_array()) {
            if let Some(entries) = vcard.get(1).and_then(|v| v.as_array()) {
                for item in entries {
                    if let Some(arr) = item.as_array() {
                        if arr.first().and_then(|v| v.as_str()) == Some("fn") {
                            if let Some(name) = arr.get(3).and_then(|v| v.as_str()) {
                                let clean = name.trim();
                                if !clean.is_empty() {
                                    return Some(clean.to_string());
                                }
                            }
                        }
                    }
                }
            }
        }
        if let Some(handle) = entity.get("handle").and_then(|v| v.as_str()) {
            let clean = handle.trim();
            if !clean.is_empty() {
                return Some(clean.to_string());
            }
        }
    }
    None
}

pub fn parse_html_metadata(html: &str, final_url: &str, platform: &str) -> ParsedHtmlFacts {
    let doc = Html::parse_document(html);
    let mut facts = ParsedHtmlFacts::default();

    facts.page_title = select_text(&doc, "title");
    facts.og_title = select_meta_content(&doc, "meta[property='og:title']")
        .or_else(|| select_meta_content(&doc, "meta[name='twitter:title']"));
    facts.og_description = select_meta_content(&doc, "meta[property='og:description']")
        .or_else(|| select_meta_content(&doc, "meta[name='description']"))
        .or_else(|| select_meta_content(&doc, "meta[name='twitter:description']"));
    facts.og_image = select_meta_content(&doc, "meta[property='og:image']")
        .or_else(|| select_meta_content(&doc, "meta[name='twitter:image']"))
        .map(|raw| resolve_asset_url(final_url, &raw));

    if facts.og_title.is_some() || facts.og_image.is_some() {
        push_unique(&mut facts.extracted_signals, "open_graph_found");
    }

    let mut jsonld_reviews: Vec<ReviewSample> = Vec::new();
    if let Ok(ld_sel) = Selector::parse("script[type='application/ld+json']") {
        for el in doc.select(&ld_sel) {
            let raw_json = el.text().collect::<String>();
            if let Ok(val) = serde_json::from_str::<Value>(raw_json.trim()) {
                extract_json_ld(&val, &mut facts, &mut jsonld_reviews);
            }
        }
    }
    if !jsonld_reviews.is_empty() {
        let analysis = analyze_reviews(&jsonld_reviews);
        facts.review_snippets = analysis.snippets;
        facts.reviews_negative_hits = analysis.negative_hits;
        facts.reviews_fake_burst_suspected = analysis.fake_burst_suspected;
        facts.reviews_summary_ru = Some(analysis.summary_ru);
        facts.reviews_summary_en = Some(analysis.summary_en);
        push_unique(&mut facts.extracted_signals, "jsonld_reviews_parsed");
    }

    if facts.detected_price.is_some() || facts.detected_rating.is_some() {
        push_unique(&mut facts.extracted_signals, "json_ld_found");
    }

    if facts.detected_price.is_none() {
        if let Some(raw_amount) = select_meta_content(&doc, "meta[property='product:price:amount']")
        {
            if let Ok(v) = raw_amount.trim().replace(',', ".").parse::<f64>() {
                if v > 0.0 {
                    facts.detected_price = Some(v);
                    facts.detected_currency =
                        select_meta_content(&doc, "meta[property='product:price:currency']")
                            .map(|c| c.to_uppercase());
                }
            }
        }
    }

    let mut text_parts = Vec::new();
    if let Some(ref t) = facts.page_title {
        text_parts.push(t.clone());
    }
    if let Some(ref t) = facts.og_title {
        text_parts.push(t.clone());
    }
    if let Some(ref d) = facts.og_description {
        text_parts.push(d.clone());
    }
    if let Ok(body_sel) = Selector::parse("body") {
        for el in doc.select(&body_sel) {
            text_parts.push(el.text().collect::<Vec<_>>().join(" "));
        }
    } else {
        text_parts.push(doc.root_element().text().collect::<Vec<_>>().join(" "));
    }

    let combined_text = text_parts.join(" ");
    let lower_text = combined_text.to_lowercase();

    if facts.detected_price.is_none() {
        if let Some((price, curr)) = extract_price_from_text(&lower_text) {
            facts.detected_price = Some(price);
            facts.detected_currency = Some(curr);
        }
    }

    if facts.detected_followers.is_none() {
        facts.detected_followers = extract_count_near_keywords(
            &lower_text,
            &["followers", "subscribers", "подписчиков", "подписчика"],
        );
    }

    if facts.detected_reviews.is_none() {
        facts.detected_reviews = extract_count_near_keywords(
            &lower_text,
            &["reviews", "отзывов", "отзыва", "оценок"],
        )
        .map(|n| n.min(u32::MAX as u64) as u32);
    }

    let prepayment_markers = [
        "предоплата",
        "100% оплата",
        "полная оплата",
        "перевод на карту",
        "на карту",
        "mbank",
        "о!деньги",
        "odengi",
        "элсом",
        "elsom",
        "kaspi gold",
        "prepayment",
        "full prepayment",
        "no refund",
        "возврату не подлежит",
        "без возврата",
    ];
    facts.has_prepayment_signals = prepayment_markers.iter().any(|m| lower_text.contains(m));
    if facts.has_prepayment_signals {
        push_unique(&mut facts.extracted_signals, "prepayment_keywords");
    }

    let protection_markers = [
        "самовывоз",
        "оплата при получении",
        "наложенный",
        "гарантия",
        "безопасная сделка",
        "escrow",
        "примеркой",
        "buyer protection",
        "cash on delivery",
        "pickup",
        "refund policy",
    ];
    let has_negated_refund = lower_text.contains("без возврата")
        || lower_text.contains("возврату не подлежит")
        || lower_text.contains("не подлежит возврату")
        || lower_text.contains("no refund");
    let has_positive_refund = lower_text.contains("возврат") && !has_negated_refund;
    facts.has_buyer_protection_signals =
        has_positive_refund || protection_markers.iter().any(|m| lower_text.contains(m));
    if facts.has_buyer_protection_signals {
        push_unique(&mut facts.extracted_signals, "buyer_protection_keywords");
    }

    let legal_markers = [
        "инн",
        "огрн",
        "осоо",
        "осдо",
        "ооо ",
        "ип ",
        "llc",
        "inc.",
        "ltd",
        "реквизиты",
        "публичная оферта",
        "оферта",
    ];
    let has_legal_kw = legal_markers.iter().any(|m| lower_text.contains(m));

    facts.detected_phones = extract_phones(&combined_text);
    facts.detected_emails = extract_emails(&combined_text);

    facts.has_legal_entity_signals =
        has_legal_kw || (!facts.detected_phones.is_empty() && !facts.detected_emails.is_empty());

    if has_legal_kw {
        push_unique(&mut facts.extracted_signals, "legal_entity_found");
    }
    if !facts.detected_phones.is_empty() {
        push_unique(&mut facts.extracted_signals, "phone_found");
    }
    if !facts.detected_emails.is_empty() {
        push_unique(&mut facts.extracted_signals, "email_found");
    }
    if matches!(platform, "wildberries" | "ozon" | "kaspi" | "aliexpress") {
        push_unique(&mut facts.extracted_signals, "major_marketplace");
    }

    facts
}

fn select_text(doc: &Html, selector_str: &str) -> Option<String> {
    let sel = Selector::parse(selector_str).ok()?;
    let raw = doc.select(&sel).next()?.text().collect::<String>();
    let clean = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    if clean.is_empty() {
        None
    } else {
        Some(clean)
    }
}

fn select_meta_content(doc: &Html, selector_str: &str) -> Option<String> {
    let sel = Selector::parse(selector_str).ok()?;
    for el in doc.select(&sel) {
        if let Some(content) = el.value().attr("content") {
            let clean = content.trim();
            if !clean.is_empty() {
                return Some(clean.to_string());
            }
        }
    }
    None
}

fn resolve_asset_url(base_url: &str, raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        return trimmed.to_string();
    }
    if let Ok(base) = Url::parse(base_url) {
        if let Ok(joined) = base.join(trimmed) {
            return joined.to_string();
        }
    }
    trimmed.to_string()
}

fn extract_json_ld(val: &Value, facts: &mut ParsedHtmlFacts, reviews: &mut Vec<ReviewSample>) {
    match val {
        Value::Array(arr) => {
            for item in arr {
                extract_json_ld(item, facts, reviews);
            }
        }
        Value::Object(map) => {
            if let Some(graph) = map.get("@graph") {
                extract_json_ld(graph, facts, reviews);
            }

            if facts.detected_price.is_none() {
                if let Some(price) = map.get("price").or_else(|| map.get("lowPrice")) {
                    if let Some(p) = value_to_f64(price) {
                        if p > 0.0 {
                            facts.detected_price = Some(p);
                        }
                    }
                }
            }
            if facts.detected_currency.is_none() {
                if let Some(curr) = map.get("priceCurrency").and_then(|v| v.as_str()) {
                    let c = curr.trim().to_uppercase();
                    if !c.is_empty() {
                        facts.detected_currency = Some(c);
                    }
                }
            }

            if let Some(offers) = map.get("offers") {
                extract_json_ld(offers, facts, reviews);
            }

            if let Some(rev_val) = map.get("review") {
                collect_jsonld_reviews(rev_val, reviews);
            }
            if map.get("@type").and_then(|v| v.as_str()) == Some("Review") {
                collect_jsonld_reviews(val, reviews);
            }

            if let Some(agg) = map.get("aggregateRating").and_then(|v| v.as_object()) {
                if facts.detected_rating.is_none() {
                    if let Some(rv) = agg.get("ratingValue").and_then(value_to_f64) {
                        if (0.0..=5.0).contains(&rv) {
                            facts.detected_rating = Some(rv);
                        }
                    }
                }
                if facts.detected_reviews.is_none() {
                    if let Some(rc) = agg
                        .get("reviewCount")
                        .or_else(|| agg.get("ratingCount"))
                        .and_then(value_to_u64)
                    {
                        facts.detected_reviews = Some(rc.min(u32::MAX as u64) as u32);
                    }
                }
            }

            if facts.detected_rating.is_none() {
                if let Some(rv) = map.get("ratingValue").and_then(value_to_f64) {
                    if (0.0..=5.0).contains(&rv) {
                        facts.detected_rating = Some(rv);
                    }
                }
            }
            if facts.detected_reviews.is_none() {
                if let Some(rc) = map
                    .get("reviewCount")
                    .or_else(|| map.get("ratingCount"))
                    .and_then(value_to_u64)
                {
                    facts.detected_reviews = Some(rc.min(u32::MAX as u64) as u32);
                }
            }
        }
        _ => {}
    }
}

fn collect_jsonld_reviews(val: &Value, out: &mut Vec<ReviewSample>) {
    if out.len() >= 25 {
        return;
    }
    match val {
        Value::Array(arr) => {
            for item in arr {
                collect_jsonld_reviews(item, out);
            }
        }
        Value::Object(map) => {
            let text = map
                .get("reviewBody")
                .or_else(|| map.get("description"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            let rating = map
                .get("reviewRating")
                .and_then(|v| v.as_object())
                .and_then(|rr| rr.get("ratingValue"))
                .and_then(value_to_f64);
            let date_day = map
                .get("datePublished")
                .and_then(|v| v.as_str())
                .map(|s| s.chars().take(10).collect::<String>());
            if !text.is_empty() || rating.is_some() {
                out.push(ReviewSample {
                    text,
                    rating,
                    date_day,
                });
            }
        }
        _ => {}
    }
}

fn value_to_f64(val: &Value) -> Option<f64> {
    match val {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.trim().replace(',', ".").parse::<f64>().ok(),
        _ => None,
    }
}

fn value_to_u64(val: &Value) -> Option<u64> {
    match val {
        Value::Number(n) => n.as_u64().or_else(|| n.as_f64().map(|f| f.max(0.0) as u64)),
        Value::String(s) => s.trim().parse::<u64>().ok(),
        _ => None,
    }
}

fn extract_price_from_text(lower_text: &str) -> Option<(f64, String)> {
    let tokens: Vec<&str> = lower_text.split_whitespace().collect();
    for (idx, &tok) in tokens.iter().enumerate() {
        let clean = tok.trim_matches(|c: char| !c.is_alphanumeric() && !matches!(c, '$' | '₽' | '€' | '₸' | '.' | ','));
        if clean.is_empty() {
            continue;
        }

        if let Some(num_str) = clean.strip_prefix('$') {
            if let Some(v) = parse_price_number(num_str) {
                return Some((v, "USD".to_string()));
            }
        }
        if let Some(num_str) = clean.strip_prefix('€') {
            if let Some(v) = parse_price_number(num_str) {
                return Some((v, "EUR".to_string()));
            }
        }

        if let Some(curr) = detect_currency_token(clean) {
            if idx > 0 {
                if let Some(v) = combine_prev_number(&tokens, idx) {
                    return Some((v, curr.to_string()));
                }
            }
            if idx + 1 < tokens.len() {
                if let Some(v) = parse_price_number(tokens[idx + 1]) {
                    return Some((v, curr.to_string()));
                }
            }
        }
    }
    None
}

fn detect_currency_token(tok: &str) -> Option<&'static str> {
    match tok {
        "сом" | "kgs" | "с." => Some("KGS"),
        "usd" | "$" => Some("USD"),
        "rub" | "руб" | "₽" => Some("RUB"),
        "eur" | "€" => Some("EUR"),
        "kzt" | "₸" | "тг" => Some("KZT"),
        _ => None,
    }
}

fn combine_prev_number(tokens: &[&str], idx: usize) -> Option<f64> {
    let prev = tokens[idx - 1];
    if idx >= 2 && tokens[idx - 2].chars().all(|c| c.is_ascii_digit()) && prev.len() == 3 && prev.chars().all(|c| c.is_ascii_digit()) {
        let combined = format!("{}{}", tokens[idx - 2], prev);
        if let Some(v) = parse_price_number(&combined) {
            return Some(v);
        }
    }
    parse_price_number(prev)
}

fn parse_price_number(raw: &str) -> Option<f64> {
    let cleaned: String = raw
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '.' || *c == ',')
        .collect();
    if cleaned.is_empty() {
        return None;
    }
    let normalized = cleaned.replace(',', ".");
    let val = normalized.parse::<f64>().ok()?;
    if val > 0.0 && val < 100_000_000.0 {
        Some(val)
    } else {
        None
    }
}

fn extract_count_near_keywords(lower_text: &str, keywords: &[&str]) -> Option<u64> {
    let tokens: Vec<&str> = lower_text.split_whitespace().collect();
    for (idx, &tok) in tokens.iter().enumerate() {
        let clean = tok.trim_matches(|c: char| !c.is_alphanumeric());
        if keywords.iter().any(|&kw| clean.starts_with(kw)) {
            if idx > 0 {
                if let Some(n) = parse_human_count(tokens[idx - 1]) {
                    return Some(n);
                }
            }
            if idx + 1 < tokens.len() {
                if let Some(n) = parse_human_count(tokens[idx + 1]) {
                    return Some(n);
                }
            }
        }
    }
    None
}

fn parse_human_count(raw: &str) -> Option<u64> {
    let clean = raw
        .trim()
        .trim_matches(|c: char| !c.is_alphanumeric() && c != '.' && c != ',')
        .to_ascii_lowercase();
    if clean.is_empty() {
        return None;
    }
    if let Some(prefix) = clean.strip_suffix('k') {
        let f = prefix.replace(',', ".").parse::<f64>().ok()?;
        return Some((f * 1000.0).round().max(0.0) as u64);
    }
    if let Some(prefix) = clean.strip_suffix('m') {
        let f = prefix.replace(',', ".").parse::<f64>().ok()?;
        return Some((f * 1_000_000.0).round().max(0.0) as u64);
    }
    clean.parse::<u64>().ok()
}

fn extract_phones(text: &str) -> Vec<String> {
    let mut found = BTreeSet::new();
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0usize;
    while i < chars.len() {
        if chars[i] == '+' && i + 1 < chars.len() && chars[i + 1].is_ascii_digit() {
            let mut raw = String::from("+");
            let mut digits = 0usize;
            let mut j = i + 1;
            while j < chars.len() && raw.len() < 24 {
                let c = chars[j];
                if c.is_ascii_digit() {
                    raw.push(c);
                    digits += 1;
                } else if matches!(c, ' ' | '-' | '(' | ')') {
                    raw.push(c);
                } else {
                    break;
                }
                j += 1;
            }
            if (10..=15).contains(&digits) {
                let trimmed = raw.trim().to_string();
                found.insert(trimmed);
                if found.len() >= 5 {
                    break;
                }
            }
            i = j;
        } else {
            i += 1;
        }
    }
    found.into_iter().collect()
}

fn extract_emails(text: &str) -> Vec<String> {
    let mut found = BTreeSet::new();
    for raw_tok in text.split_whitespace() {
        let tok = raw_tok
            .trim_matches(|c: char| !c.is_alphanumeric() && !matches!(c, '@' | '.' | '_' | '-' | '+'))
            .to_ascii_lowercase();
        if let Some((local, domain)) = tok.split_once('@') {
            if !local.is_empty()
                && !domain.is_empty()
                && domain.contains('.')
                && !domain.starts_with('.')
                && !domain.ends_with('.')
                && !domain.ends_with(".png")
                && !domain.ends_with(".jpg")
                && !domain.ends_with(".webp")
                && !domain.ends_with(".svg")
                && local.len() <= 64
                && domain.len() <= 128
            {
                found.insert(tok);
                if found.len() >= 5 {
                    break;
                }
            }
        }
    }
    found.into_iter().collect()
}

fn push_unique(list: &mut Vec<String>, item: &str) {
    if !list.iter().any(|existing| existing == item) {
        list.push(item.to_string());
    }
}
