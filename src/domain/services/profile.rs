//! Unified user profile and isolated FSM avatar domain service.
pub use crate::domain::models::profile::Failure;
use crate::domain::models::profile::{
    AvatarDeleteResult, AvatarStream, AvatarUploadResult, ConnectedAppSummary, MAX_AVATAR_BYTES,
    PatchField, ProfileDetails, ProfilePatch, THEME_MODES, UserProfile,
};
use crate::{
    dal::{
        local::profile as storage,
        remote::fsm::{self, FsmError},
    },
    domain::State,
};
use anyhow::{Result, bail};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;

pub const AVATAR_CACHE_TTL_SECONDS: u64 = 3600;

pub fn avatar_cache_key(user_uuid_id: &str) -> String {
    format!("avatar:{user_uuid_id}")
}

pub fn avatar_url_for(user_uuid_id: &str, avatar_reference: &str) -> String {
    let encoded_reference =
        url::form_urlencoded::byte_serialize(avatar_reference.as_bytes()).collect::<String>();
    format!("/user/avatar/v1/{user_uuid_id}?v={encoded_reference}")
}

mod raw_bytes {
    use serde::{Deserializer, Serializer, de};

    pub fn serialize<S: Serializer>(bytes: &[u8], serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_bytes(bytes)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<u8>, D::Error> {
        struct Visitor;

        impl<'de> de::Visitor<'de> for Visitor {
            type Value = Vec<u8>;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("byte buffer")
            }

            fn visit_bytes<E: de::Error>(self, value: &[u8]) -> Result<Self::Value, E> {
                Ok(value.to_vec())
            }

            fn visit_byte_buf<E: de::Error>(self, value: Vec<u8>) -> Result<Self::Value, E> {
                Ok(value)
            }
        }

        deserializer.deserialize_byte_buf(Visitor)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CachedAvatar {
    reference: String,
    content_type: String,
    etag: String,
    #[serde(with = "raw_bytes")]
    bytes: Vec<u8>,
}

async fn invalidate_avatar_cache(s: &State, user_uuid_id: &str) {
    if let Err(error) = s.cache.delete(&avatar_cache_key(user_uuid_id)).await {
        tracing::warn!(%user_uuid_id, ?error, "Failed to invalidate avatar cache in Redis");
    }
}

/// Validate image format strictly by magic bytes (PNG, JPEG, or WebP).
pub fn detect_image_type(bytes: &[u8]) -> Option<(&'static str, &'static str)> {
    if bytes.len() >= 8 && bytes.starts_with(&[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]) {
        return Some(("image/png", "png"));
    }
    if bytes.len() >= 3 && bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return Some(("image/jpeg", "jpg"));
    }
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Some(("image/webp", "webp"));
    }
    None
}

pub fn valid_user_uuid(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 64
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
}

fn invalid(field: &str, reason: &str) -> Failure {
    Failure::InvalidField {
        field: field.into(),
        reason: reason.into(),
    }
}

fn normalize_single_line(
    field: &str,
    patch: PatchField<String>,
    current: Option<String>,
    max_chars: usize,
) -> Result<Option<String>> {
    match patch {
        PatchField::Missing => Ok(current),
        PatchField::Null => Ok(None),
        PatchField::Value(raw) => {
            if raw.chars().any(char::is_control) {
                bail!(invalid(field, "Must not contain control characters."))
            }
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                return Ok(None);
            }
            if trimmed.chars().count() > max_chars {
                bail!(invalid(
                    field,
                    &format!("Must have at most {max_chars} characters.")
                ))
            }
            Ok(Some(trimmed.to_owned()))
        }
    }
}

