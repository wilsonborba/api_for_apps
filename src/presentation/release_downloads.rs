//! Dynamic public release files resolved from GitHub Releases.
//! No version, tag, size, or SHA-256 values are hardcoded. Caller-controlled URLs
//! and credentials never enter this transport; Certifications and Annotations
//! downloads proxy directly to their backend services.
use axum::{
    body::{Body, Bytes},
    http::{HeaderMap, Method, StatusCode},
    response::{IntoResponse, Response},
};
use futures_util::StreamExt;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    sync::{Arc, OnceLock},
    time::{Duration, Instant},
};
use tokio::sync::{RwLock, Semaphore};

const RELEASES_TTL: Duration = Duration::from_secs(300);
const MAX_ASSET_BYTES: usize = 64 * 1024 * 1024;
const MAX_SHA256SUMS_BYTES: usize = 64 * 1024;

#[derive(Clone, Copy)]
struct RouteSpec {
    path: &'static str,
    repository: &'static str,
    filename_prefix: &'static str,
    filename_suffix: &'static str,
    content_type: &'static str,
}

struct Desktop {
    catalog: &'static str,
    platform: &'static str,
    distribution: &'static str,
    exact_versioned_name: bool,
    file: RouteSpec,
}

const DESKTOPS: &[Desktop] = &[
    Desktop {
        catalog: "/apps/cortex/v1/downloads/macos",
        platform: "macos",
        distribution: "development",
        exact_versioned_name: true,
        file: RouteSpec {
            path: "/apps/cortex/v1/downloads/macos/development.zip",
            repository: "cortex",
            filename_prefix: "cortex-",
            filename_suffix: "-macos-universal-development.zip",
            content_type: "application/zip",
        },
    },
    Desktop {
        catalog: "/apps/cortex/v1/downloads/linux-x64",
        platform: "linux-x64",
        distribution: "managed_archive",
        exact_versioned_name: true,
        file: RouteSpec {
            path: "/apps/cortex/v1/downloads/linux-x64/tar.gz",
            repository: "cortex",
            filename_prefix: "cortex-",
            filename_suffix: "-linux-x64.tar.gz",
            content_type: "application/gzip",
        },
    },
    Desktop {
        catalog: "/apps/parallax/v1/downloads/linux-amd64",
        platform: "linux-amd64",
        distribution: "deb_package",
        exact_versioned_name: false,
        file: RouteSpec {
            path: "/apps/parallax/v1/downloads/linux-amd64/deb",
            repository: "parallax",
            filename_prefix: "parallax-host_",
            filename_suffix: "_amd64.deb",
            content_type: "application/vnd.debian.binary-package",
        },
    },
    Desktop {
        catalog: "/apps/parallax/v1/downloads/macos-arm64",
        platform: "macos-arm64",
        distribution: "archive",
        exact_versioned_name: false,
        file: RouteSpec {
            path: "/apps/parallax/v1/downloads/macos-arm64/tar.gz",
            repository: "parallax",
            filename_prefix: "parallax-macos-",
            filename_suffix: "-arm64.tar.gz",
            content_type: "application/gzip",
        },
    },
    Desktop {
        catalog: "/apps/parallax/v1/downloads/macos-x64",
        platform: "macos-x64",
        distribution: "archive",
        exact_versioned_name: false,
        file: RouteSpec {
            path: "/apps/parallax/v1/downloads/macos-x64/tar.gz",
            repository: "parallax",
            filename_prefix: "parallax-macos-",
            filename_suffix: "-x86_64.tar.gz",
            content_type: "application/gzip",
        },
    },
    Desktop {
        catalog: "/apps/parallax/v1/downloads/quest",
        platform: "quest",
        distribution: "apk",
        exact_versioned_name: false,
        file: RouteSpec {
            path: "/apps/parallax/v1/downloads/quest/apk",
            repository: "parallax",
            filename_prefix: "parallax-quest",
            filename_suffix: ".apk",
            content_type: "application/vnd.android.package-archive",
        },
    },
    Desktop {
        catalog: "/apps/cortex/v1/downloads/macos/installer",
        platform: "macos",
        distribution: "dmg_installer",
        exact_versioned_name: true,
        file: RouteSpec {
            path: "/apps/cortex/v1/downloads/macos/installer.dmg",
            repository: "cortex",
            filename_prefix: "cortex-",
            filename_suffix: "-macos-universal-development.dmg",
            content_type: "application/x-apple-diskimage",
        },
    },
    Desktop {
        catalog: "/apps/cortex/v1/downloads/ios",
        platform: "ios",
        distribution: "manual_ipa",
        exact_versioned_name: false,
        file: RouteSpec {
            path: "/apps/cortex/v1/downloads/ios/manual.ipa",
            repository: "cortex",
            filename_prefix: "cortex-",
            filename_suffix: "-ios-manual.ipa",
            content_type: "application/octet-stream",
        },
    },
];

const ROUTES: &[RouteSpec] = &[
    DESKTOPS[7].file,
    DESKTOPS[0].file,
    DESKTOPS[1].file,
    DESKTOPS[2].file,
    DESKTOPS[3].file,
    DESKTOPS[4].file,
    DESKTOPS[5].file,
    DESKTOPS[6].file,
    RouteSpec {
        path: "/apps/cortex/v1/downloads/cli/linux-arm64/tar.gz",
        repository: "cortex_cli",
        filename_prefix: "cortex-v",
        filename_suffix: "-aarch64-unknown-linux-gnu.tar.gz",
        content_type: "application/gzip",
    },
    RouteSpec {
        path: "/apps/cortex/v1/downloads/cli/linux-x64/tar.gz",
        repository: "cortex_cli",
        filename_prefix: "cortex-v",
        filename_suffix: "-x86_64-unknown-linux-gnu.tar.gz",
        content_type: "application/gzip",
    },
    RouteSpec {
        path: "/apps/cortex/v1/downloads/cli/macos-arm64/tar.gz",
        repository: "cortex_cli",
        filename_prefix: "cortex-v",
        filename_suffix: "-aarch64-apple-darwin.tar.gz",
        content_type: "application/gzip",
    },
    RouteSpec {
        path: "/apps/cortex/v1/downloads/cli/macos-x64/tar.gz",
        repository: "cortex_cli",
        filename_prefix: "cortex-v",
        filename_suffix: "-x86_64-apple-darwin.tar.gz",
        content_type: "application/gzip",
    },
    RouteSpec {
        path: "/apps/cortex/v1/downloads/cli/android-arm64/tar.gz",
        repository: "cortex_cli",
        filename_prefix: "cortex-v",
        filename_suffix: "-aarch64-linux-android.tar.gz",
        content_type: "application/gzip",
    },
    RouteSpec {
        path: "/apps/cortex/v1/downloads/cli/android-x64/tar.gz",
        repository: "cortex_cli",
        filename_prefix: "cortex-v",
        filename_suffix: "-x86_64-linux-android.tar.gz",
        content_type: "application/gzip",
    },
];

