//! Explicit AutoDroid v2 cloud gateway boundary.
//! Enforces public read-only health/version routes, owner session auth on /me/*,
//! bearer token passthrough on /engines/*, and admin-only access on /logs/stream.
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

pub(super) fn owner_session(method: &Method, path: &str) -> bool {
    if !matches!(method.as_str(), "GET" | "POST" | "PUT" | "PATCH" | "DELETE") {
        return false;
    }
    let parts: Vec<_> = path.trim_start_matches('/').split('/').collect();
    matches!(parts.as_slice(), ["me", _, ..])
}

pub(super) fn engine_bearer(method: &Method, path: &str) -> bool {
    let parts: Vec<_> = path.trim_start_matches('/').split('/').collect();
    match (method.as_str(), parts.as_slice()) {
        ("POST", ["engines", engine_id, "heartbeat" | "disconnect"]) => !engine_id.is_empty(),
        ("POST", ["engines", engine_id, "commands", command_id, "result"]) => {
            !engine_id.is_empty() && !command_id.is_empty()
        }
        _ => false,
    }
}

pub(super) fn administrator(method: &Method, path: &str) -> bool {
    method == Method::GET && path == "/logs/stream"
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

    let is_admin = administrator(method, path);
    let is_owner = !is_admin && owner_session(method, path);
    let is_engine = !is_admin && !is_owner && engine_bearer(method, path);
    let is_public = !is_admin && !is_owner && !is_engine && public(method, path);

    if !is_admin && !is_owner && !is_engine && !is_public {
        return super::detail(404, "Not Found");
    }

    let mut extra = HeaderMap::new();
    if is_admin {
        match auth::verify(s, incoming, method.as_str(), true).await {
            Ok(Some(user)) => {
                if super::identity(s, &mut extra, &user).await.is_err() {
                    return super::detail(503, "Account information unavailable");
                }
            }
            Ok(None) => {
                extra.insert("x-access-level", "1".parse().unwrap());
            }
            Err(_) => return super::detail(403, "Administrator access required"),
        }
    } else if is_owner {
        match auth::verify(s, incoming, method.as_str(), false).await {
            Ok(Some(user)) => {
                if super::identity(s, &mut extra, &user).await.is_err() {
                    return super::detail(503, "Account information unavailable");
                }
            }
            Ok(None) | Err(_) => return super::detail(401, "Authentication required"),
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
    let sse = is_admin && path == "/logs/stream";
    let timeout = if sse {
        std::time::Duration::from_secs(3000)
    } else {
        std::time::Duration::from_secs(300)
    };
    let request = s
        .client
        .request(method.clone(), target)
        .timeout(timeout)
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
            if sse && !result.headers().contains_key("x-accel-buffering") {
                result
                    .headers_mut()
                    .insert("x-accel-buffering", "no".parse().unwrap());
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
        for path in ["/health", "/ready", "/version"] {
            assert!(public(&Method::GET, path));
            assert!(!public(&Method::POST, path));
            assert!(!public(&Method::DELETE, path));
        }
        assert!(!public(&Method::GET, "/me/engines"));
        assert!(!public(&Method::GET, "/engines/e1/heartbeat"));
        assert!(!public(&Method::GET, "/logs/stream"));

        for method in [
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
        ] {
            assert!(owner_session(&method, "/me/engines"));
            assert!(owner_session(&method, "/me/engines/e1/runs/r1/pause"));
        }
        assert!(!owner_session(&Method::HEAD, "/me/engines"));
        assert!(!owner_session(&Method::GET, "/me"));
        assert!(!owner_session(&Method::GET, "/engines/e1/heartbeat"));

        assert!(engine_bearer(&Method::POST, "/engines/e1/heartbeat"));
        assert!(engine_bearer(&Method::POST, "/engines/e1/disconnect"));
        assert!(engine_bearer(
            &Method::POST,
            "/engines/e1/commands/c1/result"
        ));
        assert!(!engine_bearer(&Method::GET, "/engines/e1/heartbeat"));
        assert!(!engine_bearer(&Method::POST, "/engines/e1/other"));
        assert!(!engine_bearer(&Method::POST, "/engines//heartbeat"));
        assert!(!engine_bearer(
            &Method::POST,
            "/engines/e1/commands//result"
        ));

        assert!(administrator(&Method::GET, "/logs/stream"));
        assert!(!administrator(&Method::POST, "/logs/stream"));
        assert!(!administrator(&Method::GET, "/health"));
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
