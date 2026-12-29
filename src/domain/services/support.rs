use crate::domain::State;
use anyhow::{Result, bail};
use serde_json::{Value, json};

pub const VALID_STATUSES: &[&str] = &["open", "pending", "resolved", "closed"];
pub const OWNER_STATUSES: &[&str] = &["open", "closed"];
pub const VALID_CATEGORIES: &[&str] = &["bug", "account", "feature", "general"];
pub const VALID_PRIORITIES: &[&str] = &["low", "normal", "high", "urgent"];

#[derive(Debug)]
pub enum SupportError {
    NotFound,
    Forbidden(&'static str, &'static str),
    Validation(&'static str, &'static str),
    UpstreamFailed(&'static str, &'static str),
    Internal,
}

pub fn timestamp() -> String {
    chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string()
}

pub fn with_user_uuid_id(mut t: Value) -> Value {
    if let Some(obj) = t.as_object_mut()
        && let Some(uid) = obj.get("user_id").cloned()
    {
        obj.insert("user_uuid_id".into(), uid);
    }
    t
}

fn message(body: &Value, admin: bool) -> Value {
    json!({
        "id": uuid::Uuid::new_v4().to_string(),
        "sender": if admin { "admin" } else { "user" },
        "body": body["body"].as_str().unwrap_or("").trim(),
        "attachment_reference": body["attachment_reference"],
        "timestamp": timestamp(),
        "read": false,
    })
}

fn emit_lifecycle_event(
    s: &State,
    event: &'static str,
    ticket: &Value,
    actor: &Value,
    suffix: &str,
) {
    let ticket_id = ticket["id"].as_str().unwrap_or("").to_owned();
    let source_app = ticket["source_app"].as_str().unwrap_or("").to_owned();
    let user_uuid_id = ticket["user_id"]
        .as_str()
        .or_else(|| ticket["user_uuid_id"].as_str())
        .unwrap_or("")
        .to_owned();
    let actor_user_uuid_id = actor["user_uuid_id"].as_str().unwrap_or("").to_owned();
    if ticket_id.is_empty() || user_uuid_id.is_empty() {
        return;
    }
    let status = ticket["status"].as_str().unwrap_or("open").to_owned();
    let category = ticket["category"].as_str().unwrap_or("general").to_owned();
    let priority = ticket["priority"].as_str().unwrap_or("normal").to_owned();
    let event_time = timestamp();
    let idempotency_key = if suffix.is_empty() {
        format!("support:{ticket_id}:{event}")
    } else {
        format!("support:{ticket_id}:{event}:{suffix}")
    };
    crate::dal::remote::reports::emit_support_ticket_event(
        s.client.clone(),
        &s.settings,
        crate::dal::remote::reports::SupportTicketEvent {
            event,
            ticket_id,
            source_app,
            user_uuid_id,
            actor_user_uuid_id,
            status,
            category,
            priority,
            event_time,
            idempotency_key,
        },
    );
}

pub async fn require(s: &State, id: &str, user: &str, admin: bool) -> Result<Value> {
    let t =
        s.db.find("defaultdb_support_ticket", "id", &json!(id))
            .await?
            .ok_or_else(|| anyhow::anyhow!("Support ticket not found."))?;
    if !admin && t["user_id"] != user {
        bail!("Support ticket not found.")
    }
    Ok(t)
}

/// Normalizes common application aliases to canonical central catalog IDs.
pub fn normalize_source_app(raw: &str) -> String {
    let cleaned = raw.trim().to_lowercase();
    match cleaned.as_str() {
        "support" => "supports".to_owned(),
        "asodya" | "asodya-domain" => "domain".to_owned(),
        "oryza-elo" => "oryzaelo".to_owned(),
        _ => cleaned,
    }
}

