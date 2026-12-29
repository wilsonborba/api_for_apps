use super::*;
use crate::dal::remote::fsm::FsmDownloadError;
use crate::domain::support::{self, SupportError};
use axum::body::Body;
use axum::http::header::{CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_LENGTH, CONTENT_TYPE, ETAG};

fn envelope(status: u16, code: &str, text: &str, data: Value) -> Response {
    (
        StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
        axum::Json(json!({
            "message": {
                "code": code,
                "text": text,
            },
            "data": data,
        })),
    )
        .into_response()
}

fn error_envelope(err: SupportError) -> Response {
    match err {
        SupportError::NotFound => envelope(
            404,
            "support_ticket_not_found",
            "Support ticket not found.",
            Value::Null,
        ),
        SupportError::Forbidden(code, text) => envelope(403, code, text, Value::Null),
        SupportError::Validation(code, text) => envelope(422, code, text, Value::Null),
        SupportError::UpstreamFailed(code, text) => envelope(502, code, text, Value::Null),
        SupportError::Internal => envelope(
            500,
            "support_internal_error",
            "Support ticket operation failed.",
            Value::Null,
        ),
    }
}

fn parse_option2_json(b: &Bytes) -> Result<Value, Box<Response>> {
    serde_json::from_slice(b).map_err(|_| {
        Box::new(envelope(
            422,
            "invalid_json_body",
            "Request body must be valid JSON.",
            Value::Null,
        ))
    })
}

fn is_new_support_route(m: &Method, path: &str, parts: &[&str]) -> bool {
    (path.starts_with("attachments/") && *m == Method::GET)
        || (parts.len() == 3
            && parts[0] == "tickets"
            && parts[2] == "status"
            && *m == Method::PATCH)
        || (parts.len() == 2 && parts[0] == "tickets" && *m == Method::PATCH)
        || (parts.len() == 3
            && parts[0] == "tickets"
            && parts[2] == "internal-notes"
            && *m == Method::POST)
}

