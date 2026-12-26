use super::*;
use crate::domain::{
    models::platform_rules::{CreateRule, RuleFilter, UpdateRule},
    services::{
        csv_import::{self, ImportFormat},
        platform_rules,
    },
};

const ROOT: &str = "/apps/api/v1/admin/rules";
const IMPORT: &str = "/apps/api/v1/admin/rules/import";
const ITEM_PREFIX: &str = "/apps/api/v1/admin/rules/";

pub fn route(path: &str) -> bool {
    path == ROOT || path.starts_with(ITEM_PREFIX)
}

fn no_store(mut r: Response) -> Response {
    r.headers_mut()
        .insert("cache-control", "no-store".parse().unwrap());
    r
}

fn input<T: serde::de::DeserializeOwned>(body: &Bytes) -> anyhow::Result<T> {
    serde_json::from_slice(body).map_err(|_| platform_rules::Failure::Invalid.into())
}

fn map_error(error: anyhow::Error) -> Response {
    match error.downcast_ref::<platform_rules::Failure>() {
        Some(failure) => no_store(envelope(
            failure.status(),
            failure.code(),
            failure.message(),
            None,
            Value::Null,
        )),
        None => no_store(envelope(
            503,
            "platform_rules_service_unavailable",
            "Platform rules service is unavailable.",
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
) -> Response {
    let caller = match auth::verify(s, h, m.as_str(), true).await {
        Ok(user) => user,
        Err(error) => {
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
    };
    let actor_uuid_id = caller
        .as_ref()
        .and_then(|u| u["user_uuid_id"].as_str())
        .filter(|v| !v.is_empty())
        .map(str::to_owned);

    match (m.as_str(), path) {
        ("GET", ROOT) => {
            let filter: RuleFilter = match serde_urlencoded::from_str(q.unwrap_or("")) {
                Ok(v) => v,
                Err(_) => return map_error(platform_rules::Failure::Invalid.into()),
            };
            match platform_rules::list(s, filter).await {
                Ok(rules) => no_store(envelope(
                    200,
                    "platform_rules_listed",
                    "Platform rules retrieved successfully.",
                    None,
                    serde_json::to_value(rules).unwrap_or(Value::Null),
                )),
                Err(err) => map_error(err),
            }
        }
        ("POST", ROOT) => {
            let req = match input::<CreateRule>(&b) {
                Ok(v) => v,
                Err(err) => return map_error(err),
            };
            match platform_rules::create(s, req, actor_uuid_id).await {
                Ok(rule) => no_store(envelope(
                    201,
                    "platform_rule_created",
                    "Platform rule created successfully.",
                    None,
                    serde_json::to_value(rule).unwrap_or(Value::Null),
                )),
                Err(err) => map_error(err),
            }
        }
        ("POST", IMPORT) => {
            let dry_run = match csv_import::parse_dry_run(q) {
                Ok(v) => v,
                Err(msg) => {
                    return no_store(envelope(
                        400,
                        "invalid_platform_rules_import",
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
                        "invalid_platform_rules_import",
                        msg,
                        None,
                        Value::Null,
                    ));
                }
            };
            let result = match format {
                ImportFormat::Json => match csv_import::parse_json_rows(&payload) {
                    Ok(rows) => platform_rules::import_json(s, rows, dry_run, actor_uuid_id).await,
                    Err(msg) => {
                        return no_store(envelope(
                            400,
                            "invalid_platform_rules_import",
                            msg,
                            None,
                            Value::Null,
                        ));
                    }
                },
                ImportFormat::Csv => match csv_import::parse_csv(&payload) {
                    Ok((headers, rows)) => {
                        platform_rules::import_csv(s, headers, rows, dry_run, actor_uuid_id).await
                    }
                    Err(msg) => {
                        return no_store(envelope(
                            400,
                            "invalid_platform_rules_import",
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
                        "platform_rules_import_preview"
                    } else {
                        "platform_rules_import_completed"
                    },
                    if dry_run {
                        "Platform rules import dry run completed."
                    } else {
                        "Platform rules import completed."
                    },
                    None,
                    serde_json::to_value(summary).unwrap_or(Value::Null),
                )),
                Err(err) => map_error(err),
            }
        }
        (_, IMPORT) => no_store(envelope(
            405,
            "method_not_allowed",
            "Method Not Allowed.",
            None,
            Value::Null,
        )),
        ("PATCH", _) if path.starts_with(ITEM_PREFIX) => {
            let id = &path[ITEM_PREFIX.len()..];
            let req = match input::<UpdateRule>(&b) {
                Ok(v) => v,
                Err(err) => return map_error(err),
            };
            match platform_rules::update(s, id, req, actor_uuid_id).await {
                Ok(rule) => no_store(envelope(
                    200,
                    "platform_rule_updated",
                    "Platform rule updated successfully.",
                    None,
                    serde_json::to_value(rule).unwrap_or(Value::Null),
                )),
                Err(err) => map_error(err),
            }
        }
        ("DELETE", _) if path.starts_with(ITEM_PREFIX) => {
            let id = &path[ITEM_PREFIX.len()..];
            match platform_rules::delete(s, id).await {
                Ok(()) => no_store(envelope(
                    200,
                    "platform_rule_deleted",
                    "Platform rule deleted successfully.",
                    None,
                    json!({"id": id, "deleted": true}),
                )),
                Err(err) => map_error(err),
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
