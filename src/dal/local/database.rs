use crate::core::settings::Settings;
use anyhow::{Result, bail};
use serde_json::{Value, json};
use sqlx::{Column, Row};
// Typed query helpers shared by the normalized central tables.
macro_rules! all {
    ($db:expr,$kind:ty,$sql:expr $(,$value:expr)* $(,)?) => {{
        match $db {
            Database::Pg(pool) => sqlx::query_as::<_, $kind>($sql)$(.bind($value))*.fetch_all(pool).await?,
            Database::Sqlite(pool) => sqlx::query_as::<_, $kind>($sql)$(.bind($value))*.fetch_all(pool).await?,
        }
    }};
}
macro_rules! one {
    ($db:expr,$kind:ty,$sql:expr $(,$value:expr)* $(,)?) => {{
        match $db {
            Database::Pg(pool) => sqlx::query_as::<_, $kind>($sql)$(.bind($value))*.fetch_optional(pool).await?,
            Database::Sqlite(pool) => sqlx::query_as::<_, $kind>($sql)$(.bind($value))*.fetch_optional(pool).await?,
        }
    }};
}
macro_rules! execute {
    ($db:expr,$sql:expr $(,$value:expr)* $(,)?) => {{
        match $db {
            Database::Pg(pool) => sqlx::query($sql)$(.bind($value))*.execute(pool).await?.rows_affected(),
            Database::Sqlite(pool) => sqlx::query($sql)$(.bind($value))*.execute(pool).await?.rows_affected(),
        }
    }};
}
pub(crate) use {all, execute, one};
#[derive(Clone)]
pub enum Database {
    Pg(sqlx::PgPool),
    Sqlite(sqlx::SqlitePool),
}
impl Database {
    pub async fn new(s: &Settings) -> Result<Self> {
        let path = s.get("TEST_SQLITE_PATH");
        if !path.is_empty() {
            if !std::path::Path::new(&path).is_file() {
                bail!("SQLite fixture must already exist")
            }
            return Ok(Self::Sqlite(
                sqlx::SqlitePool::connect(&format!("sqlite://{path}")).await?,
            ));
        }
        let opts = sqlx::postgres::PgConnectOptions::new()
            .host(&s.get("DEFAULT_DB_HOST"))
            .port(s.number("DEFAULT_DB_PORT", 5432) as u16)
            .username(&s.get("DEFAULT_DB_USER"))
            .password(&s.get("DEFAULT_DB_PASSWORD"))
            .database(&s.get("DEFAULT_DB_NAME"))
            .ssl_mode(
                s.get("DEFAULT_DB_SSLMODE")
                    .parse()
                    .unwrap_or(sqlx::postgres::PgSslMode::Require),
            );
        Ok(Self::Pg(
            sqlx::postgres::PgPoolOptions::new()
                .max_connections(12)
                .connect_lazy_with(opts),
        ))
    }
    pub async fn all(&self, table: &str) -> Result<Vec<Value>> {
        if !matches!(
            table,
            "defaultdb_user" | "defaultdb_support_ticket" | "alembic_version"
        ) {
            bail!("Unsupported table")
        }
        match self {
            Self::Pg(p) => Ok(sqlx::query_scalar::<_, Value>(&format!(
                "SELECT to_jsonb(t) FROM {table} t"
            ))
            .fetch_all(p)
            .await?),
            Self::Sqlite(p) => {
                let rows = sqlx::query(&format!("SELECT * FROM {table}"))
                    .fetch_all(p)
                    .await?;
                Ok(rows.iter().map(|r| sqlite_row(table, r)).collect())
            }
        }
    }
    /// One bounded, filtered page of support tickets, newest activity first.
    /// `user` restricts the page to that owner; `None` is the administrator view.
    pub async fn support_tickets(
        &self,
        user: Option<&str>,
        source_app: Option<&str>,
        status: Option<&str>,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<Value>> {
        const FILTER: &str = "WHERE (CAST($1 AS TEXT) IS NULL OR t.user_id=$1) AND (CAST($2 AS TEXT) IS NULL OR t.source_app=$2) AND (CAST($3 AS TEXT) IS NULL OR t.status=$3) ORDER BY t.updated_at DESC,t.id LIMIT $4 OFFSET $5";
        match self {
            Self::Pg(p) => Ok(sqlx::query_scalar::<_, Value>(&format!(
                "SELECT to_jsonb(t) FROM defaultdb_support_ticket t {FILTER}"
            ))
            .bind(user)
            .bind(source_app)
            .bind(status)
            .bind(limit)
            .bind(offset)
            .fetch_all(p)
            .await?),
            Self::Sqlite(p) => {
                let rows = sqlx::query(&format!(
                    "SELECT * FROM defaultdb_support_ticket t {FILTER}"
                ))
                .bind(user)
                .bind(source_app)
                .bind(status)
                .bind(limit)
                .bind(offset)
                .fetch_all(p)
                .await?;
                Ok(rows
                    .iter()
                    .map(|r| sqlite_row("defaultdb_support_ticket", r))
                    .collect())
            }
        }
    }
    /// All ticket IDs owned by one user, used to authorize attachment downloads.
    pub async fn support_ticket_ids_for_user(&self, user: &str) -> Result<Vec<String>> {
        match self {
            Self::Pg(p) => Ok(sqlx::query_scalar::<_, String>(
                "SELECT id::text FROM defaultdb_support_ticket WHERE user_id = $1",
            )
            .bind(user)
            .fetch_all(p)
            .await?),
            Self::Sqlite(p) => Ok(sqlx::query_scalar::<_, String>(
                "SELECT id FROM defaultdb_support_ticket WHERE user_id = $1",
            )
            .bind(user)
            .fetch_all(p)
            .await?),
        }
    }
    pub async fn find(&self, table: &str, key: &str, v: &Value) -> Result<Option<Value>> {
        let valid = matches!(
            (table, key),
            ("defaultdb_user", "id" | "email" | "uuid_id")
                | ("defaultdb_support_ticket", "id" | "email")
        );
        if !valid {
            bail!("Unsupported lookup")
        }
        if let Self::Pg(p) = self {
            let cols = self.fields_for(table).await?;
            let typ = resolve_pg_column_type(&cols, table, key)?;
            let value = v
                .as_str()
                .map(str::to_owned)
                .unwrap_or_else(|| v.to_string());
            if typ.eq_ignore_ascii_case("uuid") && uuid::Uuid::parse_str(value.trim()).is_err() {
                return Ok(None);
            }
            return Ok(sqlx::query_scalar::<_, Value>(&format!(
                "SELECT to_jsonb(t) FROM {table} t WHERE \"{key}\"=CAST($1 AS {typ})"
            ))
            .bind(value)
            .fetch_optional(p)
            .await?);
        }
        Ok(self.all(table).await?.into_iter().find(|r| &r[key] == v))
    }
    pub async fn fields(&self) -> Result<Value> {
        match self {
            Self::Pg(p) => {
                let rows=sqlx::query("SELECT a.attname,pg_catalog.format_type(a.atttypid,a.atttypmod) FROM pg_catalog.pg_attribute a JOIN pg_catalog.pg_class c ON c.oid=a.attrelid JOIN pg_catalog.pg_namespace n ON n.oid=c.relnamespace WHERE c.relname='defaultdb_user' AND n.nspname=current_schema() AND a.attnum>0 AND NOT a.attisdropped").fetch_all(p).await?;
                let mut o = serde_json::Map::new();
                for r in rows {
                    o.insert(
                        r.get::<String, _>(0),
                        json!(
                            r.get::<String, _>(1)
                                .to_uppercase()
                                .replace("CHARACTER VARYING", "VARCHAR")
                                .replace("TIMESTAMP WITH TIME ZONE", "TIMESTAMP")
                        ),
                    );
                }
                Ok(Value::Object(o))
            }
            Self::Sqlite(p) => {
                let rows = sqlx::query("PRAGMA table_info(defaultdb_user)")
                    .fetch_all(p)
                    .await?;
                let mut o = serde_json::Map::new();
                for r in rows {
                    o.insert(
                        r.get::<String, _>("name"),
                        json!(r.get::<String, _>("type")),
                    );
                }
                Ok(Value::Object(o))
            }
        }
    }
    pub async fn insert(&self, table: &str, v: &Value) -> Result<Value> {
        self.write(table, None, v).await
    }
    pub async fn update(&self, table: &str, id: &Value, v: &Value) -> Result<Value> {
        self.write(table, Some(id), v).await
    }
    async fn write(&self, table: &str, id: Option<&Value>, v: &Value) -> Result<Value> {
        if !matches!(table, "defaultdb_user" | "defaultdb_support_ticket") {
            bail!("Unsupported table")
        }
        let o = v
            .as_object()
            .ok_or_else(|| anyhow::anyhow!("Expected object"))?;
        for k in o.keys() {
            if !k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                bail!("Invalid column")
            }
        }
        match self {
            Self::Pg(p) => {
                let cols = self.fields_for(table).await?;
                let mut qb = sqlx::QueryBuilder::<sqlx::Postgres>::new(if id.is_some() {
                    format!("UPDATE {table} SET ")
                } else {
                    format!("INSERT INTO {table} (")
                });
                if id.is_none() {
                    qb.push(
                        o.keys()
                            .map(|s| format!("\"{s}\""))
                            .collect::<Vec<_>>()
                            .join(","),
                    )
                    .push(") SELECT ");
                }
                for (i, k) in o.keys().enumerate() {
                    if i > 0 {
                        qb.push(",");
                    }
                    if id.is_some() {
                        qb.push(format!("\"{k}\" = "));
                    }
                    let ty = cols.get(k).and_then(Value::as_str).unwrap_or("text");
                    if !ty.chars().all(|c| {
                        c.is_ascii_alphanumeric() || c == ' ' || c == '_' || c == '[' || c == ']'
                    }) {
                        bail!("Unsupported SQL type")
                    }
                    qb.push("CAST(")
                        .push_bind(if o[k].is_null() {
                            None
                        } else {
                            Some(
                                o[k].as_str()
                                    .map(str::to_owned)
                                    .unwrap_or_else(|| o[k].to_string()),
                            )
                        })
                        .push(format!(" AS {ty})"));
                }
                if let Some(id) = id {
                    let ty = resolve_pg_column_type(&cols, table, "id")?;
                    let id_str = id
                        .as_str()
                        .map(str::to_owned)
                        .unwrap_or_else(|| id.to_string());
                    if ty.eq_ignore_ascii_case("uuid")
                        && uuid::Uuid::parse_str(id_str.trim()).is_err()
                    {
                        bail!("Invalid UUID identifier");
                    }
                    qb.push(" WHERE id = CAST(")
                        .push_bind(id_str)
                        .push(format!(" AS {ty})"));
                }
                qb.push(format!(" RETURNING to_jsonb({table}.*)"));
                Ok(qb.build_query_scalar::<Value>().fetch_one(p).await?)
            }
            Self::Sqlite(p) => {
                let keys: Vec<_> = o.keys().collect();
                let sql = if id.is_some() {
                    format!(
                        "UPDATE {table} SET {} WHERE id = ?",
                        keys.iter()
                            .map(|k| format!("\"{k}\"=?"))
                            .collect::<Vec<_>>()
                            .join(",")
                    )
                } else {
                    format!(
                        "INSERT INTO {table} ({}) VALUES ({})",
                        keys.iter()
                            .map(|k| format!("\"{k}\""))
                            .collect::<Vec<_>>()
                            .join(","),
                        vec!["?"; keys.len()].join(",")
                    )
                };
                let mut q = sqlx::query(&sql);
                for k in keys {
                    q = if o[k].is_boolean() {
                        q.bind(o[k].as_bool().map(|b| if b { 1i64 } else { 0 }))
                    } else if o[k].is_i64() {
                        q.bind(o[k].as_i64())
                    } else {
                        q.bind(if o[k].is_null() {
                            None
                        } else {
                            Some(
                                o[k].as_str()
                                    .map(str::to_owned)
                                    .unwrap_or_else(|| o[k].to_string()),
                            )
                        })
                    };
                }
                if let Some(id) = id {
                    q = q.bind(
                        id.as_str()
                            .map(str::to_owned)
                            .unwrap_or_else(|| id.to_string()),
                    );
                }
                let r = q.execute(p).await?;
                let id = id.cloned().unwrap_or_else(|| {
                    v.get("id").cloned().unwrap_or(json!(r.last_insert_rowid()))
                });
                Ok(self
                    .find(table, "id", &id)
                    .await?
                    .unwrap_or_else(|| v.clone()))
            }
        }
    }
    async fn fields_for(&self, table: &str) -> Result<Value> {
        if let Self::Pg(p) = self {
            let r = sqlx::query(
                "SELECT column_name,data_type FROM information_schema.columns WHERE table_schema = current_schema() AND table_name=$1",
            )
            .bind(table)
            .fetch_all(p)
            .await?;
            let mut o = serde_json::Map::new();
            for x in r {
                o.insert(x.get::<String, _>(0), json!(x.get::<String, _>(1)));
            }
            Ok(Value::Object(o))
        } else {
            Ok(json!({}))
        }
    }
}

