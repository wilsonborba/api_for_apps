//! Finite public release files. Caller-controlled URLs and credentials never enter
//! this transport; unsigned/manual files remain separate from official channels.
use axum::{
    body::{Body, Bytes},
    http::{HeaderMap, Method, StatusCode},
    response::Response,
};
use futures_util::StreamExt;
use sha2::{Digest, Sha256};
use std::{sync::OnceLock, time::Duration};
use tokio::sync::{OnceCell, Semaphore};

#[derive(Clone, Copy)]
struct Asset {
    path: &'static str,
    repository: &'static str,
    tag: &'static str,
    filename: &'static str,
    size: usize,
    sha256: &'static str,
}

const ASSETS: &[Asset] = &[
    Asset {
        path: "/apps/certifications/v1/downloads/ios/manual.ipa",
        repository: "certifications",
        tag: "v2.4.0",
        filename: "certifications-2.4.0-ios-universal-manual.ipa",
        size: 15_631_124,
        sha256: "e99aaeec8601f4983ca239deca365b35cb407ba9bf112c8687367170b7932d7f",
    },
    Asset {
        path: "/apps/certifications/v1/downloads/macos/development.zip",
        repository: "certifications",
        tag: "v2.4.0",
        filename: "certifications-2.4.0-macos-universal-development.zip",
        size: 27_980_852,
        sha256: "0f60355ffbec37c4cad7cd1cf5e12c459d64b2f9e4129bf2495f7a683851089b",
    },
    Asset {
        path: "/apps/cortex/v1/downloads/ios/manual.ipa",
        repository: "cortex",
        tag: "v2.9.1",
        filename: "cortex-2.9.1-ios-manual.ipa",
        size: 12_074_353,
        sha256: "826ad3b428351507702ef5539c11ba8b2a62d9f4710a13b705739e76b65e4bde",
    },
    Asset {
        path: "/apps/cortex/v1/downloads/macos/development.zip",
        repository: "cortex",
        tag: "v2.9.1",
        filename: "cortex-2.9.1-macos-universal-development.zip",
        size: 24_420_388,
        sha256: "b156cb23388d0b359fe5c931086ca52221690cb204aeca7752c1aa2f01abd680",
    },
    Asset {
        path: "/apps/annotations/v1/downloads/macos/development.zip",
        repository: "annotations",
        tag: "v2.9.2-apple-preview.1",
        filename: "annotations-2.9.2-macos-universal-development.zip",
        size: 39_207_230,
        sha256: "f0f7385fca9df2f14e2b3e66fcbf291f53cb0f4e20a5ead90bd7fafd59f2be01",
    },
    Asset {
        path: "/apps/annotations/v1/downloads/ios/manual.ipa",
        repository: "annotations",
        tag: "v2.9.2-apple-preview.1",
        filename: "annotations-2.9.2-ios-universal-manual.ipa",
        size: 18_453_942,
        sha256: "71cca1aeed4eba997817a65833942f6211f16d107a87eb03d98defad0aba55ef",
    },
    Asset {
        path: "/apps/cortex/v1/downloads/cli/linux-arm64/tar.gz",
        repository: "cortex_cli",
        tag: "v0.13.2",
        filename: "cortex-v0.13.2-aarch64-unknown-linux-gnu.tar.gz",
        size: 3_898_070,
        sha256: "b69213eadc60f1c0fdb2214969c44889f98482406e4b4b59c345122058e2ec05",
    },
    Asset {
        path: "/apps/cortex/v1/downloads/cli/linux-x64/tar.gz",
        repository: "cortex_cli",
        tag: "v0.13.2",
        filename: "cortex-v0.13.2-x86_64-unknown-linux-gnu.tar.gz",
        size: 4_152_891,
        sha256: "f362c961615be643c272d62eefcac2ba35df4c2f1458087fcd1d069626fc037b",
    },
    Asset {
        path: "/apps/cortex/v1/downloads/cli/macos-arm64/tar.gz",
        repository: "cortex_cli",
        tag: "v0.13.2",
        filename: "cortex-v0.13.2-aarch64-apple-darwin.tar.gz",
        size: 3_543_106,
        sha256: "1c4cd6b703089a1b6a7c0a16d21e4aa27564461fddad0f0233d09f5be6c594b7",
    },
    Asset {
        path: "/apps/cortex/v1/downloads/cli/macos-x64/tar.gz",
        repository: "cortex_cli",
        tag: "v0.13.2",
        filename: "cortex-v0.13.2-x86_64-apple-darwin.tar.gz",
        size: 3_893_303,
        sha256: "28a297751e2183d37bc8b1621569cbf21a19e8583a7adfcca945251808b630ae",
    },
    Asset {
        path: "/apps/cortex/v1/downloads/cli/android-arm64/tar.gz",
        repository: "cortex_cli",
        tag: "v0.13.2",
        filename: "cortex-v0.13.2-aarch64-linux-android.tar.gz",
        size: 3_022_220,
        sha256: "c2a46913fcdc5a5373653d7d5e7b35e292e41dc18ad5f5d3a4c0fea384ee2bdd",
    },
    Asset {
        path: "/apps/cortex/v1/downloads/cli/android-x64/tar.gz",
        repository: "cortex_cli",
        tag: "v0.13.2",
        filename: "cortex-v0.13.2-x86_64-linux-android.tar.gz",
        size: 3_243_430,
        sha256: "507559d0b4e26de7804c65b8ab7b12617f38ca87b38315f78485a09c6d3f14c3",
    },
];

