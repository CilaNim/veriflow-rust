use std::time::Duration;

use chrono::{DateTime, Utc};
use reqwest::header::{ACCEPT_LANGUAGE, USER_AGENT};
use scraper::{Html, Selector};
use serde_json::Value;
use url::Url;

use crate::models::InspectedSiteData;
use crate::services::reviews_analyzer::{analyze_reviews, ReviewSample};

const ADAPTER_TIMEOUT: Duration = Duration::from_secs(5);
const BROWSER_UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0.0.0 Safari/537.36";

pub fn extract_wb_nm_id(raw_url: &str) -> Option<u64> {
    let parsed = Url::parse(raw_url).ok()?;
    let host = parsed.host_str()?.to_ascii_lowercase();
    if !host.contains("wildberries.") && host != "wb.ru" && !host.ends_with(".wb.ru") {
        return None;
    }

    let segments: Vec<&str> = parsed.path().split('/').filter(|s| !s.is_empty()).collect();
    for (idx, &seg) in segments.iter().enumerate() {
        if seg.eq_ignore_ascii_case("catalog") {
            if let Some(next) = segments.get(idx + 1) {
                if let Ok(nm) = next.parse::<u64>() {
                    if nm > 0 {
                        return Some(nm);
                    }
                }
            }
        }
        if let Ok(nm) = seg.parse::<u64>() {
            if nm >= 10_000 {
                return Some(nm);
            }
        }
    }

    for (k, v) in parsed.query_pairs() {
        if k == "nm" || k == "nmId" {
            if let Ok(nm) = v.parse::<u64>() {
                if nm > 0 {
                    return Some(nm);
                }
            }
        }
    }

    None
}

pub fn wb_basket_host(vol: u64) -> &'static str {
    match vol {
        0..=143 => "01",
        144..=287 => "02",
        288..=431 => "03",
        432..=719 => "04",
        720..=1007 => "05",
        1008..=1061 => "06",
        1062..=1115 => "07",
        1116..=1169 => "08",
        1170..=1313 => "09",
        1314..=1601 => "10",
        1602..=1655 => "11",
        1656..=1919 => "12",
        1920..=2045 => "13",
        2046..=2189 => "14",
        2190..=2405 => "15",
        2406..=2621 => "16",
        2622..=2837 => "17",
        2838..=3053 => "18",
        3054..=3269 => "19",
        3270..=3485 => "20",
        3486..=3701 => "21",
        3702..=3917 => "22",
        3918..=4133 => "23",
        4134..=4349 => "24",
        _ => "25",
    }
}