pub async fn handle(
    s: &State,
    m: &Method,
    path: &str,
    q: Option<&str>,
    h: &HeaderMap,
    b: Bytes,
) -> Response {
    let parts: Vec<_> = path.split('/').collect();
    if is_new_support_route(m, path, &parts) {
        return handle_extended(s, m, path, &parts, h, b).await;
    }
    if let Err(e) = auth::verify(s, h, m.as_str(), false).await {
        return detail(403, &e.to_string());
    }
    let u = match auth::session(s, h).await {
        Ok(Some(u)) if u["user_uuid_id"].is_string() => u,
        _ => return detail(403, "Support tickets require an authenticated user session"),
    };
    let contract_path = if path.starts_with("tickets/") && path.ends_with("/messages") {
        "/apps/support/v1/tickets/{ticket_id}/messages".to_owned()
    } else {
        format!("/apps/support/v1/{path}")
    };
    if let Some(r) = super::validation::request(m.as_str(), &contract_path, h, &b) {
        return r;
    }
    let admin = u["access_level"] == 1;
    if path == "attachments" && m == Method::POST {
        return attachment(s, &u, h, b).await;
    }
    if parts.first() != Some(&"tickets") {
        return detail(404, "Not Found");
    }
    if path == "tickets" && m == Method::GET {
        let params: std::collections::HashMap<_, _> =
            url::form_urlencoded::parse(q.unwrap_or("").as_bytes())
                .into_owned()
                .collect();
        if params
            .get("source_app")
            .is_some_and(|v| v.chars().count() > 64)
            || params.get("status").is_some_and(|v| v.chars().count() > 32)
        {
            return detail(422, "Support filter exceeds maximum length");
        }
        if let Some(status) = params.get("status")
            && !status.is_empty()
            && !support::VALID_STATUSES.contains(&status.as_str())
        {
            return response(
                400,
                "Invalid status filter. Expected one of ('open', 'pending', 'resolved', 'closed').",
                Value::Null,
            );
        }
        let page = |key: &str, default: i64, range: std::ops::RangeInclusive<i64>| {
            params.get(key).map_or(Some(default), |v| {
                v.parse::<i64>().ok().filter(|v| range.contains(v))
            })
        };
        let (Some(limit), Some(offset)) =
            (page("limit", 50, 1..=100), page("offset", 0, 0..=10_000))
        else {
            return detail(422, "Support pagination is outside the allowed range");
        };
        let source_app = params
            .get("source_app")
            .map(|a| support::normalize_source_app(a))
            .filter(|a| !a.is_empty());
        let status = params.get("status").filter(|a| !a.is_empty());
        let owner = (!admin).then(|| text(&u, "user_uuid_id"));
        return match s
            .db
            .support_tickets(
                owner,
                source_app.as_deref(),
                status.map(String::as_str),
                limit,
                offset,
            )
            .await
        {
            Ok(ts) => {
                let enriched = futures_util::future::join_all(ts.into_iter().map(|t| async {
                    let mut item = support::with_user_uuid_id(t);
                    if let Some(tid) = item["id"].as_str()
                        && let Some(doc) = s.support.get(tid).await
                    {
                        if let Some(subject) = doc.get("subject").filter(|v| !v.is_null()) {
                            item["subject"] = subject.clone();
                        }
                    }
                    item
                }))
                .await;
                response(
                    200,
                    "Support tickets retrieved successfully.",
                    json!(enriched),
                )
            }
            Err(_) => response(400, "Failed to retrieve support tickets.", Value::Null),
        };
    }
    let body = if m == Method::POST {
        match parse(&b) {
            Ok(v) => v,
            Err(r) => return *r,
        }
    } else {
        Value::Null
    };
    if m == Method::POST
        && (!valid_string(&body, "body", 1, 8000, false)
            || !valid_string(&body, "attachment_reference", 0, 2000, true))
    {
        return detail(422, "Invalid support message");
    }
    let result: anyhow::Result<(u16, &str, Value)> = async {
        if path == "tickets" && m == Method::POST {
            if !valid_string(&body, "source_app", 2, 64, false)
                || !valid_string(&body, "subject", 0, 200, true)
            {
                return Ok((422, "Invalid support ticket", Value::Null));
            }
            if let Some(cat) = body.get("category")
                && !cat.is_null()
                && !cat
                    .as_str()
                    .is_some_and(|v| support::VALID_CATEGORIES.contains(&v.trim()))
            {
                return Ok((422, "Invalid support ticket", Value::Null));
            }
            if let Some(prio) = body.get("priority")
                && !prio.is_null()
                && !prio
                    .as_str()
                    .is_some_and(|v| support::VALID_PRIORITIES.contains(&v.trim()))
            {
                return Ok((422, "Invalid support ticket", Value::Null));
            }
            return Ok(match support::create(s, &u, &body).await? {
                Some(ticket) => (201, "Support ticket created successfully.", ticket),
                None => (422, "Unknown source application.", Value::Null),
            });
        }
        let id = *parts
            .get(1)
            .ok_or_else(|| anyhow::anyhow!("Support ticket not found."))?;
        if parts.len() == 2 && m == Method::GET {
            return Ok((
                200,
                "Support ticket retrieved successfully.",
                support::get(s, id, &u).await?,
            ));
        }
        if parts.len() == 3 && parts[2] == "messages" && m == Method::POST {
            return Ok((
                201,
                "Message posted successfully.",
                support::reply(s, id, &u, &body).await?,
            ));
        }
        if parts.len() == 3 && parts[2] == "read" && m == Method::PATCH {
            let out = support::mark(s, id, None, &u).await?;
            return Ok((
                200,
                "Support ticket marked as read.",
                json!({"messages_marked_read": out["count"]}),
            ));
        }
        if parts.len() == 5 && parts[2] == "messages" && parts[4] == "read" && m == Method::PATCH {
            let out = support::mark(s, id, Some(parts[3]), &u).await?;
            return Ok(if out["found"] == true {
                (200, "Message marked as read.", Value::Null)
            } else {
                (
                    404,
                    "Message not found on this support ticket.",
                    Value::Null,
                )
            });
        }
        Ok((405, "Method Not Allowed", Value::Null))
    }
    .await;
    match result {
        Ok((status, msg, v)) => response(status, msg, v),
        Err(e) if e.to_string() == "Support ticket not found." => {
            response(404, "Support ticket not found.", Value::Null)
        }
        Err(_) => response(
            400,
            if path == "tickets" {
                "Failed to create the support ticket."
            } else if parts.get(2) == Some(&"messages") {
                "Failed to post the message."
            } else {
                "Failed to retrieve the support ticket."
            },
            Value::Null,
        ),
    }
}

