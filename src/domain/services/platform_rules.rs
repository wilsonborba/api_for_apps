//! Dynamic platform rules management and typed CSV/JSON bulk import.
pub use crate::domain::models::platform_rules::Failure;
use crate::domain::models::platform_rules::{
    CreateRule, DEFAULT_LIMIT, GLOBAL_SCOPE_SENTINEL, ImportRowError, ImportSummary,
    MAX_DESCRIPTION_LEN, MAX_IMPORT_ROWS, MAX_KEY_LEN, MAX_LIMIT, MAX_OFFSET, MAX_VALUE_LEN,
    NewPlatformRule, PlatformRule, RuleFilter, UpdateRule, VALUE_TYPES,
};
use crate::{dal::local::platform_rules as storage, domain::State};
use anyhow::{Result, bail};
use serde_json::Value;

impl Failure {
    pub fn code(self) -> &'static str {
        match self {
            Self::Invalid => "invalid_platform_rule",
            Self::AppNotFound => "platform_rule_app_not_found",
            Self::NotFound => "platform_rule_not_found",
            Self::Conflict => "platform_rule_conflict",
        }
    }
    pub fn status(self) -> u16 {
        match self {
            Self::Invalid => 400,
            Self::AppNotFound | Self::NotFound => 404,
            Self::Conflict => 409,
        }
    }
    pub fn message(self) -> &'static str {
        match self {
            Self::Invalid => "Invalid platform rule data.",
            Self::AppNotFound => "Scoped application is not registered.",
            Self::NotFound => "Platform rule not found.",
            Self::Conflict => "A platform rule with this scope and key already exists.",
        }
    }
}
impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.message())
    }
}
impl std::error::Error for Failure {}

fn valid_app_code(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 64
        && value.as_bytes()[0].is_ascii_lowercase()
        && value
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
}

fn valid_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 64
        && !value.contains('/')
        && !value.chars().any(|c| c.is_whitespace() || c.is_control())
}

fn valid_rule_key(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= MAX_KEY_LEN
        && value.as_bytes()[0].is_ascii_alphanumeric()
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-' | b':'))
}

static DECIMAL_RE: std::sync::LazyLock<regex::Regex> =
    std::sync::LazyLock::new(|| regex::Regex::new(r"^[+-]?(\d+(\.\d+)?|\.\d+)$").unwrap());

fn normalize_typed_value(value_type: &str, raw: &str) -> Option<String> {
    if raw.chars().count() > MAX_VALUE_LEN {
        return None;
    }
    match value_type {
        "string" => Some(raw.to_owned()),
        "boolean" => match raw.trim().to_ascii_lowercase().as_str() {
            "true" => Some("true".to_owned()),
            "false" => Some("false".to_owned()),
            _ => None,
        },
        "integer" => {
            let trimmed = raw.trim();
            trimmed.parse::<i64>().ok().map(|_| trimmed.to_owned())
        }
        "decimal" => {
            let trimmed = raw.trim();
            if !DECIMAL_RE.is_match(trimmed) {
                return None;
            }
            trimmed
                .parse::<f64>()
                .ok()
                .filter(|v| v.is_finite())
                .map(|_| trimmed.to_owned())
        }
        _ => None,
    }
}

fn normalize_scope(raw: Option<String>) -> std::result::Result<Option<String>, ()> {
    match raw {
        None => Ok(None),
        Some(v) => {
            let trimmed = v.trim();
            if trimmed.is_empty() || trimmed == GLOBAL_SCOPE_SENTINEL {
                Ok(None)
            } else if valid_app_code(trimmed) {
                Ok(Some(trimmed.to_owned()))
            } else {
                Err(())
            }
        }
    }
}

fn normalize_description(raw: Option<String>) -> std::result::Result<Option<String>, ()> {
    match raw {
        None => Ok(None),
        Some(v) => {
            if v.chars().count() > MAX_DESCRIPTION_LEN {
                return Err(());
            }
            let trimmed = v.trim();
            if trimmed.is_empty() {
                Ok(None)
            } else {
                Ok(Some(trimmed.to_owned()))
            }
        }
    }
}