pub async fn inspect_wildberries(
    http: &reqwest::Client,
    normalized_url: &str,
    data: &mut InspectedSiteData,
) -> bool {
    let Some(nm) = extract_wb_nm_id(normalized_url) else {
        return false;
    };

    let vol = nm / 100_000;
    let part = nm / 1_000;
    let basket = wb_basket_host(vol);
    let base = format!("https://basket-{basket}.wbbasket.ru/vol{vol}/part{part}/{nm}/info");

    let card_url = format!("{base}/ru/card.json");
    let sellers_url = format!("{base}/sellers.json");
    let price_url = format!("{base}/price-history.json");

    let (card_res, sellers_res, price_res) = tokio::join!(
        fetch_json(http, &card_url),
        fetch_json(http, &sellers_url),
        fetch_json(http, &price_url),
    );

    let mut any_ok = false;
    let mut imt_id: Option<u64> = None;

    if let Some(card) = card_res {
        any_ok = true;
        imt_id = card.get("imt_id").and_then(|v| v.as_u64());
        if let Some(name) = card.get("imt_name").and_then(|v| v.as_str()) {
            let clean = name.trim();
            if !clean.is_empty() {
                data.page_title = Some(clean.to_string());
                data.og_title = Some(clean.to_string());
            }
        }
        if let Some(desc) = card.get("description").and_then(|v| v.as_str()) {
            let clean = desc.trim();
            if !clean.is_empty() {
                let snippet: String = clean.chars().take(240).collect();
                data.og_description = Some(snippet);
            }
        }
    }

    if let Some(seller) = sellers_res {
        any_ok = true;
        let supplier_id = seller.get("supplierId").and_then(|v| v.as_u64());
        let supplier_name = seller
            .get("supplierName")
            .or_else(|| seller.get("supplierFullName"))
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty());
        let trademark = seller
            .get("trademark")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty());

        if let Some(sid) = supplier_id {
            data.seller_id = Some(format!("wb:{sid}"));
        } else {
            data.seller_id = Some(format!("wb_nm:{nm}"));
        }

        data.seller_name = supplier_name
            .or(trademark)
            .map(|s| s.to_string());

        let inn = seller
            .get("inn")
            .or_else(|| seller.get("taxpayerCode"))
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty());
        let ogrn = seller
            .get("ogrn")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty());

        match (inn, ogrn) {
            (Some(i), Some(o)) => {
                data.seller_legal_id = Some(format!("ИНН {i} · ОГРН {o}"));
                data.has_legal_entity_signals = true;
            }
            (Some(i), None) => {
                data.seller_legal_id = Some(format!("ИНН {i}"));
                data.has_legal_entity_signals = true;
            }
            (None, Some(o)) => {
                data.seller_legal_id = Some(format!("ОГРН {o}"));
                data.has_legal_entity_signals = true;
            }
            (None, None) => {}
        }
    }

    if let Some(Value::Array(points)) = price_res {
        let mut prices: Vec<f64> = Vec::new();
        let mut earliest_dt: Option<i64> = None;
        for pt in &points {
            if let Some(dt) = pt.get("dt").and_then(|v| v.as_i64()) {
                earliest_dt = Some(match earliest_dt {
                    Some(prev) => prev.min(dt),
                    None => dt,
                });
            }
            if let Some(p_obj) = pt.get("price").and_then(|v| v.as_object()) {
                if let Some((curr, val)) = p_obj.iter().next() {
                    if let Some(kopecks) = val.as_f64() {
                        if kopecks > 0.0 {
                            prices.push(kopecks / 100.0);
                            if data.detected_currency.is_none() {
                                data.detected_currency = Some(curr.to_uppercase());
                            }
                        }
                    }
                }
            }
        }
        if let Some(&latest) = prices.last() {
            any_ok = true;
            data.detected_price = Some((latest * 100.0).round() / 100.0);
            let mut sorted = prices.clone();
            sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            let median = sorted[sorted.len() / 2];
            data.detected_market_price = Some((median * 100.0).round() / 100.0);
        }
        if let Some(first_dt) = earliest_dt {
            let now_ts = Utc::now().timestamp();
            if now_ts >= first_dt {
                let days = ((now_ts - first_dt) / 86_400).max(0) as i32;
                data.domain_age_days = Some(days);
            }
        }
    }

    if let Some(root_id) = imt_id {
        let fb_url = format!("https://feedbacks2.wb.ru/feedbacks/v1/{root_id}");
        if let Some(fb_json) = fetch_json(http, &fb_url).await {
            if let Some(val) = fb_json.get("valuation") {
                let parsed_rating = val
                    .as_f64()
                    .or_else(|| val.as_str().and_then(|s| s.trim().replace(',', ".").parse::<f64>().ok()));
                if let Some(r) = parsed_rating {
                    if (0.0..=5.0).contains(&r) {
                        data.detected_rating = Some(r);
                    }
                }
            }
            if let Some(cnt) = fb_json.get("feedbackCount").and_then(|v| v.as_u64()) {
                data.detected_reviews = Some(cnt.min(u32::MAX as u64) as u32);
            }
            if let Some(items) = fb_json.get("feedbacks").and_then(|v| v.as_array()) {
                let mut samples = Vec::new();
                for item in items.iter().take(25) {
                    let text = item
                        .get("text")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .trim()
                        .to_string();
                    let rating = item.get("productValuation").and_then(|v| v.as_f64());
                    let date_day = item
                        .get("createdDate")
                        .and_then(|v| v.as_str())
                        .map(|s| s.chars().take(10).collect::<String>());
                    if !text.is_empty() || rating.is_some() {
                        samples.push(ReviewSample {
                            text,
                            rating,
                            date_day,
                        });
                    }
                }
                if !samples.is_empty() {
                    let analysis = analyze_reviews(&samples);
                    data.review_snippets = analysis.snippets;
                    data.reviews_negative_hits = analysis.negative_hits;
                    data.reviews_fake_burst_suspected = analysis.fake_burst_suspected;
                    data.reviews_summary_ru = Some(analysis.summary_ru);
                    data.reviews_summary_en = Some(analysis.summary_en);
                    push_unique_signal(&mut data.extracted_signals, "wb_reviews_parsed");
                }
            }
        }
    }

    if any_ok {
        data.fetch_status = "OK".to_string();
        data.http_status = Some(200);
        data.has_buyer_protection_signals = true;
        data.data_confidence = "HIGH".to_string();
        if !data
            .extracted_signals
            .iter()
            .any(|s| s == "wb_basket_verified")
        {
            data.extracted_signals.push("wb_basket_verified".to_string());
        }
    }

    any_ok
}

