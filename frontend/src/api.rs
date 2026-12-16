use gloo_net::http::{Request, Response};
use serde::{de::DeserializeOwned, Deserialize};

use crate::types::{
    ActivityLogRecord, ActivityReportResponse, AnalyzeBuyerCheckRequest, AnalyzeTransactionRequest,
    AuthResponse, BuyerCheckRecord, BuyerFeedbackRequest, BuyerStatsResponse,
    CreateActivityRequest, DeleteActivityResponse, LoginRequest, LoginResponse, MetricsResponse,
    NetworkIpResponse, OverrideDecisionRequest, RegisterRequest, TransactionRecord,
    TrustedIpsResponse, UpdateRoleRequest, UserProfile, UserSettings, VerifyIpRequest,
};

pub const API_BASE: &str = match option_env!("VERIFLOW_API_BASE") {
    Some(url) => url,
    None => "http://127.0.0.1:8000/api/v1",
};

#[derive(Deserialize)]
struct ApiErrorBody {
    error: String,
}

async fn extract_error(resp: Response) -> String {
    let status = resp.status();
    let text = resp.text().await.unwrap_or_default();
    if let Ok(parsed) = serde_json::from_str::<ApiErrorBody>(&text) {
        if !parsed.error.is_empty() {
            return parsed.error;
        }
    }
    if text.trim().is_empty() {
        format!("Request failed with HTTP {status}")
    } else {
        format!("HTTP {status}: {text}")
    }
}

async fn parse_json<T: DeserializeOwned>(resp: Response) -> Result<T, String> {
    if !resp.ok() {
        return Err(extract_error(resp).await);
    }
    resp.json::<T>()
        .await
        .map_err(|e| format!("Invalid server response: {e}"))
}