fn database_error(error: anyhow::Error) -> anyhow::Error {
    if let Some(sqlx::Error::Database(db)) = error.downcast_ref::<sqlx::Error>()
        && (db.is_unique_violation() || db.is_foreign_key_violation() || db.is_check_violation())
    {
        return Failure::Conflict.into();
    }
    error
}

pub async fn list(s: &State, filter: RuleFilter) -> Result<Vec<PlatformRule>> {
    let limit = filter.limit.unwrap_or(DEFAULT_LIMIT);
    let offset = filter.offset.unwrap_or(0);
    if !(1..=MAX_LIMIT).contains(&limit) || !(0..=MAX_OFFSET).contains(&offset) {
        bail!(Failure::Invalid)
    }
    let (scope_mode, scope_app) = match filter.scope_app_id.as_deref().map(str::trim) {
        None | Some("") => ("all", String::new()),
        Some(GLOBAL_SCOPE_SENTINEL) => ("global", String::new()),
        Some(app) if valid_app_code(app) => ("app", app.to_owned()),
        Some(_) => bail!(Failure::Invalid),
    };
    let enabled_mode = match filter.is_enabled {
        None => -1,
        Some(true) => 1,
        Some(false) => 0,
    };
    storage::list(&s.db, scope_mode, &scope_app, enabled_mode, limit, offset).await
}

pub async fn create(
    s: &State,
    input: CreateRule,
    actor_uuid_id: Option<String>,
) -> Result<PlatformRule> {
    let scope_app_id = normalize_scope(input.scope_app_id).map_err(|_| Failure::Invalid)?;
    let rule_key = input.rule_key.trim().to_owned();
    let value_type = input
        .value_type
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .unwrap_or("string")
        .to_ascii_lowercase();
    if !valid_rule_key(&rule_key) || !VALUE_TYPES.contains(&value_type.as_str()) {
        bail!(Failure::Invalid)
    }
    let rule_value =
        normalize_typed_value(&value_type, &input.rule_value).ok_or(Failure::Invalid)?;
    let description = normalize_description(input.description).map_err(|_| Failure::Invalid)?;
    if let Some(ref app) = scope_app_id
        && !storage::app_exists(&s.db, app).await?
    {
        bail!(Failure::AppNotFound)
    }
    let id = uuid::Uuid::new_v4().to_string();
    let row = NewPlatformRule {
        id: id.clone(),
        scope_app_id,
        rule_key,
        rule_value,
        value_type,
        description,
        is_enabled: input.is_enabled.unwrap_or(true),
        updated_by_uuid_id: actor_uuid_id,
    };
    storage::insert(&s.db, &row).await.map_err(database_error)?;
    storage::get(&s.db, &id)
        .await?
        .ok_or_else(|| Failure::NotFound.into())
}

pub async fn update(
    s: &State,
    id: &str,
    input: UpdateRule,
    actor_uuid_id: Option<String>,
) -> Result<PlatformRule> {
    if !valid_id(id) || input.is_empty() {
        bail!(Failure::Invalid)
    }
    let existing = storage::get(&s.db, id).await?.ok_or(Failure::NotFound)?;

    let scope_app_id = match input.scope_app_id {
        None => existing.scope_app_id,
        Some(new_scope) => normalize_scope(new_scope).map_err(|_| Failure::Invalid)?,
    };
    let rule_key = match input.rule_key {
        None => existing.rule_key,
        Some(key) => {
            let trimmed = key.trim().to_owned();
            if !valid_rule_key(&trimmed) {
                bail!(Failure::Invalid)
            }
            trimmed
        }
    };
    let value_type = match input.value_type {
        None => existing.value_type,
        Some(vt) => {
            let lower = vt.trim().to_ascii_lowercase();
            if !VALUE_TYPES.contains(&lower.as_str()) {
                bail!(Failure::Invalid)
            }
            lower
        }
    };
    let raw_value = input.rule_value.unwrap_or(existing.rule_value);
    let rule_value = normalize_typed_value(&value_type, &raw_value).ok_or(Failure::Invalid)?;
    let description = match input.description {
        None => existing.description,
        Some(desc) => normalize_description(desc).map_err(|_| Failure::Invalid)?,
    };
    let is_enabled = input.is_enabled.unwrap_or(existing.is_enabled);

    if let Some(ref app) = scope_app_id
        && !storage::app_exists(&s.db, app).await?
    {
        bail!(Failure::AppNotFound)
    }
    let updated = NewPlatformRule {
        id: id.to_owned(),
        scope_app_id,
        rule_key,
        rule_value,
        value_type,
        description,
        is_enabled,
        updated_by_uuid_id: actor_uuid_id,
    };
    if !storage::update(&s.db, &updated)
        .await
        .map_err(database_error)?
    {
        bail!(Failure::NotFound)
    }
    storage::get(&s.db, id)
        .await?
        .ok_or_else(|| Failure::NotFound.into())
}