pub fn extract_telegram_handle(raw_url: &str) -> Option<String> {
    let parsed = Url::parse(raw_url).ok()?;
    let host = parsed.host_str()?.to_ascii_lowercase();
    if host != "t.me" && host != "telegram.me" && !host.ends_with(".t.me") {
        return None;
    }

    let segs: Vec<&str> = parsed.path().split('/').filter(|s| !s.is_empty()).collect();
    let candidate = if segs.first().copied() == Some("s") {
        segs.get(1).copied()?
    } else {
        segs.first().copied()?
    };

    let clean = candidate.trim_start_matches('@').trim();
    if clean.is_empty()
        || clean.starts_with('+')
        || clean.eq_ignore_ascii_case("joinchat")
        || clean.eq_ignore_ascii_case("addstickers")
        || clean.eq_ignore_ascii_case("share")
    {
        return None;
    }

    Some(clean.to_string())
}

pub fn parse_telegram_channel_html(html: &str, handle: &str, data: &mut InspectedSiteData) {
    let doc = Html::parse_document(html);

    data.seller_id = Some(format!("tg:@{}", handle.to_ascii_lowercase()));

    if let Some(title) = select_first_text(&doc, ".tgme_channel_info_header_title") {
        data.seller_name = Some(title.clone());
        data.page_title = Some(title.clone());
        data.og_title = Some(title);
    } else {
        data.seller_name = Some(format!("@{handle}"));
    }

    if let Some(desc) = select_first_text(&doc, ".tgme_channel_info_description") {
        data.og_description = Some(desc);
    }

    if let Some(sub_txt) = select_first_text(&doc, ".tgme_channel_info_counter .counter_value")
        .or_else(|| select_first_text(&doc, ".tgme_header_counter"))
    {
        if let Some(subs) = parse_tg_counter(&sub_txt) {
            data.detected_followers = Some(subs);
        }
    }

    if has_selector(&doc, ".verified-icon") {
        data.platform_verified = true;
        push_unique_signal(&mut data.extracted_signals, "tg_verified_badge");
    }

    if has_selector(&doc, ".scam-icon") || has_selector(&doc, ".fake-icon") {
        data.platform_scam_flag = true;
        push_unique_signal(&mut data.extracted_signals, "tg_scam_badge");
    }
    if let Some(labels) = select_first_text(&doc, ".tgme_channel_info_header_labels") {
        let up = labels.to_ascii_uppercase();
        if up.contains("SCAM") || up.contains("FAKE") {
            data.platform_scam_flag = true;
            push_unique_signal(&mut data.extracted_signals, "tg_scam_badge");
        }
    }

    let mut post_texts = Vec::new();
    if let Ok(msg_sel) = Selector::parse(".tgme_widget_message_text") {
        for el in doc.select(&msg_sel) {
            let txt = el.text().collect::<Vec<_>>().join(" ");
            let clean = txt.split_whitespace().collect::<Vec<_>>().join(" ");
            if !clean.is_empty() {
                post_texts.push(clean);
            }
        }
    }

    let mut earliest_post: Option<DateTime<Utc>> = None;
    if let Ok(time_sel) = Selector::parse("time[datetime]") {
        for el in doc.select(&time_sel) {
            if let Some(dt_raw) = el.value().attr("datetime") {
                if let Ok(dt) = DateTime::parse_from_rfc3339(dt_raw) {
                    let utc_dt = dt.with_timezone(&Utc);
                    earliest_post = Some(match earliest_post {
                        Some(prev) => prev.min(utc_dt),
                        None => utc_dt,
                    });
                }
            }
        }
    }

    if let Some(first_post) = earliest_post {
        let days = (Utc::now() - first_post).num_days().max(0) as i32;
        data.domain_age_days = Some(days);
    } else {
        data.domain_age_days = None;
    }

    let combined = format!(
        "{} {} {}",
        data.seller_name.as_deref().unwrap_or(""),
        data.og_description.as_deref().unwrap_or(""),
        post_texts.join(" ")
    );
    let lower = combined.to_lowercase();

    let prepay_markers = [
        "предоплата",
        "100% оплата",
        "полная оплата",
        "на карту",
        "перевод на карту",
        "mbank",
        "о!деньги",
        "odengi",
        "элсом",
        "kaspi gold",
        "без возврата",
        "возврату не подлежит",
        "оплата до отправки",
    ];
    if prepay_markers.iter().any(|m| lower.contains(m)) {
        data.has_prepayment_signals = true;
        push_unique_signal(&mut data.extracted_signals, "prepayment_keywords");
    }

    let protection_markers = [
        "самовывоз",
        "оплата при получении",
        "наложенный",
        "гарантия",
        "безопасная сделка",
        "примеркой",
    ];
    if protection_markers.iter().any(|m| lower.contains(m)) {
        data.has_buyer_protection_signals = true;
        push_unique_signal(&mut data.extracted_signals, "buyer_protection_keywords");
    }

    data.handle_risk_signals = analyze_handle_risk(handle);

    if data.detected_followers.is_some() || !post_texts.is_empty() {
        data.fetch_status = "OK".to_string();
        data.http_status = Some(200);
        data.data_confidence = "HIGH".to_string();
        push_unique_signal(&mut data.extracted_signals, "tg_channel_parsed");
    } else {
        data.fetch_status = "LIMITED_BY_PLATFORM".to_string();
        data.data_confidence = "LIMITED_BY_PLATFORM".to_string();
        push_unique_signal(&mut data.extracted_signals, "limited_by_platform");
    }
}

