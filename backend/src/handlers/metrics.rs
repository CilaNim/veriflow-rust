use std::collections::BTreeMap;

use axum::{extract::State, Json};
use chrono::{DateTime, NaiveDate};
use serde_json::json;

use crate::{
    error::AppError,
    firebase::{
        auth::AuthUser,
        firestore::{Filter, StructuredQuery},
    },
    models::{DailyActivityPoint, MetricsResponse, TransactionRecord},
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
    let mut needs_review_count = 0usize;
    let mut prevented_loss_usd = 0.0f64;
    let mut risk_sum = 0.0f64;
    let mut latency_sum = 0.0f64;
    let mut by_day: BTreeMap<NaiveDate, (usize, usize, usize)> = BTreeMap::new();

    for tx in &txs {
        let day = DateTime::parse_from_rfc3339(&tx.created_at)
            .ok()
            .map(|dt| dt.date_naive());

        match tx.final_status.as_str() {
            "APPROVE" => {
                approved_count += 1;
                if let Some(d) = day {
                    by_day.entry(d).or_default().0 += 1;
                }
            }
            "REVIEW" => {
                review_count += 1;
                if !tx.is_overridden {
                    needs_review_count += 1;
                }
                if let Some(d) = day {
                    by_day.entry(d).or_default().1 += 1;
                }
            }
            "BLOCK" => {
                blocked_count += 1;
                prevented_loss_usd += tx.amount_usd;
                if let Some(d) = day {
                    by_day.entry(d).or_default().2 += 1;
                }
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

    let daily_activity: Vec<DailyActivityPoint> = by_day
        .into_iter()
        .map(|(date, (approved, review, blocked))| DailyActivityPoint {
            label: date.format("%d %b").to_string(),
            approved,
            review,
            blocked,
        })
        .collect();

    Ok(Json(MetricsResponse {
        total_checked,
        approved_count,
        review_count,
        blocked_count,
        needs_review_count,
        prevented_loss_usd: (prevented_loss_usd * 100.0).round() / 100.0,
        avg_risk_score: (avg_risk_score * 10.0).round() / 10.0,
        avg_latency_ms: (avg_latency_ms * 100.0).round() / 100.0,
        ml_roc_auc: state.model.roc_auc(),
        daily_activity,
    }))
}
