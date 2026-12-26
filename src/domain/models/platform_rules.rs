//! Dynamic platform rules models and typed request structures. Scalar columns only.
use chrono::{DateTime, Utc};
use serde::{Deserialize, Deserializer, Serialize};
use sqlx::FromRow;

pub const VALUE_TYPES: [&str; 4] = ["string", "boolean", "integer", "decimal"];
pub const GLOBAL_SCOPE_SENTINEL: &str = "__global__";
pub const DEFAULT_LIMIT: i64 = 100;
pub const MAX_LIMIT: i64 = 200;
pub const MAX_OFFSET: i64 = 10_000;
pub const MAX_KEY_LEN: usize = 128;
pub const MAX_VALUE_LEN: usize = 4_096;
pub const MAX_DESCRIPTION_LEN: usize = 2_048;
pub const MAX_IMPORT_ROWS: usize = 5_000;

fn deserialize_some<'de, T, D>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    T: Deserialize<'de>,
    D: Deserializer<'de>,
{
    Deserialize::deserialize(deserializer).map(Some)
}

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct PlatformRule {
    pub id: String,
    pub scope_app_id: Option<String>,
    pub rule_key: String,
    pub rule_value: String,
    pub value_type: String,
    pub description: Option<String>,
    pub is_enabled: bool,
    pub updated_by_uuid_id: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

pub struct NewPlatformRule {
    pub id: String,
    pub scope_app_id: Option<String>,
    pub rule_key: String,
    pub rule_value: String,
    pub value_type: String,
    pub description: Option<String>,
    pub is_enabled: bool,
    pub updated_by_uuid_id: Option<String>,
}

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuleFilter {
    pub scope_app_id: Option<String>,
    pub is_enabled: Option<bool>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateRule {
    #[serde(default)]
    pub scope_app_id: Option<String>,
    pub rule_key: String,
    pub rule_value: String,
    #[serde(default)]
    pub value_type: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub is_enabled: Option<bool>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateRule {
    #[serde(default, deserialize_with = "deserialize_some")]
    pub scope_app_id: Option<Option<String>>,
    pub rule_key: Option<String>,
    pub rule_value: Option<String>,
    pub value_type: Option<String>,
    #[serde(default, deserialize_with = "deserialize_some")]
    pub description: Option<Option<String>>,
    pub is_enabled: Option<bool>,
}

impl UpdateRule {
    pub fn is_empty(&self) -> bool {
        self.scope_app_id.is_none()
            && self.rule_key.is_none()
            && self.rule_value.is_none()
            && self.value_type.is_none()
            && self.description.is_none()
            && self.is_enabled.is_none()
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ImportRowError {
    pub row: usize,
    pub field: String,
    pub code: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct ImportSummary {
    pub dry_run: bool,
    pub total_rows: usize,
    pub valid_count: usize,
    pub invalid_count: usize,
    pub imported_count: usize,
    pub errors: Vec<ImportRowError>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failure {
    Invalid,
    AppNotFound,
    NotFound,
    Conflict,
}