static CACHE: OnceLock<Vec<OnceCell<Bytes>>> = OnceLock::new();
static TRANSFERS: Semaphore = Semaphore::const_new(2);

pub fn route(path: &str) -> bool {
    ASSETS.iter().any(|asset| asset.path == path)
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

fn source_url(asset: &Asset) -> String {
    format!(
        "https://github.com/wilsonborba/{}/releases/download/{}/{}",
        asset.repository, asset.tag, asset.filename
    )
}

async fn upstream(
    client: &reqwest::Client,
    asset: &Asset,
    method: Method,
) -> Result<reqwest::Response, u16> {
    let url = url::Url::parse(&source_url(asset)).map_err(|_| 503u16)?;
    follow(client, asset, method, url, trusted_url).await
}

async fn follow(
    client: &reqwest::Client,
    asset: &Asset,
    method: Method,
    mut url: url::Url,
    allowed: fn(&url::Url) -> bool,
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
            .timeout(Duration::from_secs(180))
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
        let length = response
            .headers()
            .get("content-length")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.parse::<usize>().ok());
        if length != Some(asset.size) || response.headers().contains_key("content-encoding") {
            return Err(503);
        }
        return Ok(response);
    }
    Err(503)
}

async fn collect_verified(response: reqwest::Response, asset: &Asset) -> Result<Bytes, u16> {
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

fn response(asset: &Asset, method: &Method, headers: &HeaderMap, data: Option<Bytes>) -> Response {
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
    let mime = if asset.filename.ends_with(".ipa") {
        "application/octet-stream"
    } else if asset.filename.ends_with(".zip") {
        "application/zip"
    } else {
        "application/gzip"
    };
    h.insert("content-type", mime.parse().unwrap());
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
    h.insert(
        "cache-control",
        "public, max-age=3600, immutable".parse().unwrap(),
    );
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

pub async fn handle(
    client: &reqwest::Client,
    method: &Method,
    path: &str,
    query: Option<&str>,
    headers: &HeaderMap,
) -> Response {
    let Some((index, asset)) = ASSETS
        .iter()
        .enumerate()
        .find(|(_, asset)| asset.path == path)
    else {
        return super::detail(404, "Not Found");
    };
    if !matches!(*method, Method::GET | Method::HEAD) {
        let mut response = super::detail(405, "Method Not Allowed");
        response
            .headers_mut()
            .insert("allow", "GET, HEAD".parse().unwrap());
        return response;
    }
    if query.is_some() {
        return super::detail(400, "Release downloads do not accept query parameters");
    }
    let cells = CACHE.get_or_init(|| ASSETS.iter().map(|_| OnceCell::new()).collect());
    if method == Method::HEAD && cells[index].get().is_some() {
        return response(asset, method, headers, None);
    }
    if method == Method::HEAD {
        let Ok(Ok(_permit)) =
            tokio::time::timeout(Duration::from_secs(5), TRANSFERS.acquire()).await
        else {
            return failure(503);
        };
        return match tokio::time::timeout(
            Duration::from_secs(30),
            upstream(client, asset, Method::HEAD),
        )
        .await
        {
            Ok(Ok(_)) => response(asset, method, headers, None),
            Ok(Err(status)) => failure(status),
            Err(_) => failure(503),
        };
    }
    let result = cells[index]
        .get_or_try_init(|| async {
            let _permit = tokio::time::timeout(Duration::from_secs(5), TRANSFERS.acquire())
                .await
                .map_err(|_| 503u16)?
                .map_err(|_| 503u16)?;
            tokio::time::timeout(Duration::from_secs(180), async {
                collect_verified(upstream(client, asset, Method::GET).await?, asset).await
            })
            .await
            .map_err(|_| 503u16)?
        })
        .await;
    match result {
        Ok(data) => response(asset, method, headers, Some(data.clone())),
        Err(status) => failure(status),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{Router, body::to_bytes, routing::get};
    use std::collections::HashSet;

    fn fixture_asset() -> Asset {
        Asset {
            path: "/fixture",
            repository: "certifications",
            tag: "v2.4.0",
            filename: "fixture.ipa",
            size: 6,
            sha256: "bef57ec7f53a6d40beb640a780a639c83bc29ac8a9816f1fc6c5c6dcd93c4721",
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
    fn finite_manifest_has_twelve_exact_unique_bounded_public_files() {
        assert_eq!(ASSETS.len(), 12);
        assert!(ASSETS.iter().map(|a| a.size).sum::<usize>() < 192 * 1024 * 1024);
        let mut paths = HashSet::new();
        for asset in ASSETS {
            assert!(paths.insert(asset.path));
            assert!(route(asset.path));
            assert!(asset.size > 0 && asset.size < 64 * 1024 * 1024);
            assert_eq!(asset.sha256.len(), 64);
            assert!(
                asset
                    .sha256
                    .bytes()
                    .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
            );
            assert!(!asset.filename.contains('/'));
            assert!(trusted_url(&url::Url::parse(&source_url(asset)).unwrap()));
        }
        for path in [
            "/apps/other/v1/downloads/ios/manual.ipa",
            "/apps/cortex/v1/downloads/ios/manual.ipa/",
            "/apps/certifications/v1/downloads/macos-arm64/zip",
            "/apps/certifications/v1/downloads/ios",
            "/apps/cortex/v1/downloads/cli/../tar.gz",
        ] {
            assert!(!route(path), "{path}");
        }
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
    async fn timed_out_stream_does_not_initialize_cache_and_retry_starts_clean() {
        let router=Router::new().route("/slow",get(||async {
            let stream=async_stream::stream! { yield Ok::<_, std::io::Error>(Bytes::from_static(b"abc"));tokio::time::sleep(Duration::from_secs(5)).await;yield Ok(Bytes::from_static(b"def")); };
            Body::from_stream(stream)
        })).route("/valid",get(||async{"abcdef"}));
        let (base, task) = server(router).await;
        let client = client();
        let asset = fixture_asset();
        let cell = OnceCell::new();
        let semaphore = Semaphore::new(1);
        let interrupted = tokio::time::timeout(
            Duration::from_millis(50),
            cell.get_or_try_init(|| async {
                let _permit = semaphore.acquire().await.unwrap();
                collect_verified(
                    client.get(format!("{base}/slow")).send().await.unwrap(),
                    &asset,
                )
                .await
            }),
        )
        .await;
        assert!(interrupted.is_err());
        assert!(cell.get().is_none());
        assert_eq!(semaphore.available_permits(), 1);
        let retry = cell
            .get_or_try_init(|| async {
                collect_verified(
                    client.get(format!("{base}/valid")).send().await.unwrap(),
                    &asset,
                )
                .await
            })
            .await
            .unwrap();
        assert_eq!(retry, "abcdef");
        task.abort();
    }
    #[tokio::test]
    async fn unsupported_method_and_queries_never_contact_origin() {
        let client = client();
        let post = handle(
            &client,
            &Method::POST,
            ASSETS[0].path,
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
                ASSETS[0].path,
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
}
