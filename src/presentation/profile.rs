//! Presentation handlers for unified user profile and avatar routes under `/user/`.
use super::*;
use crate::domain::{models::profile::ProfilePatch, services::profile};

const PROFILE_PATH: &str = "/user/profile/v1/";
const AVATAR_COLLECTION: &str = "/user/avatar/v1/";
const AVATAR_PREFIX: &str = "/user/avatar/v1/";

pub fn route(path: &str) -> bool {
    path == PROFILE_PATH || path == AVATAR_COLLECTION || path.starts_with(AVATAR_PREFIX)
}

fn envelope(status: u16, code: &str, text: &str, details: Option<Value>, data: Value) -> Response {
    let mut message = json!({"code": code, "text": text});
    if let Some(details) = details {
        message["details"] = details;
    }
    let mut response = (
        StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
        axum::Json(json!({"message": message, "data": data})),
    )
        .into_response();
    response
        .headers_mut()
        .insert("cache-control", "no-store".parse().unwrap());
    response
}

fn failure_response(error: &anyhow::Error) -> Response {
    match error.downcast_ref::<profile::Failure>() {
        Some(failure) => envelope(
            failure.status(),
            failure.code(),
            failure.message(),
            failure.details(),
            Value::Null,
        ),
        None => envelope(
            503,
            "profile_storage_unavailable",
            "Profile service is unavailable.",
            None,
            Value::Null,
        ),
    }
}

async fn require_session(s: &State, h: &HeaderMap, mutate: bool) -> Result<Value, Response> {
    let user = match auth::session(s, h).await {
        Ok(Some(user)) if user["user_uuid_id"].as_str().is_some_and(|v| !v.is_empty()) => user,
        Ok(_) => {
            return Err(envelope(
                401,
                "authentication_required",
                "Authentication is required.",
                None,
                Value::Null,
            ));
        }
        Err(_) => {
            return Err(envelope(
                503,
                "session_unavailable",
                "Session lookup is temporarily unavailable.",
                None,
                Value::Null,
            ));
        }
    };
    if mutate {
        let cookie_csrf =
            auth::cookie(h, &s.settings.get("CSRF_COOKIE_KEY_NAME")).unwrap_or_default();
        let header_csrf = auth::header(h, "x-csrf-token");
        let session_csrf = user["csrf_token"].as_str().unwrap_or("");
        if cookie_csrf.is_empty()
            || !auth::same_secret(header_csrf, &cookie_csrf)
            || !auth::same_secret(session_csrf, &cookie_csrf)
        {
            return Err(envelope(
                403,
                "csrf_invalid",
                "A valid CSRF token is required.",
                None,
                Value::Null,
            ));
        }
    }
    Ok(user)
}

fn etag_matches(header_value: &str, current_etag: &str) -> bool {
    let target = current_etag.trim().trim_start_matches("W/").trim();
    header_value.split(',').any(|candidate| {
        let candidate = candidate.trim();
        candidate == "*" || candidate.trim_start_matches("W/").trim() == target
    })
}

pub async fn handle(
    s: &State,
    m: &Method,
    path: &str,
    q: Option<&str>,
    h: &HeaderMap,
    b: Bytes,
) -> Response {
    if path == PROFILE_PATH {
        return match *m {
            Method::GET => get_profile(s, h).await,
            Method::PATCH => patch_profile(s, h, b).await,
            _ => envelope(
                405,
                "method_not_allowed",
                "Method Not Allowed.",
                None,
                Value::Null,
            ),
        };
    }

    if path == AVATAR_COLLECTION {
        return match *m {
            Method::POST => upload_avatar(s, h, b).await,
            Method::DELETE => delete_avatar(s, h).await,
            _ => envelope(
                405,
                "method_not_allowed",
                "Method Not Allowed.",
                None,
                Value::Null,
            ),
        };
    }

    if let Some(user_uuid_id) = path.strip_prefix(AVATAR_PREFIX) {
        if user_uuid_id.is_empty() || user_uuid_id.contains('/') {
            return envelope(404, "not_found", "Not Found.", None, Value::Null);
        }
        return match *m {
            Method::GET => get_avatar(s, user_uuid_id, q, h).await,
            _ => envelope(
                405,
                "method_not_allowed",
                "Method Not Allowed.",
                None,
                Value::Null,
            ),
        };
    }

    envelope(404, "not_found", "Not Found.", None, Value::Null)
}

async fn get_profile(s: &State, h: &HeaderMap) -> Response {
    let user = match require_session(s, h, false).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let user_uuid_id = text(&user, "user_uuid_id");
    match profile::get_profile(s, user_uuid_id).await {
        Ok(data) => {
            let mut out = envelope(
                200,
                "profile_retrieved",
                "User profile retrieved successfully.",
                None,
                serde_json::to_value(data).unwrap_or(Value::Null),
            );
            auth_routes::sync_browser_csrf_cookie(s, h, &mut out, &user);
            out
        }
        Err(error) => failure_response(&error),
    }
}

