use super::*;
use crate::domain::{models::admin_users::AdminUserPatch, services::admin_users};

const PREFIX: &str = "/apps/api/v1/admin/users/";

pub fn route(path: &str) -> bool {
    path.starts_with(PREFIX)
}

fn no_store(mut r: Response) -> Response {
    r.headers_mut()
        .insert("cache-control", "no-store".parse().unwrap());
    r
}

pub async fn handle(s: &State, m: &Method, path: &str, h: &HeaderMap, b: Bytes) -> Response {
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
    if *m != Method::PATCH {
        return no_store(envelope(
            405,
            "method_not_allowed",
            "Method Not Allowed.",
            None,
            Value::Null,
        ));
    }
    let uuid_id = &path[PREFIX.len()..];
    let input: AdminUserPatch = match serde_json::from_slice(&b) {
        Ok(v) => v,
        Err(_) => {
            return no_store(envelope(
                400,
                admin_users::Failure::Invalid.code(),
                admin_users::Failure::Invalid.message(),
                None,
                Value::Null,
            ));
        }
    };
    let caller_uuid = caller
        .as_ref()
        .and_then(|u| u["user_uuid_id"].as_str())
        .filter(|v| !v.is_empty());

    match admin_users::patch_user(s, caller_uuid, uuid_id, input).await {
        Ok(updated) => no_store(envelope(
            200,
            "admin_user_updated",
            "User account updated successfully.",
            None,
            updated,
        )),
        Err(error) => match error.downcast_ref::<admin_users::Failure>() {
            Some(failure) => {
                let details = matches!(
                    failure,
                    admin_users::Failure::SelfDeactivation | admin_users::Failure::SelfDemotion
                )
                .then(|| json!({"user_uuid_id": uuid_id}));
                no_store(envelope(
                    failure.status(),
                    failure.code(),
                    failure.message(),
                    details,
                    Value::Null,
                ))
            }
            None => no_store(envelope(
                503,
                "admin_user_service_unavailable",
                "User administration service is unavailable.",
                None,
                Value::Null,
            )),
        },
    }
}
