use super::*;
use crate::dal::local::instant_visitors::Query;
use crate::domain::services::instant_visit_links::{self, LinkedVisit, RoomRef};
use std::collections::HashMap;

/// An internal connector address is not evidence of a visitor's address.
/// Historical records have no trusted ingress attribution, so never expose a
/// private/special-use peer as an individual visitor. Collection is unchanged.
fn display_ip(value: &str) -> Option<&str> {
    use std::net::IpAddr;
    let ip = value.parse::<IpAddr>().ok()?;
    let public = match ip {
        IpAddr::V4(ip) => {
            let [a, b, _, _] = ip.octets();
            !ip.is_private()
                && !ip.is_loopback()
                && !ip.is_link_local()
                && !ip.is_documentation()
                && !ip.is_multicast()
                && a != 0
                && a < 240
                && !(a == 100 && (64..=127).contains(&b))
                && !(a == 198 && (18..=19).contains(&b))
                && !(a == 192 && b == 0)
        }
        IpAddr::V6(ip) => {
            let segments = ip.segments();
            (0x2000..=0x3fff).contains(&segments[0])
                && !(segments[0] == 0x2001 && segments[1] == 0xdb8)
        }
    };
    public.then_some(value)
}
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
    let room_ref = RoomRef {
        code: code.into(),
        created_at: from.timestamp(),
        expires_at: to.timestamp(),
    };
    let (rows, complete) = match instant_visit_links::read(s, &room_ref).await {
        Ok(rows) => rows,
        Err(_) => return detail(503, "Visitor history unavailable"),
    };
    let mut sessions: HashMap<
        String,
        (
            LinkedVisit,
            chrono::DateTime<chrono::Utc>,
            chrono::DateTime<chrono::Utc>,
        ),
    > = HashMap::new();
    for row in rows {
        let at = row.collected_at;
        let entry = sessions
            .entry(row.session_id.clone())
            .or_insert((row.clone(), at, at));
        if at < entry.1 {
            entry.1 = at;
        }
        if at >= entry.2 {
            entry.0 = row;
            entry.2 = at;
        }
    }
    let account = q.account.as_deref().unwrap_or("all");
    let mut rows = sessions
        .into_values()
        .filter(|(r, _, _)| match account {
            "signed_in" => r.signed_in,
            "anonymous" => !r.signed_in,
            _ => true,
        })
        .collect::<Vec<_>>();
    rows.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.session_id.cmp(&b.0.session_id)));
    if q.sort.as_deref() != Some("oldest") {
        rows.reverse();
    }
    let limit = q.limit.unwrap_or(25) as usize;
    let offset = ((q.page.unwrap_or(1) - 1) * q.limit.unwrap_or(25)) as usize;
    let more = rows.len() > offset.saturating_add(limit);
    let items:Vec<Value>=rows.into_iter().skip(offset).take(limit).map(|(v,entered_at,last_observed_at)|json!({"ip":display_ip(&v.ip),"ip_attribution":"observed_request_network","entered_at":entered_at,"last_observed_at":last_observed_at,"departed_at":null,"duration_minutes":null,"signed_in":v.signed_in,"masked_email":v.masked_email,"user_agent":v.user_agent,"locale":v.locale})).collect();
    let mut out=axum::Json(json!({"items":items,"page":q.page.unwrap_or(1),"has_more":more,"source":"fresh_existing_usage_events","coverage":"collected_events_only","association_complete":complete,"departure_available":false})).into_response();
    out.headers_mut()
        .insert("cache-control", "no-store".parse().unwrap());
    out
}

#[cfg(test)]
mod tests {
    use super::display_ip;

    #[test]
    fn internal_or_unattributable_peers_are_not_presented_as_visitors() {
        for value in [
            "192.168.1.2",
            "10.0.0.1",
            "172.20.0.1",
            "127.0.0.1",
            "::1",
            "::ffff:192.168.1.2",
            "fc00::1",
            "fe80::1",
            "100.64.0.1",
            "198.18.0.1",
            "0.0.0.0",
            "255.255.255.255",
            "2001:db8::1",
            "not-an-ip",
        ] {
            assert_eq!(display_ip(value), None, "{value}");
        }
        assert_eq!(display_ip("8.8.4.4"), Some("8.8.4.4"));
        assert_eq!(
            display_ip("2606:4700:4700::1111"),
            Some("2606:4700:4700::1111")
        );
    }
}
