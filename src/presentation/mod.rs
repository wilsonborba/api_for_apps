pub mod admin_users;
mod annotations;
pub mod auth_routes;
mod autodroid;
pub mod docs;
mod instant_visitors;
pub mod logs;
pub mod plans;
pub mod platform_rules;
pub mod profile;
pub(crate) mod release_downloads;
pub mod support_routes;
pub mod telemetry;
pub mod validation;
pub mod waitlist;
use crate::domain::{State, auth, proxy};
use axum::{
    Router,
    body::{Bytes, to_bytes},
    extract::{ConnectInfo, Request, State as Extract},
    http::{HeaderMap, Method, StatusCode},
    response::{IntoResponse, Response},
};
use serde_json::{Value, json};
pub fn response(status: u16, message: &str, data: Value) -> Response {
    (
        StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
        axum::Json(json!({"message":message,"data":data})),
    )
        .into_response()
}
pub fn envelope(
    status: u16,
    code: &str,
    text: &str,
    details: Option<Value>,
    data: Value,
) -> Response {
    let mut message = json!({
        "code": code,
        "text": text,
    });
    if let Some(details) = details {
        message["details"] = details;
    }
    (
        StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
        axum::Json(json!({
            "message": message,
            "data": data,
        })),
    )
        .into_response()
}
pub fn detail(status: u16, message: &str) -> Response {
    (
        StatusCode::from_u16(status).unwrap(),
        axum::Json(json!({"detail":message})),
    )
        .into_response()
}
pub fn router(s: State) -> Router {
    Router::new().fallback(dispatch).with_state(s)
}
async fn dispatch(
    Extract(s): Extract<State>,
    ConnectInfo(addr): ConnectInfo<std::net::SocketAddr>,
    request: Request,
) -> Response {
    let (mut parts, body) = request.into_parts();
    let path = parts.uri.path().to_string();
    let method = parts.method.clone();
    let h = parts.headers.clone();
    let ip = addr.ip().to_string();
    let query = parts.uri.query().map(str::to_owned);
    let origin = auth::header(&h, "origin").to_owned();
    let cors = allowed_origin(&s, &origin);
    let is_preflight = method == Method::OPTIONS
        && !origin.is_empty()
        && h.contains_key("access-control-request-method");
    if is_preflight {
        let mut r = if cors {
            StatusCode::OK.into_response()
        } else {
            (StatusCode::BAD_REQUEST, "Disallowed CORS origin").into_response()
        };
        add_cors(&mut r, &h, cors);
        return r;
    }
    if auth::header(&h, "upgrade").eq_ignore_ascii_case("websocket") {
        if let Some((app, suffix)) = path
            .strip_prefix("/apps/")
            .and_then(|p| p.split_once("/v1/"))
            && suffix == "logs/stream"
            && matches!(app, "cortex" | "certifications")
        {
            if let Err(e) = auth::verify(&s, &h, "GET", true).await {
                return detail(403, &e.to_string());
            }
            use axum::extract::FromRequestParts;
            return match axum::extract::ws::WebSocketUpgrade::from_request_parts(&mut parts, &())
                .await
            {
                Ok(upgrade) => {
                    logs::websocket(s, h, app.to_owned(), format!("/{suffix}"), upgrade).await
                }
                Err(_) => detail(400, "Invalid WebSocket upgrade"),
            };
        }
        return detail(404, "WebSocket route not found");
    }
    let out = if release_downloads::route(&path) {
        release_downloads::handle(&s.client, &method, &path, query.as_deref(), &h).await
    } else if path == "/docs" && method == Method::GET {
        docs::page()
    } else if path == "/openapi.json" && method == Method::GET {
        docs::spec()
    } else if path == "/docs/favicon.svg" && method == Method::GET {
        docs::favicon()
    } else if path.starts_with("/docs/assets/") && method == Method::GET {
        docs::asset(&path, &h)
    } else if path == "/apps/api/v1/logs/stream" && method == Method::GET {
        logs::stream(&s, &h).await
    } else if let Some(app) = logs::app_stream_id(&path) {
        if method != Method::GET {
            detail(405, "Method Not Allowed")
        } else {
            logs::app_stream(&s, &h, app, query.as_deref()).await
        }
    } else if logs::recording_route(&path) {
        logs::recording(&s, &method, &path, query.as_deref(), &h, body).await
    } else if matches!(
        path.as_str(),
        "/apps/api/v1/client-error" | "/apps/api/v1/client-reports"
    ) {
        telemetry::legacy(&s, &method, query.as_deref(), &h, body, addr.ip()).await
    } else if telemetry::route(&path) {
        telemetry::dispatch(&s, &method, &path, query.as_deref(), &h, body, addr.ip()).await
    } else if let Some(suffix) = path.strip_prefix("/apps/annotations/v1") {
        annotations::forward(&s, &method, suffix, query.as_deref(), &h, body, addr.ip()).await
    } else if let Some(suffix) = path.strip_prefix("/apps/autodroid/v1") {
        autodroid::forward(&s, &method, suffix, query.as_deref(), &h, body, addr.ip()).await
    } else {
        let bytes = match to_bytes(body, usize::MAX).await {
            Ok(v) => v,
            Err(_) => return detail(413, "Request body too large"),
        };
        handle(&s, &method, &path, query.as_deref(), &h, bytes, &ip).await
    };
    let mut out = out;
    add_cors(&mut out, &h, cors);
    tracing::info!(method=%method,path=%path,status=out.status().as_u16(),"Request completed");
    out
}
fn allowed_origin(s: &State, origin: &str) -> bool {
    if matches!(
        origin,
        "https://auth.asodya.com"
            | "https://certifications.asodya.com"
            | "https://cortex.asodya.com"
            | "https://reports.asodya.com"
            | "https://annotations.asodya.com"
            | "https://tasks.asodya.com"
            | "https://supports.asodya.com"
            | "https://profile.asodya.com"
            | "https://admin.asodya.com"
            | "https://oryzelo.asodya.com"
            | "https://parallax.asodya.com"
            | "https://wilson.asodya.com"
            | "https://wilsonborba.asodya.com"
            | "https://asodya.com"
            | "https://www.asodya.com"
            | "https://oryza-elo.asodya.com"
            | "https://wilsonborba.com"
            | "https://www.wilsonborba.com"
    ) || s.settings.origin_app(origin).is_some()
    {
        return true;
    }
    regex::Regex::new(r"^https?://(localhost|127\.0\.0\.1|192\.168\.\d+\.\d+|172\.\d+\.\d+\.\d+|100\.\d+\.\d+\.\d+)(:\d+)?$").unwrap().is_match(origin)
}
#[cfg(test)]
pub(crate) fn add_cors_for_test(r: &mut Response, h: &HeaderMap, allowed: bool) {
    add_cors(r, h, allowed);
}
fn add_cors(r: &mut Response, h: &HeaderMap, allowed: bool) {
    if allowed {
        let hs = r.headers_mut();
        if let Some(origin) = h.get("origin") {
            hs.insert("access-control-allow-origin", origin.clone());
            hs.insert("vary", "Origin".parse().unwrap());
        }
        hs.insert("access-control-allow-credentials", "true".parse().unwrap());
        // Retry timing is nonsecret response metadata. Merge any upstream
        // exposed fields into a single comma-separated header so reverse
        // proxies and HTTP/2 clients never drop earlier values.
        let mut exposed: Vec<String> = hs
            .get_all("access-control-expose-headers")
            .iter()
            .filter_map(|v| v.to_str().ok())
            .flat_map(|s| s.split(','))
            .map(|part| part.trim())
            .filter(|part| !part.is_empty())
            .map(str::to_owned)
            .collect();
        if !exposed
            .iter()
            .any(|name| name.eq_ignore_ascii_case("Retry-After"))
        {
            exposed.push("Retry-After".to_owned());
        }
        if let Ok(val) = exposed.join(", ").parse() {
            hs.insert("access-control-expose-headers", val);
        }
    }
    if h.contains_key("access-control-request-method") {
        let hs = r.headers_mut();
        hs.insert(
            "access-control-allow-methods",
            "GET, POST, PUT, PATCH, DELETE, OPTIONS, HEAD"
                .parse()
                .unwrap(),
        );
        hs.insert(
            "access-control-allow-headers",
            h.get("access-control-request-headers")
                .cloned()
                .unwrap_or_else(|| "Authorization,Content-Type,X-CSRF-Token".parse().unwrap()),
        );
        hs.insert("access-control-max-age", "600".parse().unwrap());
    }
}
async fn handle(
    s: &State,
    m: &Method,
    path: &str,
    q: Option<&str>,
    h: &HeaderMap,
    b: Bytes,
    ip: &str,
) -> Response {
    if matches!(
        path,
        "/user/info/v1"
            | "/user/info/v1/all/"
            | "/user/info/v1/fields/"
            | "/user/profile/v1"
            | "/user/avatar/v1"
    ) {
        let target = if path.ends_with('/') {
            path.trim_end_matches('/').to_owned()
        } else {
            format!("{path}/")
        };
        let target = if let Some(q) = q {
            format!("{target}?{q}")
        } else {
            target
        };
        return (StatusCode::TEMPORARY_REDIRECT, [("location", target)]).into_response();
    }
    if profile::route(path) {
        return profile::handle(s, m, path, q, h, b).await;
    }
    if plans::route(path) {
        return plans::handle(s, m, path, q, h, b).await;
    }
    if waitlist::route(path) {
        return waitlist::handle(s, m, path, q, h, b, ip).await;
    }
    if admin_users::route(path) {
        return admin_users::handle(s, m, path, h, b).await;
    }
    if platform_rules::route(path) {
        return platform_rules::handle(s, m, path, q, h, b).await;
    }
    if validation::method_allowed(m.as_str(), path) == Some(false) {
        return detail(405, "Method Not Allowed");
    }
    if !path.starts_with("/apps/support/")
        && let Some(r) = validation::request(m.as_str(), path, h, &b)
    {
        return r;
    }
    if matches!(path, "/apps/api/v1/hello_apps" | "/user/v1/hello_user") && m == Method::GET {
        return docs::hello();
    }
    if path == "/apps/api/v1/version" && m == Method::GET {
        return docs::version();
    }
    if path.starts_with("/user/") || path == "/apps/api/v1/exchange" {
        return auth_routes::handle(s, m, path, q, h, b, ip).await;
    }
    if let Some(rest) = path.strip_prefix("/apps/support/v1/") {
        return support_routes::handle(s, m, rest, q, h, b).await;
    }
    if path == "/apps/certifications/v1/waitlist" && m == Method::POST {
        return waitlist(s, h, b, ip).await;
    }
    if let Some(p) = path.strip_prefix("/apps/")
        && let Some((app, rest)) = p.split_once("/v1/")
    {
        let normalized_app = app.trim().to_lowercase();
        let app = normalized_app.as_str();
        if m == Method::OPTIONS {
            return StatusCode::NO_CONTENT.into_response();
        }
        if !matches!(
            *m,
            Method::GET
                | Method::POST
                | Method::PUT
                | Method::PATCH
                | Method::DELETE
                | Method::HEAD
        ) {
            return detail(405, "Method Not Allowed");
        }
        let suffix = format!("/{}", rest.trim_start_matches('/'));
        let decoded = percent_encoding::percent_decode_str(&suffix).decode_utf8_lossy();
        // URL clients normalize dot segments before forwarding. Refuse those aliases
        // for job routes so policy checks and the upstream target cannot disagree.
        if app == "reports"
            && decoded.split('/').any(|segment| segment == "render_jobs")
            && decoded
                .split('/')
                .any(|segment| matches!(segment, "." | ".."))
        {
            return detail(400, "Invalid render job path");
        }
        let reports_user_job =
            app == "reports" && (decoded == "/render_jobs" || decoded.starts_with("/render_jobs/"));
        if reports_user_job {
            if decoded == "/render_jobs/cleanup" {
                return detail(404, "Not Found");
            }
            let item = decoded
                .strip_prefix("/render_jobs/")
                .is_some_and(|id| !id.is_empty() && !id.contains('/'));
            let allowed = (decoded == "/render_jobs" && *m == Method::POST)
                || (item && matches!(*m, Method::GET | Method::DELETE));
            if !allowed {
                return detail(405, "Method Not Allowed");
            }
            let user = match auth::verify_user_session(s, h, m.as_str()).await {
                Ok(user) => user,
                Err(error) => return response(403, &error.to_string(), Value::Null),
            };
            let mut extra = HeaderMap::new();
            if identity(s, &mut extra, &user).await.is_err() {
                return detail(503, "Account information unavailable");
            }
            return proxy::forward(s, app, &suffix, q, m.clone(), h, b, extra, ip).await;
        }
        let admin = crate::core::settings::glob("/logs*", &decoded)
            || crate::core::settings::glob("*/logs*", &decoded)
            || s.settings
                .matches("ADMIN_PROTECTED_PROXY_ROUTES", app, m.as_str(), &decoded);
        let force_auth = !admin
            && s.settings
                .matches("FORCE_AUTH_PROXY_ROUTES", app, m.as_str(), &decoded);
        let optional_auth = !admin
            && !force_auth
            && s.settings
                .matches("OPTIONAL_AUTH_PROXY_ROUTES", app, m.as_str(), &decoded);
        let protected = admin
            || force_auth
            || (!optional_auth
                && !s
                    .settings
                    .matches("PUBLIC_PROXY_ROUTES", app, m.as_str(), &decoded));
        let mut extra = HeaderMap::new();
        if optional_auth {
            match auth::session(s, h).await {
                Ok(Some(_)) => match auth::verify(s, h, m.as_str(), false).await {
                    Ok(Some(u)) => {
                        if identity(s, &mut extra, &u).await.is_err() {
                            return detail(503, "Account information unavailable");
                        }
                    }
                    Ok(None) => {}
                    Err(_) => return detail(403, "Invalid session or CSRF token"),
                },
                Ok(None) => {}
                Err(_) => return detail(503, "Session lookup unavailable"),
            }
        } else if protected {
            match auth::verify(s, h, m.as_str(), admin).await {
                Ok(u) => {
                    if !admin {
                        let u = match u {
                            Some(u) => Some(u),
                            None => auth::session(s, h).await.ok().flatten(),
                        };
                        if let Some(u) = u {
                            if identity(s, &mut extra, &u).await.is_err() {
                                return detail(503, "Account information unavailable");
                            }
                        } else {
                            return response(400, "Bad request", Value::Null);
                        }
                    } else if let Some(u) = u {
                        if identity(s, &mut extra, &u).await.is_err() {
                            return detail(503, "Account information unavailable");
                        }
                    } else if matches!(app, "certifications" | "cortex") {
                        extra.insert("x-access-level", "1".parse().unwrap());
                    } else if app == "parallax" {
                        if let Ok(Some(u)) = auth::session(s, h).await
                            && identity(s, &mut extra, &u).await.is_err()
                        {
                            return detail(503, "Account information unavailable");
                        }
                        if !extra.contains_key("x-uuid") {
                            extra.insert(
                                "x-uuid",
                                "00000000-0000-0000-0000-000000000000".parse().unwrap(),
                            );
                        }
                        extra.insert("x-access-level", "1".parse().unwrap());
                    } else if let Ok(Some(u)) = auth::session(s, h).await
                        && identity(s, &mut extra, &u).await.is_err()
                    {
                        return detail(503, "Account information unavailable");
                    }
                }
                Err(e) => return response(403, &e.to_string(), Value::Null),
            }
        }
        return proxy::forward(s, app, &suffix, q, m.clone(), h, b, extra, ip).await;
    }
    detail(404, "Not Found")
}
pub async fn identity(s: &State, h: &mut HeaderMap, u: &Value) -> anyhow::Result<()> {
    for (key, field) in [
        ("x-uuid", "user_uuid_id"),
        ("x-access-level", "access_level"),
        ("x-project-admin", "is_project_admin"),
    ] {
        if !u[field].is_null() {
            let v = u[field]
                .as_str()
                .map(str::to_owned)
                .unwrap_or_else(|| u[field].to_string());
            if let Ok(v) = v.parse() {
                h.insert(key, v);
            }
        }
    }
    if !u["user_id"].is_null()
        && let Some(account) = s.db.find("defaultdb_user", "id", &u["user_id"]).await?
    {
        let name = ["first_name", "last_name"]
            .into_iter()
            .filter_map(|field| account[field].as_str())
            .filter(|part| !part.trim().is_empty())
            .collect::<Vec<_>>()
            .join(" ");
        if !name.is_empty() {
            let encoded =
                percent_encoding::utf8_percent_encode(&name, percent_encoding::NON_ALPHANUMERIC)
                    .to_string();
            h.insert("x-display-name", encoded.parse()?);
        }
    }
    Ok(())
}
pub fn parse(b: &Bytes) -> Result<Value, Box<Response>> {
    serde_json::from_slice(b).map_err(|_| Box::new(detail(422, "Invalid JSON request body")))
}
pub fn text<'a>(b: &'a Value, k: &str) -> &'a str {
    b[k].as_str().unwrap_or("")
}
pub fn valid_string(b: &Value, k: &str, min: usize, max: usize, optional: bool) -> bool {
    if optional && (b.get(k).is_none() || b[k].is_null()) {
        return true;
    }
    b[k].as_str().is_some_and(|v| {
        let n = v.chars().count();
        n >= min && n <= max
    })
}
async fn waitlist(s: &State, h: &HeaderMap, b: Bytes, ip: &str) -> Response {
    let v = match parse(&b) {
        Ok(v) => v,
        Err(r) => return *r,
    };
    let email = text(&v, "email").trim().to_lowercase();
    if email.len() < 3
        || email.len() > 320
        || !regex::Regex::new(r"^[^@\s]+@[^@\s]+\.[^@\s]+$")
            .unwrap()
            .is_match(&email)
        || v.get("plan").is_some_and(|x| x != "free")
    {
        return detail(422, "Invalid waitlist request");
    }
    if let Err(e) = auth::rate(s, h, ip, "waitlist", Some(&email), false).await {
        return response(
            if e.to_string().starts_with("Too many") {
                429
            } else {
                503
            },
            "Request could not be completed. Please try again later.",
            Value::Null,
        );
    }
    let mut page = 1;
    let registered = loop {
        match auth::provider(
            s,
            reqwest::Method::GET,
            &format!("admin/users?page={page}&per_page=1000"),
            None,
            None,
        )
        .await
        {
            Ok(v) => {
                let users = v["users"].as_array();
                if users.is_some_and(|us| {
                    us.iter()
                        .any(|u| text(u, "email").trim().to_lowercase() == email)
                }) {
                    break true;
                }
                if users.is_none_or(|us| us.len() < 1000) {
                    break false;
                }
                page += 1
            }
            Err(_) => {
                return response(
                    503,
                    "Waitlist is temporarily unavailable. Please try again later.",
                    Value::Null,
                );
            }
        }
    };
    let mut extra = HeaderMap::new();
    extra.insert(
        "x-certifications-service-key",
        s.settings
            .get("CERTIFICATIONS_SERVICE_KEY")
            .parse()
            .unwrap(),
    );
    extra.insert(
        "x-certifications-waitlist-registered",
        registered.to_string().parse().unwrap(),
    );
    proxy::forward(
        s,
        "certifications",
        "/waitlist",
        None,
        Method::POST,
        h,
        b,
        extra,
        ip,
    )
    .await
}