async fn handle_extended(
    s: &State,
    m: &Method,
    path: &str,
    parts: &[&str],
    h: &HeaderMap,
    b: Bytes,
) -> Response {
    let u = match auth::verify_user_session(s, h, m.as_str()).await {
        Ok(u) if u["user_uuid_id"].is_string() => u,
        _ => {
            return envelope(
                403,
                "authentication_required",
                "Support operations require an authenticated user session and valid CSRF token.",
                Value::Null,
            );
        }
    };
    if path.starts_with("attachments/") && *m == Method::GET {
        let raw_ref = &path["attachments/".len()..];
        return download_attachment(s, &u, raw_ref).await;
    }
    if parts.len() == 3 && parts[0] == "tickets" && parts[2] == "status" && *m == Method::PATCH {
        if parts[1].is_empty() {
            return error_envelope(SupportError::NotFound);
        }
        let body = match parse_option2_json(&b) {
            Ok(v) => v,
            Err(r) => return *r,
        };
        return match support::update_status(s, parts[1], &u, &body).await {
            Ok(ticket) => envelope(
                200,
                "support_ticket_status_updated",
                "Support ticket status updated successfully.",
                ticket,
            ),
            Err(err) => error_envelope(err),
        };
    }
    if parts.len() == 2 && parts[0] == "tickets" && *m == Method::PATCH {
        if u["access_level"] != 1 {
            return envelope(
                403,
                "admin_required",
                "Administrator access is required.",
                Value::Null,
            );
        }
        if parts[1].is_empty() {
            return error_envelope(SupportError::NotFound);
        }
        let body = match parse_option2_json(&b) {
            Ok(v) => v,
            Err(r) => return *r,
        };
        return match support::update_metadata(s, parts[1], &u, &body).await {
            Ok(ticket) => envelope(
                200,
                "support_ticket_updated",
                "Support ticket metadata updated successfully.",
                ticket,
            ),
            Err(err) => error_envelope(err),
        };
    }
    if parts.len() == 3
        && parts[0] == "tickets"
        && parts[2] == "internal-notes"
        && *m == Method::POST
    {
        if u["access_level"] != 1 {
            return envelope(
                403,
                "admin_required",
                "Administrator access is required.",
                Value::Null,
            );
        }
        if parts[1].is_empty() {
            return error_envelope(SupportError::NotFound);
        }
        let body = match parse_option2_json(&b) {
            Ok(v) => v,
            Err(r) => return *r,
        };
        return match support::add_internal_note(s, parts[1], &u, &body).await {
            Ok(note) => envelope(
                201,
                "internal_note_created",
                "Internal note added successfully.",
                note,
            ),
            Err(err) => error_envelope(err),
        };
    }
    envelope(404, "not_found", "Not Found.", Value::Null)
}

async fn download_attachment(s: &State, u: &Value, raw_ref: &str) -> Response {
    let attachment_ref = match support::validate_attachment_ref(raw_ref) {
        Ok(v) => v,
        Err(err) => return error_envelope(err),
    };
    if let Err(err) = support::authorize_attachment(s, &attachment_ref, u).await {
        return error_envelope(err);
    }
    let upstream = match crate::dal::remote::fsm::download_support_attachment(
        &s.client,
        &s.settings,
        &attachment_ref,
    )
    .await
    {
        Ok(resp) => resp,
        Err(FsmDownloadError::NotConfigured) => {
            return envelope(
                503,
                "attachment_storage_not_configured",
                "Attachment storage is not configured.",
                Value::Null,
            );
        }
        Err(FsmDownloadError::NotFound) => {
            return envelope(
                404,
                "attachment_not_found",
                "Attachment not found.",
                Value::Null,
            );
        }
        Err(FsmDownloadError::UpstreamFailed) => {
            return envelope(
                502,
                "attachment_fetch_failed",
                "Failed to retrieve the attachment.",
                Value::Null,
            );
        }
    };
    let content_type = safe_content_type(
        upstream
            .headers()
            .get(CONTENT_TYPE)
            .and_then(|v| v.to_str().ok()),
    );
    let content_disposition = safe_content_disposition(
        upstream
            .headers()
            .get(CONTENT_DISPOSITION)
            .and_then(|v| v.to_str().ok()),
        &attachment_ref,
    );
    let content_length = upstream.headers().get(CONTENT_LENGTH).cloned();
    let etag = upstream.headers().get(ETAG).cloned();
    let stream = upstream.bytes_stream();
    let mut builder = axum::http::Response::builder()
        .status(StatusCode::OK)
        .header(CONTENT_TYPE, content_type)
        .header(CONTENT_DISPOSITION, content_disposition)
        .header(
            "access-control-expose-headers",
            "Content-Disposition, Content-Length, ETag",
        )
        .header("x-content-type-options", "nosniff")
        .header(CACHE_CONTROL, "private, no-store");
    if let Some(len) = content_length {
        builder = builder.header(CONTENT_LENGTH, len);
    }
    if let Some(tag) = etag {
        builder = builder.header(ETAG, tag);
    }
    builder.body(Body::from_stream(stream)).unwrap_or_else(|_| {
        envelope(
            502,
            "attachment_fetch_failed",
            "Failed to retrieve the attachment.",
            Value::Null,
        )
    })
}

