//! Typed SQL operations over `defaultdb_user` and `user_profile_details`.
use super::database::{Database, all, execute, one};
use crate::domain::models::profile::{AccountRow, AppActivityRow, ProfileDetails, RegisteredApp};
use anyhow::Result;
use chrono::{DateTime, Utc};
use serde_json::Value;
use sqlx::Row;

const DETAILS_COLUMNS: &str = "user_uuid_id,avatar_reference,bio,address_line,city,state_region,postal_code,country_code,timezone,locale,theme_mode,minimal_3d_mode,updated_at";

pub async fn account_by_uuid(db: &Database, user_uuid_id: &str) -> Result<Option<AccountRow>> {
    match db {
        Database::Pg(pool) => {
            let row = sqlx::query_scalar::<_, Value>(
                "SELECT to_jsonb(t) FROM defaultdb_user t WHERE uuid_id=$1",
            )
            .bind(user_uuid_id)
            .fetch_optional(pool)
            .await?;
            Ok(row.and_then(account_from_json))
        }
        Database::Sqlite(pool) => {
            let row = sqlx::query(
                "SELECT uuid_id,email,username,first_name,last_name,phone_number,access_level,is_active,last_login,date_joined FROM defaultdb_user WHERE uuid_id=$1",
            )
            .bind(user_uuid_id)
            .fetch_optional(pool)
            .await?;
            Ok(row.map(|r| AccountRow {
                user_uuid_id: r.try_get::<String, _>("uuid_id").unwrap_or_default(),
                email: r.try_get::<String, _>("email").unwrap_or_default(),
                username: r.try_get::<Option<String>, _>("username").ok().flatten(),
                first_name: r.try_get::<Option<String>, _>("first_name").ok().flatten(),
                last_name: r.try_get::<Option<String>, _>("last_name").ok().flatten(),
                phone_number: r
                    .try_get::<Option<String>, _>("phone_number")
                    .ok()
                    .flatten(),
                access_level: r.try_get::<i64, _>("access_level").unwrap_or(3),
                is_active: r
                    .try_get::<i64, _>("is_active")
                    .map(|v| v != 0)
                    .or_else(|_| r.try_get::<bool, _>("is_active"))
                    .unwrap_or(false),
                last_login: r.try_get::<Option<String>, _>("last_login").ok().flatten(),
                date_joined: r.try_get::<Option<String>, _>("date_joined").ok().flatten(),
            }))
        }
    }
}

fn account_from_json(value: Value) -> Option<AccountRow> {
    let obj = value.as_object()?;
    let opt_str = |key: &str| obj.get(key).and_then(Value::as_str).map(str::to_owned);
    Some(AccountRow {
        user_uuid_id: opt_str("uuid_id")?,
        email: opt_str("email").unwrap_or_default(),
        username: opt_str("username"),
        first_name: opt_str("first_name"),
        last_name: opt_str("last_name"),
        phone_number: opt_str("phone_number"),
        access_level: obj.get("access_level").and_then(Value::as_i64).unwrap_or(3),
        is_active: obj
            .get("is_active")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        last_login: opt_str("last_login"),
        date_joined: opt_str("date_joined"),
    })
}

pub async fn update_account(
    db: &Database,
    user_uuid_id: &str,
    first_name: Option<&str>,
    last_name: Option<&str>,
    phone_number: Option<&str>,
) -> Result<bool> {
    Ok(execute!(
        db,
        "UPDATE defaultdb_user SET first_name=$1,last_name=$2,phone_number=$3 WHERE uuid_id=$4",
        first_name,
        last_name,
        phone_number,
        user_uuid_id
    ) > 0)
}

pub async fn details(db: &Database, user_uuid_id: &str) -> Result<Option<ProfileDetails>> {
    Ok(one!(
        db,
        ProfileDetails,
        &format!("SELECT {DETAILS_COLUMNS} FROM user_profile_details WHERE user_uuid_id=$1"),
        user_uuid_id
    ))
}

pub async fn upsert_details(db: &Database, row: &ProfileDetails) -> Result<()> {
    execute!(
        db,
        "INSERT INTO user_profile_details(user_uuid_id,avatar_reference,bio,address_line,city,state_region,postal_code,country_code,timezone,locale,theme_mode,minimal_3d_mode,updated_at) VALUES($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13) ON CONFLICT(user_uuid_id) DO UPDATE SET bio=excluded.bio,address_line=excluded.address_line,city=excluded.city,state_region=excluded.state_region,postal_code=excluded.postal_code,country_code=excluded.country_code,timezone=excluded.timezone,locale=excluded.locale,theme_mode=excluded.theme_mode,minimal_3d_mode=excluded.minimal_3d_mode,updated_at=excluded.updated_at",
        &row.user_uuid_id,
        &row.avatar_reference,
        &row.bio,
        &row.address_line,
        &row.city,
        &row.state_region,
        &row.postal_code,
        &row.country_code,
        &row.timezone,
        &row.locale,
        &row.theme_mode,
        row.minimal_3d_mode,
        row.updated_at
    );
    Ok(())
}

pub async fn avatar_reference(db: &Database, user_uuid_id: &str) -> Result<Option<String>> {
    let row: Option<(Option<String>,)> = one!(
        db,
        (Option<String>,),
        "SELECT avatar_reference FROM user_profile_details WHERE user_uuid_id=$1",
        user_uuid_id
    );
    Ok(row
        .and_then(|r| r.0)
        .filter(|value| !value.trim().is_empty()))
}

pub async fn set_avatar_reference(
    db: &Database,
    user_uuid_id: &str,
    reference: &str,
    now: DateTime<Utc>,
) -> Result<()> {
    execute!(
        db,
        "INSERT INTO user_profile_details(user_uuid_id,avatar_reference,updated_at) VALUES($1,$2,$3) ON CONFLICT(user_uuid_id) DO UPDATE SET avatar_reference=excluded.avatar_reference,updated_at=excluded.updated_at",
        user_uuid_id,
        reference,
        now
    );
    Ok(())
}

pub async fn clear_avatar_reference(
    db: &Database,
    user_uuid_id: &str,
    now: DateTime<Utc>,
) -> Result<bool> {
    Ok(execute!(
        db,
        "UPDATE user_profile_details SET avatar_reference=NULL,updated_at=$1 WHERE user_uuid_id=$2",
        now,
        user_uuid_id
    ) > 0)
}

pub async fn active_apps(db: &Database) -> Result<Vec<RegisteredApp>> {
    Ok(all!(
        db,
        RegisteredApp,
        "SELECT id,name,is_active FROM defaultdb_app WHERE is_active=TRUE ORDER BY id"
    ))
}

pub async fn user_app_activity(db: &Database, user_uuid_id: &str) -> Result<Vec<AppActivityRow>> {
    Ok(all!(
        db,
        AppActivityRow,
        "SELECT app_id,COUNT(*) AS session_count,MAX(started_at) AS last_seen_at FROM defaultdb_usage_session WHERE user_id=$1 GROUP BY app_id",
        user_uuid_id
    ))
}
