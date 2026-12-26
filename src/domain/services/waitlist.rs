//! Central, app-linked waitlist. A target is a plan, a feature or a stated
//! communication interest of one registered application. Repeated public sign-ups
//! are no-ops and responses never reveal whether an email is already listed.
pub use crate::domain::models::waitlist::Failure;
use crate::domain::models::waitlist::{
    AdminCreate, DEFAULT_LIMIT, Entry, Filter, ImportRowError, ImportSummary, Join,
    MAX_IMPORT_ROWS, MAX_LIMIT, MAX_OFFSET, NewEntry, STATUSES, StatusUpdate, TARGET_TYPES,
};
use crate::{dal::local::waitlist as storage, domain::State};
use anyhow::{Result, bail};
use serde_json::Value;

impl Failure {
    pub fn code(self) -> &'static str {
        match self {
            Self::Invalid => "INVALID_WAITLIST_DATA",
            Self::AppNotFound => "WAITLIST_APP_NOT_FOUND",
            Self::TargetNotFound => "WAITLIST_TARGET_NOT_FOUND",
            Self::NotFound => "WAITLIST_ENTRY_NOT_FOUND",
            Self::Conflict => "WAITLIST_ENTRY_CONFLICT",
            Self::RateLimited => "WAITLIST_RATE_LIMITED",
        }
    }
    pub fn option2_code(self) -> &'static str {
        match self {
            Self::Invalid => "invalid_waitlist_data",
            Self::AppNotFound => "waitlist_app_not_found",
            Self::TargetNotFound => "waitlist_target_not_found",
            Self::NotFound => "waitlist_entry_not_found",
            Self::Conflict => "waitlist_entry_conflict",
            Self::RateLimited => "waitlist_rate_limited",
        }
    }
    pub fn status(self) -> u16 {
        match self {
            Self::Invalid => 400,
            Self::Conflict => 409,
            Self::RateLimited => 429,
            _ => 404,
        }
    }
    pub fn message(self) -> &'static str {
        match self {
            Self::Invalid => "Invalid waitlist data.",
            Self::AppNotFound => "Application is not registered or not active.",
            Self::TargetNotFound => "Waitlist target is not available for this application.",
            Self::NotFound => "Waitlist entry not found.",
            Self::Conflict => {
                "Waitlist entry already exists for this application, target and email."
            }
            Self::RateLimited => "Request could not be completed. Please try again later.",
        }
    }
}
impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.message())
    }
}
impl std::error::Error for Failure {}