#[derive(Debug, Clone, Deserialize)]
struct GithubAsset {
    name: String,
    size: u64,
    browser_download_url: String,
    #[serde(default)]
    digest: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
struct GithubRelease {
    #[serde(default)]
    tag_name: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<GithubAsset>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ResolvedAsset {
    version: String,
    filename: String,
    download_url: String,
    size: usize,
    sha256: String,
    content_type: &'static str,
}

struct CachedReleases {
    fetched_at: Instant,
    releases: Arc<Vec<GithubRelease>>,
}

static RELEASES_CACHE: OnceLock<RwLock<HashMap<&'static str, CachedReleases>>> = OnceLock::new();
static BYTES_CACHE: OnceLock<RwLock<HashMap<&'static str, (String, Bytes)>>> = OnceLock::new();
static TRANSFERS: Semaphore = Semaphore::const_new(2);

pub fn route(path: &str) -> bool {
    ROUTES.iter().any(|spec| spec.path == path) || DESKTOPS.iter().any(|d| d.catalog == path)
}

fn releases_cache() -> &'static RwLock<HashMap<&'static str, CachedReleases>> {
    RELEASES_CACHE.get_or_init(|| RwLock::new(HashMap::new()))
}

fn bytes_cache() -> &'static RwLock<HashMap<&'static str, (String, Bytes)>> {
    BYTES_CACHE.get_or_init(|| RwLock::new(HashMap::new()))
}

fn trusted_url(url: &url::Url) -> bool {
    url.scheme() == "https"
        && url.username().is_empty()
        && url.password().is_none()
        && url.port().is_none()
        && url.fragment().is_none()
        && match url.host_str() {
            Some("github.com") => {
                url.path().starts_with("/wilsonborba/")
                    && url.path().contains("/releases/download/")
            }
            Some("release-assets.githubusercontent.com" | "objects.githubusercontent.com") => true,
            _ => false,
        }
}

fn valid_sha256(raw: &str) -> Option<String> {
    let hex = raw.trim().to_ascii_lowercase();
    (hex.len() == 64 && hex.bytes().all(|b| b.is_ascii_hexdigit())).then_some(hex)
}

fn parse_digest(digest: Option<&str>) -> Option<String> {
    let raw = digest?.strip_prefix("sha256:")?;
    valid_sha256(raw)
}

fn parse_sha256_sidecar(contents: &str, filename: &str) -> Option<String> {
    if let Some(hash) = parse_sha256sums(contents, filename) {
        return Some(hash);
    }
    let mut non_empty = contents
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'));
    let first = non_empty.next()?;
    if non_empty.next().is_some() {
        return None;
    }
    valid_sha256(first)
}

// Compare numeric components instead of relying on the GitHub publish order.
// Preview tags, build suffixes and non-canonical version strings are excluded.
fn stable_version(tag: &str) -> Option<[u32; 3]> {
    let mut parts = tag.strip_prefix('v').unwrap_or(tag).split('.');
    let mut version = [0; 3];
    for component in &mut version {
        let part = parts.next()?;
        if part.len() > 9
            || (part.starts_with('0') && part.len() > 1)
            || !part.bytes().all(|b| b.is_ascii_digit())
        {
            return None;
        }
        *component = part.parse().ok()?;
    }
    parts.next().is_none().then_some(version)
}

fn parse_sha256sums(contents: &str, filename: &str) -> Option<String> {
    for line in contents.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let mut parts = trimmed.split_whitespace();
        let hash = parts.next()?;
        let name = parts.next()?.trim_start_matches('*');
        if name == filename {
            return valid_sha256(hash);
        }
    }
    None
}

fn match_release_asset<'a>(
    releases: &'a [GithubRelease],
    spec: &RouteSpec,
) -> Option<(&'a GithubRelease, &'a GithubAsset)> {
    let desktop = DESKTOPS.iter().find(|d| d.file.path == spec.path);
    if desktop.is_some_and(|d| d.exact_versioned_name) {
        return releases
            .iter()
            .filter(|release| !release.draft && !release.prerelease)
            .filter_map(|release| {
                let version = stable_version(&release.tag_name)?;
                let name = format!(
                    "{}{}.{}.{}{}",
                    spec.filename_prefix, version[0], version[1], version[2], spec.filename_suffix
                );
                let asset = release.assets.iter().find(|a| a.name == name)?;
                Some((version, release, asset))
            })
            .max_by_key(|(version, _, _)| *version)
            .map(|(_, release, asset)| (release, asset));
    }
    let matches_spec = |asset: &&GithubAsset| {
        asset.name.starts_with(spec.filename_prefix)
            && asset.name.ends_with(spec.filename_suffix)
            && !asset.name.contains('/')
            && asset.name.len() >= spec.filename_prefix.len() + spec.filename_suffix.len()
    };
    if desktop.is_some()
        && let Some((_, release, asset)) = releases
            .iter()
            .filter(|release| !release.draft && !release.prerelease)
            .filter_map(|release| {
                let version = stable_version(&release.tag_name)?;
                let asset = release.assets.iter().find(matches_spec)?;
                Some((version, release, asset))
            })
            .max_by_key(|(version, _, _)| *version)
    {
        return Some((release, asset));
    }
    for allow_prerelease in [false, true] {
        for release in releases {
            if release.draft || (release.prerelease && !allow_prerelease) {
                continue;
            }
            if let Some(asset) = release.assets.iter().find(matches_spec) {
                return Some((release, asset));
            }
        }
    }
    None
}

