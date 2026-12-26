//! Unified user profile models and typed PATCH structures. Scalar columns only.
use chrono::{DateTime, Utc};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Value, json};
use sqlx::FromRow;

pub const MAX_AVATAR_BYTES: usize = 5 * 1024 * 1024;
pub const THEME_MODES: [&str; 3] = ["system", "light", "dark"];

/// Distinguishes an omitted PATCH field from an explicit JSON `null`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum PatchField<T> {
    #[default]
    Missing,
    Null,
    Value(T),
}

impl<'de, T> Deserialize<'de> for PatchField<T>
where
    T: Deserialize<'de>,
{
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        Ok(match Option::<T>::deserialize(deserializer)? {
            Some(value) => Self::Value(value),
            None => Self::Null,
        })
    }
}

impl<T> PatchField<T> {
    pub fn is_present(&self) -> bool {
        !matches!(self, Self::Missing)
    }
}

/// Safe projection of `defaultdb_user` columns exposed by `/user/profile/v1/`.
#[derive(Debug, Clone)]
pub struct AccountRow {
    pub user_uuid_id: String,
    pub email: String,
    pub username: Option<String>,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub phone_number: Option<String>,
    pub access_level: i64,
    pub is_active: bool,
    pub last_login: Option<String>,
    pub date_joined: Option<String>,
}

/// 1-to-1 row in `public.user_profile_details`.
#[derive(Debug, Clone, FromRow)]
pub struct ProfileDetails {
    pub user_uuid_id: String,
    pub avatar_reference: Option<String>,
    pub bio: Option<String>,
    pub address_line: Option<String>,
    pub city: Option<String>,
    pub state_region: Option<String>,
    pub postal_code: Option<String>,
    pub country_code: Option<String>,
    pub timezone: Option<String>,
    pub locale: Option<String>,
    pub theme_mode: String,
    pub minimal_3d_mode: bool,
    pub updated_at: DateTime<Utc>,
}

/// Registered application row from `defaultdb_app`.
#[derive(Debug, Clone, FromRow)]
pub struct RegisteredApp {
    pub id: String,
    pub name: String,
    pub is_active: bool,
}

/// Per-application session summary from `defaultdb_usage_session`.
#[derive(Debug, Clone, FromRow)]
pub struct AppActivityRow {
    pub app_id: String,
    pub session_count: i64,
    pub last_seen_at: Option<DateTime<Utc>>,
}

/// Connected Asodya application summary included in `GET /user/profile/v1/`.
#[derive(Debug, Clone, Serialize)]
pub struct ConnectedAppSummary {
    pub app_id: String,
    pub name: String,
    pub is_active: bool,
    pub origin: Option<String>,
    pub has_activity: bool,
    pub session_count: i64,
    pub last_seen_at: Option<DateTime<Utc>>,
}

/// Merged response payload for `GET /user/profile/v1/` and `PATCH /user/profile/v1/`.
#[derive(Debug, Clone, Serialize)]
pub struct UserProfile {
    pub user_uuid_id: String,
    pub email: String,
    pub username: Option<String>,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub phone_number: Option<String>,
    pub access_level: i64,
    pub is_active: bool,
    pub last_login: Option<String>,
    pub date_joined: Option<String>,
    pub avatar_reference: Option<String>,
    pub avatar_url: Option<String>,
    pub bio: Option<String>,
    pub address_line: Option<String>,
    pub city: Option<String>,
    pub state_region: Option<String>,
    pub postal_code: Option<String>,
    pub country_code: Option<String>,
    pub timezone: Option<String>,
    pub locale: Option<String>,
    pub theme_mode: String,
    pub minimal_3d_mode: bool,
    pub updated_at: Option<DateTime<Utc>>,
    pub connected_apps: Vec<ConnectedAppSummary>,
}