fn code(value: &str) -> bool {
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
fn database_error(error: anyhow::Error) -> anyhow::Error {
    if let Some(sqlx::Error::Database(db)) = error.downcast_ref::<sqlx::Error>()
        && (db.is_unique_violation() || db.is_foreign_key_violation() || db.is_check_violation())
    {
        return Failure::Conflict.into();
    }
    error
}
static EMAIL: std::sync::LazyLock<regex::Regex> =
    std::sync::LazyLock::new(|| regex::Regex::new(r"^[^@\s]+@[^@\s]+\.[^@\s]+$").unwrap());
/// Normalized email, or `None` when it is not a plausible address.
pub fn email(value: &str) -> Option<String> {
    let email = value.trim().to_lowercase();
    ((3..=320).contains(&email.len()) && EMAIL.is_match(&email)).then_some(email)
}
/// Validated public request with its normalized email. Done before rate limiting.
pub fn validate(input: Join) -> Result<Join> {
    let email = email(&input.email).ok_or(Failure::Invalid)?;
    if !code(&input.app_id)
        || !TARGET_TYPES.contains(&input.target_type.as_str())
        || !code(&input.target)
    {
        bail!(Failure::Invalid)
    }
    Ok(Join { email, ..input })
}
/// Records a validated request. `user` is the session user whose own email
/// matches the request; other sessions never link an entry.
pub async fn join(s: &State, input: Join, user: Option<String>) -> Result<()> {
    if storage::app_active(&s.db, &input.app_id).await? != Some(true) {
        bail!(Failure::AppNotFound)
    }
    let (mut plan_id, mut feature_id, mut interest) = (None, None, None);
    match input.target_type.as_str() {
        "interest" => interest = Some(input.target),
        kind => {
            let id = storage::target_id(&s.db, kind, &input.app_id, &input.target)
                .await?
                .ok_or(Failure::TargetNotFound)?;
            if kind == "plan" {
                plan_id = Some(id)
            } else {
                feature_id = Some(id)
            }
        }
    }
    storage::join(
        &s.db,
        &NewEntry {
            app_id: input.app_id,
            target_type: input.target_type,
            plan_id,
            feature_id,
            interest,
            email: input.email,
            user_id: user,
            status: "pending".to_owned(),
        },
    )
    .await
}
pub async fn entries(s: &State, q: Filter) -> Result<Vec<Entry>> {
    let limit = q.limit.unwrap_or(DEFAULT_LIMIT);
    let offset = q.offset.unwrap_or(0);
    if !(1..=MAX_LIMIT).contains(&limit)
        || !(0..=MAX_OFFSET).contains(&offset)
        || q.app_id.as_deref().is_some_and(|v| !code(v))
        || q.target.as_deref().is_some_and(|v| !code(v))
        || q.target_type
            .as_deref()
            .is_some_and(|v| !TARGET_TYPES.contains(&v))
        || q.status.as_deref().is_some_and(|v| !STATUSES.contains(&v))
    {
        bail!(Failure::Invalid)
    }
    storage::entries(&s.db, &q, limit, offset).await
}
pub async fn update(s: &State, id: &str, input: StatusUpdate) -> Result<Entry> {
    if uuid::Uuid::parse_str(id).is_err() || !STATUSES.contains(&input.status.as_str()) {
        bail!(Failure::Invalid)
    }
    if !storage::set_status(&s.db, id, &input.status).await? {
        bail!(Failure::NotFound)
    }
    storage::entry(&s.db, id)
        .await?
        .ok_or_else(|| Failure::NotFound.into())
}

/// Validates and resolves an administrator-created waitlist row against registered apps and targets.
async fn resolve_admin_entry(
    s: &State,
    input: AdminCreate,
) -> Result<std::result::Result<NewEntry, (&'static str, Failure, &'static str)>> {
    let app_id = input.app_id.trim().to_owned();
    let target_type = input.target_type.trim().to_owned();
    let target = input.target.trim().to_owned();
    let status = input
        .status
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .unwrap_or("pending")
        .to_owned();
    let user_id = input
        .user_uuid_id
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .map(str::to_owned);

    if !code(&app_id) {
        return Ok(Err(("app_id", Failure::Invalid, "Invalid app_id format.")));
    }
    if !TARGET_TYPES.contains(&target_type.as_str()) {
        return Ok(Err((
            "target_type",
            Failure::Invalid,
            "target_type must be plan, feature, or interest.",
        )));
    }
    if !code(&target) {
        return Ok(Err((
            "target",
            Failure::Invalid,
            "Invalid target code format.",
        )));
    }
    let Some(normalized_email) = email(&input.email) else {
        return Ok(Err(("email", Failure::Invalid, "Invalid email address.")));
    };
    if !STATUSES.contains(&status.as_str()) {
        return Ok(Err((
            "status",
            Failure::Invalid,
            "status must be pending, contacted, converted, or declined.",
        )));
    }
    if let Some(ref uid) = user_id {
        if !valid_id(uid) {
            return Ok(Err((
                "user_uuid_id",
                Failure::Invalid,
                "Invalid user_uuid_id format.",
            )));
        }
        if !storage::user_exists(&s.db, uid).await? {
            return Ok(Err((
                "user_uuid_id",
                Failure::Invalid,
                "Referenced user_uuid_id does not exist.",
            )));
        }
    }
    if !storage::app_exists(&s.db, &app_id).await? {
        return Ok(Err((
            "app_id",
            Failure::AppNotFound,
            "Application is not registered.",
        )));
    }
    let (mut plan_id, mut feature_id, mut interest) = (None, None, None);
    match target_type.as_str() {
        "interest" => interest = Some(target),
        kind => {
            let Some(id) = storage::target_id(&s.db, kind, &app_id, &target).await? else {
                return Ok(Err((
                    "target",
                    Failure::TargetNotFound,
                    "Waitlist target is not available for this application.",
                )));
            };
            if kind == "plan" {
                plan_id = Some(id);
            } else {
                feature_id = Some(id);
            }
        }
    }
    Ok(Ok(NewEntry {
        app_id,
        target_type,
        plan_id,
        feature_id,
        interest,
        email: normalized_email,
        user_id,
        status,
    }))
}

/// Administrator manual waitlist creation.
pub async fn admin_create(s: &State, input: AdminCreate) -> Result<Entry> {
    let app_id = input.app_id.trim().to_owned();
    let target_type = input.target_type.trim().to_owned();
    let target = input.target.trim().to_owned();
    let normalized_email = email(&input.email).ok_or(Failure::Invalid)?;
    let status = input
        .status
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .unwrap_or("pending")
        .to_owned();
    let user_id = input
        .user_uuid_id
        .as_deref()
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .map(str::to_owned);

    if !code(&app_id)
        || !TARGET_TYPES.contains(&target_type.as_str())
        || !code(&target)
        || !STATUSES.contains(&status.as_str())
    {
        bail!(Failure::Invalid)
    }
    if let Some(ref uid) = user_id
        && (!valid_id(uid) || !storage::user_exists(&s.db, uid).await?)
    {
        bail!(Failure::Invalid)
    }
    if !storage::app_exists(&s.db, &app_id).await? {
        bail!(Failure::AppNotFound)
    }
    let (mut plan_id, mut feature_id, mut interest) = (None, None, None);
    match target_type.as_str() {
        "interest" => interest = Some(target),
        kind => {
            let id = storage::target_id(&s.db, kind, &app_id, &target)
                .await?
                .ok_or(Failure::TargetNotFound)?;
            if kind == "plan" {
                plan_id = Some(id);
            } else {
                feature_id = Some(id);
            }
        }
    }
    let row = NewEntry {
        app_id,
        target_type,
        plan_id,
        feature_id,
        interest,
        email: normalized_email,
        user_id,
        status,
    };
    let id = storage::insert_admin(&s.db, &row)
        .await
        .map_err(database_error)?;
    storage::entry(&s.db, &id)
        .await?
        .ok_or_else(|| Failure::NotFound.into())
}

/// Administrator delete of one waitlist entry by id.
pub async fn delete(s: &State, id: &str) -> Result<()> {
    if !valid_id(id) {
        bail!(Failure::Invalid)
    }
    if !storage::delete(&s.db, id).await? {
        bail!(Failure::NotFound)
    }
    Ok(())
}

async fn process_import_rows(
    s: &State,
    parsed_rows: Vec<std::result::Result<AdminCreate, ImportRowError>>,
    dry_run: bool,
) -> Result<ImportSummary> {
    let total_rows = parsed_rows.len();
    if total_rows > MAX_IMPORT_ROWS {
        bail!(Failure::Invalid)
    }
    // Fail fast with 503 if waitlist storage schema is missing before reporting row-level errors.
    let _ = storage::entry(&s.db, "__probe__").await?;

    let mut valid_count = 0usize;
    let mut invalid_count = 0usize;
    let mut imported_count = 0usize;
    let mut errors = Vec::new();

    for (idx, item) in parsed_rows.into_iter().enumerate() {
        let row_num = idx + 1;
        let create_req = match item {
            Ok(req) => req,
            Err(err) => {
                invalid_count += 1;
                errors.push(err);
                continue;
            }
        };
        match resolve_admin_entry(s, create_req).await? {
            Ok(entry) => {
                valid_count += 1;
                if !dry_run && storage::import_insert(&s.db, &entry).await? {
                    imported_count += 1;
                }
            }
            Err((field, failure, msg)) => {
                invalid_count += 1;
                errors.push(ImportRowError {
                    row: row_num,
                    field: field.to_owned(),
                    code: failure.option2_code().to_owned(),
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

pub async fn import_json(s: &State, rows: Vec<Value>, dry_run: bool) -> Result<ImportSummary> {
    if rows.len() > MAX_IMPORT_ROWS {
        bail!(Failure::Invalid)
    }
    let parsed = rows
        .into_iter()
        .enumerate()
        .map(|(idx, val)| {
            serde_json::from_value::<AdminCreate>(val).map_err(|_| ImportRowError {
                row: idx + 1,
                field: "row".to_owned(),
                code: "invalid_waitlist_data".to_owned(),
                message: "Row must be an object with app_id, target_type, target, email, and optional status or user_uuid_id.".to_owned(),
            })
        })
        .collect();
    process_import_rows(s, parsed, dry_run).await
}

pub async fn import_csv(
    s: &State,
    headers: Vec<String>,
    rows: Vec<Vec<String>>,
    dry_run: bool,
) -> Result<ImportSummary> {
    if rows.len() > MAX_IMPORT_ROWS {
        bail!(Failure::Invalid)
    }
    const ALLOWED: [&str; 7] = [
        "app_id",
        "target_type",
        "target",
        "email",
        "status",
        "user_uuid_id",
        "user_id",
    ];
    if !headers.iter().all(|h| ALLOWED.contains(&h.as_str())) {
        bail!(Failure::Invalid)
    }
    let col = |name: &str| headers.iter().position(|h| h == name);
    let (Some(i_app), Some(i_type), Some(i_target), Some(i_email)) = (
        col("app_id"),
        col("target_type"),
        col("target"),
        col("email"),
    ) else {
        bail!(Failure::Invalid)
    };
    let i_status = col("status");
    let i_user = col("user_uuid_id").or_else(|| col("user_id"));

    let parsed = rows
        .into_iter()
        .enumerate()
        .map(|(idx, cols)| {
            if cols.len() != headers.len() {
                return Err(ImportRowError {
                    row: idx + 1,
                    field: "row".to_owned(),
                    code: "invalid_waitlist_data".to_owned(),
                    message: "CSV row column count does not match header count.".to_owned(),
                });
            }
            Ok(AdminCreate {
                app_id: cols[i_app].clone(),
                target_type: cols[i_type].clone(),
                target: cols[i_target].clone(),
                email: cols[i_email].clone(),
                status: i_status.map(|i| cols[i].clone()),
                user_uuid_id: i_user.map(|i| cols[i].clone()),
            })
        })
        .collect();
    process_import_rows(s, parsed, dry_run).await
}
