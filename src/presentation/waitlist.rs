use super::*;
use crate::domain::{
    models::waitlist::{AdminCreate, Filter, Join, StatusUpdate},
    services::{
        csv_import::{self, ImportFormat},
        waitlist,
    },
};

const PUBLIC: &str = "/apps/api/v1/waitlist";
const ADMIN: &str = "/apps/api/v1/admin/waitlist";
const ADMIN_IMPORT: &str = "/apps/api/v1/admin/waitlist/import";

pub fn route(path: &str) -> bool {
    path == PUBLIC || path == ADMIN || path.starts_with("/apps/api/v1/admin/waitlist/")
}
fn input<T: serde::de::DeserializeOwned>(body: &Bytes) -> anyhow::Result<T> {
    serde_json::from_slice(body).map_err(|_| waitlist::Failure::Invalid.into())
}
fn uses_option2_envelope(m: &Method, path: &str) -> bool {
    path == ADMIN_IMPORT
        || (path == ADMIN && *m == Method::POST)
        || (path.starts_with("/apps/api/v1/admin/waitlist/") && *m == Method::DELETE)
}
/// Public sign-up. The same answer is returned for new and repeated emails.
async fn join(s: &State, h: &HeaderMap, b: &Bytes, ip: &str) -> anyhow::Result<(u16, Value)> {
    let request = waitlist::validate(input::<Join>(b)?)?;
    if let Err(error) = auth::rate(s, h, ip, "waitlist", Some(&request.email), false).await {
        if error.to_string().starts_with("Too many") {
            anyhow::bail!(waitlist::Failure::RateLimited)
        }
        return Err(error);
    }
    let user = auth::session(s, h).await.ok().flatten().and_then(|u| {
        let own = waitlist::email(text(&u, "email")).as_deref() == Some(request.email.as_str());
        own.then(|| text(&u, "user_uuid_id").to_owned())
            .filter(|id| !id.is_empty())
    });
    waitlist::join(s, request, user).await?;
    Ok((202, Value::Null))
}

fn no_store(mut r: Response) -> Response {
    r.headers_mut()
        .insert("cache-control", "no-store".parse().unwrap());
    r
}

fn option2_error(error: anyhow::Error) -> Response {
    match error.downcast_ref::<waitlist::Failure>() {
        Some(failure) => no_store(envelope(
            failure.status(),
            failure.option2_code(),
            failure.message(),
            None,
            Value::Null,
        )),
        None => no_store(envelope(
            503,
            "waitlist_service_unavailable",
            "Waitlist service is unavailable.",
            None,
            Value::Null,
        )),
    }
}