pub async fn inspect_telegram(
    http: &reqwest::Client,
    normalized_url: &str,
    data: &mut InspectedSiteData,
) -> bool {
    let Some(handle) = extract_telegram_handle(normalized_url) else {
        data.fetch_status = "LIMITED_BY_PLATFORM".to_string();
        data.data_confidence = "LIMITED_BY_PLATFORM".to_string();
        data.domain_age_days = None;
        return false;
    };

    let preview_url = format!("https://t.me/s/{handle}");
    let resp = match http
        .get(&preview_url)
        .timeout(ADAPTER_TIMEOUT)
        .header(USER_AGENT, BROWSER_UA)
        .header(ACCEPT_LANGUAGE, "ru-RU,ru;q=0.9,en-US;q=0.8")
        .send()
        .await
    {
        Ok(r) if r.status().is_success() => r,
        _ => {
            data.seller_id = Some(format!("tg:@{}", handle.to_ascii_lowercase()));
            data.seller_name = Some(format!("@{handle}"));
            data.handle_risk_signals = analyze_handle_risk(&handle);
            data.fetch_status = "LIMITED_BY_PLATFORM".to_string();
            data.data_confidence = "LIMITED_BY_PLATFORM".to_string();
            data.domain_age_days = None;
            return false;
        }
    };

    let html = match resp.text().await {
        Ok(t) if !t.is_empty() => t,
        _ => {
            data.seller_id = Some(format!("tg:@{}", handle.to_ascii_lowercase()));
            data.seller_name = Some(format!("@{handle}"));
            data.handle_risk_signals = analyze_handle_risk(&handle);
            data.fetch_status = "LIMITED_BY_PLATFORM".to_string();
            data.data_confidence = "LIMITED_BY_PLATFORM".to_string();
            data.domain_age_days = None;
            return false;
        }
    };

    parse_telegram_channel_html(&html, &handle, data);
    true
}

