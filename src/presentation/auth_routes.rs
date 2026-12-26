use super::*;
use crate::domain::{auth, services::browser_handoff};
pub async fn handle(
    s: &State,
    m: &Method,
    path: &str,
    q: Option<&str>,
    h: &HeaderMap,
    b: Bytes,
    ip: &str,
) -> Response {
    if !matches!(
        path,
        "/user/info/v1/"
            | "/user/info/v1/all"
            | "/user/info/v1/fields"
            | "/user/sync/v1/log-out"
            | "/user/sync/v1/log-in"
            | "/user/sync/v1/sign-up"
            | "/user/sync/v1/password-recovery"
            | "/user/sync/v1/email-confirmation-resend"
            | "/user/sync/v1/reset-password"
            | "/user/sync/v1/oauth/start"
            | "/user/sync/v1/oauth/callback"
            | "/apps/api/v1/exchange"
    ) {
        return detail(404, "Not Found");
    }
    if path.starts_with("/user/info/v1") {
        return user_info(s, m, path, h, b).await;
    }
    if path == "/user/sync/v1/log-out" && m == Method::POST {
        if let Err(e) = auth::verify(s, h, "POST", false).await {
            return detail(403, &e.to_string());
        }
        if let Some(sid) = auth::cookie(h, &s.settings.get("HTTP_ONLY_COOKIE_KEY_NAME")) {
            let _ = s
                .cache
                .delete(&format!("{}:{sid}", s.settings.get("CACHE_AUTH_PREFIX")))
                .await;
        }
        let mut r = response(200, "Logged out successfully.", Value::Null);
        cookies(s, h, &mut r, None);
        return r;
    }
    if path == "/apps/api/v1/exchange" && m == Method::GET {
        let pairs: Vec<(String, String)> = url::form_urlencoded::parse(q.unwrap_or("").as_bytes())
            .into_owned()
            .collect();
        let mut result = match pairs.as_slice() {
            [(key, id)] if key == "handoff_id" => match browser_handoff::preview(s, h, id).await {
                Ok(preview) => {
                    let mut r = response(200, "Continuation preview", preview.data);
                    continuation_cookie(
                        h,
                        &mut r,
                        browser_handoff::BROWSER_COOKIE,
                        &preview.browser_cookie,
                        preview.ttl,
                        true,
                        "",
                    );
                    if auth::cookie(h, &s.settings.get("CSRF_COOKIE_KEY_NAME")).is_none() {
                        let host = auth::header(h, "host").split(':').next().unwrap_or("");
                        let domain = if host.ends_with(&s.settings.get("ASODYA_MAIN_DOMAIN")) {
                            format!("; Domain={}", s.settings.get("COOKIE_DOMAIN_PROD"))
                        } else {
                            String::new()
                        };
                        continuation_cookie(
                            h,
                            &mut r,
                            &s.settings.get("CSRF_COOKIE_KEY_NAME"),
                            &preview.csrf_cookie,
                            preview.ttl,
                            false,
                            &domain,
                        );
                    }
                    r
                }
                Err(error) => browser_handoff_error(error),
            },
            _ => browser_handoff_error(browser_handoff::Failure::Invalid.into()),
        };
        private_continuation(&mut result);
        return result;
    }
    let mut v = match parse(&b) {
        Ok(v) => v,
        Err(r) => {
            return if path == "/apps/api/v1/exchange" {
                response(400, "Bad request", Value::Null)
            } else {
                *r
            };
        }
    };
    super::validation::app_id_alias(&mut v);
    if path == "/apps/api/v1/exchange" && m == Method::POST {
        if let Some(action) = v.get("action") {
            let mut r = match action.as_str() {
                Some("create_browser_handoff") => match browser_handoff::create(s, h, &v).await {
                    Ok(data) => response(200, "Continuation created", data),
                    Err(error) => browser_handoff_error(error),
                },
                Some("redeem_browser_handoff") => match browser_handoff::redeem(s, h, &v).await {
                    Ok(result) => {
                        let mut r =
                            response(200, "Success", json!({"target_url":result.target_url}));
                        if let Some(session) = result.session {
                            cookies(s, h, &mut r, Some(&session));
                        }
                        r
                    }
                    Err(error) => browser_handoff_error(error),
                },
                Some("cancel_browser_handoff") => match browser_handoff::cancel(s, h, &v).await {
                    Ok(()) => response(200, "Continuation cancelled", Value::Null),
                    Err(error) => browser_handoff_error(error),
                },
                _ => browser_handoff_error(browser_handoff::Failure::Invalid.into()),
            };
            private_continuation(&mut r);
            return r;
        }
        // Installed-app finish: native branch, no Origin check. The web branch below is unchanged.
        if v.get("handoff_id").is_some_and(|id| !id.is_null()) {
            if !auth::native_enabled(s) {
                return handoff_error(auth::HandoffFailure::Disabled.into());
            }
            if let Err(e) = auth::rate(s, h, ip, "exchange", None, false).await {
                return if e.to_string().starts_with("Too many") {
                    response(429, &e.to_string(), json!({"code":"RATE_LIMITED"}))
                } else {
                    handoff_error(e)
                };
            }
            return match auth::finish_handoff(s, &v, h, ip).await {
                Ok(data) => {
                    let message = auth::handoff_success_message(&data, &v);
                    response(200, &message, data)
                }
                Err(e) => handoff_error(e),
            };
        }
        let token = v["auth_exchange_token"]
            .as_str()
            .filter(|t| !t.is_empty())
            .or(v["token"].as_str())
            .unwrap_or("");
        if token.is_empty() {
            return response(400, "Authentication is required", Value::Null);
        }
        let Some(app) = s.settings.origin_app(auth::header(h, "origin")) else {
            return response(
                400,
                "Exchange origin is not registered for an application",
                Value::Null,
            );
        };
        if v["app"]
            .as_str()
            .is_some_and(|x| !x.is_empty() && x.trim().to_lowercase() != app)
        {
            return response(
                400,
                "Exchange application does not match its registered origin",
                Value::Null,
            );
        }
        return match auth::redeem(s, token, &app).await {
            Ok(u) => {
                let mut r = response(200, "Success", Value::Null);
                cookies(s, h, &mut r, Some(&u));
                r
            }
            Err(e) if e.to_string() == "Invalid exchange artifact" => {
                response(503, "Internal Server Error", Value::Null)
            }
            Err(e) => response(400, &e.to_string(), Value::Null),
        };
    }
    let Some(action) = path.strip_prefix("/user/sync/v1/") else {
        return detail(404, "Not Found");
    };
    if action == "oauth/start" && m == Method::POST {
        return oauth_start(s, &v).await;
    }
    if action == "oauth/callback" && m == Method::POST {
        return oauth_callback(s, &v, h, ip).await;
    }
    let login = action == "log-in" && m == Method::PATCH;
    let signup = action == "sign-up" && m == Method::POST;
    if login || signup {
        let default_app = s.settings.get("DEFAULT_EXCHANGE_APP");
        let app = v["app"]
            .as_str()
            .unwrap_or(&default_app)
            .trim()
            .to_lowercase();
        let handoff = match auth::handoff_request(s, &app, &v) {
            Ok(handoff) => handoff,
            Err(e) => return handoff_error(e),
        };
        let action = if signup { "signup" } else { "login" };
        let access = text(&v, "access_token");
        let email = text(&v, "email");
        if access.is_empty() && email.is_empty() {
            return detail(400, "email is required");
        }
        if let Err(e) = auth::rate(
            s,
            h,
            ip,
            action,
            if access.is_empty() { Some(email) } else { None },
            signup,
        )
        .await
        {
            return detail(
                if e.to_string().starts_with("Too many") {
                    429
                } else {
                    503
                },
                &e.to_string(),
            );
        }
        let res: anyhow::Result<Option<Value>> = async {
            let access = if !access.is_empty() {
                access.to_owned()
            } else {
                if !regex::Regex::new(r"^[^@\s]+@[^@\s]+\.[^@\s]+$")
                    .unwrap()
                    .is_match(email)
                {
                    anyhow::bail!("Invalid email format.")
                }
                let mut payload = json!({"email":email,"password":text(&v,"password")});
                if signup && !text(&v, "display_name").is_empty() {
                    payload["data"] = json!({"display_name":v["display_name"]})
                }
                let path = if signup {
                    format!(
                        "signup?redirect_to={}",
                        url::form_urlencoded::byte_serialize(s.settings.auth_url(false).as_bytes())
                            .collect::<String>()
                    )
                } else {
                    "token?grant_type=password".into()
                };
                let r =
                    auth::provider(s, reqwest::Method::POST, &path, Some(payload), None).await?;
                match r["access_token"].as_str() {
                    Some(t) => t.to_owned(),
                    None if signup => return Ok(None),
                    _ => anyhow::bail!("Supabase did not return an authenticated session"),
                }
            };
            Ok(Some(
                auth::complete_login(s, &access, &app, handoff.as_ref(), h, ip).await?,
            ))
        }
        .await;
        return match res {
            Ok(Some(t)) => response(
                if signup { 201 } else { 200 },
                if handoff.is_some() {
                    "Login complete. Return to the app."
                } else if signup {
                    "User signed up successfully."
                } else {
                    "User logged in successfully."
                },
                t,
            ),
            Ok(None) => response(
                201,
                "User signed up successfully. Email confirmation is required before sign in can continue.",
                Value::Null,
            ),
            Err(e) if e.is::<auth::HandoffFailure>() => handoff_error(e),
            Err(e) => response(if signup { 400 } else { 401 }, &e.to_string(), Value::Null),
        };
    }
    if m != Method::POST {
        return detail(405, "Method Not Allowed");
    }
    let (field, provider_path, success, failure, method) = match action {
        "password-recovery" => (
            "email",
            "recover",
            "Password recovery email sent successfully.",
            "Failed to send password recovery email.",
            reqwest::Method::POST,
        ),
        "email-confirmation-resend" => (
            "email",
            "resend",
            "Confirmation email sent successfully.",
            "Failed to resend confirmation email.",
            reqwest::Method::POST,
        ),
        "reset-password" => (
            "new_password",
            "user",
            "Password updated successfully.",
            "Failed to update password.",
            reqwest::Method::PUT,
        ),
        _ => return detail(404, "Not Found"),
    };
    if !v[field].is_string() || (action == "reset-password" && !v["access_token"].is_string()) {
        return detail(422, "Missing required field");
    }
    if action != "reset-password"
        && let Err(e) = auth::rate(
            s,
            h,
            ip,
            if action == "password-recovery" {
                "password_recovery"
            } else {
                "email_confirmation_resend"
            },
            Some(text(&v, "email")),
            false,
        )
        .await
    {
        return detail(429, &e.to_string());
    }
    let payload = if action == "reset-password" {
        json!({"password":v["new_password"]})
    } else if action == "email-confirmation-resend" {
        json!({"type":"signup","email":v["email"]})
    } else {
        json!({"email":v["email"]})
    };
    let provider_path = if action == "reset-password" {
        provider_path.to_owned()
    } else {
        format!(
            "{provider_path}?redirect_to={}",
            url::form_urlencoded::byte_serialize(
                s.settings
                    .auth_url(action == "password-recovery")
                    .as_bytes()
            )
            .collect::<String>()
        )
    };
    match auth::provider(
        s,
        method,
        &provider_path,
        Some(payload),
        if action == "reset-password" {
            Some(text(&v, "access_token"))
        } else {
            None
        },
    )
    .await
    {
        Ok(_) => response(200, success, Value::Null),
        Err(_) => response(400, failure, Value::Null),
    }
}
fn session_cookie_ttls(s: &State) -> (u64, u64) {
    let session_ttl = s.settings.number("SESSION_TTL_SECONDS", 90000);
    let csrf_ttl = s
        .settings
        .number("CSRF_TTL_SECONDS", session_ttl)
        .max(session_ttl);
    (session_ttl, csrf_ttl)
}
fn cookie_scope(s: &State, h: &HeaderMap) -> (String, &'static str) {
    let host = auth::header(h, "x-forwarded-host");
    let host = if host.is_empty() {
        auth::header(h, "host").split(':').next().unwrap_or("")
    } else {
        host
    };
    let domain = if host
        .to_lowercase()
        .ends_with(&s.settings.get("ASODYA_MAIN_DOMAIN"))
    {
        format!("; Domain={}", s.settings.get("COOKIE_DOMAIN_PROD"))
    } else {
        String::new()
    };
    let secure = if auth::header(h, "x-forwarded-proto").eq_ignore_ascii_case("https") {
        "; Secure"
    } else {
        ""
    };
    (domain, secure)
}
fn append_cookie(
    s: &State,
    h: &HeaderMap,
    r: &mut Response,
    name: &str,
    value: &str,
    ttl: u64,
    http_only: bool,
) {
    let (domain, secure) = cookie_scope(s, h);
    let http_only = if http_only { "; HttpOnly" } else { "" };
    let cookie =
        format!("{name}={value}; Path=/; Max-Age={ttl}; SameSite=lax{domain}{secure}{http_only}");
    r.headers_mut()
        .append("set-cookie", cookie.parse().unwrap());
}
pub(super) fn sync_browser_csrf_cookie(s: &State, h: &HeaderMap, r: &mut Response, user: &Value) {
    if user["native"] == true {
        return;
    }
    let session_csrf = text(user, "csrf_token");
    let csrf_key = s.settings.get("CSRF_COOKIE_KEY_NAME");
    if !session_csrf.is_empty() && auth::cookie(h, &csrf_key).as_deref() != Some(session_csrf) {
        let (_, csrf_ttl) = session_cookie_ttls(s);
        append_cookie(s, h, r, &csrf_key, session_csrf, csrf_ttl, false);
    }
}