async fn fetch_releases(
    client: &reqwest::Client,
    repository: &'static str,
) -> Result<Arc<Vec<GithubRelease>>, u16> {
    if let Some(cached) = releases_cache().read().await.get(repository)
        && cached.fetched_at.elapsed() < RELEASES_TTL
    {
        return Ok(cached.releases.clone());
    }
    let url = format!("https://api.github.com/repos/wilsonborba/{repository}/releases?per_page=30");
    let fetched = client
        .get(url)
        .header("user-agent", "Asodya-release-gateway")
        .header("accept", "application/vnd.github+json")
        .timeout(Duration::from_secs(15))
        .send()
        .await;
    match fetched {
        Ok(resp) if resp.status().is_success() => match resp.json::<Vec<GithubRelease>>().await {
            Ok(list) => {
                let releases = Arc::new(list);
                releases_cache().write().await.insert(
                    repository,
                    CachedReleases {
                        fetched_at: Instant::now(),
                        releases: releases.clone(),
                    },
                );
                Ok(releases)
            }
            Err(_) => stale_releases(repository),
        },
        _ => stale_releases(repository),
    }
}

fn stale_releases(repository: &'static str) -> Result<Arc<Vec<GithubRelease>>, u16> {
    releases_cache()
        .try_read()
        .ok()
        .and_then(|guard| guard.get(repository).map(|c| c.releases.clone()))
        .ok_or(503)
}

async fn fetch_sha256sums_hash(
    client: &reqwest::Client,
    release: &GithubRelease,
    filename: &str,
) -> Result<String, u16> {
    let sidecar_name = format!("{filename}.sha256");
    let sums_asset = release
        .assets
        .iter()
        .find(|a| {
            (a.name == "SHA256SUMS" || a.name == sidecar_name)
                && a.size as usize <= MAX_SHA256SUMS_BYTES
        })
        .ok_or(503u16)?;
    let url = url::Url::parse(&sums_asset.browser_download_url).map_err(|_| 503u16)?;
    let resp = follow_raw(client, Method::GET, url, trusted_url, 30).await?;
    let bytes = resp.bytes().await.map_err(|_| 503u16)?;
    if bytes.len() > MAX_SHA256SUMS_BYTES {
        return Err(503);
    }
    let text = std::str::from_utf8(&bytes).map_err(|_| 503u16)?;
    parse_sha256_sidecar(text, filename).ok_or(503)
}

async fn resolve_asset(client: &reqwest::Client, spec: &RouteSpec) -> Result<ResolvedAsset, u16> {
    let releases = fetch_releases(client, spec.repository).await?;
    let (release, asset) = match_release_asset(&releases, spec).ok_or(404u16)?;
    let size = usize::try_from(asset.size).map_err(|_| 503u16)?;
    if size == 0 || size > MAX_ASSET_BYTES {
        return Err(503);
    }
    let parsed_url = url::Url::parse(&asset.browser_download_url).map_err(|_| 503u16)?;
    if DESKTOPS.iter().any(|d| d.file.path == spec.path)
        && asset.browser_download_url
            != format!(
                "https://github.com/wilsonborba/{}/releases/download/{}/{}",
                spec.repository, release.tag_name, asset.name
            )
    {
        return Err(503);
    }
    if !trusted_url(&parsed_url) {
        return Err(503);
    }
    let sha256 = match parse_digest(asset.digest.as_deref()) {
        Some(hash) => hash,
        None => fetch_sha256sums_hash(client, release, &asset.name).await?,
    };
    Ok(ResolvedAsset {
        version: release
            .tag_name
            .strip_prefix('v')
            .unwrap_or(&release.tag_name)
            .to_owned(),
        filename: asset.name.clone(),
        download_url: asset.browser_download_url.clone(),
        size,
        sha256,
        content_type: spec.content_type,
    })
}

async fn follow_raw(
    client: &reqwest::Client,
    method: Method,
    mut url: url::Url,
    allowed: fn(&url::Url) -> bool,
    timeout_secs: u64,
) -> Result<reqwest::Response, u16> {
    for _ in 0..5 {
        if !allowed(&url) {
            return Err(503);
        }
        // Construct each hop anew. Never propagate browser, auth, cookie or
        // operator headers, nor retain headers across GitHub's public redirect.
        let response = client
            .request(method.clone(), url.clone())
            .header("user-agent", "Asodya-release-gateway")
            .header("accept", "application/octet-stream")
            .header("accept-encoding", "identity")
            .timeout(Duration::from_secs(timeout_secs))
            .send()
            .await
            .map_err(|_| 503u16)?;
        if response.status().is_redirection() {
            let next = response
                .headers()
                .get("location")
                .and_then(|v| v.to_str().ok())
                .ok_or(503u16)?;
            url = url.join(next).map_err(|_| 503u16)?;
            continue;
        }
        if response.status() == StatusCode::NOT_FOUND {
            return Err(404);
        }
        if response.status() != StatusCode::OK {
            return Err(503);
        }
        return Ok(response);
    }
    Err(503)
}

async fn follow(
    client: &reqwest::Client,
    asset: &ResolvedAsset,
    method: Method,
    url: url::Url,
    allowed: fn(&url::Url) -> bool,
) -> Result<reqwest::Response, u16> {
    let response = follow_raw(client, method, url, allowed, 180).await?;
    let length = response
        .headers()
        .get("content-length")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<usize>().ok());
    if length != Some(asset.size) || response.headers().contains_key("content-encoding") {
        return Err(503);
    }
    Ok(response)
}