fn normalize_bio(patch: PatchField<String>, current: Option<String>) -> Result<Option<String>> {
    match patch {
        PatchField::Missing => Ok(current),
        PatchField::Null => Ok(None),
        PatchField::Value(raw) => {
            if raw
                .chars()
                .any(|c| c.is_control() && !matches!(c, '\n' | '\r' | '\t'))
            {
                bail!(invalid(
                    "bio",
                    "Must not contain disallowed control characters."
                ))
            }
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                return Ok(None);
            }
            if trimmed.chars().count() > 2000 {
                bail!(invalid("bio", "Must have at most 2000 characters."))
            }
            Ok(Some(trimmed.to_owned()))
        }
    }
}

fn normalize_phone(patch: PatchField<String>, current: Option<String>) -> Result<Option<String>> {
    match patch {
        PatchField::Missing => Ok(current),
        PatchField::Null => Ok(None),
        PatchField::Value(raw) => {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                return Ok(None);
            }
            if trimmed.chars().count() > 32
                || !trimmed
                    .chars()
                    .all(|c| c.is_ascii_digit() || matches!(c, '+' | '-' | ' ' | '(' | ')'))
            {
                bail!(invalid(
                    "phone_number",
                    "Must be up to 32 characters using digits, spaces, +, -, (, or )."
                ))
            }
            Ok(Some(trimmed.to_owned()))
        }
    }
}

fn normalize_country_code(
    patch: PatchField<String>,
    current: Option<String>,
) -> Result<Option<String>> {
    match patch {
        PatchField::Missing => Ok(current),
        PatchField::Null => Ok(None),
        PatchField::Value(raw) => {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                return Ok(None);
            }
            if !(2..=8).contains(&trimmed.len())
                || !trimmed.bytes().all(|b| b.is_ascii_alphabetic())
            {
                bail!(invalid(
                    "country_code",
                    "Must contain 2 to 8 ASCII letters."
                ))
            }
            Ok(Some(trimmed.to_ascii_uppercase()))
        }
    }
}

fn normalize_timezone(
    patch: PatchField<String>,
    current: Option<String>,
) -> Result<Option<String>> {
    match patch {
        PatchField::Missing => Ok(current),
        PatchField::Null => Ok(None),
        PatchField::Value(raw) => {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                return Ok(None);
            }
            if trimmed.len() > 64
                || !trimmed
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'/' | b'_' | b'-' | b'+'))
            {
                bail!(invalid(
                    "timezone",
                    "Must be a valid timezone identifier up to 64 ASCII characters."
                ))
            }
            Ok(Some(trimmed.to_owned()))
        }
    }
}

fn normalize_locale(patch: PatchField<String>, current: Option<String>) -> Result<Option<String>> {
    match patch {
        PatchField::Missing => Ok(current),
        PatchField::Null => Ok(None),
        PatchField::Value(raw) => {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                return Ok(None);
            }
            if !(2..=16).contains(&trimmed.len())
                || !trimmed
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
            {
                bail!(invalid(
                    "locale",
                    "Must be a valid locale tag between 2 and 16 ASCII characters."
                ))
            }
            Ok(Some(trimmed.to_owned()))
        }
    }
}

fn normalize_theme_mode(patch: PatchField<String>, current: String) -> Result<String> {
    match patch {
        PatchField::Missing => Ok(current),
        PatchField::Null => bail!(invalid(
            "theme_mode",
            "Must not be null. Expected one of: system, light, dark."
        )),
        PatchField::Value(raw) => {
            let normalized = raw.trim().to_ascii_lowercase();
            if !THEME_MODES.contains(&normalized.as_str()) {
                bail!(invalid(
                    "theme_mode",
                    "Expected one of: system, light, dark."
                ))
            }
            Ok(normalized)
        }
    }
}

fn normalize_minimal_3d(patch: PatchField<bool>, current: bool) -> Result<bool> {
    match patch {
        PatchField::Missing => Ok(current),
        PatchField::Null => bail!(invalid("minimal_3d_mode", "Must be a boolean value.")),
        PatchField::Value(value) => Ok(value),
    }
}