pub fn extract_social_handle(platform: &str, raw_url: &str) -> Option<String> {
    let parsed = Url::parse(raw_url).ok()?;
    let segs: Vec<&str> = parsed.path().split('/').filter(|s| !s.is_empty()).collect();

    match platform {
        "instagram" => {
            let first = segs.first().copied()?;
            let clean = first.trim_start_matches('@').trim();
            if clean.is_empty()
                || matches!(
                    clean.to_ascii_lowercase().as_str(),
                    "p" | "reel" | "reels" | "stories" | "explore" | "accounts"
                )
            {
                return None;
            }
            Some(clean.to_string())
        }
        "tiktok" => {
            let first = segs.first().copied()?;
            let clean = first.trim_start_matches('@').trim();
            if clean.is_empty() {
                None
            } else {
                Some(clean.to_string())
            }
        }
        "whatsapp" => {
            if let Some(first) = segs.first().copied() {
                let digits: String = first.chars().filter(|c| c.is_ascii_digit()).collect();
                if digits.len() >= 7 {
                    return Some(digits);
                }
            }
            for (k, v) in parsed.query_pairs() {
                if k == "phone" {
                    let digits: String = v.chars().filter(|c| c.is_ascii_digit()).collect();
                    if digits.len() >= 7 {
                        return Some(digits);
                    }
                }
            }
            None
        }
        _ => None,
    }
}

pub fn analyze_handle_risk(handle: &str) -> Vec<String> {
    let lower = handle.trim().trim_start_matches('@').to_ascii_lowercase();
    if lower.is_empty() {
        return Vec::new();
    }

    let mut signals = Vec::new();

    let brand_tokens = [
        "apple", "iphone", "dyson", "zara", "nike", "adidas", "kaspi", "wildberries", "ozon",
        "samsung", "playstation", "gucci", "louis", "dior", "balenciaga",
    ];
    let commercial_bait = [
        "opt", "stock", "sale", "confiscat", "konfiskat", "copy", "lux", "replica", "drop",
        "outlet", "discount", "skidka", "shop", "store", "kg", "kz", "ru", "70", "80", "50",
    ];

    let has_brand = brand_tokens.iter().any(|b| lower.contains(b));
    let has_bait = commercial_bait.iter().any(|w| lower.contains(w));
    if has_brand && has_bait && !matches!(lower.as_str(), "apple" | "zara" | "nike" | "dyson") {
        signals.push("handle_brand_impersonation".to_string());
    }

    let scam_words = [
        "confiscat", "konfiskat", "halava", "giveaway", "rozygrysh", "skidka70", "skidka80",
        "invest", "zarabotok", "carding", "scam", "fraud", "lux_copy", "dublikat",
    ];
    if scam_words.iter().any(|w| lower.contains(w)) {
        signals.push("handle_scam_keyword".to_string());
    }

    let trailing_digits = lower.chars().rev().take_while(|c| c.is_ascii_digit()).count();
    let total_digits = lower.chars().filter(|c| c.is_ascii_digit()).count();
    let underscores = lower.chars().filter(|&c| c == '_' || c == '.').count();
    if trailing_digits >= 4 || (total_digits >= 5 && underscores >= 1) {
        signals.push("handle_throwaway_pattern".to_string());
    }

    signals
}

pub fn apply_closed_social_profile_metadata(platform: &str, data: &mut InspectedSiteData) {
    let prefix = match platform {
        "instagram" => "ig",
        "tiktok" => "tt",
        "whatsapp" => "wa",
        _ => platform,
    };

    if let Some(handle) = extract_social_handle(platform, &data.normalized_url) {
        data.seller_id = Some(format!("{prefix}:@{}", handle.to_ascii_lowercase()));
        data.seller_name = Some(if platform == "whatsapp" {
            format!("+{handle}")
        } else {
            format!("@{handle}")
        });
        data.handle_risk_signals = analyze_handle_risk(&handle);
    }

    // Platform domain RDAP age belongs to Meta/TikTok/WhatsApp, NOT to this seller.
    data.domain_age_days = None;
    data.rdap_registrar = None;
    data.fetch_status = "LIMITED_BY_PLATFORM".to_string();
    data.data_confidence = "LIMITED_BY_PLATFORM".to_string();
    push_unique_signal(&mut data.extracted_signals, "limited_by_platform");
}