/// Opens a ticket for a registered application; `None` when `source_app` is
/// not in the central app catalog (the database foreign key enforces the same).
pub async fn create(s: &State, u: &Value, b: &Value) -> Result<Option<Value>> {
    let source_app = normalize_source_app(b["source_app"].as_str().unwrap_or(""));
    if !crate::dal::local::plans::app_exists(&s.db, &source_app).await? {
        return Ok(None);
    }
    let category = match b.get("category") {
        None | Some(Value::Null) => "general",
        Some(Value::String(v)) if VALID_CATEGORIES.contains(&v.trim()) => v.trim(),
        _ => bail!("Invalid support ticket metadata."),
    };
    let priority = match b.get("priority") {
        None | Some(Value::Null) => "normal",
        Some(Value::String(v)) if VALID_PRIORITIES.contains(&v.trim()) => v.trim(),
        _ => bail!("Invalid support ticket metadata."),
    };
    let id = uuid::Uuid::new_v4().to_string();
    let now = timestamp();
    let mut t =
        s.db.insert(
            "defaultdb_support_ticket",
            &json!({
                "id": id,
                "user_id": u["user_uuid_id"],
                "source_app": source_app,
                "status": "open",
                "category": category,
                "priority": priority,
                "created_at": now,
                "updated_at": now,
            }),
        )
        .await?;
    let m = message(b, false);
    let doc = json!({
        "ticket_id": id,
        "subject": b["subject"].as_str().map(str::trim),
        "messages": [m],
        "internal_notes": [],
        "extra": {},
    });
    if !s.support.put(&id, doc.clone()).await {
        tracing::warn!("Support opening message storage failed")
    };
    emit_lifecycle_event(s, "created", &t, u, "");
    t = with_user_uuid_id(t);
    t["subject"] = doc["subject"].clone();
    t["messages"] = doc["messages"].clone();
    Ok(Some(t))
}

pub async fn get(s: &State, id: &str, u: &Value) -> Result<Value> {
    let admin = u["access_level"] == 1;
    let mut t = require(s, id, u["user_uuid_id"].as_str().unwrap_or(""), admin).await?;
    t = with_user_uuid_id(t);
    let d = s.support.get(id).await.unwrap_or(json!({}));
    t["subject"] = d["subject"].clone();
    t["messages"] = d.get("messages").cloned().unwrap_or(json!([]));
    let mut extra = d.get("extra").cloned().unwrap_or(json!({}));
    if admin {
        t["internal_notes"] = d.get("internal_notes").cloned().unwrap_or(json!([]));
    } else {
        if let Some(obj) = t.as_object_mut() {
            obj.remove("internal_notes");
        }
        if let Some(obj) = extra.as_object_mut() {
            obj.remove("internal_notes");
        }
    }
    t["extra"] = extra;
    t["messages_available"] = json!(s.support.available().await);
    Ok(t)
}

pub async fn reply(s: &State, id: &str, u: &Value, b: &Value) -> Result<Value> {
    let ticket = require(
        s,
        id,
        u["user_uuid_id"].as_str().unwrap_or(""),
        u["access_level"] == 1,
    )
    .await?;
    let mut doc = s.support.get(id).await.unwrap_or(json!({
        "ticket_id": id,
        "subject": null,
        "messages": [],
        "internal_notes": [],
        "extra": {},
    }));
    let m = message(b, u["access_level"] == 1);
    doc["messages"]
        .as_array_mut()
        .ok_or_else(|| anyhow::anyhow!("Invalid thread"))?
        .push(m.clone());
    let stored = s.support.put(id, doc).await;
    let updated =
        s.db.update(
            "defaultdb_support_ticket",
            &json!(id),
            &json!({"updated_at": timestamp()}),
        )
        .await?;
    if !stored {
        bail!("Support ticket message could not be stored")
    }
    let event_ticket = if updated["id"].is_string() {
        &updated
    } else {
        &ticket
    };
    emit_lifecycle_event(
        s,
        "replied",
        event_ticket,
        u,
        m["id"].as_str().unwrap_or(""),
    );
    Ok(m)
}

pub async fn mark(s: &State, id: &str, mid: Option<&str>, u: &Value) -> Result<Value> {
    require(
        s,
        id,
        u["user_uuid_id"].as_str().unwrap_or(""),
        u["access_level"] == 1,
    )
    .await?;
    let Some(mut doc) = s.support.get(id).await else {
        return Ok(json!({"count": 0, "found": false}));
    };
    let mut count = 0;
    let mut found = false;
    if let Some(ms) = doc["messages"].as_array_mut() {
        for m in ms {
            if mid.is_none_or(|id| m["id"] == id) {
                found = true;
                if m["read"] != true {
                    m["read"] = json!(true);
                    count += 1;
                }
            }
        }
    }
    if count > 0 {
        let _ = s.support.put(id, doc).await;
        s.db.update(
            "defaultdb_support_ticket",
            &json!(id),
            &json!({"updated_at": timestamp()}),
        )
        .await?;
    }
    Ok(json!({"count": count, "found": found}))
}