fn percent_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for byte in input.as_bytes() {
        let ch = *byte as char;
        if ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.' | '~') {
            out.push(ch);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

pub async fn get_network_ip() -> Result<NetworkIpResponse, String> {
    let resp = Request::get(&format!("{API_BASE}/network/ip"))
        .send()
        .await
        .map_err(|e| format!("Network error: {e}"))?;
    parse_json(resp).await
}

pub async fn register(req: &RegisterRequest) -> Result<AuthResponse, String> {
    let resp = Request::post(&format!("{API_BASE}/auth/register"))
        .json(req)
        .map_err(|e| format!("Serialization error: {e}"))?
        .send()
        .await
        .map_err(|e| format!("Network error: {e}"))?;
    parse_json(resp).await
}

pub async fn login(req: &LoginRequest) -> Result<LoginResponse, String> {
    let resp = Request::post(&format!("{API_BASE}/auth/login"))
        .json(req)
        .map_err(|e| format!("Serialization error: {e}"))?
        .send()
        .await
        .map_err(|e| format!("Network error: {e}"))?;
    parse_json(resp).await
}

pub async fn verify_ip(req: &VerifyIpRequest) -> Result<AuthResponse, String> {
    let resp = Request::post(&format!("{API_BASE}/auth/verify-ip"))
        .json(req)
        .map_err(|e| format!("Serialization error: {e}"))?
        .send()
        .await
        .map_err(|e| format!("Network error: {e}"))?;
    parse_json(resp).await
}

pub async fn get_me(token: &str) -> Result<UserProfile, String> {
    let resp = Request::get(&format!("{API_BASE}/auth/me"))
        .header("Authorization", &format!("Bearer {token}"))
        .send()
        .await
        .map_err(|e| format!("Network error: {e}"))?;
    parse_json(resp).await
}

pub async fn update_role(token: &str, req: &UpdateRoleRequest) -> Result<UserProfile, String> {
    let resp = Request::patch(&format!("{API_BASE}/auth/role"))
        .header("Authorization", &format!("Bearer {token}"))
        .json(req)
        .map_err(|e| format!("Serialization error: {e}"))?
        .send()
        .await
        .map_err(|e| format!("Network error: {e}"))?;
    parse_json(resp).await
}

pub async fn get_trusted_ips(token: &str) -> Result<TrustedIpsResponse, String> {
    let resp = Request::get(&format!("{API_BASE}/auth/trusted-ips"))
        .header("Authorization", &format!("Bearer {token}"))
        .send()
        .await
        .map_err(|e| format!("Network error: {e}"))?;
    parse_json(resp).await
}

pub async fn revoke_trusted_ip(token: &str, ip: &str) -> Result<TrustedIpsResponse, String> {
    let encoded_ip = percent_encode(ip);
    let resp = Request::delete(&format!("{API_BASE}/auth/trusted-ips/{encoded_ip}"))
        .header("Authorization", &format!("Bearer {token}"))
        .send()
        .await
        .map_err(|e| format!("Network error: {e}"))?;
    parse_json(resp).await
}

pub async fn analyze_buyer_check(
    token: &str,
    req: &AnalyzeBuyerCheckRequest,
) -> Result<BuyerCheckRecord, String> {
    let resp = Request::post(&format!("{API_BASE}/buyer/checks/analyze"))
        .header("Authorization", &format!("Bearer {token}"))
        .json(req)
        .map_err(|e| format!("Serialization error: {e}"))?
        .send()
        .await
        .map_err(|e| format!("Network error: {e}"))?;
    parse_json(resp).await
}

pub async fn list_buyer_checks(
    token: &str,
    verdict: Option<&str>,
    search: Option<&str>,
) -> Result<Vec<BuyerCheckRecord>, String> {
    let mut params: Vec<String> = Vec::new();
    if let Some(v) = verdict {
        let trimmed = v.trim();
        if !trimmed.is_empty() && trimmed != "ALL" {
            params.push(format!("verdict={}", percent_encode(trimmed)));
        }
    }
    if let Some(q) = search {
        let trimmed = q.trim();
        if !trimmed.is_empty() {
            params.push(format!("search={}", percent_encode(trimmed)));
        }
    }

    let url = if params.is_empty() {
        format!("{API_BASE}/buyer/checks")
    } else {
        format!("{API_BASE}/buyer/checks?{}", params.join("&"))
    };

    let resp = Request::get(&url)
        .header("Authorization", &format!("Bearer {token}"))
        .send()
        .await
        .map_err(|e| format!("Network error: {e}"))?;
    parse_json(resp).await
}

pub async fn report_buyer_feedback(
    token: &str,
    id: &str,
    req: &BuyerFeedbackRequest,
) -> Result<BuyerCheckRecord, String> {
    let encoded_id = percent_encode(id);
    let resp = Request::patch(&format!("{API_BASE}/buyer/checks/{encoded_id}/report"))
        .header("Authorization", &format!("Bearer {token}"))
        .json(req)
        .map_err(|e| format!("Serialization error: {e}"))?
        .send()
        .await
        .map_err(|e| format!("Network error: {e}"))?;
    parse_json(resp).await
}

pub async fn export_buyer_checks_csv(token: &str) -> Result<String, String> {
    let resp = Request::get(&format!("{API_BASE}/buyer/checks/export"))
        .header("Authorization", &format!("Bearer {token}"))
        .send()
        .await
        .map_err(|e| format!("Network error: {e}"))?;
    if !resp.ok() {
        return Err(extract_error(resp).await);
    }
    resp.text()
        .await
        .map_err(|e| format!("Failed to read CSV response: {e}"))
}

pub async fn get_buyer_stats(token: &str) -> Result<BuyerStatsResponse, String> {
    let resp = Request::get(&format!("{API_BASE}/buyer/stats"))
        .header("Authorization", &format!("Bearer {token}"))
        .send()
        .await
        .map_err(|e| format!("Network error: {e}"))?;
    parse_json(resp).await
}

pub async fn get_metrics(token: &str) -> Result<MetricsResponse, String> {
    let resp = Request::get(&format!("{API_BASE}/metrics"))
        .header("Authorization", &format!("Bearer {token}"))
        .send()
        .await
        .map_err(|e| format!("Network error: {e}"))?;
    parse_json(resp).await
}

pub async fn list_transactions(
    token: &str,
    status: Option<&str>,
    search: Option<&str>,
) -> Result<Vec<TransactionRecord>, String> {
    let mut params: Vec<String> = Vec::new();
    if let Some(st) = status {
        let trimmed = st.trim();
        if !trimmed.is_empty() && trimmed != "ALL" {
            params.push(format!("status={}", percent_encode(trimmed)));
        }
    }
    if let Some(q) = search {
        let trimmed = q.trim();
        if !trimmed.is_empty() {
            params.push(format!("search={}", percent_encode(trimmed)));
        }
    }

    let url = if params.is_empty() {
        format!("{API_BASE}/transactions")
    } else {
        format!("{API_BASE}/transactions?{}", params.join("&"))
    };

    let resp = Request::get(&url)
        .header("Authorization", &format!("Bearer {token}"))
        .send()
        .await
        .map_err(|e| format!("Network error: {e}"))?;
    parse_json(resp).await
}

pub async fn analyze_transaction(
    token: &str,
    req: &AnalyzeTransactionRequest,
) -> Result<TransactionRecord, String> {
    let resp = Request::post(&format!("{API_BASE}/transactions/analyze"))
        .header("Authorization", &format!("Bearer {token}"))
        .json(req)
        .map_err(|e| format!("Serialization error: {e}"))?
        .send()
        .await
        .map_err(|e| format!("Network error: {e}"))?;
    parse_json(resp).await
}

pub async fn override_decision(
    token: &str,
    id: &str,
    req: &OverrideDecisionRequest,
) -> Result<TransactionRecord, String> {
    let encoded_id = percent_encode(id);
    let resp = Request::patch(&format!("{API_BASE}/transactions/{encoded_id}/decision"))
        .header("Authorization", &format!("Bearer {token}"))
        .json(req)
        .map_err(|e| format!("Serialization error: {e}"))?
        .send()
        .await
        .map_err(|e| format!("Network error: {e}"))?;
    parse_json(resp).await
}

pub async fn export_transactions_csv(token: &str) -> Result<String, String> {
    let resp = Request::get(&format!("{API_BASE}/transactions/export"))
        .header("Authorization", &format!("Bearer {token}"))
        .send()
        .await
        .map_err(|e| format!("Network error: {e}"))?;
    if !resp.ok() {
        return Err(extract_error(resp).await);
    }
    resp.text()
        .await
        .map_err(|e| format!("Failed to read CSV response: {e}"))
}

pub async fn get_settings(token: &str) -> Result<UserSettings, String> {
    let resp = Request::get(&format!("{API_BASE}/settings"))
        .header("Authorization", &format!("Bearer {token}"))
        .send()
        .await
        .map_err(|e| format!("Network error: {e}"))?;
    parse_json(resp).await
}

pub async fn update_settings(
    token: &str,
    settings: &UserSettings,
) -> Result<UserSettings, String> {
    let resp = Request::put(&format!("{API_BASE}/settings"))
        .header("Authorization", &format!("Bearer {token}"))
        .json(settings)
        .map_err(|e| format!("Serialization error: {e}"))?
        .send()
        .await
        .map_err(|e| format!("Network error: {e}"))?;
    parse_json(resp).await
}

pub async fn post_activity(
    token: &str,
    req: &CreateActivityRequest,
) -> Result<ActivityLogRecord, String> {
    let resp = Request::post(&format!("{API_BASE}/activity"))
        .header("Authorization", &format!("Bearer {token}"))
        .json(req)
        .map_err(|e| format!("Serialization error: {e}"))?
        .send()
        .await
        .map_err(|e| format!("Network error: {e}"))?;
    parse_json(resp).await
}

pub async fn get_activity(token: &str) -> Result<ActivityReportResponse, String> {
    let resp = Request::get(&format!("{API_BASE}/activity"))
        .header("Authorization", &format!("Bearer {token}"))
        .send()
        .await
        .map_err(|e| format!("Network error: {e}"))?;
    parse_json(resp).await
}

pub async fn delete_activity(token: &str) -> Result<DeleteActivityResponse, String> {
    let resp = Request::delete(&format!("{API_BASE}/activity"))
        .header("Authorization", &format!("Bearer {token}"))
        .send()
        .await
        .map_err(|e| format!("Network error: {e}"))?;
    parse_json(resp).await
}