fn primary_origin(s: &State, app_id: &str) -> Option<String> {
    let origins = s.settings.value("APP_EXCHANGE_ORIGINS");
    let entries = origins.get(app_id)?.as_array()?;
    entries
        .iter()
        .filter_map(|v| v.as_str())
        .find(|origin| origin.starts_with("https://"))
        .or_else(|| entries.first().and_then(|v| v.as_str()))
        .map(str::to_owned)
}

fn display_app_name(app_id: &str) -> String {
    app_id
        .split(['-', '_'])
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => format!("{}{}", first.to_ascii_uppercase(), chars.as_str()),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

async fn connected_apps(s: &State, user_uuid_id: &str) -> Vec<ConnectedAppSummary> {
    let activity: HashMap<String, (i64, Option<chrono::DateTime<Utc>>)> =
        storage::user_app_activity(&s.db, user_uuid_id)
            .await
            .unwrap_or_default()
            .into_iter()
            .map(|row| (row.app_id, (row.session_count, row.last_seen_at)))
            .collect();

    let registered = match storage::active_apps(&s.db).await {
        Ok(apps) => apps
            .into_iter()
            .map(|app| (app.id, app.name, app.is_active))
            .collect::<Vec<_>>(),
        Err(_) => s
            .settings
            .value("EXCHANGE_ALLOWED_APPS")
            .as_array()
            .map(|items| {
                let mut list: Vec<(String, String, bool)> = items
                    .iter()
                    .filter_map(|v| v.as_str())
                    .map(|id| (id.to_owned(), display_app_name(id), true))
                    .collect();
                list.sort_by(|a, b| a.0.cmp(&b.0));
                list
            })
            .unwrap_or_default(),
    };

    registered
        .into_iter()
        .map(|(app_id, name, is_active)| {
            let (session_count, last_seen_at) = activity.get(&app_id).copied().unwrap_or((0, None));
            let origin = primary_origin(s, &app_id);
            ConnectedAppSummary {
                app_id,
                name,
                is_active,
                origin,
                has_activity: session_count > 0,
                session_count,
                last_seen_at,
            }
        })
        .collect()
}

pub async fn get_profile(s: &State, user_uuid_id: &str) -> Result<UserProfile> {
    let account = storage::account_by_uuid(&s.db, user_uuid_id)
        .await
        .map_err(|_| Failure::DatabaseUnavailable)?
        .ok_or(Failure::UserNotFound)?;
    let details = storage::details(&s.db, user_uuid_id)
        .await
        .map_err(|_| Failure::DatabaseUnavailable)?;
    let apps = connected_apps(s, user_uuid_id).await;

    let avatar_reference = details
        .as_ref()
        .and_then(|d| d.avatar_reference.clone())
        .filter(|v| !v.trim().is_empty());
    let avatar_url = avatar_reference
        .as_deref()
        .map(|reference| avatar_url_for(&account.user_uuid_id, reference));

    Ok(UserProfile {
        user_uuid_id: account.user_uuid_id,
        email: account.email,
        username: account.username,
        first_name: account.first_name,
        last_name: account.last_name,
        phone_number: account.phone_number,
        access_level: account.access_level,
        is_active: account.is_active,
        last_login: account.last_login,
        date_joined: account.date_joined,
        avatar_reference,
        avatar_url,
        bio: details.as_ref().and_then(|d| d.bio.clone()),
        address_line: details.as_ref().and_then(|d| d.address_line.clone()),
        city: details.as_ref().and_then(|d| d.city.clone()),
        state_region: details.as_ref().and_then(|d| d.state_region.clone()),
        postal_code: details.as_ref().and_then(|d| d.postal_code.clone()),
        country_code: details.as_ref().and_then(|d| d.country_code.clone()),
        timezone: details.as_ref().and_then(|d| d.timezone.clone()),
        locale: details.as_ref().and_then(|d| d.locale.clone()),
        theme_mode: details
            .as_ref()
            .map(|d| d.theme_mode.clone())
            .unwrap_or_else(|| "system".to_owned()),
        minimal_3d_mode: details.as_ref().map(|d| d.minimal_3d_mode).unwrap_or(false),
        updated_at: details.map(|d| d.updated_at),
        connected_apps: apps,
    })
}

pub async fn patch_profile(
    s: &State,
    user_uuid_id: &str,
    patch: ProfilePatch,
) -> Result<UserProfile> {
    let account = storage::account_by_uuid(&s.db, user_uuid_id)
        .await
        .map_err(|_| Failure::DatabaseUnavailable)?
        .ok_or(Failure::UserNotFound)?;
    let existing = storage::details(&s.db, user_uuid_id)
        .await
        .map_err(|_| Failure::DatabaseUnavailable)?;

    let account_changed = patch.first_name.is_present()
        || patch.last_name.is_present()
        || patch.phone_number.is_present();
    let details_changed = patch.bio.is_present()
        || patch.address_line.is_present()
        || patch.city.is_present()
        || patch.state_region.is_present()
        || patch.postal_code.is_present()
        || patch.country_code.is_present()
        || patch.timezone.is_present()
        || patch.locale.is_present()
        || patch.theme_mode.is_present()
        || patch.minimal_3d_mode.is_present();

    let first_name =
        normalize_single_line("first_name", patch.first_name, account.first_name, 150)?;
    let last_name = normalize_single_line("last_name", patch.last_name, account.last_name, 150)?;
    let phone_number = normalize_phone(patch.phone_number, account.phone_number)?;

    let base = existing.unwrap_or_else(|| ProfileDetails {
        user_uuid_id: user_uuid_id.to_owned(),
        avatar_reference: None,
        bio: None,
        address_line: None,
        city: None,
        state_region: None,
        postal_code: None,
        country_code: None,
        timezone: None,
        locale: None,
        theme_mode: "system".to_owned(),
        minimal_3d_mode: false,
        updated_at: Utc::now(),
    });

    let next_details = ProfileDetails {
        user_uuid_id: user_uuid_id.to_owned(),
        avatar_reference: base.avatar_reference,
        bio: normalize_bio(patch.bio, base.bio)?,
        address_line: normalize_single_line(
            "address_line",
            patch.address_line,
            base.address_line,
            255,
        )?,
        city: normalize_single_line("city", patch.city, base.city, 120)?,
        state_region: normalize_single_line(
            "state_region",
            patch.state_region,
            base.state_region,
            120,
        )?,
        postal_code: normalize_single_line("postal_code", patch.postal_code, base.postal_code, 32)?,
        country_code: normalize_country_code(patch.country_code, base.country_code)?,
        timezone: normalize_timezone(patch.timezone, base.timezone)?,
        locale: normalize_locale(patch.locale, base.locale)?,
        theme_mode: normalize_theme_mode(patch.theme_mode, base.theme_mode)?,
        minimal_3d_mode: normalize_minimal_3d(patch.minimal_3d_mode, base.minimal_3d_mode)?,
        updated_at: Utc::now(),
    };

    if account_changed {
        let updated = storage::update_account(
            &s.db,
            user_uuid_id,
            first_name.as_deref(),
            last_name.as_deref(),
            phone_number.as_deref(),
        )
        .await
        .map_err(|_| Failure::DatabaseUnavailable)?;
        if !updated {
            bail!(Failure::UserNotFound);
        }
    }

    if details_changed {
        storage::upsert_details(&s.db, &next_details)
            .await
            .map_err(|_| Failure::DatabaseUnavailable)?;
    }

    get_profile(s, user_uuid_id).await
}

pub async fn upload_avatar(
    s: &State,
    user_uuid_id: &str,
    data: Vec<u8>,
) -> Result<AvatarUploadResult> {
    if data.is_empty() {
        bail!(Failure::EmptyAvatar);
    }
    if data.len() > MAX_AVATAR_BYTES {
        bail!(Failure::AvatarTooLarge);
    }
    let Some((mime, ext)) = detect_image_type(&data) else {
        bail!(Failure::UnsupportedAvatarType);
    };
    if storage::account_by_uuid(&s.db, user_uuid_id)
        .await
        .map_err(|_| Failure::DatabaseUnavailable)?
        .is_none()
    {
        bail!(Failure::UserNotFound);
    }
    let previous = storage::avatar_reference(&s.db, user_uuid_id)
        .await
        .map_err(|_| Failure::DatabaseUnavailable)?;

    let size_bytes = data.len();
    let new_reference = fsm::upload_profile_avatar(
        &s.client,
        &s.settings,
        &format!("user-{user_uuid_id}"),
        format!("avatar.{ext}"),
        mime,
        data,
    )
    .await
    .map_err(map_fsm_error)?;

    let now = Utc::now();
    if storage::set_avatar_reference(&s.db, user_uuid_id, &new_reference, now)
        .await
        .is_err()
    {
        let _ = fsm::delete_profile_avatar(&s.client, &s.settings, &new_reference).await;
        bail!(Failure::DatabaseUnavailable);
    }

    invalidate_avatar_cache(s, user_uuid_id).await;

    if let Some(old_reference) = previous
        && old_reference != new_reference
        && let Err(error) = fsm::delete_profile_avatar(&s.client, &s.settings, &old_reference).await
    {
        tracing::warn!(%user_uuid_id, ?error, "Failed to remove previous avatar object from FSM");
    }

    let avatar_url = avatar_url_for(user_uuid_id, &new_reference);

    Ok(AvatarUploadResult {
        user_uuid_id: user_uuid_id.to_owned(),
        avatar_reference: new_reference,
        avatar_url,
        content_type: mime.to_owned(),
        size_bytes,
        updated_at: now,
    })
}

pub async fn delete_avatar(s: &State, user_uuid_id: &str) -> Result<AvatarDeleteResult> {
    if storage::account_by_uuid(&s.db, user_uuid_id)
        .await
        .map_err(|_| Failure::DatabaseUnavailable)?
        .is_none()
    {
        bail!(Failure::UserNotFound);
    }
    let existing = storage::avatar_reference(&s.db, user_uuid_id)
        .await
        .map_err(|_| Failure::DatabaseUnavailable)?;

    let Some(reference) = existing else {
        invalidate_avatar_cache(s, user_uuid_id).await;
        return Ok(AvatarDeleteResult {
            user_uuid_id: user_uuid_id.to_owned(),
            avatar_reference: None,
            avatar_url: None,
            removed: false,
        });
    };

    fsm::delete_profile_avatar(&s.client, &s.settings, &reference)
        .await
        .map_err(map_fsm_error)?;
    storage::clear_avatar_reference(&s.db, user_uuid_id, Utc::now())
        .await
        .map_err(|_| Failure::DatabaseUnavailable)?;
    invalidate_avatar_cache(s, user_uuid_id).await;

    Ok(AvatarDeleteResult {
        user_uuid_id: user_uuid_id.to_owned(),
        avatar_reference: None,
        avatar_url: None,
        removed: true,
    })
}

pub async fn fetch_avatar(
    s: &State,
    user_uuid_id: &str,
    expected_version: Option<&str>,
) -> Result<AvatarStream> {
    if !valid_user_uuid(user_uuid_id) {
        bail!(Failure::AvatarNotFound);
    }

    let cache_key = avatar_cache_key(user_uuid_id);
    let mut cached_candidate: Option<CachedAvatar> = None;
    match s.cache.get_bytes(&cache_key).await {
        Ok(Some(encoded)) => match rmp_serde::from_slice::<CachedAvatar>(&encoded) {
            Ok(cached) if !cached.reference.trim().is_empty() => {
                if expected_version.is_none_or(|version| version == cached.reference) {
                    return Ok(AvatarStream {
                        reference: cached.reference,
                        bytes: cached.bytes,
                        content_type: cached.content_type,
                        etag: cached.etag,
                    });
                }
                cached_candidate = Some(cached);
            }
            Ok(_) => {}
            Err(error) => {
                tracing::warn!(%user_uuid_id, ?error, "Corrupt cached avatar payload; falling back to FSM");
            }
        },
        Ok(None) => {}
        Err(error) => {
            tracing::warn!(%user_uuid_id, ?error, "Avatar cache read failed; falling back to FSM");
        }
    }

    let reference = match storage::avatar_reference(&s.db, user_uuid_id)
        .await
        .map_err(|_| Failure::DatabaseUnavailable)?
    {
        Some(reference) => reference,
        None => {
            invalidate_avatar_cache(s, user_uuid_id).await;
            bail!(Failure::AvatarNotFound);
        }
    };

    if let Some(cached) = cached_candidate
        && cached.reference == reference
    {
        return Ok(AvatarStream {
            reference: cached.reference,
            bytes: cached.bytes,
            content_type: cached.content_type,
            etag: cached.etag,
        });
    }

    let blob = fsm::download_profile_avatar(&s.client, &s.settings, &reference)
        .await
        .map_err(map_fsm_error)?;

    let content_type = detect_image_type(&blob.bytes)
        .map(|(mime, _)| mime.to_owned())
        .unwrap_or_else(|| match blob.content_type.as_str() {
            "image/png" | "image/jpeg" | "image/webp" => blob.content_type,
            _ => "application/octet-stream".to_owned(),
        });

    let etag = normalize_etag(blob.etag.as_deref(), &blob.bytes);

    let still_current = storage::avatar_reference(&s.db, user_uuid_id)
        .await
        .ok()
        .flatten()
        .as_deref()
        == Some(reference.as_str());
    if still_current {
        let cached = CachedAvatar {
            reference: reference.clone(),
            content_type: content_type.clone(),
            etag: etag.clone(),
            bytes: blob.bytes.clone(),
        };
        match rmp_serde::to_vec_named(&cached) {
            Ok(encoded) => {
                if let Err(error) = s
                    .cache
                    .set_bytes(&cache_key, encoded, AVATAR_CACHE_TTL_SECONDS)
                    .await
                {
                    tracing::warn!(%user_uuid_id, ?error, "Avatar cache write failed");
                }
            }
            Err(error) => {
                tracing::warn!(%user_uuid_id, ?error, "Avatar cache serialization failed");
            }
        }
    }

    Ok(AvatarStream {
        reference,
        bytes: blob.bytes,
        content_type,
        etag,
    })
}

fn normalize_etag(raw: Option<&str>, bytes: &[u8]) -> String {
    if let Some(tag) = raw.map(str::trim).filter(|v| !v.is_empty()) {
        let stripped = tag.trim_start_matches("W/").trim().trim_matches('"');
        if !stripped.is_empty()
            && stripped.len() <= 128
            && stripped
                .bytes()
                .all(|b| b.is_ascii_graphic() && b != b'"' && b != b'\\')
        {
            return format!("\"{stripped}\"");
        }
    }
    let digest = Sha256::digest(bytes);
    let mut hex = String::with_capacity(digest.len() * 2 + 2);
    hex.push('"');
    for byte in digest {
        use std::fmt::Write;
        let _ = write!(&mut hex, "{byte:02x}");
    }
    hex.push('"');
    hex
}

fn map_fsm_error(error: FsmError) -> Failure {
    match error {
        FsmError::NotConfigured => Failure::StorageNotConfigured,
        FsmError::NotFound => Failure::AvatarNotFound,
        FsmError::Upstream(_) => Failure::StorageUpstream,
    }
}