pub fn validate_attachment_ref(raw: &str) -> std::result::Result<String, SupportError> {
    let decoded = percent_encoding::percent_decode_str(raw)
        .decode_utf8()
        .map_err(|_| {
            SupportError::Validation(
                "invalid_attachment_reference",
                "Attachment reference must be valid UTF-8.",
            )
        })?
        .into_owned();
    if decoded.is_empty()
        || decoded.chars().count() > 2000
        || decoded.contains('/')
        || decoded.contains('\\')
        || decoded.contains("..")
        || decoded.contains('?')
        || decoded.contains('#')
        || decoded.chars().any(|c| c.is_control() || c.is_whitespace())
    {
        return Err(SupportError::Validation(
            "invalid_attachment_reference",
            "Attachment reference is invalid.",
        ));
    }
    Ok(decoded)
}

pub async fn authorize_attachment(
    s: &State,
    attachment_ref: &str,
    u: &Value,
) -> std::result::Result<(), SupportError> {
    if u["access_level"] == 1 {
        return Ok(());
    }
    let user_id = u["user_uuid_id"].as_str().unwrap_or("");
    if user_id.is_empty() {
        return Err(SupportError::Forbidden(
            "support_attachment_forbidden",
            "You do not have permission to access this attachment.",
        ));
    }
    let ticket_ids =
        s.db.support_ticket_ids_for_user(user_id)
            .await
            .map_err(|_| SupportError::Internal)?;
    for ticket_id in ticket_ids {
        let Some(doc) = s.support.get(&ticket_id).await else {
            continue;
        };
        let referenced = doc["messages"].as_array().is_some_and(|messages| {
            messages
                .iter()
                .any(|m| m["attachment_reference"].as_str() == Some(attachment_ref))
        });
        if referenced {
            return Ok(());
        }
    }
    Err(SupportError::Forbidden(
        "support_attachment_forbidden",
        "You do not have permission to access this attachment.",
    ))
}

pub async fn update_status(
    s: &State,
    id: &str,
    u: &Value,
    body: &Value,
) -> std::result::Result<Value, SupportError> {
    let admin = u["access_level"] == 1;
    let user_id = u["user_uuid_id"].as_str().unwrap_or("");
    let ticket =
        s.db.find("defaultdb_support_ticket", "id", &json!(id))
            .await
            .map_err(|_| SupportError::Internal)?
            .ok_or(SupportError::NotFound)?;
    if !admin && ticket["user_id"] != user_id {
        return Err(SupportError::NotFound);
    }
    let Some(obj) = body.as_object() else {
        return Err(SupportError::Validation(
            "invalid_support_status",
            "Request body must be a JSON object with a status field.",
        ));
    };
    let status = obj
        .get("status")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|v| VALID_STATUSES.contains(v))
        .ok_or(SupportError::Validation(
            "invalid_support_status",
            "Status must be one of: open, pending, resolved, closed.",
        ))?;
    if !admin && !OWNER_STATUSES.contains(&status) {
        return Err(SupportError::Forbidden(
            "status_transition_forbidden",
            "Ticket owners may only set status to closed or open.",
        ));
    }
    let now = timestamp();
    let mut patch = serde_json::Map::new();
    patch.insert("status".into(), json!(status));
    patch.insert("updated_at".into(), json!(now));
    match status {
        "resolved" => {
            patch.insert("resolved_at".into(), json!(now));
        }
        "open" | "pending" => {
            patch.insert("resolved_at".into(), Value::Null);
        }
        "closed" => {}
        _ => {}
    }
    let updated =
        s.db.update(
            "defaultdb_support_ticket",
            &json!(id),
            &Value::Object(patch),
        )
        .await
        .map_err(|_| SupportError::Internal)?;
    if let Some(event) = match status {
        "resolved" => Some("resolved"),
        "closed" => Some("closed"),
        _ => None,
    } {
        let suffix = uuid::Uuid::new_v4().to_string();
        emit_lifecycle_event(s, event, &updated, u, &suffix);
    }
    Ok(with_user_uuid_id(updated))
}

