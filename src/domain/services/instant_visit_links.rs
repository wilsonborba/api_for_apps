//! Private, expiring references to freshly collected usage events. No new visitor identity.
use crate::{dal::cache::Cache, domain::State};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Serialize, Deserialize)]
pub struct RoomRef {
    pub code: String,
    pub created_at: i64,
    pub expires_at: i64,
}
#[derive(Clone, Serialize, Deserialize)]
pub struct LinkedVisit {
    pub event_id: i64,
    pub session_id: String,
    pub seq: i64,
    pub collected_at: DateTime<Utc>,
    pub ip: String,
    pub signed_in: bool,
    pub masked_email: Option<String>,
    pub user_agent: String,
    pub locale: String,
}
#[derive(Clone)]
pub struct LinkContext {
    pub cache: Cache,
    pub entries: HashMap<i64, RoomRef>,
    pub masked_email: Option<String>,
    pub incomplete_rooms: Vec<RoomRef>,
}
#[derive(Clone)]
pub struct FreshEvent {
    pub id: i64,
    pub seq: i64,
    pub collected_at: DateTime<Utc>,
}
#[derive(Default, Serialize, Deserialize)]
struct Bucket {
    entries: Vec<LinkedVisit>,
    incomplete: bool,
}
impl RoomRef {
    pub fn key(&self) -> String {
        format!(
            "annotations:private-visits:{:x}",
            Sha256::digest(
                format!("{}\0{}\0{}", self.code, self.created_at, self.expires_at).as_bytes()
            )
        )
    }
}
fn cipher(s: &State) -> anyhow::Result<fernet::Fernet> {
    fernet::Fernet::new(&s.settings.get("SERVER_FERNET_KEY_SECRET"))
        .ok_or_else(|| anyhow::anyhow!("Private room reference unavailable"))
}
pub fn issue(s: &State, code: &str, body: &Value) -> Option<String> {
    let room = RoomRef {
        code: code.into(),
        created_at: body.get("created_at")?.as_i64()?,
        expires_at: body.get("expires_at")?.as_i64()?,
    };
    if room.expires_at <= Utc::now().timestamp() {
        return None;
    }
    Some(cipher(s).ok()?.encrypt(&serde_json::to_vec(&room).ok()?))
}
pub async fn context(
    s: &State,
    header: Option<&str>,
    user: Option<&str>,
) -> anyhow::Result<Option<LinkContext>> {
    let Some(header) = header else {
        return Ok(None);
    };
    if header.len() > 16000 {
        return Ok(None);
    }
    let Ok(tokens) = serde_json::from_str::<HashMap<String, String>>(header) else {
        return Ok(None);
    };
    if tokens.len() > 50 {
        return Ok(None);
    }
    let mut entries = HashMap::new();
    let mut checked = HashMap::new();
    let mut incomplete_rooms = vec![];
    for (seq, token) in tokens {
        if token.len() > 2048 {
            continue;
        }
        let Ok(cipher) = cipher(s) else { continue };
        let Ok(bytes) = cipher.decrypt(&token) else {
            continue;
        };
        let Ok(room) = serde_json::from_slice::<RoomRef>(&bytes) else {
            continue;
        };
        let Ok(seq) = seq.parse::<i64>() else {
            continue;
        };
        if seq < 0
            || room.expires_at <= Utc::now().timestamp()
            || room.code.is_empty()
            || room.code.len() > 100
            || !room
                .code
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
        {
            continue;
        }
        let key = room.key();
        let valid = if let Some(valid) = checked.get(&key) {
            *valid
        } else {
            let status = async {
                let base = s.settings.target("annotations")?;
                let response = s
                    .client
                    .get(format!(
                        "{}/instant/{}",
                        base.trim_end_matches('/'),
                        room.code
                    ))
                    .header("x-room-expires-at", room.expires_at.to_string())
                    .timeout(std::time::Duration::from_secs(10))
                    .send()
                    .await
                    .ok()?;
                if response.status() == http::StatusCode::GONE
                    || response.status() == http::StatusCode::NOT_FOUND
                {
                    return Some(false);
                }
                if !response.status().is_success() {
                    return None;
                }
                let current: Value = response.json().await.ok()?;
                Some(
                    current["expires_at"].as_i64() == Some(room.expires_at)
                        && current["created_at"].as_i64() == Some(room.created_at),
                )
            }
            .await;
            if status.is_none() {
                incomplete_rooms.push(room.clone());
            }
            let valid = status.unwrap_or(false);
            checked.insert(key, valid);
            valid
        };
        if valid {
            entries.insert(seq, room);
        }
    }
    let email = match user {
        Some(id) => s.db.telemetry_email(id).await.unwrap_or(None),
        None => None,
    };
    Ok(Some(LinkContext {
        cache: s.cache.clone(),
        entries,
        incomplete_rooms,
        masked_email: email
            .as_deref()
            .map(crate::dal::local::instant_visitors::mask_email),
    }))
}
impl LinkContext {
    pub async fn publish(
        &self,
        events: &[FreshEvent],
        batch: &crate::domain::services::telemetry::EventBatch,
        user: Option<&str>,
        ip: &str,
        agent: &str,
    ) -> anyhow::Result<()> {
        let view: HashSet<i64> = batch
            .events
            .iter()
            .filter(|e| {
                e.event_type == "view"
                    && e.path == "/v1/instant/:code"
                    && e.route == "/v1/instant/:code"
            })
            .map(|e| e.seq)
            .collect();
        for event in events.iter().filter(|e| view.contains(&e.seq)) {
            let Some(room) = self.entries.get(&event.seq) else {
                continue;
            };
            if event.collected_at.timestamp() < room.created_at
                || event.collected_at.timestamp() >= room.expires_at
            {
                continue;
            }
            let record = LinkedVisit {
                event_id: event.id,
                session_id: batch.session_id.clone(),
                seq: event.seq,
                collected_at: event.collected_at,
                ip: ip.into(),
                signed_in: user.is_some(),
                masked_email: self.masked_email.clone(),
                user_agent: agent.into(),
                locale: batch.locale.clone(),
            };
            let key = room.key();
            let mut stored = false;
            for _ in 0..24 {
                let ttl = room.expires_at - Utc::now().timestamp();
                if ttl <= 0 {
                    stored = true;
                    break;
                }
                let old = self.cache.get(&key, false).await?;
                let mut bucket: Bucket = old
                    .as_ref()
                    .map(|v| serde_json::from_value(v.clone()))
                    .transpose()?
                    .unwrap_or_default();
                let rows = &mut bucket.entries;
                if rows
                    .iter()
                    .any(|r| r.event_id == record.event_id && r.collected_at == record.collected_at)
                {
                    stored = true;
                    break;
                }
                if rows.len() < 5000 {
                    rows.push(record.clone());
                } else {
                    bucket.incomplete = true;
                }
                let next = json!(bucket);
                stored = match old {
                    Some(old) => {
                        self.cache
                            .compare_and_swap(&key, &old, next, Some(ttl as u64), None)
                            .await?
                    }
                    None => self.cache.set(&key, next, ttl as u64, true).await?,
                };
                if stored {
                    break;
                }
            }
            anyhow::ensure!(stored, "Private visit association busy");
        }
        for room in &self.incomplete_rooms {
            let key = room.key();
            let ttl = room.expires_at - Utc::now().timestamp();
            if ttl <= 0 {
                continue;
            }
            for _ in 0..24 {
                let old = self.cache.get(&key, false).await?;
                let mut bucket: Bucket = old
                    .as_ref()
                    .map(|v| serde_json::from_value(v.clone()))
                    .transpose()?
                    .unwrap_or_default();
                bucket.incomplete = true;
                let next = json!(bucket);
                let stored = match old {
                    Some(old) => {
                        self.cache
                            .compare_and_swap(&key, &old, next, Some(ttl as u64), None)
                            .await?
                    }
                    None => self.cache.set(&key, next, ttl as u64, true).await?,
                };
                if stored {
                    break;
                }
            }
        }
        Ok(())
    }
}
pub async fn read(s: &State, room: &RoomRef) -> anyhow::Result<(Vec<LinkedVisit>, bool)> {
    let bucket: Bucket = s
        .cache
        .get(&room.key(), false)
        .await?
        .map(serde_json::from_value)
        .transpose()?
        .unwrap_or_default();
    let ids = bucket
        .entries
        .iter()
        .map(|r| r.event_id)
        .collect::<Vec<_>>();
    let committed = s.db.immutable_usage_events(&ids).await?;
    let committed: HashSet<_> = committed
        .into_iter()
        .map(|e| (e.id, e.session_id, e.seq, e.collected_at))
        .collect();
    Ok((
        bucket
            .entries
            .into_iter()
            .filter(|r| {
                r.collected_at.timestamp() >= room.created_at
                    && r.collected_at.timestamp() < room.expires_at
                    && committed.contains(&(
                        r.event_id,
                        r.session_id.clone(),
                        r.seq,
                        r.collected_at,
                    ))
            })
            .collect(),
        !bucket.incomplete,
    ))
}
