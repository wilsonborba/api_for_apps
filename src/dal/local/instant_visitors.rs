//! Read-only projection of existing usage telemetry, scoped to one room lifetime.
#[cfg(test)]
use super::database::Database;
#[cfg(test)]
use chrono::{DateTime, Utc};
use serde::Deserialize;
#[cfg(test)]
use serde::Serialize;
#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Query {
    pub page: Option<i64>,
    pub limit: Option<i64>,
    pub account: Option<String>,
    pub sort: Option<String>,
}
#[cfg(test)]
#[derive(sqlx::FromRow, Serialize)]
pub struct Visit {
    pub ip: String,
    pub entered_at: DateTime<Utc>,
    pub last_observed_at: DateTime<Utc>,
    #[serde(skip_serializing)]
    pub email: Option<String>,
    #[serde(skip_serializing)]
    pub user_id: Option<String>,
    pub user_agent: String,
    pub locale: String,
}
#[cfg(test)]
impl Database {
    pub async fn instant_visitors(
        &self,
        code: &str,
        from: DateTime<Utc>,
        to: DateTime<Utc>,
        q: &Query,
    ) -> anyhow::Result<Vec<Visit>> {
        let sort = match q.sort.as_deref().unwrap_or("newest") {
            "oldest" => "entered_at ASC,s.id ASC",
            _ => "entered_at DESC,s.id DESC",
        };
        let account = match q.account.as_deref().unwrap_or("all") {
            "signed_in" => "AND s.user_id IS NOT NULL",
            "anonymous" => "AND s.user_id IS NULL",
            _ => "",
        };
        let sql = format!(
            "SELECT s.ip,MIN(e.created_at) AS entered_at,MAX(e.created_at) AS last_observed_at,u.email,s.user_id,s.user_agent,s.locale FROM defaultdb_usage_event e JOIN defaultdb_usage_session s ON s.id=e.session_id LEFT JOIN defaultdb_user u ON u.uuid_id=s.user_id WHERE s.app_id='annotations' AND e.path=$1 AND e.created_at >= $2 AND e.created_at < $3 {account} GROUP BY s.id,s.ip,u.email,s.user_id,s.user_agent,s.locale ORDER BY {sort} LIMIT $4 OFFSET $5"
        );
        let path = format!("/v1/instant/{code}");
        let limit = q.limit.unwrap_or(25);
        Ok(match self {
            Self::Pg(pool) => {
                sqlx::query_as::<_, Visit>(&sql)
                    .bind(&path)
                    .bind(from)
                    .bind(to)
                    .bind(limit + 1)
                    .bind((q.page.unwrap_or(1) - 1) * limit)
                    .fetch_all(pool)
                    .await?
            }
            Self::Sqlite(pool) => {
                sqlx::query_as::<_, Visit>(&sql)
                    .bind(&path)
                    .bind(from)
                    .bind(to)
                    .bind(limit + 1)
                    .bind((q.page.unwrap_or(1) - 1) * limit)
                    .fetch_all(pool)
                    .await?
            }
        })
    }
}
pub fn mask_email(email: &str) -> String {
    match email.split_once('@') {
        Some((name, domain)) if !name.is_empty() && !domain.is_empty() => format!(
            "{}***@{domain}",
            name.chars()
                .take(3.min(name.chars().count().saturating_sub(1)))
                .collect::<String>()
        ),
        _ => "***".into(),
    }
}
