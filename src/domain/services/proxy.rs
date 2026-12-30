use crate::domain::{State, auth};
use axum::{
    body::Body,
    http::{HeaderMap, Method, StatusCode},
    response::{IntoResponse, Response},
};
use serde_json::{Value, json};
use std::{sync::OnceLock, time::Duration};
/// Hop-by-hop headers and client credentials never cross the gateway: the admin key
/// and session cookie are verified here; backends receive the derived identity headers.
pub fn blocked(k: &str) -> bool {
    matches!(
        k,
        "authorization"
            | "cookie"
            | "connection"
            | "keep-alive"
            | "proxy-authenticate"
            | "proxy-authorization"
            | "te"
            | "trailers"
            | "transfer-encoding"
            | "upgrade"
            | "host"
            | "x-uuid"
            | "x-access-level"
            | "x-project-admin"
            | "x-display-name"
            | "x-certifications-service-key"
            | "x-certifications-waitlist-registered"
    )
}
fn sse_client() -> &'static reqwest::Client {
    static CLIENT: OnceLock<reqwest::Client> = OnceLock::new();
    CLIENT.get_or_init(|| {
        reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .connect_timeout(Duration::from_secs(3))
            .build()
            .expect("SSE proxy HTTP client")
    })
}
fn is_long_lived_sse(app: &str, method: &Method, decoded_suffix: &str) -> bool {
    if app != "parallax" || *method != Method::GET {
        return false;
    }
    let parts: Vec<&str> = decoded_suffix.trim_start_matches('/').split('/').collect();
    matches!(parts.as_slice(), ["devices", device_id, "events"] if !device_id.is_empty())
}
// Forwarding keeps protocol inputs explicit at this shared boundary.
#[allow(clippy::too_many_arguments)]
pub async fn forward(
    s: &State,
    app: &str,
    suffix: &str,
    query: Option<&str>,
    method: Method,
    h: &HeaderMap,
    body: axum::body::Bytes,
    extra: HeaderMap,
    ip: &str,
) -> Response {
    let Some(base) = s.settings.target(app) else {
        return crate::presentation::response(400, "Bad request", Value::Null);
    };
    let mut target = format!("{}{}", base.trim_end_matches('/'), suffix);
    if let Some(q) = query {
        target.push('?');
        target.push_str(q);
    }
    let decoded_suffix = percent_encoding::percent_decode_str(suffix).decode_utf8_lossy();
    let user_reports_job = app == "reports" && decoded_suffix.starts_with("/render_jobs");
    let sse_stream = is_long_lived_sse(app, &method, &decoded_suffix);
    let mut headers = HeaderMap::new();
    for (k, v) in h {
        if !(blocked(k.as_str()) || user_reports_job && k.as_str() == "x-reports-service-key") {
            headers.append(k.clone(), v.clone());
        }
    }
    headers.extend(extra);
    headers.insert("x-forwarded-for", ip.parse().unwrap());
    headers.insert(
        "x-forwarded-proto",
        auth::header(h, "x-forwarded-proto")
            .parse()
            .unwrap_or_else(|_| "http".parse().unwrap()),
    );
    headers.insert(
        "x-forwarded-host",
        auth::header(h, "host")
            .parse()
            .unwrap_or_else(|_| "localhost".parse().unwrap()),
    );
    let r = if sse_stream {
        match tokio::time::timeout(
            Duration::from_secs(15),
            sse_client()
                .request(method.clone(), target)
                .headers(headers)
                .send(),
        )
        .await
        {
            Ok(res) => res,
            Err(_) => {
                tracing::error!(kind = "timeout", "Upstream SSE proxy connect timed out");
                return (
                    StatusCode::BAD_REQUEST,
                    axum::Json(json!({"message":"Bad request","data":null})),
                )
                    .into_response();
            }
        }
    } else {
        s.client
            .request(method.clone(), target)
            .timeout(Duration::from_secs(3000))
            .headers(headers)
            .body(if method == Method::HEAD {
                axum::body::Bytes::new()
            } else {
                body
            })
            .send()
            .await
    };
    match r {
        Ok(up) => {
            let status = up.status();
            let mut headers = HeaderMap::new();
            for (k, v) in up.headers() {
                if !blocked(k.as_str()) {
                    headers.append(k.clone(), v.clone());
                }
            }
            if sse_stream {
                if !headers.contains_key("x-accel-buffering") {
                    headers.insert("x-accel-buffering", "no".parse().unwrap());
                }
                if !headers.contains_key("cache-control") {
                    headers.insert("cache-control", "no-store".parse().unwrap());
                }
            }
            let body = if method == Method::HEAD {
                Body::empty()
            } else {
                Body::from_stream(up.bytes_stream())
            };
            let mut out = Response::new(body);
            *out.status_mut() = status;
            *out.headers_mut() = headers;
            out
        }
        Err(e) => {
            tracing::error!(
                kind = if e.is_timeout() { "timeout" } else { "connect" },
                "Upstream proxy failed"
            );
            (
                StatusCode::BAD_REQUEST,
                axum::Json(json!({"message":"Bad request","data":null})),
            )
                .into_response()
        }
    }
}