pub(crate) fn resolve_pg_column_type(cols: &Value, table: &str, key: &str) -> Result<String> {
    let fallback = match (table, key) {
        ("defaultdb_user", "id") => "integer",
        ("defaultdb_support_ticket", "id") => "uuid",
        _ => "text",
    };
    let ty = cols.get(key).and_then(Value::as_str).unwrap_or(fallback);
    if !ty
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == ' ' || c == '_' || c == '[' || c == ']')
    {
        bail!("Unsupported SQL type");
    }
    Ok(ty.to_owned())
}
fn sqlite_row(table: &str, r: &sqlx::sqlite::SqliteRow) -> Value {
    let mut o = serde_json::Map::new();
    for c in r.columns() {
        let k = c.name();
        let v = if k == "is_active" {
            r.try_get::<Option<i64>, _>(k)
                .ok()
                .flatten()
                .map(|x| json!(x != 0))
                .unwrap_or(Value::Null)
        } else if matches!(k, "id" | "access_level") && table == "defaultdb_user" {
            r.try_get::<Option<i64>, _>(k)
                .ok()
                .flatten()
                .map(Value::from)
                .unwrap_or(Value::Null)
        } else {
            r.try_get::<Option<String>, _>(k)
                .ok()
                .flatten()
                .map(Value::from)
                .unwrap_or(Value::Null)
        };
        o.insert(k.into(), v);
    }
    Value::Object(o)
}