fn safe_content_type(raw: Option<&str>) -> &'static str {
    let essence = raw
        .unwrap_or("")
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    match essence.as_str() {
        "image/png" => "image/png",
        "image/jpeg" => "image/jpeg",
        "image/webp" => "image/webp",
        "image/gif" => "image/gif",
        "image/bmp" => "image/bmp",
        "image/avif" => "image/avif",
        "application/pdf" => "application/pdf",
        "text/plain" => "text/plain; charset=utf-8",
        "text/csv" => "text/csv; charset=utf-8",
        "text/markdown" => "text/markdown; charset=utf-8",
        "application/json" => "application/json",
        "application/zip" => "application/zip",
        "application/gzip" => "application/gzip",
        "application/x-tar" => "application/x-tar",
        "application/x-7z-compressed" => "application/x-7z-compressed",
        "application/rtf" => "application/rtf",
        "application/msword" => "application/msword",
        "application/vnd.ms-excel" => "application/vnd.ms-excel",
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet" => {
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
        }
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document" => {
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document"
        }
        "application/vnd.openxmlformats-officedocument.presentationml.presentation" => {
            "application/vnd.openxmlformats-officedocument.presentationml.presentation"
        }
        "video/mp4" => "video/mp4",
        "video/webm" => "video/webm",
        "audio/mpeg" => "audio/mpeg",
        "audio/ogg" => "audio/ogg",
        "audio/wav" => "audio/wav",
        "audio/mp4" => "audio/mp4",
        "audio/webm" => "audio/webm",
        _ => "application/octet-stream",
    }
}

fn extract_filename(disposition: &str) -> Option<String> {
    for part in disposition.split(';').skip(1) {
        let trimmed = part.trim();
        let lower = trimmed.to_ascii_lowercase();
        if lower.starts_with("filename*=") {
            let value = trimmed["filename*=".len()..].trim().trim_matches('"');
            let encoded = value.split("''").nth(1).unwrap_or(value);
            if let Ok(decoded) = percent_encoding::percent_decode_str(encoded).decode_utf8() {
                return Some(decoded.into_owned());
            }
        }
    }
    for part in disposition.split(';').skip(1) {
        let trimmed = part.trim();
        let lower = trimmed.to_ascii_lowercase();
        if lower.starts_with("filename=") {
            return Some(
                trimmed["filename=".len()..]
                    .trim()
                    .trim_matches('"')
                    .to_owned(),
            );
        }
    }
    None
}

fn sanitize_filename(name: &str) -> String {
    let base = name.rsplit(['/', '\\']).next().unwrap_or("").trim();
    let cleaned: String = base
        .chars()
        .filter(|c| {
            (c.is_ascii_graphic() || *c == ' ') && *c != '"' && *c != ';' && *c != '/' && *c != '\\'
        })
        .take(180)
        .collect();
    let cleaned = cleaned.trim_matches('.').trim();
    if cleaned.is_empty() {
        "attachment".to_owned()
    } else {
        cleaned.to_owned()
    }
}

fn safe_content_disposition(raw: Option<&str>, fallback_ref: &str) -> String {
    let candidate = raw
        .and_then(extract_filename)
        .unwrap_or_else(|| fallback_ref.to_owned());
    let safe = sanitize_filename(&candidate);
    format!("attachment; filename=\"{safe}\"")
}

async fn attachment(s: &State, u: &Value, h: &HeaderMap, b: Bytes) -> Response {
    let boundary = match multer::parse_boundary(auth::header(h, "content-type")) {
        Ok(v) => v,
        Err(_) => return detail(422, "Invalid multipart attachment"),
    };
    let input = futures_util::stream::once(async move { Ok::<_, std::convert::Infallible>(b) });
    let mut multipart = multer::Multipart::new(input, boundary);
    let mut file = None;
    while let Ok(Some(field)) = multipart.next_field().await {
        if field.name() != Some("file") {
            continue;
        }
        let name = field.file_name().unwrap_or("attachment").to_owned();
        let mime = field
            .content_type()
            .map(ToString::to_string)
            .unwrap_or_else(|| "application/octet-stream".to_owned());
        if let Ok(data) = field.bytes().await {
            file = Some((name, mime, data));
        }
        break;
    }
    let Some((name, mime, data)) = file else {
        return detail(422, "File is required");
    };
    if data.is_empty() {
        return envelope(
            422,
            "empty_attachment",
            "Attachment file must not be empty.",
            Value::Null,
        );
    }
    if data.len() > 15 * 1024 * 1024 {
        return response(
            400,
            "Attachment exceeds the maximum allowed size.",
            Value::Null,
        );
    }
    let key = s.settings.get("SUPPORT_FSM_APP_KEY");
    if key.is_empty() {
        return response(503, "Attachment storage is not configured.", Value::Null);
    }
    let result = crate::dal::remote::fsm::upload_support_attachment(
        &s.client,
        &s.settings,
        &format!("user-{}", text(u, "user_uuid_id")),
        name,
        &mime,
        data.to_vec(),
    )
    .await;
    match result {
        Ok(key) => response(
            201,
            "Attachment uploaded successfully.",
            json!({"attachment_reference": key}),
        ),
        Err(_) => response(502, "Failed to upload the attachment.", Value::Null),
    }
}