async fn collect_verified(
    response: reqwest::Response,
    asset: &ResolvedAsset,
) -> Result<Bytes, u16> {
    let mut stream = response.bytes_stream();
    let mut bytes = Vec::with_capacity(asset.size);
    let mut hash = Sha256::new();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|_| 503u16)?;
        if chunk.len() > asset.size.saturating_sub(bytes.len()) {
            return Err(503);
        }
        hash.update(&chunk);
        bytes.extend_from_slice(&chunk);
    }
    if bytes.len() != asset.size || format!("{:x}", hash.finalize()) != asset.sha256 {
        return Err(503);
    }
    Ok(bytes.into())
}

fn byte_range(value: &str, size: usize) -> Option<(usize, usize)> {
    let (start, end) = value.strip_prefix("bytes=")?.split_once('-')?;
    if !start.bytes().all(|b| b.is_ascii_digit()) || !end.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    if start.is_empty() {
        let count = end.parse::<usize>().ok()?;
        if count == 0 {
            return None;
        }
        return Some((size.saturating_sub(count), size));
    }
    let start = start.parse::<usize>().ok()?;
    if start >= size {
        return None;
    }
    let end = if end.is_empty() {
        size
    } else {
        end.parse::<usize>().ok()?.min(size - 1) + 1
    };
    (start < end).then_some((start, end))
}

fn failure(status: u16) -> Response {
    let mut response = super::detail(
        status,
        if status == 404 {
            "Release file not available"
        } else {
            "Release file temporarily unavailable"
        },
    );
    response
        .headers_mut()
        .insert("cache-control", "no-store".parse().unwrap());
    if status == 503 {
        response
            .headers_mut()
            .insert("retry-after", "5".parse().unwrap());
    }
    response
}

fn response(
    asset: &ResolvedAsset,
    method: &Method,
    headers: &HeaderMap,
    data: Option<Bytes>,
) -> Response {
    let etag = format!("\"{}\"", asset.sha256);
    let range = headers.get("range").filter(|_| {
        headers
            .get("if-range")
            .is_none_or(|value| value.as_bytes() == etag.as_bytes())
    });
    let (start, end, status) = match range {
        Some(value) => match value.to_str().ok().and_then(|v| byte_range(v, asset.size)) {
            Some((start, end)) => (start, end, StatusCode::PARTIAL_CONTENT),
            None => {
                let mut response = super::detail(416, "Requested range not satisfiable");
                response.headers_mut().insert(
                    "content-range",
                    format!("bytes */{}", asset.size).parse().unwrap(),
                );
                return response;
            }
        },
        None => (0, asset.size, StatusCode::OK),
    };
    let body = if method == Method::HEAD {
        Body::empty()
    } else {
        Body::from(data.expect("verified GET bytes").slice(start..end))
    };
    let mut response = Response::new(body);
    *response.status_mut() = status;
    let h = response.headers_mut();
    h.insert("content-type", asset.content_type.parse().unwrap());
    h.insert("content-length", (end - start).to_string().parse().unwrap());
    h.insert(
        "content-disposition",
        format!("attachment; filename=\"{}\"", asset.filename)
            .parse()
            .unwrap(),
    );
    h.insert("etag", etag.parse().unwrap());
    h.insert("x-content-sha256", asset.sha256.parse().unwrap());
    h.insert("accept-ranges", "bytes".parse().unwrap());
    h.insert("cache-control", "public, max-age=300".parse().unwrap());
    h.insert("x-content-type-options", "nosniff".parse().unwrap());
    h.insert(
        "access-control-expose-headers",
        "Content-Length,Content-Disposition,Content-Range,Accept-Ranges,ETag,X-Content-SHA256"
            .parse()
            .unwrap(),
    );
    if status == StatusCode::PARTIAL_CONTENT {
        h.insert(
            "content-range",
            format!("bytes {}-{}/{}", start, end - 1, asset.size)
                .parse()
                .unwrap(),
        );
    }
    response
}

async fn cached_bytes(path: &'static str, sha256: &str) -> Option<Bytes> {
    bytes_cache()
        .read()
        .await
        .get(path)
        .filter(|(cached_sha, _)| cached_sha == sha256)
        .map(|(_, data)| data.clone())
}

fn desktop_metadata(desktop: &Desktop, asset: Option<&ResolvedAsset>) -> Response {
    let mut data = serde_json::json!({
        "available": asset.is_some(),
        "platform": desktop.platform,
        "distribution": desktop.distribution,
        "download_path": desktop.file.path,
    });
    if let Some(asset) = asset {
        data["version"] = asset.version.clone().into();
        data["size_bytes"] = asset.size.into();
        data["sha256"] = asset.sha256.clone().into();
    }
    let mut response = axum::Json(serde_json::json!({
        "message": {"code": "desktop_release_checked", "text": if asset.is_some() { "Desktop download available" } else { "No desktop download available" }},
        "data": data,
    })).into_response();
    response
        .headers_mut()
        .insert("cache-control", "no-store".parse().unwrap());
    response
}

