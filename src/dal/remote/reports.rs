use crate::core::settings::Settings;
use serde_json::json;

const DEFAULT_REPORTS_PROJECT: &str = "support";
const DEFAULT_REPORTS_SCHEMA: &str = "support_ticket_event";

#[derive(Debug, Clone)]
pub struct SupportTicketEvent {
    pub event: &'static str,
    pub ticket_id: String,
    pub source_app: String,
    pub user_uuid_id: String,
    pub actor_user_uuid_id: String,
    pub status: String,
    pub category: String,
    pub priority: String,
    pub event_time: String,
    pub idempotency_key: String,
}

fn non_empty_env(s: &Settings, key: &str) -> Option<String> {
    s.values
        .get(key)
        .map(|v| v.trim().to_owned())
        .filter(|v| !v.is_empty())
}

fn ingest_target(s: &Settings) -> Option<(String, String, String, Option<String>)> {
    let project = non_empty_env(s, "SUPPORT_REPORTS_PROJECT")
        .unwrap_or_else(|| DEFAULT_REPORTS_PROJECT.to_owned());
    let schema = non_empty_env(s, "SUPPORT_REPORTS_SCHEMA")
        .unwrap_or_else(|| DEFAULT_REPORTS_SCHEMA.to_owned());
    let service_key = non_empty_env(s, "SUPPORT_REPORTS_SERVICE_KEY")
        .or_else(|| non_empty_env(s, "REPORTS_SERVICE_API_KEY"));

    if let Some(full_url) = non_empty_env(s, "SUPPORT_REPORTS_INGEST_URL") {
        return Some((full_url, project, schema, service_key));
    }
    if let Some(base) = non_empty_env(s, "REPORTS_UPSTREAM") {
        let url = format!(
            "{}/projects/{project}/admin/ingest/{schema}",
            base.trim_end_matches('/')
        );
        return Some((url, project, schema, service_key));
    }
    if service_key.is_some()
        && let Some(base) = s.target("reports")
    {
        let url = format!(
            "{}/projects/{project}/admin/ingest/{schema}",
            base.trim_end_matches('/')
        );
        return Some((url, project, schema, service_key));
    }
    None
}

/// Emits one support ticket lifecycle event to the reports ingest endpoint on a
/// background task. Silently returns when no reports endpoint is configured and
/// never blocks or fails the caller.
pub fn emit_support_ticket_event(
    client: reqwest::Client,
    settings: &Settings,
    event: SupportTicketEvent,
) {
    let Some((url, project, schema, service_key)) = ingest_target(settings) else {
        return;
    };
    let payload = json!({
        "project": project,
        "schema_name": schema,
        "schema_version": 1,
        "records": [
            {
                "idempotency_key": event.idempotency_key,
                "event_time": event.event_time,
                "payload": {
                    "event": event.event,
                    "ticket_id": event.ticket_id,
                    "source_app": event.source_app,
                    "user_uuid_id": event.user_uuid_id,
                    "actor_user_uuid_id": event.actor_user_uuid_id,
                    "status": event.status,
                    "category": event.category,
                    "priority": event.priority,
                }
            }
        ]
    });
    let event_name = event.event;
    let ticket_id = event.ticket_id;
    tokio::spawn(async move {
        let mut req = client
            .post(&url)
            .timeout(std::time::Duration::from_secs(3))
            .json(&payload);
        if let Some(key) = service_key {
            req = req.header("x-reports-service-key", key);
        }
        match req.send().await {
            Ok(resp) if resp.status().is_success() => {}
            Ok(resp) => {
                tracing::warn!(
                    event = event_name,
                    ticket_id = %ticket_id,
                    status = resp.status().as_u16(),
                    "Support lifecycle event ingest returned non-success status"
                );
            }
            Err(err) => {
                tracing::warn!(
                    event = event_name,
                    ticket_id = %ticket_id,
                    error = %err,
                    "Support lifecycle event ingest failed"
                );
            }
        }
    });
}
