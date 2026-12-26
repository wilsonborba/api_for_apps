use crate::core::settings::Settings;
use anyhow::{Result, bail};
use reqwest::StatusCode;

const PATH_SEGMENT: &percent_encoding::AsciiSet = &percent_encoding::CONTROLS
    .add(b' ')
    .add(b'"')
    .add(b'#')
    .add(b'%')
    .add(b'/')
    .add(b'<')
    .add(b'>')
    .add(b'?')
    .add(b'\\')
    .add(b'`')
    .add(b'{')
    .add(b'}');

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FsmDownloadError {
    NotConfigured,
    NotFound,
    UpstreamFailed,
}

#[derive(Debug)]
pub struct AvatarBlob {
    pub bytes: Vec<u8>,
    pub content_type: String,
    pub etag: Option<String>,
}

#[derive(Debug)]
pub enum FsmError {
    NotConfigured,
    NotFound,
    Upstream(String),
}

impl std::fmt::Display for FsmError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotConfigured => f.write_str("FSM credential is not configured"),
            Self::NotFound => f.write_str("FSM media object not found"),
            Self::Upstream(reason) => f.write_str(reason),
        }
    }
}

impl std::error::Error for FsmError {}

fn profile_key(s: &Settings) -> std::result::Result<String, FsmError> {
    let key = s.get("PROFILE_FSM_APP_KEY");
    if key.trim().is_empty() {
        return Err(FsmError::NotConfigured);
    }
    Ok(key)
}

fn valid_media_key(key: &str) -> bool {
    !key.is_empty()
        && key.len() <= 255
        && !key.contains("..")
        && key
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
}

pub async fn upload_support_attachment(
    client: &reqwest::Client,
    s: &Settings,
    album: &str,
    name: String,
    mime: &str,
    data: Vec<u8>,
) -> Result<String> {
    let key = s.get("SUPPORT_FSM_APP_KEY");
    if key.is_empty() {
        bail!("not configured")
    }
    let part = reqwest::multipart::Part::bytes(data)
        .file_name(name)
        .mime_str(mime)?;
    let form = reqwest::multipart::Form::new()
        .text("album", album.to_owned())
        .text("force", "false")
        .part("file", part);
    let response = client
        .post(format!(
            "{}/support/media",
            s.get("FSM_MEDIA_ENDPOINT").trim_end_matches('/')
        ))
        .bearer_auth(key)
        .timeout(std::time::Duration::from_secs(90))
        .multipart(form)
        .send()
        .await?
        .error_for_status()?;
    let v: serde_json::Value = response.json().await?;
    let key = v["item"]["key"]
        .as_str()
        .filter(|v| !v.is_empty())
        .ok_or_else(|| anyhow::anyhow!("Invalid FSM upload response"))?;
    Ok(key.into())
}

pub async fn download_support_attachment(
    client: &reqwest::Client,
    s: &Settings,
    attachment_ref: &str,
) -> std::result::Result<reqwest::Response, FsmDownloadError> {
    let key = s.get("SUPPORT_FSM_APP_KEY");
    if key.is_empty() {
        return Err(FsmDownloadError::NotConfigured);
    }
    let encoded_ref = percent_encoding::utf8_percent_encode(attachment_ref, PATH_SEGMENT);
    let url = format!(
        "{}/support/media/{encoded_ref}",
        s.get("FSM_MEDIA_ENDPOINT").trim_end_matches('/')
    );
    let response = client
        .get(url)
        .bearer_auth(key)
        .timeout(std::time::Duration::from_secs(90))
        .send()
        .await
        .map_err(|_| FsmDownloadError::UpstreamFailed)?;
    if response.status() == StatusCode::NOT_FOUND {
        return Err(FsmDownloadError::NotFound);
    }
    if !response.status().is_success() {
        return Err(FsmDownloadError::UpstreamFailed);
    }
    Ok(response)
}

pub async fn upload_profile_avatar(
    client: &reqwest::Client,
    s: &Settings,
    album: &str,
    name: String,
    mime: &str,
    data: Vec<u8>,
) -> std::result::Result<String, FsmError> {
    let key = profile_key(s)?;
    let part = reqwest::multipart::Part::bytes(data)
        .file_name(name)
        .mime_str(mime)
        .map_err(|e| FsmError::Upstream(e.to_string()))?;
    let form = reqwest::multipart::Form::new()
        .text("album", album.to_owned())
        .text("force", "false")
        .part("file", part);
    let response = client
        .post(format!(
            "{}/profile/media",
            s.get("FSM_MEDIA_ENDPOINT").trim_end_matches('/')
        ))
        .bearer_auth(key)
        .timeout(std::time::Duration::from_secs(60))
        .multipart(form)
        .send()
        .await
        .map_err(|e| FsmError::Upstream(e.to_string()))?;
    if !response.status().is_success() {
        return Err(FsmError::Upstream(format!(
            "FSM upload returned HTTP {}",
            response.status().as_u16()
        )));
    }
    let v: serde_json::Value = response
        .json()
        .await
        .map_err(|e| FsmError::Upstream(e.to_string()))?;
    let media_key = v["item"]["key"]
        .as_str()
        .filter(|value| valid_media_key(value))
        .ok_or_else(|| FsmError::Upstream("Invalid FSM upload response".into()))?;
    Ok(media_key.to_owned())
}

pub async fn download_profile_avatar(
    client: &reqwest::Client,
    s: &Settings,
    media_key: &str,
) -> std::result::Result<AvatarBlob, FsmError> {
    let key = profile_key(s)?;
    if !valid_media_key(media_key) {
        return Err(FsmError::NotFound);
    }
    let response = client
        .get(format!(
            "{}/profile/media/{media_key}",
            s.get("FSM_MEDIA_ENDPOINT").trim_end_matches('/')
        ))
        .bearer_auth(key)
        .timeout(std::time::Duration::from_secs(30))
        .send()
        .await
        .map_err(|e| FsmError::Upstream(e.to_string()))?;
    if response.status() == StatusCode::NOT_FOUND {
        return Err(FsmError::NotFound);
    }
    if !response.status().is_success() {
        return Err(FsmError::Upstream(format!(
            "FSM download returned HTTP {}",
            response.status().as_u16()
        )));
    }
    let content_type = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .map(|v| v.split(';').next().unwrap_or("").trim().to_owned())
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| "application/octet-stream".to_owned());
    let etag = response
        .headers()
        .get(reqwest::header::ETAG)
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned);
    let bytes = response
        .bytes()
        .await
        .map_err(|e| FsmError::Upstream(e.to_string()))?;
    Ok(AvatarBlob {
        bytes: bytes.to_vec(),
        content_type,
        etag,
    })
}

pub async fn delete_profile_avatar(
    client: &reqwest::Client,
    s: &Settings,
    media_key: &str,
) -> std::result::Result<bool, FsmError> {
    let key = profile_key(s)?;
    if !valid_media_key(media_key) {
        return Ok(false);
    }
    let response = client
        .delete(format!(
            "{}/profile/media/{media_key}",
            s.get("FSM_MEDIA_ENDPOINT").trim_end_matches('/')
        ))
        .bearer_auth(key)
        .timeout(std::time::Duration::from_secs(30))
        .send()
        .await
        .map_err(|e| FsmError::Upstream(e.to_string()))?;
    if response.status() == StatusCode::NOT_FOUND {
        return Ok(false);
    }
    if !response.status().is_success() {
        return Err(FsmError::Upstream(format!(
            "FSM delete returned HTTP {}",
            response.status().as_u16()
        )));
    }
    Ok(true)
}