async fn handle_option2_admin(
    s: &State,
    m: &Method,
    path: &str,
    q: Option<&str>,
    h: &HeaderMap,
    b: Bytes,
) -> Response {
    match (m.as_str(), path) {
        ("POST", ADMIN) => {
            let req = match input::<AdminCreate>(&b) {
                Ok(req) => req,
                Err(err) => return option2_error(err),
            };
            match waitlist::admin_create(s, req).await {
                Ok(entry) => no_store(envelope(
                    201,
                    "waitlist_entry_created",
                    "Waitlist entry created successfully.",
                    None,
                    serde_json::to_value(entry).unwrap_or(Value::Null),
                )),
                Err(err) => option2_error(err),
            }
        }
        ("POST", ADMIN_IMPORT) => {
            let dry_run = match csv_import::parse_dry_run(q) {
                Ok(v) => v,
                Err(msg) => {
                    return no_store(envelope(
                        400,
                        "invalid_waitlist_import",
                        msg,
                        None,
                        Value::Null,
                    ));
                }
            };
            let (format, payload) = match csv_import::extract_payload(h, b).await {
                Ok(v) => v,
                Err(msg) => {
                    return no_store(envelope(
                        400,
                        "invalid_waitlist_import",
                        msg,
                        None,
                        Value::Null,
                    ));
                }
            };
            let result = match format {
                ImportFormat::Json => match csv_import::parse_json_rows(&payload) {
                    Ok(rows) => waitlist::import_json(s, rows, dry_run).await,
                    Err(msg) => {
                        return no_store(envelope(
                            400,
                            "invalid_waitlist_import",
                            msg,
                            None,
                            Value::Null,
                        ));
                    }
                },
                ImportFormat::Csv => match csv_import::parse_csv(&payload) {
                    Ok((headers, rows)) => waitlist::import_csv(s, headers, rows, dry_run).await,
                    Err(msg) => {
                        return no_store(envelope(
                            400,
                            "invalid_waitlist_import",
                            msg,
                            None,
                            Value::Null,
                        ));
                    }
                },
            };
            match result {
                Ok(summary) => no_store(envelope(
                    200,
                    if dry_run {
                        "waitlist_import_preview"
                    } else {
                        "waitlist_import_completed"
                    },
                    if dry_run {
                        "Waitlist import dry run completed."
                    } else {
                        "Waitlist import completed."
                    },
                    None,
                    serde_json::to_value(summary).unwrap_or(Value::Null),
                )),
                Err(err) => option2_error(err),
            }
        }
        (_, ADMIN_IMPORT) => no_store(envelope(
            405,
            "method_not_allowed",
            "Method Not Allowed.",
            None,
            Value::Null,
        )),
        ("DELETE", _) if path.starts_with("/apps/api/v1/admin/waitlist/") => {
            let id = &path["/apps/api/v1/admin/waitlist/".len()..];
            match waitlist::delete(s, id).await {
                Ok(()) => no_store(envelope(
                    200,
                    "waitlist_entry_deleted",
                    "Waitlist entry deleted successfully.",
                    None,
                    json!({"id": id, "deleted": true}),
                )),
                Err(err) => option2_error(err),
            }
        }
        _ => no_store(envelope(
            405,
            "method_not_allowed",
            "Method Not Allowed.",
            None,
            Value::Null,
        )),
    }
}

pub async fn handle(
    s: &State,
    m: &Method,
    path: &str,
    q: Option<&str>,
    h: &HeaderMap,
    b: Bytes,
    ip: &str,
) -> Response {
    let option2 = uses_option2_envelope(m, path);
    if path != PUBLIC
        && let Err(error) = auth::verify(s, h, m.as_str(), true).await
    {
        if option2 {
            let code = if error.to_string().starts_with("Forbidden") {
                "admin_required"
            } else {
                "auth_required"
            };
            return no_store(envelope(
                403,
                code,
                "Administrator access is required.",
                None,
                Value::Null,
            ));
        }
        return no_store(response(
            403,
            "Administrator access is required.",
            json!({"code":if error.to_string().starts_with("Forbidden") {"ADMIN_REQUIRED"} else {"AUTH_REQUIRED"}}),
        ));
    }
    if option2 {
        return handle_option2_admin(s, m, path, q, h, b).await;
    }
    let result: anyhow::Result<(u16, Value)> = async {
        match (m.as_str(), path) {
            ("POST", PUBLIC) => join(s, h, &b, ip).await,
            ("GET", ADMIN) => {
                let filter: Filter = serde_urlencoded::from_str(q.unwrap_or(""))
                    .map_err(|_| waitlist::Failure::Invalid)?;
                Ok((
                    200,
                    serde_json::to_value(waitlist::entries(s, filter).await?)?,
                ))
            }
            ("PATCH", _) if path.starts_with("/apps/api/v1/admin/waitlist/") => {
                let id = &path["/apps/api/v1/admin/waitlist/".len()..];
                Ok((
                    200,
                    serde_json::to_value(
                        waitlist::update(s, id, input::<StatusUpdate>(&b)?).await?,
                    )?,
                ))
            }
            _ => Ok((405, json!({"code":"METHOD_NOT_ALLOWED"}))),
        }
    }
    .await;
    let r = match result {
        Ok((202, data)) => response(202, "Waitlist request received.", data),
        Ok((status, data)) => response(
            status,
            if status < 400 {
                "Success"
            } else {
                "Method Not Allowed"
            },
            data,
        ),
        Err(error) => match error.downcast_ref::<waitlist::Failure>() {
            Some(error) => response(
                error.status(),
                error.message(),
                json!({"code":error.code()}),
            ),
            None => response(
                503,
                "Waitlist service is unavailable.",
                json!({"code":"WAITLIST_SERVICE_UNAVAILABLE"}),
            ),
        },
    };
    no_store(r)
}
