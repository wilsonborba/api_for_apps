//! Typed SQL over normalized dynamic platform rules. Scalar columns only.
use super::database::{Database, all, execute, one};
use crate::domain::models::platform_rules::{GLOBAL_SCOPE_SENTINEL, NewPlatformRule, PlatformRule};
use anyhow::Result;
use chrono::Utc;

const COLUMNS: &str = "id,scope_app_id,rule_key,rule_value,value_type,description,is_enabled,updated_by_uuid_id,created_at,updated_at";

pub async fn app_exists(db: &Database, app: &str) -> Result<bool> {
    let row: Option<(String,)> = one!(
        db,
        (String,),
        "SELECT id FROM defaultdb_app WHERE id=$1",
        app
    );
    Ok(row.is_some())
}

pub async fn list(
    db: &Database,
    scope_mode: &str,
    scope_app_id: &str,
    enabled_mode: i64,
    limit: i64,
    offset: i64,
) -> Result<Vec<PlatformRule>> {
    Ok(all!(
        db,
        PlatformRule,
        &format!(
            "SELECT {COLUMNS} FROM platform_rules WHERE ($1='all' OR ($1='global' AND scope_app_id IS NULL) OR ($1='app' AND scope_app_id=$2)) AND ($3=-1 OR ($3=1 AND is_enabled=TRUE) OR ($3=0 AND is_enabled=FALSE)) ORDER BY COALESCE(scope_app_id,'{GLOBAL_SCOPE_SENTINEL}') ASC,rule_key ASC,id ASC LIMIT $4 OFFSET $5"
        ),
        scope_mode,
        scope_app_id,
        enabled_mode,
        limit,
        offset
    ))
}

pub async fn get(db: &Database, id: &str) -> Result<Option<PlatformRule>> {
    Ok(one!(
        db,
        PlatformRule,
        &format!("SELECT {COLUMNS} FROM platform_rules WHERE id=$1"),
        id
    ))
}

pub async fn find_by_scope_and_key(
    db: &Database,
    scope_app_id: Option<&str>,
    rule_key: &str,
) -> Result<Option<PlatformRule>> {
    let scope = scope_app_id.unwrap_or(GLOBAL_SCOPE_SENTINEL);
    Ok(one!(
        db,
        PlatformRule,
        &format!(
            "SELECT {COLUMNS} FROM platform_rules WHERE COALESCE(scope_app_id,'{GLOBAL_SCOPE_SENTINEL}')=$1 AND rule_key=$2"
        ),
        scope,
        rule_key
    ))
}

pub async fn insert(db: &Database, row: &NewPlatformRule) -> Result<()> {
    let now = Utc::now();
    execute!(
        db,
        "INSERT INTO platform_rules(id,scope_app_id,rule_key,rule_value,value_type,description,is_enabled,updated_by_uuid_id,created_at,updated_at) VALUES($1,$2,$3,$4,$5,$6,$7,(SELECT uuid_id FROM defaultdb_user WHERE uuid_id=$8),$9,$9)",
        &row.id,
        &row.scope_app_id,
        &row.rule_key,
        &row.rule_value,
        &row.value_type,
        &row.description,
        row.is_enabled,
        &row.updated_by_uuid_id,
        now
    );
    Ok(())
}

pub async fn update(db: &Database, row: &NewPlatformRule) -> Result<bool> {
    let now = Utc::now();
    Ok(execute!(
        db,
        "UPDATE platform_rules SET scope_app_id=$1,rule_key=$2,rule_value=$3,value_type=$4,description=$5,is_enabled=$6,updated_by_uuid_id=(SELECT uuid_id FROM defaultdb_user WHERE uuid_id=$7),updated_at=$8 WHERE id=$9",
        &row.scope_app_id,
        &row.rule_key,
        &row.rule_value,
        &row.value_type,
        &row.description,
        row.is_enabled,
        &row.updated_by_uuid_id,
        now,
        &row.id
    ) > 0)
}

pub async fn upsert_by_scope_key(db: &Database, row: &NewPlatformRule) -> Result<bool> {
    if let Some(existing) =
        find_by_scope_and_key(db, row.scope_app_id.as_deref(), &row.rule_key).await?
    {
        let updated = NewPlatformRule {
            id: existing.id,
            scope_app_id: row.scope_app_id.clone(),
            rule_key: row.rule_key.clone(),
            rule_value: row.rule_value.clone(),
            value_type: row.value_type.clone(),
            description: row.description.clone(),
            is_enabled: row.is_enabled,
            updated_by_uuid_id: row.updated_by_uuid_id.clone(),
        };
        return update(db, &updated).await;
    }
    insert(db, row).await?;
    Ok(true)
}

pub async fn delete(db: &Database, id: &str) -> Result<bool> {
    Ok(execute!(db, "DELETE FROM platform_rules WHERE id=$1", id) > 0)
}