async fn patch_profile(s: &State, h: &HeaderMap, b: Bytes) -> Response {
    let user = match require_session(s, h, true).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let content_type = auth::header(h, "content-type")
        .split(';')
        .next()
        .unwrap_or("")
        .trim();
    if !content_type.is_empty()
        && content_type != "application/json"
        && !content_type.ends_with("+json")
    {
        return envelope(
            422,
            "invalid_profile_data",
            "Request body must be a valid JSON object.",
            None,
            Value::Null,
        );
    }
    let patch: ProfilePatch = match serde_json::from_slice(&b) {
        Ok(patch) => patch,
        Err(error) => {
            return envelope(
                422,
                "invalid_profile_data",
                "Invalid profile update payload.",
                Some(json!({"reason": error.to_string()})),
                Value::Null,
            );
        }
    };
    let user_uuid_id = text(&user, "user_uuid_id");
    match profile::patch_profile(s, user_uuid_id, patch).await {
        Ok(data) => envelope(
            200,
            "profile_updated",
            "User profile updated successfully.",
            None,
            serde_json::to_value(data).unwrap_or(Value::Null),
        ),
        Err(error) => failure_response(&error),
    }
}

async fn upload_avatar(s: &State, h: &HeaderMap, b: Bytes) -> Response {
    let user = match require_session(s, h, true).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let boundary = match multer::parse_boundary(auth::header(h, "content-type")) {
        Ok(boundary) => boundary,
        Err(_) => {
            return envelope(
                422,
                "invalid_avatar_upload",
                "Request must be multipart/form-data with a file field.",
                None,
                Value::Null,
            );
        }
    };
    let input = futures_util::stream::once(async move { Ok::<_, std::convert::Infallible>(b) });
    let mut multipart = multer::Multipart::new(input, boundary);
    let mut file_bytes = None;
    while let Ok(Some(field)) = multipart.next_field().await {
        if field.name() != Some("file") {
            continue;
        }
        match field.bytes().await {
            Ok(data) => {
                file_bytes = Some(data);
            }
            Err(_) => {
                return envelope(
                    422,
                    "invalid_avatar_upload",
                    "Failed to read avatar file field.",
                    None,
                    Value::Null,
                );
            }
        }
        break;
    }
    let Some(data) = file_bytes else {
        return envelope(
            422,
            "invalid_avatar_upload",
            "Multipart field 'file' is required.",
            None,
            Value::Null,
        );
    };
    let user_uuid_id = text(&user, "user_uuid_id");
    match profile::upload_avatar(s, user_uuid_id, data.to_vec()).await {
        Ok(data) => envelope(
            201,
            "avatar_uploaded",
            "Avatar uploaded successfully.",
            None,
            serde_json::to_value(data).unwrap_or(Value::Null),
        ),
        Err(error) => failure_response(&error),
    }
}

async fn delete_avatar(s: &State, h: &HeaderMap) -> Response {
    let user = match require_session(s, h, true).await {
        Ok(user) => user,
        Err(response) => return response,
    };
    let user_uuid_id = text(&user, "user_uuid_id");
    match profile::delete_avatar(s, user_uuid_id).await {
        Ok(data) => envelope(
            200,
            "avatar_removed",
            "Avatar removed successfully.",
            None,
            serde_json::to_value(data).unwrap_or(Value::Null),
        ),
        Err(error) => failure_response(&error),
    }
}

fn version_query_param(query: Option<&str>) -> Option<String> {
    query.and_then(|raw| {
        url::form_urlencoded::parse(raw.as_bytes())
            .find(|(key, _)| key == "v")
            .map(|(_, value)| value.trim().to_owned())
            .filter(|value| !value.is_empty())
    })
}

fn apply_avatar_cors_headers(headers: &mut HeaderMap, include_etag_expose: bool) {
    headers.insert("access-control-allow-origin", "*".parse().unwrap());
    headers.insert(
        "cross-origin-resource-policy",
        "cross-origin".parse().unwrap(),
    );
    headers.insert("vary", "Origin".parse().unwrap());
    if include_etag_expose {
        headers.insert("access-control-expose-headers", "ETag".parse().unwrap());
    }
}

async fn get_avatar(s: &State, user_uuid_id: &str, q: Option<&str>, h: &HeaderMap) -> Response {
    let requested_version = version_query_param(q);
    match profile::fetch_avatar(s, user_uuid_id, requested_version.as_deref()).await {
        Ok(stream) => {
            let cache_control = if requested_version.as_deref() == Some(stream.reference.as_str()) {
                "public, max-age=31536000, immutable"
            } else {
                "public, max-age=60, must-revalidate"
            };
            let if_none_match = auth::header(h, "if-none-match");
            if !if_none_match.is_empty() && etag_matches(if_none_match, &stream.etag) {
                let mut response = (
                    StatusCode::NOT_MODIFIED,
                    [
                        ("cache-control", cache_control),
                        ("etag", stream.etag.as_str()),
                    ],
                )
                    .into_response();
                apply_avatar_cors_headers(response.headers_mut(), true);
                return response;
            }
            let mut response = (StatusCode::OK, stream.bytes).into_response();
            let headers = response.headers_mut();
            if let Ok(content_type) = stream.content_type.parse() {
                headers.insert("content-type", content_type);
            }
            headers.insert("cache-control", cache_control.parse().unwrap());
            if let Ok(etag) = stream.etag.parse() {
                headers.insert("etag", etag);
            }
            headers.insert("x-content-type-options", "nosniff".parse().unwrap());
            apply_avatar_cors_headers(headers, true);
            response
        }
        Err(error) => {
            let mut response = failure_response(&error);
            apply_avatar_cors_headers(response.headers_mut(), false);
            response
        }
    }
}