/// Allowed writable fields for `PATCH /user/profile/v1/`.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProfilePatch {
    #[serde(default)]
    pub first_name: PatchField<String>,
    #[serde(default)]
    pub last_name: PatchField<String>,
    #[serde(default)]
    pub phone_number: PatchField<String>,
    #[serde(default)]
    pub bio: PatchField<String>,
    #[serde(default)]
    pub address_line: PatchField<String>,
    #[serde(default)]
    pub city: PatchField<String>,
    #[serde(default)]
    pub state_region: PatchField<String>,
    #[serde(default)]
    pub postal_code: PatchField<String>,
    #[serde(default)]
    pub country_code: PatchField<String>,
    #[serde(default)]
    pub timezone: PatchField<String>,
    #[serde(default)]
    pub locale: PatchField<String>,
    #[serde(default)]
    pub theme_mode: PatchField<String>,
    #[serde(default)]
    pub minimal_3d_mode: PatchField<bool>,
}

/// Response payload for `POST /user/avatar/v1/`.
#[derive(Debug, Clone, Serialize)]
pub struct AvatarUploadResult {
    pub user_uuid_id: String,
    pub avatar_reference: String,
    pub avatar_url: String,
    pub content_type: String,
    pub size_bytes: usize,
    pub updated_at: DateTime<Utc>,
}

/// Response payload for `DELETE /user/avatar/v1/`.
#[derive(Debug, Clone, Serialize)]
pub struct AvatarDeleteResult {
    pub user_uuid_id: String,
    pub avatar_reference: Option<String>,
    pub avatar_url: Option<String>,
    pub removed: bool,
}

/// Verified image payload returned by `GET /user/avatar/v1/{user_uuid_id}`.
#[derive(Debug, Clone)]
pub struct AvatarStream {
    pub reference: String,
    pub bytes: Vec<u8>,
    pub content_type: String,
    pub etag: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Failure {
    InvalidField { field: String, reason: String },
    EmptyAvatar,
    AvatarTooLarge,
    UnsupportedAvatarType,
    UserNotFound,
    AvatarNotFound,
    StorageNotConfigured,
    StorageUpstream,
    DatabaseUnavailable,
}

impl Failure {
    pub fn status(&self) -> u16 {
        match self {
            Self::InvalidField { .. } | Self::EmptyAvatar => 422,
            Self::AvatarTooLarge => 413,
            Self::UnsupportedAvatarType => 415,
            Self::UserNotFound | Self::AvatarNotFound => 404,
            Self::StorageUpstream => 502,
            Self::StorageNotConfigured | Self::DatabaseUnavailable => 503,
        }
    }

    pub fn code(&self) -> &'static str {
        match self {
            Self::InvalidField { .. } => "invalid_profile_data",
            Self::EmptyAvatar => "empty_avatar_file",
            Self::AvatarTooLarge => "avatar_too_large",
            Self::UnsupportedAvatarType => "unsupported_avatar_type",
            Self::UserNotFound => "user_not_found",
            Self::AvatarNotFound => "avatar_not_found",
            Self::StorageNotConfigured => "avatar_storage_not_configured",
            Self::StorageUpstream => "avatar_storage_unavailable",
            Self::DatabaseUnavailable => "profile_storage_unavailable",
        }
    }

    pub fn message(&self) -> &'static str {
        match self {
            Self::InvalidField { .. } => "Profile request contains invalid field values.",
            Self::EmptyAvatar => "Avatar file must not be empty.",
            Self::AvatarTooLarge => "Avatar exceeds the maximum allowed size of 5 MiB.",
            Self::UnsupportedAvatarType => "Avatar must be a valid PNG, JPEG, or WebP image.",
            Self::UserNotFound => "User account not found.",
            Self::AvatarNotFound => "User avatar not found.",
            Self::StorageNotConfigured => "Avatar storage is not configured.",
            Self::StorageUpstream => "Avatar storage request failed.",
            Self::DatabaseUnavailable => "Profile service is unavailable.",
        }
    }

    pub fn details(&self) -> Option<Value> {
        match self {
            Self::InvalidField { field, reason } => Some(json!({"field": field, "reason": reason})),
            Self::AvatarTooLarge => Some(json!({"max_bytes": MAX_AVATAR_BYTES})),
            Self::UnsupportedAvatarType => Some(json!({
                "allowed_types": ["image/png", "image/jpeg", "image/webp"]
            })),
            _ => None,
        }
    }
}

impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.message())
    }
}

impl std::error::Error for Failure {}
