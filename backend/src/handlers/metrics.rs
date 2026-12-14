use axum::{extract::State, Json};
use serde_json::json;

use crate::{
    error::AppError,
    firebase::{
        auth::AuthUser,
        firestore::{Filter, StructuredQuery},
    },
    models::{MetricsResponse, TransactionRecord},
    AppState,
};

pub async fn get_metrics(
    auth: AuthUser,
    State(state): State<AppState>,
) -> Result<Json<MetricsResponse>, AppError> {
    let query = StructuredQuery::collection("transactions")
        .with_filter(Filter::eq("owner_uid", json!(auth.uid)))
        .order_by_desc("created_at")
        .with_limit(500);

    let txs: Vec<TransactionRecord> = state.firestore.run_query(query, &auth.id_token).await?;

    let total_checked = txs.len();
    let mut approved_count = 0usize;
    let mut review_count = 0usize;
    let mut blocked_count = 0usize;
    let mut prevented_loss_usd = 0.0f64;
    let mut risk_sum = 0.0f64;
    let mut latency_sum = 0.0f64;

    for tx in &txs {
        match tx.final_status.as_str() {
            "APPROVE" => approved_count += 1,
            "REVIEW" => review_count += 1,
            "BLOCK" => {
                blocked_count += 1;
                prevented_loss_usd += tx.amount_usd;
            }
            _ => {}
        }
        risk_sum += tx.risk_score;
        latency_sum += tx.latency_ms;
    }

    let (avg_risk_score, avg_latency_ms) = if total_checked > 0 {
        let n = total_checked as f64;
        (risk_sum / n, latency_sum / n)
    } else {
        (0.0, 0.0)
    };

    Ok(Json(MetricsResponse {
        total_checked,
        approved_count,
        review_count,
        blocked_count,
        prevented_loss_usd: (prevented_loss_usd * 100.0).round() / 100.0,
        avg_risk_score: (avg_risk_score * 10.0).round() / 10.0,
        avg_latency_ms: (avg_latency_ms * 100.0).round() / 100.0,
        ml_roc_auc: state.model.roc_auc(),
    }))
}