pub async fn delete(s: &State, id: &str) -> Result<()> {
    if !valid_id(id) {
        bail!(Failure::Invalid)
    }
    if !storage::delete(&s.db, id).await? {
        bail!(Failure::NotFound)
    }
    Ok(())
}

async fn resolve_import_rule(
    s: &State,
    input: CreateRule,
    actor_uuid_id: Option<String>,
) -> Result<std::result::Result<NewPlatformRule, (&'static str, Failure, &'static str)>> {
    let Ok(scope_app_id) = normalize_scope(input.scope_app_id) else {
        return Ok(Err((
            "scope_app_id",
            Failure::Invalid,
            "Invalid scope_app_id format.",
        )));
    };
    let rule_key = input.rule_key.trim().to_owned();
    if !valid_rule_key(&rule_key) {
        return Ok(Err((
            "rule_key",
            Failure::Invalid,
            "Invalid rule_key format.",
        )));
    }
    let value_type = input
        .value_type
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .unwrap_or("string")
        .to_ascii_lowercase();
    if !VALUE_TYPES.contains(&value_type.as_str()) {
        return Ok(Err((
            "value_type",
            Failure::Invalid,
            "value_type must be string, boolean, integer, or decimal.",
        )));
    }
    let Some(rule_value) = normalize_typed_value(&value_type, &input.rule_value) else {
        return Ok(Err((
            "rule_value",
            Failure::Invalid,
            "rule_value does not match value_type.",
        )));
    };
    let Ok(description) = normalize_description(input.description) else {
        return Ok(Err((
            "description",
            Failure::Invalid,
            "description exceeds maximum allowed length.",
        )));
    };
    if let Some(ref app) = scope_app_id
        && !storage::app_exists(&s.db, app).await?
    {
        return Ok(Err((
            "scope_app_id",
            Failure::AppNotFound,
            "Scoped application is not registered.",
        )));
    }
    Ok(Ok(NewPlatformRule {
        id: uuid::Uuid::new_v4().to_string(),
        scope_app_id,
        rule_key,
        rule_value,
        value_type,
        description,
        is_enabled: input.is_enabled.unwrap_or(true),
        updated_by_uuid_id: actor_uuid_id,
    }))
}