pub async fn update_metadata(
    s: &State,
    id: &str,
    u: &Value,
    body: &Value,
) -> std::result::Result<Value, SupportError> {
    if u["access_level"] != 1 {
        return Err(SupportError::Forbidden(
            "admin_required",
            "Administrator access is required.",
        ));
    }
    let Some(obj) = body.as_object() else {
        return Err(SupportError::Validation(
            "invalid_ticket_metadata",
            "Request body must be a JSON object.",
        ));
    };
    for key in obj.keys() {
        if !matches!(key.as_str(), "category" | "priority" | "assigned_admin_id") {
            return Err(SupportError::Validation(
                "unsupported_metadata_field",
                "Only category, priority, and assigned_admin_id may be updated.",
            ));
        }
    }
    if obj.is_empty() {
        return Err(SupportError::Validation(
            "empty_ticket_metadata_update",
            "Provide at least one field to update: category, priority, or assigned_admin_id.",
        ));
    }
    let mut patch = serde_json::Map::new();
    if let Some(val) = obj.get("category") {
        let category = val
            .as_str()
            .map(str::trim)
            .filter(|v| VALID_CATEGORIES.contains(v))
            .ok_or(SupportError::Validation(
                "invalid_support_category",
                "Category must be one of: bug, account, feature, general.",
            ))?;
        patch.insert("category".into(), json!(category));
    }
    if let Some(val) = obj.get("priority") {
        let priority = val
            .as_str()
            .map(str::trim)
            .filter(|v| VALID_PRIORITIES.contains(v))
            .ok_or(SupportError::Validation(
                "invalid_support_priority",
                "Priority must be one of: low, normal, high, urgent.",
            ))?;
        patch.insert("priority".into(), json!(priority));
    }
    if let Some(val) = obj.get("assigned_admin_id") {
        match val {
            Value::Null => {
                patch.insert("assigned_admin_id".into(), Value::Null);
            }
            Value::String(raw) => {
                let trimmed = raw.trim();
                let len = trimmed.chars().count();
                if len == 0 || len > 64 || trimmed.chars().any(char::is_control) {
                    return Err(SupportError::Validation(
                        "invalid_assigned_admin_id",
                        "assigned_admin_id must be a non-empty string of at most 64 characters or null.",
                    ));
                }
                patch.insert("assigned_admin_id".into(), json!(trimmed));
            }
            _ => {
                return Err(SupportError::Validation(
                    "invalid_assigned_admin_id",
                    "assigned_admin_id must be a string or null.",
                ));
            }
        }
    }
    s.db.find("defaultdb_support_ticket", "id", &json!(id))
        .await
        .map_err(|_| SupportError::Internal)?
        .ok_or(SupportError::NotFound)?;
    patch.insert("updated_at".into(), json!(timestamp()));
    let updated =
        s.db.update(
            "defaultdb_support_ticket",
            &json!(id),
            &Value::Object(patch),
        )
        .await
        .map_err(|_| SupportError::Internal)?;
    Ok(with_user_uuid_id(updated))
}

pub async fn add_internal_note(
    s: &State,
    id: &str,
    u: &Value,
    body: &Value,
) -> std::result::Result<Value, SupportError> {
    if u["access_level"] != 1 {
        return Err(SupportError::Forbidden(
            "admin_required",
            "Administrator access is required.",
        ));
    }
    let Some(obj) = body.as_object() else {
        return Err(SupportError::Validation(
            "invalid_internal_note",
            "Request body must be a JSON object with a body field.",
        ));
    };
    let text = obj
        .get("body")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|v| !v.is_empty() && v.chars().count() <= 8000)
        .ok_or(SupportError::Validation(
            "invalid_internal_note",
            "Internal note body must be between 1 and 8000 characters.",
        ))?;
    s.db.find("defaultdb_support_ticket", "id", &json!(id))
        .await
        .map_err(|_| SupportError::Internal)?
        .ok_or(SupportError::NotFound)?;
    let mut doc = s.support.get(id).await.unwrap_or(json!({
        "ticket_id": id,
        "subject": null,
        "messages": [],
        "internal_notes": [],
        "extra": {},
    }));
    if !doc["internal_notes"].is_array() {
        doc["internal_notes"] = json!([]);
    }
    let note = json!({
        "id": uuid::Uuid::new_v4().to_string(),
        "author_user_uuid_id": u["user_uuid_id"],
        "body": text,
        "created_at": timestamp(),
    });
    doc["internal_notes"]
        .as_array_mut()
        .ok_or(SupportError::Internal)?
        .push(note.clone());
    if !s.support.put(id, doc).await {
        return Err(SupportError::UpstreamFailed(
            "internal_note_storage_failed",
            "Internal note could not be stored.",
        ));
    }
    s.db.update(
        "defaultdb_support_ticket",
        &json!(id),
        &json!({"updated_at": timestamp()}),
    )
    .await
    .map_err(|_| SupportError::Internal)?;
    Ok(note)
}
