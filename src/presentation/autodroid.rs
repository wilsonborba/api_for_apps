//! Explicit AutoDroid v2 cloud gateway boundary.
//! Enforces public read-only health/version routes, owner session auth on /engines
//! resource routes, and bearer token passthrough on engine transport routes.
//! Admin /logs/stream is handled by presentation::logs::app_stream before requests
//! reach this module.
use crate::domain::{State, auth, proxy};
use axum::{
    body::{Body, to_bytes},
    http::{HeaderMap, Method},
    response::Response,
};
use std::net::IpAddr;

const MAX_REQUEST_BYTES: usize = 2 * 1024 * 1024;

pub(super) fn public(method: &Method, path: &str) -> bool {
    let parts: Vec<_> = path.trim_start_matches('/').split('/').collect();
    matches!(
        (method.as_str(), parts.as_slice()),
        ("GET", ["health" | "ready" | "version"])
    )
}

pub(super) fn engine_only_bearer(method: &Method, path: &str) -> bool {
    let parts: Vec<_> = path.trim_start_matches('/').split('/').collect();
    match (method.as_str(), parts.as_slice()) {
        ("POST", ["engines", engine_id, "heartbeat"]) => !engine_id.is_empty(),
        ("POST", ["engines", engine_id, "commands", command_id, "result"]) => {
            !engine_id.is_empty() && !command_id.is_empty()
        }
        _ => false,
    }
}

pub(super) fn engine_disconnect(method: &Method, path: &str) -> bool {
    let parts: Vec<_> = path.trim_start_matches('/').split('/').collect();
    matches!(
        (method.as_str(), parts.as_slice()),
        ("POST", ["engines", engine_id, "disconnect"]) if !engine_id.is_empty()
    )
}

fn has_bearer_header(headers: &HeaderMap) -> bool {
    headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .is_some_and(|raw| {
            let trimmed = raw.trim_start();
            trimmed.eq_ignore_ascii_case("bearer")
                || trimmed
                    .split_once(' ')
                    .is_some_and(|(scheme, _)| scheme.eq_ignore_ascii_case("bearer"))
        })
}

pub(super) fn engine_bearer(method: &Method, path: &str, headers: &HeaderMap) -> bool {
    engine_only_bearer(method, path)
        || (engine_disconnect(method, path) && has_bearer_header(headers))
}

pub(super) fn owner_session(method: &Method, path: &str) -> bool {
    if !matches!(method.as_str(), "GET" | "POST" | "PUT" | "PATCH" | "DELETE") {
        return false;
    }
    if engine_only_bearer(method, path) {
        return false;
    }
    let parts: Vec<_> = path.trim_start_matches('/').split('/').collect();
    matches!(parts.as_slice(), ["engines"] | ["engines", ..])
}

fn valid_bearer_header(headers: &HeaderMap) -> Option<&axum::http::HeaderValue> {
    let value = headers.get("authorization")?;
    let raw = value.to_str().ok()?;
    let (scheme, token) = raw.split_once(' ')?;
    if scheme.eq_ignore_ascii_case("bearer") && !token.trim().is_empty() {
        Some(value)
    } else {
        None
    }
}

pub(super) fn client_ip(peer: IpAddr, headers: &HeaderMap) -> IpAddr {
    auth::request_ip(headers, peer)
}