fn cookies(s: &State, h: &HeaderMap, r: &mut Response, u: Option<&Value>) {
    let (session_ttl, csrf_ttl) = session_cookie_ttls(s);
    for (key, field, ttl, http_only) in [
        ("HTTP_ONLY_COOKIE_KEY_NAME", "session_id", session_ttl, true),
        ("CSRF_COOKIE_KEY_NAME", "csrf_token", csrf_ttl, false),
    ] {
        let value = u.map(|v| text(v, field)).unwrap_or("");
        let ttl = if u.is_some() { ttl } else { 0 };
        append_cookie(s, h, r, &s.settings.get(key), value, ttl, http_only);
    }
}
async fn oauth_start(s: &State, v: &Value) -> Response {
    if !v["provider"].is_string() || !v["app"].is_string() {
        return detail(422, "Missing required field");
    }
    let p = text(v, "provider").trim().to_lowercase();
    let p = if p == "microsoft" { "azure" } else { &p };
    if !s
        .settings
        .value("OAUTH_PROVIDERS")
        .as_array()
        .is_some_and(|ps| ps.iter().any(|v| v == p))
    {
        return response(400, "Unsupported OAuth provider", Value::Null);
    }
    let app = text(v, "app").trim().to_lowercase();
    if !s.settings.allowed_app(&app) {
        return response(400, "Unsupported initiating application", Value::Null);
    }
    let handoff = match auth::handoff_request(s, &app, v) {
        Ok(value) => value,
        Err(e) => return handoff_error(e),
    };
    let state = auth::token(32);
    let verifier = auth::token(64);
    let Ok(mut redirect_to) = url::Url::parse(&s.settings.auth_url(false)) else {
        return response(503, "OAuth callback URL is not configured.", Value::Null);
    };
    // Supabase owns the provider-facing state. Its PKCE redirect appends code
    // to redirect_to, so our cache lookup state must travel in that URL.
    redirect_to.query_pairs_mut().append_pair("state", &state);
    let mut val = json!({"provider":p,"app":app,"intent":v["intent"].as_str().unwrap_or("login"),"code_verifier":verifier,"created_at":auth::now()});
    if let Some(handoff) = handoff {
        val["handoff_id"] = json!(handoff.id);
        val["challenge"] = json!(handoff.challenge);
        val["platform"] = json!(handoff.platform);
    }
    if s.cache
        .set(
            &format!("{}:{state}", s.settings.get("OAUTH_STATE_PREFIX")),
            val,
            600,
            false,
        )
        .await
        .is_err()
    {
        return response(503, "Internal Server Error", Value::Null);
    }
    let mut u = url::Url::parse(&format!(
        "{}/auth/v1/authorize",
        s.settings.get("SUPABASE_URL")
    ))
    .unwrap();
    {
        let mut q = u.query_pairs_mut();
        q.append_pair("provider", p)
            .append_pair("redirect_to", redirect_to.as_str())
            .append_pair("code_challenge", &auth::pkce(&verifier))
            .append_pair("code_challenge_method", "s256");
        if p == "google" {
            q.append_pair("prompt", "select_account");
        } else if p == "azure" {
            q.append_pair("scopes", "email");
        }
    }
    let authorization_url = if p == "google" {
        clean_google_authorization_url(&u).await
    } else {
        u.to_string()
    };
    response(
        200,
        "OAuth authorization URL created successfully.",
        json!({"authorization_url":authorization_url}),
    )
}