async fn process_import_rows(
    s: &State,
    parsed_rows: Vec<std::result::Result<CreateRule, ImportRowError>>,
    dry_run: bool,
    actor_uuid_id: Option<String>,
) -> Result<ImportSummary> {
    let total_rows = parsed_rows.len();
    if total_rows > MAX_IMPORT_ROWS {
        bail!(Failure::Invalid)
    }
    // Fail fast with 503 if platform_rules table is not migrated yet.
    let _ = storage::list(&s.db, "all", "", -1, 1, 0).await?;

    let mut valid_count = 0usize;
    let mut invalid_count = 0usize;
    let mut imported_count = 0usize;
    let mut errors = Vec::new();

    for (idx, item) in parsed_rows.into_iter().enumerate() {
        let row_num = idx + 1;
        let req = match item {
            Ok(r) => r,
            Err(err) => {
                invalid_count += 1;
                errors.push(err);
                continue;
            }
        };
        match resolve_import_rule(s, req, actor_uuid_id.clone()).await? {
            Ok(rule) => {
                valid_count += 1;
                if !dry_run && storage::upsert_by_scope_key(&s.db, &rule).await? {
                    imported_count += 1;
                }
            }
            Err((field, failure, msg)) => {
                invalid_count += 1;
                errors.push(ImportRowError {
                    row: row_num,
                    field: field.to_owned(),
                    code: failure.code().to_owned(),
                    message: msg.to_owned(),
                });
            }
        }
    }

    Ok(ImportSummary {
        dry_run,
        total_rows,
        valid_count,
        invalid_count,
        imported_count,
        errors,
    })
}

pub async fn import_json(
    s: &State,
    rows: Vec<Value>,
    dry_run: bool,
    actor_uuid_id: Option<String>,
) -> Result<ImportSummary> {
    if rows.len() > MAX_IMPORT_ROWS {
        bail!(Failure::Invalid)
    }
    let parsed = rows
        .into_iter()
        .enumerate()
        .map(|(idx, val)| {
            serde_json::from_value::<CreateRule>(val).map_err(|_| ImportRowError {
                row: idx + 1,
                field: "row".to_owned(),
                code: "invalid_platform_rule".to_owned(),
                message: "Row must be an object with rule_key, rule_value, and optional scope_app_id, value_type, description, is_enabled.".to_owned(),
            })
        })
        .collect();
    process_import_rows(s, parsed, dry_run, actor_uuid_id).await
}

pub async fn import_csv(
    s: &State,
    headers: Vec<String>,
    rows: Vec<Vec<String>>,
    dry_run: bool,
    actor_uuid_id: Option<String>,
) -> Result<ImportSummary> {
    if rows.len() > MAX_IMPORT_ROWS {
        bail!(Failure::Invalid)
    }
    const ALLOWED: [&str; 6] = [
        "scope_app_id",
        "rule_key",
        "rule_value",
        "value_type",
        "description",
        "is_enabled",
    ];
    if !headers.iter().all(|h| ALLOWED.contains(&h.as_str())) {
        bail!(Failure::Invalid)
    }
    let col = |name: &str| headers.iter().position(|h| h == name);
    let (Some(i_key), Some(i_val)) = (col("rule_key"), col("rule_value")) else {
        bail!(Failure::Invalid)
    };
    let i_scope = col("scope_app_id");
    let i_type = col("value_type");
    let i_desc = col("description");
    let i_enabled = col("is_enabled");

    let parsed = rows
        .into_iter()
        .enumerate()
        .map(|(idx, cols)| {
            if cols.len() != headers.len() {
                return Err(ImportRowError {
                    row: idx + 1,
                    field: "row".to_owned(),
                    code: "invalid_platform_rule".to_owned(),
                    message: "CSV row column count does not match header count.".to_owned(),
                });
            }
            let is_enabled = match i_enabled.map(|i| cols[i].trim()) {
                None | Some("") => Some(true),
                Some(v) => match v.to_ascii_lowercase().as_str() {
                    "true" | "1" => Some(true),
                    "false" | "0" => Some(false),
                    _ => {
                        return Err(ImportRowError {
                            row: idx + 1,
                            field: "is_enabled".to_owned(),
                            code: "invalid_platform_rule".to_owned(),
                            message: "is_enabled must be true or false.".to_owned(),
                        });
                    }
                },
            };
            Ok(CreateRule {
                scope_app_id: i_scope.map(|i| cols[i].clone()),
                rule_key: cols[i_key].clone(),
                rule_value: cols[i_val].clone(),
                value_type: i_type.map(|i| cols[i].clone()),
                description: i_desc.map(|i| cols[i].clone()),
                is_enabled,
            })
        })
        .collect();
    process_import_rows(s, parsed, dry_run, actor_uuid_id).await
}