#[allow(clippy::too_many_arguments)]
pub async fn forward(
    s: &State,
    method: &Method,
    path: &str,
    query: Option<&str>,
    incoming: &HeaderMap,
    body: Body,
    peer: IpAddr,
) -> Response {
    if !path.starts_with('/')
        || path.contains('%')
        || path.contains("//")
        || path.split('/').any(|p| p == "." || p == "..")
    {
        return super::detail(404, "Not Found");
    }

    let is_engine = engine_bearer(method, path, incoming);
    let is_owner = !is_engine && owner_session(method, path);
    let is_public = !is_engine && !is_owner && public(method, path);

    if !is_engine && !is_owner && !is_public {
        return super::detail(404, "Not Found");
    }

    let mut extra = HeaderMap::new();
    if is_owner {
        match auth::verify(s, incoming, method.as_str(), false).await {
            Ok(Some(user)) => {
                if super::identity(s, &mut extra, &user).await.is_err() {
                    return super::detail(503, "Account information unavailable");
                }
            }
            Ok(None) => return super::detail(401, "Authentication required"),
            Err(_) => {
                // Distinguish a valid session that failed CSRF from an unauthenticated request.
                if matches!(auth::session(s, incoming).await, Ok(Some(_))) {
                    return super::detail(403, "CSRF token missing or invalid");
                }
                return super::detail(401, "Authentication required");
            }
        }
    } else if is_engine {
        let Some(auth_value) = valid_bearer_header(incoming) else {
            return super::detail(401, "Engine bearer token required");
        };
        extra.insert("authorization", auth_value.clone());
    }

    let ip_str = client_ip(peer, incoming).to_string();
    let mut headers = HeaderMap::new();
    for (key, value) in incoming {
        if !proxy::blocked(key.as_str())
            && !matches!(
                key.as_str(),
                "authorization"
                    | "cookie"
                    | "x-uuid"
                    | "x-access-level"
                    | "x-project-admin"
                    | "x-display-name"
                    | "x-forwarded-for"
                    | "cf-connecting-ip"
                    | "content-length"
            )
        {
            headers.append(key.clone(), value.clone());
        }
    }
    headers.extend(extra);
    headers.insert("x-forwarded-for", ip_str.parse().unwrap());

    if incoming
        .get("content-length")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<usize>().ok())
        .is_some_and(|v| v > MAX_REQUEST_BYTES)
    {
        return super::detail(413, "Request body too large");
    }

    let Some(base) = s.settings.target("autodroid") else {
        return super::detail(503, "AutoDroid unavailable");
    };
    let target = format!(
        "{}{path}{}",
        base.trim_end_matches('/'),
        query.map(|q| format!("?{q}")).unwrap_or_default()
    );
    let request = s
        .client
        .request(method.clone(), target)
        .timeout(std::time::Duration::from_secs(300))
        .headers(headers);

    let request = match to_bytes(body, MAX_REQUEST_BYTES).await {
        Ok(bytes) => request.body(bytes),
        Err(_) => return super::detail(413, "Request body too large"),
    };

    match request.send().await {
        Ok(upstream) => {
            let mut result = Response::new(Body::empty());
            *result.status_mut() = upstream.status();
            for (key, value) in upstream.headers() {
                if !proxy::blocked(key.as_str()) {
                    result.headers_mut().append(key.clone(), value.clone());
                }
            }
            result
                .headers_mut()
                .insert("cache-control", "no-store".parse().unwrap());
            *result.body_mut() = Body::from_stream(upstream.bytes_stream());
            result
        }
        Err(_) => super::detail(502, "AutoDroid unavailable"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn route_boundaries_are_explicit() {
        let empty = HeaderMap::new();
        let mut bearer = HeaderMap::new();
        bearer.insert("authorization", "Bearer tok-123".parse().unwrap());
        let mut empty_bearer = HeaderMap::new();
        empty_bearer.insert("authorization", "Bearer   ".parse().unwrap());

        for path in ["/health", "/ready", "/version"] {
            assert!(public(&Method::GET, path));
            assert!(!public(&Method::POST, path));
            assert!(!public(&Method::DELETE, path));
        }
        assert!(!public(&Method::GET, "/engines"));
        assert!(!public(&Method::GET, "/me/engines"));
        assert!(!public(&Method::GET, "/logs/stream"));

        for method in [
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
        ] {
            assert!(owner_session(&method, "/engines"));
            assert!(owner_session(&method, "/engines/e1/runs/r1/pause"));
            assert!(!owner_session(&method, "/me/engines"));
        }
        assert!(!owner_session(&Method::HEAD, "/engines"));
        assert!(!owner_session(&Method::POST, "/engines/e1/heartbeat"));
        assert!(!owner_session(
            &Method::POST,
            "/engines/e1/commands/c1/result"
        ));
        assert!(!owner_session(&Method::GET, "/logs/stream"));

        assert!(engine_bearer(
            &Method::POST,
            "/engines/e1/heartbeat",
            &empty
        ));
        assert!(engine_bearer(
            &Method::POST,
            "/engines/e1/commands/c1/result",
            &empty
        ));
        assert!(engine_bearer(
            &Method::POST,
            "/engines/e1/disconnect",
            &bearer
        ));
        assert!(engine_bearer(
            &Method::POST,
            "/engines/e1/disconnect",
            &empty_bearer
        ));
        assert!(!engine_bearer(
            &Method::POST,
            "/engines/e1/disconnect",
            &empty
        ));
        assert!(owner_session(&Method::POST, "/engines/e1/disconnect"));
        assert!(!engine_bearer(
            &Method::GET,
            "/engines/e1/heartbeat",
            &bearer
        ));
        assert!(!engine_bearer(&Method::POST, "/engines/e1/other", &bearer));
        assert!(!engine_bearer(
            &Method::POST,
            "/engines//heartbeat",
            &bearer
        ));
        assert!(!engine_bearer(
            &Method::POST,
            "/engines/e1/commands//result",
            &bearer
        ));
        assert!(!engine_bearer(&Method::GET, "/logs/stream", &bearer));
    }

    #[test]
    fn bearer_validation_rejects_missing_and_empty_tokens() {
        let mut h = HeaderMap::new();
        assert!(valid_bearer_header(&h).is_none());
        h.insert("authorization", "Basic abc".parse().unwrap());
        assert!(valid_bearer_header(&h).is_none());
        h.insert("authorization", "Bearer   ".parse().unwrap());
        assert!(valid_bearer_header(&h).is_none());
        h.insert("authorization", "Bearer tok-123".parse().unwrap());
        assert!(valid_bearer_header(&h).is_some());
    }
}