fn oauth_redirect_client() -> Option<&'static reqwest::Client> {
    static CLIENT: std::sync::OnceLock<Option<reqwest::Client>> = std::sync::OnceLock::new();
    CLIENT
        .get_or_init(|| {
            reqwest::Client::builder()
                .redirect(reqwest::redirect::Policy::none())
                .connect_timeout(std::time::Duration::from_secs(2))
                .timeout(std::time::Duration::from_secs(5))
                .build()
                .ok()
        })
        .as_ref()
}

/// Resolve Supabase's `/auth/v1/authorize` redirect for Google server-side so
/// leaked GoTrue query params (`redirect_to`, `flow_type`) are stripped before
/// the browser reaches `accounts.google.com`. Falls back to `authorize_url` if
/// the upstream hop fails or does not target `accounts.google.com`.
async fn clean_google_authorization_url(authorize_url: &url::Url) -> String {
    let fallback = authorize_url.to_string();
    let Some(client) = oauth_redirect_client() else {
        return fallback;
    };
    let Ok(resp) = client.get(authorize_url.as_str()).send().await else {
        return fallback;
    };
    if !resp.status().is_redirection() {
        return fallback;
    }
    let Some(location) = resp
        .headers()
        .get(reqwest::header::LOCATION)
        .and_then(|v| v.to_str().ok())
    else {
        return fallback;
    };
    let Ok(mut target) = url::Url::parse(location) else {
        return fallback;
    };
    if target.scheme() != "https" || target.host_str() != Some("accounts.google.com") {
        return fallback;
    }
    let mut pairs: Vec<(String, String)> = target
        .query_pairs()
        .into_owned()
        .filter(|(k, _)| !matches!(k.to_ascii_lowercase().as_str(), "redirect_to" | "flow_type"))
        .collect();
    if !pairs.iter().any(|(k, _)| k.eq_ignore_ascii_case("prompt")) {
        pairs.push(("prompt".to_owned(), "select_account".to_owned()));
    }
    target.query_pairs_mut().clear().extend_pairs(pairs);
    target.to_string()
}
async fn oauth_callback(s: &State, v: &Value, h: &HeaderMap, ip: &str) -> Response {
    if !text(v, "error").is_empty() {
        return response(
            400,
            v["error_description"].as_str().unwrap_or(text(v, "error")),
            Value::Null,
        );
    }
    if text(v, "code").is_empty() || text(v, "state").is_empty() {
        return response(400, "OAuth callback is missing code or state.", Value::Null);
    }
    let key = format!(
        "{}:{}",
        s.settings.get("OAUTH_STATE_PREFIX"),
        text(v, "state")
    );
    let Ok(Some(old)) = s.cache.get(&key, false).await else {
        return response(400, "OAuth state is missing or expired.", Value::Null);
    };
    let app = text(&old, "app").trim().to_lowercase();
    if !s.settings.allowed_app(&app) {
        let _ = s.cache.delete(&key).await;
        return response(
            400,
            "OAuth state has no valid initiating application.",
            Value::Null,
        );
    }
    let handoff = match auth::handoff_request(s, &app, &old) {
        Ok(value) => value,
        Err(e) => return handoff_error(e),
    };
    let res: anyhow::Result<Value> = async {
        let r = auth::provider(
            s,
            reqwest::Method::POST,
            "token?grant_type=pkce",
            Some(json!({"auth_code":v["code"],"code_verifier":old["code_verifier"]})),
            None,
        )
        .await?;
        let access = r["access_token"]
            .as_str()
            .filter(|token| !token.trim().is_empty())
            .or_else(|| {
                r["session"]["access_token"]
                    .as_str()
                    .filter(|token| !token.trim().is_empty())
            })
            .ok_or_else(|| anyhow::anyhow!("Missing provider access token"))?;
        let t = auth::complete_login(s, access, &app, handoff.as_ref(), h, ip).await?;
        s.cache.delete(&key).await?;
        Ok(t)
    }
    .await;
    match res {
        Ok(t) => response(
            200,
            if handoff.is_some() {
                "Login complete. Return to the app."
            } else {
                "OAuth callback completed successfully."
            },
            t,
        ),
        Err(e) if e.is::<auth::HandoffFailure>() => handoff_error(e),
        Err(_) => response(400, "Failed to complete the OAuth callback.", Value::Null),
    }
}
async fn user_info(s: &State, m: &Method, path: &str, h: &HeaderMap, b: Bytes) -> Response {
    // Listing every user is an administrator operation.
    let u = match auth::verify(s, h, m.as_str(), path.ends_with("/all")).await {
        Ok(u) => u,
        Err(e) => return detail(403, &e.to_string()),
    };
    let out: anyhow::Result<(Value, &str)> = async {
        if path.ends_with("/all") && m == Method::GET {
            let mut users = s.db.all("defaultdb_user").await?;
            for u in &mut users {
                u.as_object_mut().unwrap().remove("password");
            }
            return Ok((json!(users), "All user information retrieved successfully."));
        }
        if path.ends_with("/fields") && m == Method::GET {
            return Ok((
                s.db.fields().await?,
                "User information fields retrieved successfully.",
            ));
        }
        let u = u
            .as_ref()
            .ok_or_else(|| anyhow::anyhow!("Missing user session"))?;
        if m == Method::PATCH {
            let v: Value = serde_json::from_slice(&b)?;
            s.db.update(
                "defaultdb_user",
                &u["user_id"],
                &json!({
                    "first_name": v["first_name"],
                    "last_name": v["last_name"],
                    "phone_number": v["phone_number"]
                }),
            )
            .await?;
            Ok((Value::Null, "User information updated successfully."))
        } else {
            let mut row =
                s.db.find("defaultdb_user", "id", &u["user_id"])
                    .await?
                    .unwrap_or(Value::Null);
            if let Some(row) = row.as_object_mut() {
                row.remove("password");
            }
            Ok((row, "User information retrieved successfully."))
        }
    }
    .await;
    match out {
        Ok((v, msg)) => {
            let mut r = response(200, msg, v);
            if m == Method::GET
                && path == "/user/info/v1/"
                && let Some(user) = u.as_ref()
                && user["native"] != true
            {
                let session_csrf = text(user, "csrf_token");
                let csrf_key = s.settings.get("CSRF_COOKIE_KEY_NAME");
                if !session_csrf.is_empty()
                    && auth::cookie(h, &csrf_key).as_deref() != Some(session_csrf)
                {
                    let (_, csrf_ttl) = session_cookie_ttls(s);
                    append_cookie(s, h, &mut r, &csrf_key, session_csrf, csrf_ttl, false);
                }
            }
            r
        }
        Err(_) => response(
            if m == Method::PATCH { 500 } else { 400 },
            if m == Method::PATCH {
                "Failed to update user information."
            } else {
                "Failed to retrieve user information."
            },
            Value::Null,
        ),
    }
}

