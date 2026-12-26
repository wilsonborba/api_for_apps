//! Typed admin user management request models and domain errors.
use serde::{Deserialize, Deserializer};

pub const VALID_ACCESS_LEVELS: [i64; 3] = [1, 2, 3];
pub const MAX_NAME_LEN: usize = 150;
pub const MAX_PHONE_LEN: usize = 50;

fn deserialize_some<'de, T, D>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    T: Deserialize<'de>,
    D: Deserializer<'de>,
{
    Deserialize::deserialize(deserializer).map(Some)
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AdminUserPatch {
    pub is_active: Option<bool>,
    pub access_level: Option<i64>,
    #[serde(default, deserialize_with = "deserialize_some")]
    pub first_name: Option<Option<String>>,
    #[serde(default, deserialize_with = "deserialize_some")]
    pub last_name: Option<Option<String>>,
    #[serde(default, deserialize_with = "deserialize_some")]
    pub phone_number: Option<Option<String>>,
}

impl AdminUserPatch {
    pub fn is_empty(&self) -> bool {
        self.is_active.is_none()
            && self.access_level.is_none()
            && self.first_name.is_none()
            && self.last_name.is_none()
            && self.phone_number.is_none()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failure {
    Invalid,
    SelfDeactivation,
    SelfDemotion,
    NotFound,
}