pub fn extract_next_data_facts(html: &str, data: &mut InspectedSiteData) {
    let doc = Html::parse_document(html);
    let Ok(sel) = Selector::parse("script#__NEXT_DATA__") else {
        return;
    };
    let Some(el) = doc.select(&sel).next() else {
        return;
    };
    let raw = el.text().collect::<String>();
    let Ok(val) = serde_json::from_str::<Value>(raw.trim()) else {
        return;
    };
    scan_next_json(&val, data, 0);
}

fn scan_next_json(val: &Value, data: &mut InspectedSiteData, depth: usize) {
    if depth > 7 {
        return;
    }
    match val {
        Value::Object(map) => {
            if data.detected_price.is_none() {
                if let Some(p) = map.get("price").and_then(|v| v.as_f64()) {
                    if p > 0.0 && p < 100_000_000.0 {
                        data.detected_price = Some(p);
                    }
                }
            }
            if data.detected_currency.is_none() {
                if let Some(c) = map.get("currency").and_then(|v| v.as_str()) {
                    let clean = c.trim().to_uppercase();
                    if matches!(clean.as_str(), "KGS" | "USD" | "KZT" | "RUB" | "EUR") {
                        data.detected_currency = Some(clean);
                    }
                }
            }
            if data.seller_name.is_none() {
                if let Some(user) = map.get("user").and_then(|v| v.as_object()) {
                    if let Some(name) = user.get("username").or_else(|| user.get("name")).and_then(|v| v.as_str()) {
                        let clean = name.trim();
                        if !clean.is_empty() {
                            data.seller_name = Some(clean.to_string());
                        }
                    }
                    if data.seller_id.is_none() {
                        if let Some(uid) = user.get("id").and_then(|v| v.as_u64()) {
                            data.seller_id = Some(format!("lalafo:{uid}"));
                        }
                    }
                }
            }
            for v in map.values() {
                scan_next_json(v, data, depth + 1);
            }
        }
        Value::Array(arr) => {
            for v in arr.iter().take(20) {
                scan_next_json(v, data, depth + 1);
            }
        }
        _ => {}
    }
}

async fn fetch_json(http: &reqwest::Client, url: &str) -> Option<Value> {
    let resp = http
        .get(url)
        .timeout(ADAPTER_TIMEOUT)
        .header(USER_AGENT, BROWSER_UA)
        .send()
        .await
        .ok()?;
    if !resp.status().is_success() {
        return None;
    }
    resp.json::<Value>().await.ok()
}

fn select_first_text(doc: &Html, selector_str: &str) -> Option<String> {
    let sel = Selector::parse(selector_str).ok()?;
    let raw = doc.select(&sel).next()?.text().collect::<Vec<_>>().join(" ");
    let clean = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    if clean.is_empty() {
        None
    } else {
        Some(clean)
    }
}

fn has_selector(doc: &Html, selector_str: &str) -> bool {
    Selector::parse(selector_str)
        .ok()
        .map(|s| doc.select(&s).next().is_some())
        .unwrap_or(false)
}

fn parse_tg_counter(raw: &str) -> Option<u64> {
    let lower = raw.to_ascii_lowercase();
    let token = lower
        .split_whitespace()
        .find(|t| t.chars().any(|c| c.is_ascii_digit()))?;
    let mult = if token.ends_with('k') {
        1_000.0
    } else if token.ends_with('m') {
        1_000_000.0
    } else {
        1.0
    };
    let num_str: String = token
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '.' || *c == ',')
        .collect();
    let val = num_str.replace(',', ".").parse::<f64>().ok()?;
    if val <= 0.0 {
        None
    } else {
        Some((val * mult) as u64)
    }
}

fn push_unique_signal(list: &mut Vec<String>, sig: &str) {
    if !list.iter().any(|s| s == sig) {
        list.push(sig.to_string());
    }
}