fn handoff_error(error: anyhow::Error) -> Response {
    match error.downcast_ref::<auth::HandoffFailure>() {
        Some(failure) => response(
            match failure {
                auth::HandoffFailure::Disabled | auth::HandoffFailure::RefusedNetwork => 403,
                auth::HandoffFailure::Invalid => 400,
                auth::HandoffFailure::Expired => 410,
                _ => 409,
            },
            failure.message(),
            json!({"code":failure.code()}),
        ),
        None => response(
            503,
            "Unable to finish login.",
            json!({"code":"SERVICE_UNAVAILABLE"}),
        ),
    }
}

fn browser_handoff_error(error: anyhow::Error) -> Response {
    match error.downcast_ref::<browser_handoff::Failure>() {
        Some(failure) => response(
            failure.status(),
            failure.message(),
            json!({"code":failure.code()}),
        ),
        None => response(
            503,
            "Unable to continue in the browser.",
            json!({"code":"SERVICE_UNAVAILABLE"}),
        ),
    }
}
fn private_continuation(r: &mut Response) {
    r.headers_mut()
        .insert("cache-control", "no-store".parse().unwrap());
    r.headers_mut()
        .insert("pragma", "no-cache".parse().unwrap());
    r.headers_mut()
        .insert("referrer-policy", "no-referrer".parse().unwrap());
}
fn continuation_cookie(
    h: &HeaderMap,
    r: &mut Response,
    name: &str,
    value: &str,
    ttl: u64,
    http_only: bool,
    domain: &str,
) {
    let secure = if auth::header(h, "x-forwarded-proto").eq_ignore_ascii_case("https") {
        "; Secure"
    } else {
        ""
    };
    let http_only = if http_only { "; HttpOnly" } else { "" };
    r.headers_mut().append(
        "set-cookie",
        format!("{name}={value}; Path=/; Max-Age={ttl}; SameSite=lax{domain}{secure}{http_only}")
            .parse()
            .unwrap(),
    );
}
