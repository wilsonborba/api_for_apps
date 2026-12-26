use crate::core::settings::Settings;
use anyhow::{Result, bail};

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
    if response.status() == reqwest::StatusCode::NOT_FOUND {
        return Err(FsmDownloadError::NotFound);
    }
    if !response.status().is_success() {
        return Err(FsmDownloadError::UpstreamFailed);
    }
    Ok(response)
}