pub async fn handle(
    client: &reqwest::Client,
    method: &Method,
    path: &str,
    query: Option<&str>,
    headers: &HeaderMap,
) -> Response {
    let desktop = DESKTOPS.iter().find(|d| d.catalog == path);
    let Some(spec) = desktop
        .map(|d| &d.file)
        .or_else(|| ROUTES.iter().find(|spec| spec.path == path))
    else {
        return super::detail(404, "Not Found");
    };
    if method != Method::GET && (method != Method::HEAD || desktop.is_some()) {
        let mut response = super::detail(405, "Method Not Allowed");
        response.headers_mut().insert(
            "allow",
            if desktop.is_some() {
                "GET"
            } else {
                "GET, HEAD"
            }
            .parse()
            .unwrap(),
        );
        return response;
    }
    if query.is_some() {
        return super::detail(400, "Release downloads do not accept query parameters");
    }
    let resolved = resolve_asset(client, spec).await;
    if let Some(desktop) = desktop {
        return match resolved {
            Ok(asset) => desktop_metadata(desktop, Some(&asset)),
            Err(404) => desktop_metadata(desktop, None),
            Err(status) => failure(status),
        };
    }
    let asset = match resolved {
        Ok(asset) => asset,
        Err(status) => return failure(status),
    };
    if let Some(data) = cached_bytes(spec.path, &asset.sha256).await {
        return response(
            &asset,
            method,
            headers,
            (method == Method::GET).then_some(data),
        );
    }
    let Ok(Ok(_permit)) = tokio::time::timeout(Duration::from_secs(5), TRANSFERS.acquire()).await
    else {
        return failure(503);
    };
    // Re-check after acquiring the transfer permit in case a concurrent request populated it.
    if let Some(data) = cached_bytes(spec.path, &asset.sha256).await {
        return response(
            &asset,
            method,
            headers,
            (method == Method::GET).then_some(data),
        );
    }
    let Ok(url) = url::Url::parse(&asset.download_url) else {
        return failure(503);
    };
    if method == Method::HEAD {
        return match tokio::time::timeout(
            Duration::from_secs(30),
            follow(client, &asset, Method::HEAD, url, trusted_url),
        )
        .await
        {
            Ok(Ok(_)) => response(&asset, method, headers, None),
            Ok(Err(status)) => failure(status),
            Err(_) => failure(503),
        };
    }
    let fetched = tokio::time::timeout(Duration::from_secs(180), async {
        collect_verified(
            follow(client, &asset, Method::GET, url, trusted_url).await?,
            &asset,
        )
        .await
    })
    .await;
    match fetched {
        Ok(Ok(data)) => {
            bytes_cache()
                .write()
                .await
                .insert(spec.path, (asset.sha256.clone(), data.clone()));
            response(&asset, method, headers, Some(data))
        }
        Ok(Err(status)) => failure(status),
        Err(_) => failure(503),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{Router, body::to_bytes, routing::get};
    use std::collections::HashSet;

    fn fixture_asset() -> ResolvedAsset {
        ResolvedAsset {
            version: "1.0.0".into(),
            filename: "fixture.ipa".into(),
            download_url: "https://github.com/wilsonborba/cortex/releases/download/tag/fixture.ipa"
                .into(),
            size: 6,
            sha256: "bef57ec7f53a6d40beb640a780a639c83bc29ac8a9816f1fc6c5c6dcd93c4721".into(),
            content_type: "application/octet-stream",
        }
    }
    async fn server(router: Router) -> (String, tokio::task::JoinHandle<()>) {
        let socket = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = socket.local_addr().unwrap();
        let task = tokio::spawn(async move {
            axum::serve(socket, router).await.unwrap();
        });
        (format!("http://{address}"), task)
    }
    fn local(url: &url::Url) -> bool {
        url.scheme() == "http" && url.host_str() == Some("127.0.0.1")
    }
    fn client() -> reqwest::Client {
        reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .unwrap()
    }

    #[test]
    fn route_table_contains_only_cortex_and_parallax_with_no_pinned_versions() {
        assert_eq!(ROUTES.len(), 14);
        let mut paths = HashSet::new();
        for spec in ROUTES {
            assert!(paths.insert(spec.path));
            assert!(route(spec.path));
            assert!(matches!(spec.repository, "cortex" | "cortex_cli" | "parallax"));
        }
        // Certifications and Annotations Apple downloads now proxy to their backends.
        for removed in [
            "/apps/certifications/v1/downloads/ios/manual.ipa",
            "/apps/certifications/v1/downloads/macos/development.zip",
            "/apps/annotations/v1/downloads/macos/development.zip",
            "/apps/annotations/v1/downloads/ios/manual.ipa",
            "/apps/other/v1/downloads/ios/manual.ipa",
            "/apps/cortex/v1/downloads/ios/manual.ipa/",
            "/apps/cortex/v1/downloads/cli/../tar.gz",
        ] {
            assert!(!route(removed), "{removed}");
        }
    }

    fn release(tag: &str, name: &str) -> GithubRelease {
        GithubRelease {
            tag_name: tag.into(),
            draft: false,
            prerelease: false,
            assets: vec![GithubAsset {
                name: name.into(),
                size: 6,
                browser_download_url: format!(
                    "https://github.com/wilsonborba/cortex/releases/download/{tag}/{name}"
                ),
                digest: Some(format!("sha256:{}", fixture_asset().sha256)),
            }],
        }
    }

    #[test]
    fn desktop_selection_requires_the_exact_stable_platform_asset() {
        let linux = &DESKTOPS[1].file;
        let name = "cortex-2.10.0-linux-x64.tar.gz";
        let candidates = [
            release("v8.1.0", name),
            release("v2.10.0", "cortex-2.10.0-cli-linux-x64.tar.gz"),
            release("v2.10.0-rc.1", "cortex-2.10.0-rc.1-linux-x64.tar.gz"),
            GithubRelease {
                draft: true,
                ..release("v2.10.0", name)
            },
            GithubRelease {
                prerelease: true,
                ..release("v2.10.0", name)
            },
        ];
        assert!(match_release_asset(&candidates, linux).is_none());
        for invalid in [
            "",
            "v2.3",
            "v2.3.0.0",
            "v2.03.0",
            "v2.1.0+1",
            "v-2.0.1",
            "v2.1.0000000001",
        ] {
            assert!(stable_version(invalid).is_none());
        }
        assert!(
            DESKTOPS
                .iter()
                .all(|d| route(d.catalog) && route(d.file.path))
        );
        for invalid in [
            "/apps/cortex/v1/downloads/linux-x64/",
            "/apps/cortex/v1/downloads/macos/",
            "/apps/cortex/v1/downloads/linux-x64/foo",
        ] {
            assert!(!route(invalid));
        }
    }

    #[tokio::test]
    async fn desktop_metadata_and_bytes_share_stable_identity_with_no_build_guess() {
        let linux = &DESKTOPS[1];
        let mac = &DESKTOPS[0];
        let linux_release = release("v2.10.0", "cortex-2.10.0-linux-x64.tar.gz");
        let seed = |releases| CachedReleases {
            fetched_at: Instant::now(),
            releases: Arc::new(releases),
        };
        let client = client();
        let headers = HeaderMap::new();
        let get = |path| handle(&client, &Method::GET, path, None, &headers);
        releases_cache().write().await.insert(
            "cortex",
            seed(vec![
                release("v3.0.1", "cortex-3.0.1-ios-manual.ipa"),
                release("v2.9.5", "cortex-2.9.5-linux-x64.tar.gz"),
                linux_release.clone(),
                release("v2.9.1", "cortex-2.9.1-macos-universal-development.zip"),
            ]),
        );
        for (d, version) in [(linux, "2.10.0"), (mac, "2.9.1")] {
            let res = get(d.catalog).await;
            assert_eq!(res.status(), 200);
            assert_eq!(res.headers()["cache-control"], "no-store");
            let body: serde_json::Value =
                serde_json::from_slice(&to_bytes(res.into_body(), 4096).await.unwrap()).unwrap();
            assert_eq!(
                body["data"],
                serde_json::json!({"available":true,"platform":d.platform,"version":version,
                "distribution":d.distribution,"download_path":d.file.path,"size_bytes":6,"sha256":fixture_asset().sha256})
            );
            let denied = handle(&client, &Method::HEAD, d.catalog, None, &headers).await;
            assert_eq!(denied.status(), 405);
            assert_eq!(denied.headers()["allow"], "GET");
        }
        bytes_cache().write().await.insert(
            linux.file.path,
            (fixture_asset().sha256, Bytes::from_static(b"abcdef")),
        );
        let file = get(linux.file.path).await;
        assert_eq!(file.status(), 200);
        assert_eq!(file.headers()["content-type"], "application/gzip");
        assert_eq!(file.headers()["x-content-sha256"], fixture_asset().sha256);
        assert_eq!(to_bytes(file.into_body(), 6).await.unwrap(), "abcdef");
        bytes_cache().write().await.remove(linux.file.path);
        let mut invalid = linux_release;
        invalid.assets[0].browser_download_url = invalid.assets[0]
            .browser_download_url
            .replace("/cortex/", "/cortex_cli/");
        releases_cache()
            .write()
            .await
            .insert("cortex", seed(vec![invalid]));
        assert_eq!(get(linux.catalog).await.status(), 503);
        assert_eq!(get(linux.file.path).await.status(), 503);
        let unavailable = get(mac.catalog).await;
        assert_eq!(unavailable.status(), 200);
        let body: serde_json::Value =
            serde_json::from_slice(&to_bytes(unavailable.into_body(), 4096).await.unwrap())
                .unwrap();
        assert_eq!(body["data"]["available"], false);
        assert!(body["data"].get("version").is_none());
        assert_eq!(get(mac.file.path).await.status(), 404);
        releases_cache().write().await.remove("cortex");
    }

    #[test]
    fn release_matching_skips_drafts_prefers_stable_and_parses_sha256sums() {
        let spec = &ROUTES[0];
        let releases = vec![
            GithubRelease {
                tag_name: String::new(),
                draft: true,
                prerelease: false,
                assets: vec![GithubAsset {
                    name: "cortex-9.9.9-ios-manual.ipa".into(),
                    size: 100,
                    browser_download_url:
                        "https://github.com/wilsonborba/cortex/releases/download/draft/cortex-9.9.9-ios-manual.ipa"
                            .into(),
                    digest: Some(format!("sha256:{}", "a".repeat(64))),
                }],
            },
            GithubRelease {
                tag_name: String::new(),
                draft: false,
                prerelease: true,
                assets: vec![GithubAsset {
                    name: "cortex-2.0.0-rc.1-ios-manual.ipa".into(),
                    size: 100,
                    browser_download_url:
                        "https://github.com/wilsonborba/cortex/releases/download/rc/cortex-2.0.0-rc.1-ios-manual.ipa"
                            .into(),
                    digest: Some(format!("sha256:{}", "b".repeat(64))),
                }],
            },
            GithubRelease {
                tag_name: String::new(),
                draft: false,
                prerelease: false,
                assets: vec![GithubAsset {
                    name: "cortex-1.0.0-ios-manual.ipa".into(),
                    size: 100,
                    browser_download_url:
                        "https://github.com/wilsonborba/cortex/releases/download/stable/cortex-1.0.0-ios-manual.ipa"
                            .into(),
                    digest: Some(format!("sha256:{}", "c".repeat(64))),
                }],
            },
        ];
        let (_, matched) = match_release_asset(&releases, spec).unwrap();
        assert_eq!(matched.name, "cortex-1.0.0-ios-manual.ipa");

        // Falls back to prerelease only if no stable release matches.
        let (_, pre) = match_release_asset(&releases[..2], spec).unwrap();
        assert_eq!(pre.name, "cortex-2.0.0-rc.1-ios-manual.ipa");

        let expected = "d".repeat(64);
        let sums = format!(
            "# comment\n{}  other.tar.gz\n{expected} *cortex-1.0.0-ios-manual.ipa\n",
            "e".repeat(64)
        );
        assert_eq!(
            parse_sha256sums(&sums, "cortex-1.0.0-ios-manual.ipa"),
            Some(expected)
        );
    }

    #[tokio::test]
    async fn bytes_cache_invalidates_when_sha256_changes() {
        let key = "/apps/test/dynamic-cache-check";
        let old_sha = "1".repeat(64);
        let new_sha = "2".repeat(64);
        bytes_cache()
            .write()
            .await
            .insert(key, (old_sha.clone(), Bytes::from_static(b"old")));
        assert_eq!(
            cached_bytes(key, &old_sha).await,
            Some(Bytes::from_static(b"old"))
        );
        assert_eq!(cached_bytes(key, &new_sha).await, None);
        bytes_cache().write().await.remove(key);
    }

    #[test]
    fn redirect_policy_denies_non_github_destinations_and_credentials() {
        for value in [
            "http://github.com/wilsonborba/cortex/releases/download/v1/a",
            "https://evil.example/a",
            "https://github.com.evil.example/wilsonborba/a/releases/download/b/c",
            "https://token@github.com/wilsonborba/a/releases/download/b/c",
            "https://github.com:444/wilsonborba/a/releases/download/b/c",
            "https://github.com/other/a/releases/download/b/c",
            "https://127.0.0.1/a",
            "file:///etc/passwd",
        ] {
            assert!(!trusted_url(&url::Url::parse(value).unwrap()), "{value}");
        }
        assert!(trusted_url(&url::Url::parse("https://release-assets.githubusercontent.com/github-production-release-asset/1/a?public=signature").unwrap()));
    }

    #[test]
    fn ranges_support_closed_open_suffix_and_reject_multipart_or_invalid() {
        for (input, expected) in [
            ("bytes=1-3", (1, 4)),
            ("bytes=2-", (2, 6)),
            ("bytes=-2", (4, 6)),
            ("bytes=-99", (0, 6)),
            ("bytes=0-99", (0, 6)),
        ] {
            assert_eq!(byte_range(input, 6), Some(expected));
        }
        for input in [
            "bytes=6-",
            "bytes=3-1",
            "bytes=-0",
            "bytes=0-1,3-4",
            "items=0-1",
            "bytes=wrong-",
            "bytes=+1-3",
            "bytes=1- 3",
        ] {
            assert_eq!(byte_range(input, 6), None);
        }
    }

    #[tokio::test]
    async fn response_has_verified_metadata_zero_copy_ranges_head_and_if_range() {
        let asset = fixture_asset();
        let bytes = Bytes::from_static(b"abcdef");
        let mut headers = HeaderMap::new();
        headers.insert("range", "bytes=1-3".parse().unwrap());
        let result = response(&asset, &Method::GET, &headers, Some(bytes.clone()));
        assert_eq!(result.status(), 206);
        assert_eq!(result.headers()["content-length"], "3");
        assert_eq!(result.headers()["content-range"], "bytes 1-3/6");
        assert_eq!(result.headers()["x-content-sha256"], asset.sha256);
        assert_eq!(to_bytes(result.into_body(), 100).await.unwrap(), "bcd");
        let head = response(&asset, &Method::HEAD, &headers, None);
        assert_eq!(head.status(), 206);
        assert_eq!(head.headers()["content-length"], "3");
        assert!(
            head.headers()["access-control-expose-headers"]
                .to_str()
                .unwrap()
                .contains("X-Content-SHA256")
        );
        assert!(to_bytes(head.into_body(), 100).await.unwrap().is_empty());
        headers.insert("if-range", "\"another-version\"".parse().unwrap());
        let result = response(&asset, &Method::GET, &headers, Some(bytes.clone()));
        assert_eq!(result.status(), 200);
        assert_eq!(to_bytes(result.into_body(), 100).await.unwrap(), bytes);
        headers.remove("if-range");
        headers.insert("range", "bytes=6-".parse().unwrap());
        let result = response(&asset, &Method::GET, &headers, Some(bytes));
        assert_eq!(result.status(), 416);
        assert_eq!(result.headers()["content-range"], "bytes */6");
    }

    #[tokio::test]
    async fn actual_http_size_hash_failures_are_rejected_before_any_public_body() {
        let router = Router::new()
            .route("/valid", get(|| async { "abcdef" }))
            .route("/short", get(|| async { "abc" }))
            .route("/long", get(|| async { "abcdefg" }))
            .route("/wrong", get(|| async { "abcdeg" }));
        let (base, task) = server(router).await;
        let client = client();
        let asset = fixture_asset();
        assert_eq!(
            collect_verified(
                client.get(format!("{base}/valid")).send().await.unwrap(),
                &asset
            )
            .await
            .unwrap(),
            "abcdef"
        );
        for suffix in ["short", "long", "wrong"] {
            assert_eq!(
                collect_verified(
                    client.get(format!("{base}/{suffix}")).send().await.unwrap(),
                    &asset
                )
                .await,
                Err(503)
            );
        }
        task.abort();
    }

    #[tokio::test]
    async fn real_head_redirects_and_length_validation_do_not_leak_or_escape() {
        let router = Router::new()
            .route(
                "/valid",
                get(|headers: HeaderMap| async move {
                    assert!(!headers.contains_key("cookie"));
                    assert!(!headers.contains_key("authorization"));
                    assert!(!headers.contains_key("x-uuid"));
                    "abcdef"
                }),
            )
            .route("/short", get(|| async { "abc" }))
            .route(
                "/redirect",
                get(|| async { (StatusCode::FOUND, [("location", "/valid")]) }),
            )
            .route(
                "/escape",
                get(|| async {
                    (
                        StatusCode::FOUND,
                        [("location", "https://evil.example/secret")],
                    )
                }),
            )
            .route(
                "/loop",
                get(|| async { (StatusCode::FOUND, [("location", "/loop")]) }),
            );
        let (base, task) = server(router).await;
        let client = client();
        let asset = fixture_asset();
        let result = follow(
            &client,
            &asset,
            Method::HEAD,
            url::Url::parse(&format!("{base}/redirect")).unwrap(),
            local,
        )
        .await
        .unwrap();
        assert_eq!(result.headers()["content-length"], "6");
        assert!(result.bytes().await.unwrap().is_empty());
        for suffix in ["short", "escape", "loop"] {
            assert_eq!(
                follow(
                    &client,
                    &asset,
                    Method::GET,
                    url::Url::parse(&format!("{base}/{suffix}")).unwrap(),
                    local
                )
                .await
                .err(),
                Some(503)
            );
        }
        assert_eq!(
            follow(
                &client,
                &asset,
                Method::GET,
                url::Url::parse(&format!("{base}/absent")).unwrap(),
                local
            )
            .await
            .err(),
            Some(404)
        );
        task.abort();
    }

    #[tokio::test]
    async fn unsupported_method_and_queries_never_contact_origin() {
        let client = client();
        let post = handle(
            &client,
            &Method::POST,
            ROUTES[0].path,
            None,
            &HeaderMap::new(),
        )
        .await;
        assert_eq!(post.status(), 405);
        assert_eq!(post.headers()["allow"], "GET, HEAD");
        assert_eq!(
            handle(
                &client,
                &Method::GET,
                ROUTES[0].path,
                Some("url=https://evil.example"),
                &HeaderMap::new()
            )
            .await
            .status(),
            400
        );
        assert_eq!(
            handle(&client, &Method::GET, "/unknown", None, &HeaderMap::new())
                .await
                .status(),
            404
        );
    }

    #[tokio::test]
    async fn parallax_routes_resolve_v030_deb_tar_gz_and_apk_with_sha256_sidecars() {
        let deb_sha = "1".repeat(64);
        let arm_sha = "2".repeat(64);
        let x64_sha = "3".repeat(64);
        let apk_sha = "4".repeat(64);

        let router = Router::new()
            .route(
                "/parallax-host_0.3.0_amd64.deb.sha256",
                get({
                    let deb_sha = deb_sha.clone();
                    move || async move { format!("{deb_sha}  parallax-host_0.3.0_amd64.deb\n") }
                }),
            )
            .route(
                "/parallax-quest.apk.sha256",
                get({
                    let apk_sha = apk_sha.clone();
                    move || async move { format!("{apk_sha}\n") }
                }),
            );
        let (base, task) = server(router).await;
        let http = client();

        // Sidecar parser accepts both "<hash>  <filename>" and bare "<hash>".
        assert_eq!(
            parse_sha256_sidecar(
                &format!("{deb_sha}  parallax-host_0.3.0_amd64.deb\n"),
                "parallax-host_0.3.0_amd64.deb"
            ),
            Some(deb_sha.clone())
        );
        assert_eq!(
            parse_sha256_sidecar(&format!("{apk_sha}\n"), "parallax-quest.apk"),
            Some(apk_sha.clone())
        );

        let release = GithubRelease {
            tag_name: "v0.3.0".into(),
            draft: false,
            prerelease: false,
            assets: vec![
                GithubAsset {
                    name: "parallax-host_0.3.0_amd64.deb".into(),
                    size: 12,
                    browser_download_url:
                        "https://github.com/wilsonborba/parallax/releases/download/v0.3.0/parallax-host_0.3.0_amd64.deb"
                            .into(),
                    digest: Some(format!("sha256:{deb_sha}")),
                },
                GithubAsset {
                    name: "parallax-macos-experimental-arm64.tar.gz".into(),
                    size: 12,
                    browser_download_url:
                        "https://github.com/wilsonborba/parallax/releases/download/v0.3.0/parallax-macos-experimental-arm64.tar.gz"
                            .into(),
                    digest: Some(format!("sha256:{arm_sha}")),
                },
                GithubAsset {
                    name: "parallax-macos-experimental-x86_64.tar.gz".into(),
                    size: 12,
                    browser_download_url:
                        "https://github.com/wilsonborba/parallax/releases/download/v0.3.0/parallax-macos-experimental-x86_64.tar.gz"
                            .into(),
                    digest: Some(format!("sha256:{x64_sha}")),
                },
                GithubAsset {
                    name: "parallax-quest.apk".into(),
                    size: 12,
                    browser_download_url:
                        "https://github.com/wilsonborba/parallax/releases/download/v0.3.0/parallax-quest.apk"
                            .into(),
                    digest: Some(format!("sha256:{apk_sha}")),
                },
                GithubAsset {
                    name: "parallax-quest.apk.sha256".into(),
                    size: 85,
                    browser_download_url: format!("{base}/parallax-quest.apk.sha256"),
                    digest: None,
                },
            ],
        };

        releases_cache().write().await.insert(
            "parallax",
            CachedReleases {
                fetched_at: Instant::now(),
                releases: Arc::new(vec![release]),
            },
        );

        let headers = HeaderMap::new();
        for (catalog_path, binary_path, expected_sha, expected_ct) in [
            (
                "/apps/parallax/v1/downloads/linux-amd64",
                "/apps/parallax/v1/downloads/linux-amd64/deb",
                deb_sha.as_str(),
                "application/vnd.debian.binary-package",
            ),
            (
                "/apps/parallax/v1/downloads/macos-arm64",
                "/apps/parallax/v1/downloads/macos-arm64/tar.gz",
                arm_sha.as_str(),
                "application/gzip",
            ),
            (
                "/apps/parallax/v1/downloads/macos-x64",
                "/apps/parallax/v1/downloads/macos-x64/tar.gz",
                x64_sha.as_str(),
                "application/gzip",
            ),
            (
                "/apps/parallax/v1/downloads/quest",
                "/apps/parallax/v1/downloads/quest/apk",
                apk_sha.as_str(),
                "application/vnd.android.package-archive",
            ),
        ] {
            assert!(route(catalog_path), "missing catalog route {catalog_path}");
            assert!(route(binary_path), "missing binary route {binary_path}");

            let res = handle(&http, &Method::GET, catalog_path, None, &headers).await;
            assert_eq!(res.status(), 200, "catalog {catalog_path}");
            let body: serde_json::Value =
                serde_json::from_slice(&to_bytes(res.into_body(), 4096).await.unwrap()).unwrap();
            assert_eq!(body["data"]["available"], true);
            assert_eq!(body["data"]["version"], "0.3.0");
            assert_eq!(body["data"]["download_path"], binary_path);
            assert_eq!(body["data"]["sha256"], expected_sha);

            let head_denied = handle(&http, &Method::HEAD, catalog_path, None, &headers).await;
            assert_eq!(head_denied.status(), 405);

            // Verify binary route serves cached verified bytes with exact content-type.
            let sample = Bytes::from_static(b"parallax-bin");
            let spec = ROUTES.iter().find(|s| s.path == binary_path).unwrap();
            assert_eq!(spec.content_type, expected_ct);
            bytes_cache()
                .write()
                .await
                .insert(spec.path, (expected_sha.to_owned(), sample.clone()));
            let dl = handle(&http, &Method::GET, binary_path, None, &headers).await;
            assert_eq!(dl.status(), 200);
            assert_eq!(dl.headers()["content-type"], expected_ct);
            assert_eq!(dl.headers()["x-content-sha256"], expected_sha);
            bytes_cache().write().await.remove(spec.path);
        }

        assert!(!route("/apps/parallax/v1/downloads/quest/tar.gz"));
        assert!(!route("/apps/parallax/v1/downloads/linux-amd64/"));
        releases_cache().write().await.remove("parallax");
        task.abort();
    }
}
