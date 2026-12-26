//! Administrator user account management with self-deactivation and self-demotion protection.
pub use crate::domain::models::admin_users::Failure;
use crate::domain::{
    State,
    models::admin_users::{AdminUserPatch, MAX_NAME_LEN, MAX_PHONE_LEN, VALID_ACCESS_LEVELS},
};
use anyhow::{Result, bail};
use serde_json::{Map, Value, json};

impl Failure {
    pub fn code(self) -> &'static str {
        match self {
            Self::Invalid => "invalid_user_update",
            Self::SelfDeactivation => "self_deactivation_forbidden",
            Self::SelfDemotion => "self_demotion_forbidden",
            Self::NotFound => "user_not_found",
        }
    }
    pub fn status(self) -> u16 {
        match self {
            Self::NotFound => 404,
            _ => 400,
        }
    }
    pub fn message(self) -> &'static str {
        match self {
            Self::Invalid => "Invalid user update payload.",
            Self::SelfDeactivation => "Administrators cannot deactivate their own account.",
            Self::SelfDemotion => "Administrators cannot demote their own access level.",
            Self::NotFound => "User account not found.",
        }
    }
}
impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.message())
    }
}
impl std::error::Error for Failure {}

fn valid_uuid_segment(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 64
        && !value.contains('/')
        && !value.chars().any(|c| c.is_whitespace() || c.is_control())
}

fn validate_optional_text(value: &Option<Option<String>>, max_len: usize) -> Result<()> {
    if let Some(Some(text)) = value {
        let trimmed = text.trim();
        if trimmed.chars().count() > max_len || trimmed.chars().any(char::is_control) {
            bail!(Failure::Invalid)
        }
    }
    Ok(())
}

/// Applies an administrator patch to a user identified by `uuid_id`.
/// Blocks self-deactivation (`is_active == false`) and self-demotion (`access_level != 1`).
pub async fn patch_user(
    s: &State,
    caller_uuid_id: Option<&str>,
    target_uuid_id: &str,
    input: AdminUserPatch,
) -> Result<Value> {
    if !valid_uuid_segment(target_uuid_id) || input.is_empty() {
        bail!(Failure::Invalid)
    }
    if let Some(level) = input.access_level
        && !VALID_ACCESS_LEVELS.contains(&level)
    {
        bail!(Failure::Invalid)
    }
    validate_optional_text(&input.first_name, MAX_NAME_LEN)?;
    validate_optional_text(&input.last_name, MAX_NAME_LEN)?;
    validate_optional_text(&input.phone_number, MAX_PHONE_LEN)?;

    if caller_uuid_id.is_some_and(|caller| !caller.is_empty() && caller == target_uuid_id) {
        if input.is_active == Some(false) {
            bail!(Failure::SelfDeactivation)
        }
        if input.access_level.is_some_and(|level| level != 1) {
            bail!(Failure::SelfDemotion)
        }
    }

    let existing =
        s.db.find("defaultdb_user", "uuid_id", &json!(target_uuid_id))
            .await?
            .ok_or(Failure::NotFound)?;

    let mut patch = Map::new();
    if let Some(active) = input.is_active {
        patch.insert("is_active".to_owned(), json!(active));
    }
    if let Some(level) = input.access_level {
        patch.insert("access_level".to_owned(), json!(level));
    }
    if let Some(first_name) = input.first_name {
        patch.insert(
            "first_name".to_owned(),
            match first_name {
                Some(v) => json!(v.trim()),
                None => Value::Null,
            },
        );
    }
    if let Some(last_name) = input.last_name {
        patch.insert(
            "last_name".to_owned(),
            match last_name {
                Some(v) => json!(v.trim()),
                None => Value::Null,
            },
        );
    }
    if let Some(phone_number) = input.phone_number {
        patch.insert(
            "phone_number".to_owned(),
            match phone_number {
                Some(v) => json!(v.trim()),
                None => Value::Null,
            },
        );
    }

    let mut updated =
        s.db.update("defaultdb_user", &existing["id"], &Value::Object(patch))
            .await?;
    if let Some(obj) = updated.as_object_mut() {
        obj.remove("password");
        if let Some(uid) = obj.get("uuid_id").cloned() {
            obj.insert("user_uuid_id".to_owned(), uid);
        }
    }
    Ok(updated)
}
