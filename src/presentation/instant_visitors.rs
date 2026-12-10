use super::*;
use crate::dal::local::instant_visitors::{Query, mask_email};
/// Ownership is checked by the room service before any telemetry query runs.
pub async fn read(s: &State, code: &str, query: Option<&str>, identity: HeaderMap) -> Response {
    let q: Query = match serde_urlencoded::from_str(query.unwrap_or("")) {
        Ok(q) => q,
        Err(_) => return detail(422, "Invalid visitor history query"),
    };
    if !(1..=10000).contains(&q.page.unwrap_or(1))
        || !(1..=100).contains(&q.limit.unwrap_or(25))
        || !matches!(
            q.account.as_deref().unwrap_or("all"),
            "all" | "signed_in" | "anonymous"
        )
        || !matches!(q.sort.as_deref().unwrap_or("newest"), "newest" | "oldest")
        || code.is_empty()
        || code.len() > 100
        || !code
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    {
        return detail(422, "Invalid visitor history query");
    }
    let Some(base) = s.settings.target("annotations") else {
        return detail(503, "Annotations unavailable");
    };
    let result = s
        .client
        .get(format!(
            "{}/me/instant/{code}/manager",
            base.trim_end_matches('/')
        ))
        .headers(identity)
        .timeout(std::time::Duration::from_secs(15))
        .send()
        .await;
    let upstream = match result {
        Ok(v) => v,
        Err(_) => return detail(502, "Room ownership lookup unavailable"),
    };
    if !upstream.status().is_success() {
        return detail(upstream.status().as_u16(), "Room manager access required");
    }
    let room: Value = match upstream.json().await {
        Ok(v) => v,
        Err(_) => return detail(502, "Invalid room response"),
    };
    let Some(from) = room["created_at"]
        .as_i64()
        .and_then(|v| chrono::DateTime::from_timestamp(v, 0))
    else {
        return detail(502, "Invalid room lifetime");
    };
    let Some(to) = room["expires_at"]
        .as_i64()
        .and_then(|v| chrono::DateTime::from_timestamp(v, 0))
    else {
        return detail(502, "Invalid room lifetime");
    };
    let mut rows = match s.db.instant_visitors(code, from, to, &q).await {
        Ok(v) => v,
        Err(_) => return detail(503, "Visitor history unavailable"),
    };
    let more = rows.len() > q.limit.unwrap_or(25) as usize;
    rows.truncate(q.limit.unwrap_or(25) as usize);
    let items:Vec<Value>=rows.into_iter().map(|v|json!({"ip":v.ip,"entered_at":v.entered_at,"last_observed_at":v.last_observed_at,"departed_at":null,"duration_minutes":null,"observed_minutes":(v.last_observed_at-v.entered_at).num_seconds() as f64/60.0,"signed_in":v.user_id.is_some(),"masked_email":v.email.as_deref().map(mask_email),"user_agent":v.user_agent,"locale":v.locale})).collect();
    let mut out=axum::Json(json!({"items":items,"page":q.page.unwrap_or(1),"has_more":more,"source":"existing_usage_telemetry","departure_available":false})).into_response();
    out.headers_mut()
        .insert("cache-control", "no-store".parse().unwrap());
    out
}
