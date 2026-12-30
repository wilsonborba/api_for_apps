use super::*;
use axum::{
    body::{Body, to_bytes},
    extract::ConnectInfo,
    http::{Request, StatusCode},
};
use serde_json::{Value, json};
use std::{collections::HashMap, sync::Arc};
use tower::ServiceExt;
async fn state() -> domain::State {
    let values: HashMap<String, String> = [
        ("REDIS_URL", "memory://"),
        ("API_KEY_SECRET", "test-admin"),
        (
            "FERNET_KEY_SECRET",
            "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=",
        ),
    ]
    .into_iter()
    .map(|(k, v)| (k.into(), v.into()))
    .collect();
    let settings = core::settings::Settings {
        values: Arc::new(values),
        defaults: Arc::new(serde_json::from_str(include_str!("core/defaults.json")).unwrap()),
    };
    let client = reqwest::Client::new();
    let db = sqlx::SqlitePool::connect("sqlite::memory:").await.unwrap();
    sqlx::query("CREATE TABLE defaultdb_user (id INTEGER PRIMARY KEY, uuid_id TEXT, email TEXT, access_level INTEGER, is_active INTEGER, username TEXT, first_name TEXT, last_name TEXT, password TEXT, last_login TEXT, date_joined TEXT, phone_number TEXT, supabase_user_id TEXT)").execute(&db).await.unwrap();
    sqlx::query("CREATE TABLE defaultdb_support_ticket(id TEXT PRIMARY KEY,user_id TEXT,source_app TEXT,status TEXT,created_at TEXT,updated_at TEXT,category TEXT NOT NULL DEFAULT 'general',priority TEXT NOT NULL DEFAULT 'normal',assigned_admin_id TEXT,resolved_at TEXT)").execute(&db).await.unwrap();
    let (logs, _) = tokio::sync::broadcast::channel(256);
    domain::State {
        cache: dal::cache::Cache::new("memory://", "").await.unwrap(),
        db: dal::database::Database::Sqlite(db),
        support: dal::documents::Documents::new(&settings, "SUPPORT", client.clone()).await,
        settings,
        client,
        logs,
        recordings: std::sync::Arc::default(),
    }
}
async fn call(
    s: domain::State,
    method: &str,
    path: &str,
    body: Value,
    headers: &[(&str, &str)],
) -> (StatusCode, Value) {
    let mut req = Request::builder().method(method).uri(path);
    for (k, v) in headers {
        req = req.header(*k, *v)
    }
    let mut req = req
        .body(Body::from(serde_json::to_vec(&body).unwrap()))
        .unwrap();
    req.extensions_mut().insert(ConnectInfo(
        "127.0.0.1:5000".parse::<std::net::SocketAddr>().unwrap(),
    ));
    let r = presentation::router(s).oneshot(req).await.unwrap();
    let status = r.status();
    let b = to_bytes(r.into_body(), 4 * 1024 * 1024).await.unwrap();
    (status, serde_json::from_slice(&b).unwrap_or(Value::Null))
}
#[tokio::test]
async fn one_use_cache_and_ttl() {
    let c = dal::cache::Cache::new("memory://", "").await.unwrap();
    assert!(c.set("k", json!({"app":"reports"}), 1, true).await.unwrap());
    assert!(!c.set("k", json!(0), 1, true).await.unwrap());
    assert!(c.get("k", true).await.unwrap().is_some());
    assert!(c.get("k", true).await.unwrap().is_none());
    assert_eq!(c.increment("n", 1).await.unwrap(), 1);
    assert_eq!(c.increment("n", 1).await.unwrap(), 2);
    tokio::time::sleep(std::time::Duration::from_millis(1050)).await;
    assert_eq!(c.increment("n", 1).await.unwrap(), 1);
}
#[tokio::test]
async fn admin_logs_deny_guests_and_users() {
    let s = state().await;
    assert_eq!(
        call(s.clone(), "GET", "/apps/api/v1/logs/stream", json!({}), &[])
            .await
            .0,
        403
    );
    s.cache
        .set(
            "exchange_auth_app:user",
            json!({"user_uuid_id":"u","access_level":3,"csrf_token":"c"}),
            60,
            false,
        )
        .await
        .unwrap();
    assert_eq!(
        call(
            s,
            "GET",
            "/apps/api/v1/logs/stream",
            json!({}),
            &[("cookie", "sid=user")]
        )
        .await
        .0,
        403
    );
}
#[tokio::test]
async fn csrf_and_admin_boundaries() {
    let s = state().await;
    s.cache
        .set(
            "exchange_auth_app:admin",
            json!({"user_uuid_id":"a","access_level":1,"csrf_token":"c"}),
            60,
            false,
        )
        .await
        .unwrap();
    let mut h = axum::http::HeaderMap::new();
    h.insert("cookie", "sid=admin; csrf=c".parse().unwrap());
    assert!(domain::auth::verify(&s, &h, "POST", true).await.is_err());
    h.insert("x-csrf-token", "c".parse().unwrap());
    assert!(domain::auth::verify(&s, &h, "POST", true).await.is_ok());
    s.cache.delete("exchange_auth_app:admin").await.unwrap();
    assert!(domain::auth::verify(&s, &h, "GET", true).await.is_err());
}
#[tokio::test]
async fn fernet_and_single_use_artifact() {
    let s = state().await;
    let p = json!({"jti":"j","app":"reports","uuid_id":"u","email":"u@example.test","access_level":3,"is_active":true,"id":1,"provider_user_id":"sub","provider":"supabase","exp":domain::auth::now()+30});
    let f = fernet::Fernet::new(&s.settings.get("FERNET_KEY_SECRET")).unwrap();
    let t = f.encrypt(&serde_json::to_vec(&p).unwrap());
    s.cache
        .set("exchange_artifact:j", json!({"app":"reports"}), 30, true)
        .await
        .unwrap();
    assert!(domain::auth::redeem(&s, &t, "cortex").await.is_err());
    let u = domain::auth::redeem(&s, &t, "reports").await.unwrap();
    assert_eq!(u["user_uuid_id"], "u");
    assert!(domain::auth::redeem(&s, &t, "reports").await.is_err());
    let encoded = rmp_serde::to_vec_named(&u).unwrap();
    assert_eq!(rmp_serde::from_slice::<Value>(&encoded).unwrap(), u);
}
#[tokio::test]
async fn ticket_ownership_and_admin_thread() {
    let s = state().await;
    let a = json!({"user_uuid_id":"a","access_level":3});
    let b = json!({"user_uuid_id":"b","access_level":3});
    let admin = json!({"user_uuid_id":"root","access_level":1});
    let dal::database::Database::Sqlite(pool) = &s.db else {
        unreachable!()
    };
    sqlx::raw_sql(&include_str!("../migrations/001_app_catalog.sql").replace("public.", ""))
        .execute(pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO defaultdb_app(id,name) VALUES('reports','Reports')")
        .execute(pool)
        .await
        .unwrap();
    assert!(
        domain::support::create(&s, &a, &json!({"source_app":"unknown","body":"Hello"}))
            .await
            .unwrap()
            .is_none()
    );
    let t = domain::support::create(&s, &a, &json!({"source_app":" Reports ","body":"Hello"}))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(t["source_app"], "reports");
    let id = t["id"].as_str().unwrap();
    assert!(domain::support::get(&s, id, &b).await.is_err());
    let m = domain::support::reply(&s, id, &admin, &json!({"body":"Reply"}))
        .await
        .unwrap();
    assert_eq!(m["sender"], "admin");
    assert_eq!(
        domain::support::get(&s, id, &a).await.unwrap()["messages"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(
        domain::support::mark(&s, id, None, &admin).await.unwrap()["count"],
        2
    );
}
#[tokio::test]
async fn docs_only_and_public_spec() {
    let s = state().await;
    assert_eq!(
        call(s.clone(), "GET", "/scalar", json!({}), &[]).await.0,
        404
    );
    let (status, v) = call(s, "GET", "/openapi.json", json!({}), &[]).await;
    assert_eq!(status, 200);
    assert!(v["paths"].as_object().unwrap().len() > 100);
}

#[test]
fn central_runtime_discovers_route_add_change_remove_without_service_openapi() {
    let workspace =
        std::env::temp_dir().join(format!("asodya-source-test-{}", uuid::Uuid::new_v4()));
    let repo = workspace.join("domain_api");
    std::fs::create_dir_all(&repo).unwrap();
    let source = repo.join("routes.py");
    let base = json!({"paths":{}});
    std::fs::write(
        &source,
        "r=APIRouter(prefix='/fixture')\n@r.get('/one')\nasync def one(): pass\n",
    )
    .unwrap();
    let one = domain::documentation::refresh(base, &workspace);
    assert!(one["paths"]["/apps/domain/v1/fixture/one"]["get"].is_object());
    std::fs::write(
        &source,
        "r=APIRouter(prefix='/fixture')\n@r.post('/two')\nasync def two(): pass\n",
    )
    .unwrap();
    let two = domain::documentation::refresh(one, &workspace);
    assert!(two["paths"]["/apps/domain/v1/fixture/one"].is_null());
    assert!(two["paths"]["/apps/domain/v1/fixture/two"]["post"].is_object());
    std::fs::write(&source,"r=APIRouter(prefix='/fixture')\n@r.post('/two')\nasync def two(): return {'changed':True}\n").unwrap();
    let changed = domain::documentation::refresh(two.clone(), &workspace);
    assert_eq!(
        changed["paths"]["/apps/domain/v1/fixture/two"]["post"]["x-source-outdated"],
        true
    );
    std::fs::write(&source, "r=APIRouter(prefix='/fixture')\n").unwrap();
    let removed = domain::documentation::refresh(two, &workspace);
    assert!(removed["paths"]["/apps/domain/v1/fixture/two"].is_null());
    std::fs::remove_dir_all(workspace).unwrap();
}

#[test]
fn central_runtime_keeps_verified_build_inventory_without_scanning_client_routes() {
    let workspace = std::env::temp_dir().join(format!(
        "asodya-verified-inventory-{}",
        uuid::Uuid::new_v4()
    ));
    let repo = workspace.join("cortex_api");
    let router = repo.join("src/presentation/chat_inputs.rs");
    let client = repo.join("src/domain/clients/provider.rs");
    std::fs::create_dir_all(router.parent().unwrap()).unwrap();
    std::fs::create_dir_all(client.parent().unwrap()).unwrap();
    std::fs::write(
        &router,
        "pub fn router() { Router::new().route(\"/chats\", post(create)); }\n",
    )
    .unwrap();
    std::fs::write(
        &client,
        "fn configured_client() { Router::new().route(\"/api/generate\", post(generate)); }\n#[cfg(test)] mod tests { fn fake_router() { Router::new().route(\"/jobs/{job}\", get(fake)); } }\n",
    )
    .unwrap();
    let snapshot = crate::dal::local::source_inventory::read(&repo, "rs").unwrap();
    let hash = snapshot.sha256;
    let path = "/apps/cortex/v1/chats";
    let mut base = json!({"paths":{}});
    base["paths"][path]["post"] = json!({
        "operationId":"verified_chat_create",
        "x-source":"cortex_api/src/presentation/chat_inputs.rs:1",
        "x-source-tree-sha256":hash.clone()
    });
    let refreshed = domain::documentation::refresh(base, &workspace);
    assert!(refreshed["paths"][path]["post"].is_object());
    assert_eq!(
        refreshed["paths"][path]["post"]["x-source-current-sha256"],
        hash
    );
    assert!(refreshed["paths"]["/apps/cortex/v1/api/generate"].is_null());
    assert!(refreshed["paths"]["/apps/cortex/v1/jobs/{job}"].is_null());
    std::fs::remove_dir_all(workspace).unwrap();
}

#[test]
fn central_runtime_ignores_gateway_owned_namespace_ops_for_reports_inventory() {
    let workspace = std::env::temp_dir().join(format!(
        "asodya-verified-reports-inventory-{}",
        uuid::Uuid::new_v4()
    ));
    let repo = workspace.join("reports");
    let router = repo.join("engine/src/presentation/api/server.rs");
    let client = repo.join("engine/src/domain/clients/provider.rs");
    std::fs::create_dir_all(router.parent().unwrap()).unwrap();
    std::fs::create_dir_all(client.parent().unwrap()).unwrap();
    std::fs::write(
        &router,
        "pub fn router() { Router::new().route(\"/projects/{project}/templates\", get(discover)); }\n",
    )
    .unwrap();
    std::fs::write(
        &client,
        "fn configured_client() { Router::new().route(\"/api/generate\", post(generate)); }\n#[cfg(test)] mod tests { fn fake_router() { Router::new().route(\"/jobs/{job}\", get(fake)); } }\n",
    )
    .unwrap();
    let snapshot = crate::dal::local::source_inventory::read(&repo, "rs").unwrap();
    let hash = snapshot.sha256;
    let producer_path = "/apps/reports/v1/projects/{project}/templates";
    let gateway_path = "/apps/reports/v1/logs/stream";
    let gateway_operation = json!({
        "operationId":"gateway_get__apps_reports_v1_logs_stream",
        "tags":["gateway"],
        "x-source":"api_for_apps/src/presentation/logs.rs",
        "summary":"Stream gateway logs",
        "responses":{"200":{"description":"Live gateway log stream"}}
    });
    let mut base = json!({"paths":{}});
    base["paths"][producer_path]["get"] = json!({
        "operationId":"reports_global_template_discovery",
        "tags":["reports"],
        "x-source":"reports/engine/src/presentation/api/server.rs:1",
        "x-source-tree-sha256":hash.clone(),
        "responses":{"200":{"description":"Current Reports template catalog"}}
    });
    base["paths"][gateway_path]["get"] = gateway_operation.clone();

    let refreshed = domain::documentation::refresh(base, &workspace);
    assert_eq!(
        refreshed["paths"][producer_path]["get"]["x-source-current-sha256"],
        hash
    );
    assert_eq!(refreshed["paths"][gateway_path]["get"], gateway_operation);
    assert!(refreshed["paths"]["/apps/reports/v1/api/generate"].is_null());
    assert!(refreshed["paths"]["/apps/reports/v1/jobs/{job}"].is_null());
    std::fs::remove_dir_all(workspace).unwrap();
}

#[test]
fn central_runtime_ignores_sibling_worktrees_under_grouping_directory() {
    let workspace =
        std::env::temp_dir().join(format!("asodya-grouping-dir-{}", uuid::Uuid::new_v4()));
    let real_router = workspace.join("reports/reports/engine/src/presentation/api/server.rs");
    let stale_router =
        workspace.join("reports/reports-ui-chart-options/engine/src/presentation/api/server.rs");
    std::fs::create_dir_all(real_router.parent().unwrap()).unwrap();
    std::fs::create_dir_all(stale_router.parent().unwrap()).unwrap();
    std::fs::write(
        &real_router,
        "pub fn router() { Router::new().route(\"/items/{id}\", get(item)); }\n",
    )
    .unwrap();
    std::fs::write(
        &stale_router,
        "pub fn router() { Router::new().route(\"/me/items/{id}\", get(old_item)); }\n",
    )
    .unwrap();

    let refreshed = domain::documentation::refresh(json!({"paths":{}}), &workspace);
    assert!(refreshed["paths"]["/apps/reports/v1/items/{id}"]["get"].is_object());
    assert!(refreshed["paths"]["/apps/reports/v1/me/items/{id}"].is_null());
    std::fs::remove_dir_all(workspace).unwrap();
}

#[test]
fn runtime_overrides_do_not_create_missing_paths_or_methods() {
    let workspace =
        std::env::temp_dir().join(format!("asodya-override-test-{}", uuid::Uuid::new_v4()));
    let assets = workspace.join("api_for_apps/src/presentation/assets");
    std::fs::create_dir_all(&assets).unwrap();
    let path = "/apps/cortex/v1/live";
    let missing = "/apps/cortex/v1/removed";
    let overrides = json!({
        format!("GET {path}"):{"summary":"Reviewed existing operation"},
        format!("POST {path}"):{"summary":"No registration for this method"},
        format!("DELETE {missing}"):{"summary":"Removed route"}
    });
    std::fs::write(
        assets.join("descriptions.json"),
        serde_json::to_vec(&overrides).unwrap(),
    )
    .unwrap();
    let base = json!({"paths":{path:{"get":{"summary":"Existing","responses":{"200":{"description":"OK"}}}}}});
    let refreshed = domain::documentation::refresh(base, &workspace);
    assert_eq!(
        refreshed["paths"][path]["get"]["summary"],
        "Reviewed existing operation"
    );
    assert!(refreshed["paths"][path].get("post").is_none());
    assert!(refreshed["paths"].get(missing).is_none());
    assert!(
        refreshed["paths"]
            .as_object()
            .unwrap()
            .values()
            .all(|methods| methods.as_object().unwrap().values().all(Value::is_object))
    );
    std::fs::remove_dir_all(workspace).unwrap();
}

#[tokio::test]
async fn method_and_typed_body_contracts() {
    let s = state().await;
    assert_eq!(
        call(s.clone(), "GET", "/user/sync/v1/log-in", json!({}), &[])
            .await
            .0,
        405
    );
    let (status, v) = call(
        s.clone(),
        "POST",
        "/user/sync/v1/password-recovery",
        json!({}),
        &[("content-type", "application/json")],
    )
    .await;
    assert_eq!(status, 422);
    assert_eq!(v["detail"][0]["type"], "missing");
    assert_eq!(v["detail"][0]["loc"], json!(["body", "email"]));
    assert_eq!(
        call(
            s,
            "POST",
            "/user/sync/v1/password-recovery",
            json!({"email":"u@example.test"}),
            &[("content-type", "text/plain")]
        )
        .await
        .0,
        422
    );
}

#[tokio::test]
async fn support_auth_precedes_body_validation() {
    let s = state().await;
    let (status, _) = call(
        s.clone(),
        "POST",
        "/apps/support/v1/tickets",
        json!({}),
        &[("content-type", "application/json")],
    )
    .await;
    assert_eq!(status, 403);
    s.cache
        .set(
            "exchange_auth_app:user",
            json!({"user_uuid_id":"u","access_level":3,"csrf_token":"c"}),
            60,
            false,
        )
        .await
        .unwrap();
    let (status, v) = call(
        s,
        "POST",
        "/apps/support/v1/tickets",
        json!({}),
        &[
            ("content-type", "application/json"),
            ("cookie", "sid=user; csrf=c"),
            ("x-csrf-token", "c"),
        ],
    )
    .await;
    assert_eq!(status, 422);
    assert!(v["detail"].is_array());
}

#[test]
fn runtime_settings_reject_missing_credentials() {
    let settings = core::settings::Settings {
        values: Arc::new(HashMap::new()),
        defaults: Arc::new(serde_json::from_str(include_str!("core/defaults.json")).unwrap()),
    };
    assert!(
        settings
            .validate_runtime()
            .unwrap_err()
            .to_string()
            .contains("API_KEY_SECRET")
    );
}

#[tokio::test]
async fn hello_only_selects_available_kjv_verses() {
    for _ in 0..1024 {
        let r = presentation::docs::hello();
        assert_eq!(r.status(), StatusCode::OK);
        let body: Value =
            serde_json::from_slice(&to_bytes(r.into_body(), 65536).await.unwrap()).unwrap();
        assert!(!body["data"].is_null());
    }
}

#[tokio::test]
async fn oauth_callback_accepts_rest_tokens_and_rejects_missing_sessions() {
    use axum::routing::{get, post};
    let provider = axum::Router::new()
        .route("/auth/v1/token", post(|axum::Json(body): axum::Json<Value>| async move {
            axum::Json(match body["auth_code"].as_str().unwrap() {
                "root" => json!({"access_token":"root-access", "token_type":"bearer"}),
                "nested" => json!({"session":{"access_token":"nested-access"}}),
                "empty" => json!({"access_token":"   "}),
                _ => json!({}),
            })
        }))
        .route("/auth/v1/user", get(|h: axum::http::HeaderMap| async move {
            assert!(matches!(h.get("authorization").unwrap().to_str().unwrap(), "Bearer root-access" | "Bearer nested-access"));
            axum::Json(json!({"id":"provider-fixture", "email":"oauth@example.test", "user_metadata":{}}))
        }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let task = tokio::spawn(async move { axum::serve(listener, provider).await.unwrap() });
    let mut s = state().await;
    let mut values = (*s.settings.values).clone();
    values.insert("SUPABASE_URL".into(), format!("http://{address}"));
    values.insert("SUPABASE_SECRET_KEY".into(), "fixture".into());
    s.settings.values = Arc::new(values);
    for (code, expected) in [
        ("root", 200),
        ("nested", 200),
        ("empty", 400),
        ("missing", 400),
    ] {
        let key = format!("{}:{code}", s.settings.get("OAUTH_STATE_PREFIX"));
        s.cache
            .set(
                &key,
                json!({"app":"reports","code_verifier":"fixture-verifier"}),
                60,
                false,
            )
            .await
            .unwrap();
        let body = json!({"code":code,"state":code});
        let (status, response) = call(
            s.clone(),
            "POST",
            "/user/sync/v1/oauth/callback",
            body.clone(),
            &[],
        )
        .await;
        assert_eq!(status.as_u16(), expected, "{code}: {response}");
        if expected == 200 {
            let artifact = response["data"].as_str().unwrap();
            let payload = fernet::Fernet::new(&s.settings.get("FERNET_KEY_SECRET"))
                .unwrap()
                .decrypt(artifact)
                .unwrap();
            let payload: Value = serde_json::from_slice(&payload).unwrap();
            assert_eq!(payload["app"], "reports");
            assert_eq!(
                call(s.clone(), "POST", "/user/sync/v1/oauth/callback", body, &[])
                    .await
                    .0,
                400
            );
        }
    }
    task.abort();
}

#[tokio::test]
async fn oauth_round_trip_preserves_state_when_provider_returns_only_code() {
    use axum::{
        extract::Query,
        response::Redirect,
        routing::{get, post},
    };
    use std::sync::{
        Mutex,
        atomic::{AtomicUsize, Ordering},
    };

    let challenge = Arc::new(Mutex::new(String::new()));
    let token_calls = Arc::new(AtomicUsize::new(0));
    let authorize_challenge = challenge.clone();
    let token_challenge = challenge.clone();
    let observed_calls = token_calls.clone();
    // Supabase owns its provider-facing state. Its PKCE callback preserves the
    // redirect_to query and appends only the authorization code.
    let provider = axum::Router::new()
        .route("/auth/v1/authorize", get(move |Query(q): Query<HashMap<String, String>>| {
            let challenge = authorize_challenge.clone();
            async move {
                *challenge.lock().unwrap() = q["code_challenge"].clone();
                assert_eq!(q["code_challenge_method"], "s256");
                let mut callback = url::Url::parse(&q["redirect_to"]).unwrap();
                callback.query_pairs_mut().append_pair("code", "provider-code");
                Redirect::temporary(callback.as_str())
            }
        }))
        .route("/auth/v1/token", post(move |axum::Json(body): axum::Json<Value>| {
            let challenge = token_challenge.clone();
            let calls = observed_calls.clone();
            async move {
                calls.fetch_add(1, Ordering::SeqCst);
                assert_eq!(body["auth_code"], "provider-code");
                assert_eq!(domain::auth::pkce(body["code_verifier"].as_str().unwrap()), *challenge.lock().unwrap());
                axum::Json(json!({"access_token":"oauth-roundtrip-access"}))
            }
        }))
        .route("/auth/v1/user", get(|| async {
            axum::Json(json!({"id":"oauth-roundtrip-user","email":"roundtrip@example.test","user_metadata":{}}))
        }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let task = tokio::spawn(async move { axum::serve(listener, provider).await.unwrap() });
    let mut s = state().await;
    let mut values = (*s.settings.values).clone();
    values.insert("SUPABASE_URL".into(), format!("http://{address}"));
    values.insert("SUPABASE_SECRET_KEY".into(), "fixture".into());
    values.insert("ENVIRONMENT".into(), "production".into());
    values.insert(
        "AUTH_APP_PROD_URL".into(),
        "https://auth.example.test".into(),
    );
    s.settings.values = Arc::new(values);
    let (status, started) = call(
        s.clone(),
        "POST",
        "/user/sync/v1/oauth/start",
        json!({"provider":"google","app":"reports","intent":"login"}),
        &[],
    )
    .await;
    assert_eq!(status, 200, "{started}");
    // The contract check accepts `app_id` alone, as the handler does.
    let (status, named) = call(
        s.clone(),
        "POST",
        "/user/sync/v1/oauth/start",
        json!({"provider":"google","app_id":"reports","intent":"login"}),
        &[],
    )
    .await;
    assert_eq!(status, 200, "{named}");
    let authorize = started["data"]["authorization_url"].as_str().unwrap();
    let provider_client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .unwrap();
    let redirected = provider_client.get(authorize).send().await.unwrap();
    assert_eq!(redirected.status(), 307);
    let callback = url::Url::parse(redirected.headers()["location"].to_str().unwrap()).unwrap();
    assert_eq!(
        callback.origin().ascii_serialization(),
        "https://auth.example.test"
    );
    assert_eq!(callback.path(), "/callback");
    let params: HashMap<String, String> = callback.query_pairs().into_owned().collect();
    let body = json!({"code":params.get("code"), "state":params.get("state")});
    let (status, completed) = call(
        s.clone(),
        "POST",
        "/user/sync/v1/oauth/callback",
        body.clone(),
        &[],
    )
    .await;
    assert_eq!(
        status, 200,
        "Provider-returned callback must be exchangeable: {completed}"
    );
    let artifact = completed["data"].as_str().unwrap();
    let decrypted = fernet::Fernet::new(&s.settings.get("FERNET_KEY_SECRET"))
        .unwrap()
        .decrypt(artifact)
        .unwrap();
    let payload: Value = serde_json::from_slice(&decrypted).unwrap();
    assert_eq!(payload["app"], "reports");
    assert_eq!(
        call(s, "POST", "/user/sync/v1/oauth/callback", body, &[])
            .await
            .0,
        400
    );
    assert_eq!(token_calls.load(Ordering::SeqCst), 1);
    task.abort();
}

#[tokio::test]
async fn oauth_start_keeps_app_state_in_configured_callback_for_each_provider() {
    for (environment, origin) in [
        ("production", "https://auth.example.test"),
        ("development", "http://127.0.0.1:8100"),
    ] {
        for (requested, expected) in [
            ("google", "google"),
            ("github", "github"),
            ("microsoft", "azure"),
            ("azure", "azure"),
        ] {
            let mut s = state().await;
            let mut values = (*s.settings.values).clone();
            values.insert("ENVIRONMENT".into(), environment.into());
            values.insert("AUTH_APP_PROD_URL".into(), origin.into());
            values.insert("AUTH_APP_LOCAL_URL".into(), origin.into());
            values.insert("SUPABASE_URL".into(), "http://127.0.0.1:1".into());
            s.settings.values = Arc::new(values);
            let (status, body) = call(
                s.clone(),
                "POST",
                "/user/sync/v1/oauth/start",
                json!({"provider":requested,"app":"reports"}),
                &[],
            )
            .await;
            assert_eq!(status, 200, "{environment}/{requested}: {body}");
            let authorization =
                url::Url::parse(body["data"]["authorization_url"].as_str().unwrap()).unwrap();
            let outer: HashMap<String, String> = authorization.query_pairs().into_owned().collect();
            assert_eq!(outer["provider"], expected);
            assert!(
                !outer.contains_key("flow_type"),
                "PKCE uses code_challenge without leaking flow_type"
            );
            if expected == "google" {
                assert_eq!(
                    outer.get("prompt").map(String::as_str),
                    Some("select_account")
                );
            }
            assert!(
                !outer.contains_key("state"),
                "Provider-facing state belongs to Supabase"
            );
            let callback = url::Url::parse(&outer["redirect_to"]).unwrap();
            assert_eq!(callback.origin().ascii_serialization(), origin);
            assert_eq!(callback.path(), "/callback");
            let inner: Vec<_> = callback.query_pairs().into_owned().collect();
            assert_eq!(inner.len(), 1);
            assert_eq!(inner[0].0, "state");
            let saved = s
                .cache
                .get(&format!("oauth_state:{}", inner[0].1), false)
                .await
                .unwrap()
                .unwrap();
            assert_eq!(saved["app"], "reports");
            assert_eq!(
                domain::auth::pkce(saved["code_verifier"].as_str().unwrap()),
                outer["code_challenge"]
            );
            assert!(
                !body["data"]["authorization_url"]
                    .as_str()
                    .unwrap()
                    .contains(saved["code_verifier"].as_str().unwrap())
            );
        }
    }
}

#[tokio::test]
async fn oauth_start_strips_leaked_supabase_params_from_google_redirect() {
    use axum::{extract::Query, response::Redirect, routing::get};
    use std::sync::Mutex;

    let observed_query = Arc::new(Mutex::new(HashMap::<String, String>::new()));
    let capture = observed_query.clone();
    let provider = axum::Router::new().route(
        "/auth/v1/authorize",
        get(move |Query(q): Query<HashMap<String, String>>| {
            let capture = capture.clone();
            async move {
                *capture.lock().unwrap() = q.clone();
                let mut google =
                    url::Url::parse("https://accounts.google.com/o/oauth2/v2/auth").unwrap();
                google
                    .query_pairs_mut()
                    .append_pair("client_id", "google-client-id")
                    .append_pair("flow_type", "pkce")
                    .append_pair(
                        "redirect_to",
                        q.get("redirect_to").map(String::as_str).unwrap_or(""),
                    )
                    .append_pair(
                        "redirect_uri",
                        "https://example.supabase.co/auth/v1/callback",
                    )
                    .append_pair("response_type", "code")
                    .append_pair("scope", "email profile")
                    .append_pair("state", "supabase-flow-uuid");
                Redirect::to(google.as_str())
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let task = tokio::spawn(async move { axum::serve(listener, provider).await.unwrap() });

    let mut s = state().await;
    let mut values = (*s.settings.values).clone();
    values.insert("SUPABASE_URL".into(), format!("http://{address}"));
    values.insert("ENVIRONMENT".into(), "production".into());
    values.insert(
        "AUTH_APP_PROD_URL".into(),
        "https://auth.example.test".into(),
    );
    s.settings.values = Arc::new(values);

    let (status, body) = call(
        s.clone(),
        "POST",
        "/user/sync/v1/oauth/start",
        json!({"provider":"google","app":"annotations","intent":"login"}),
        &[],
    )
    .await;
    assert_eq!(status, 200, "{body}");

    let sent = observed_query.lock().unwrap().clone();
    assert_eq!(sent.get("provider").map(String::as_str), Some("google"));
    assert_eq!(
        sent.get("prompt").map(String::as_str),
        Some("select_account")
    );
    assert!(!sent.contains_key("flow_type"));
    let redirect_to = url::Url::parse(&sent["redirect_to"]).unwrap();
    let inner_state = redirect_to
        .query_pairs()
        .find(|(k, _)| k == "state")
        .map(|(_, v)| v.into_owned())
        .unwrap();
    assert!(
        s.cache
            .get(&format!("oauth_state:{inner_state}"), false)
            .await
            .unwrap()
            .is_some()
    );

    let final_url = url::Url::parse(body["data"]["authorization_url"].as_str().unwrap()).unwrap();
    assert_eq!(final_url.scheme(), "https");
    assert_eq!(final_url.host_str(), Some("accounts.google.com"));
    assert_eq!(final_url.path(), "/o/oauth2/v2/auth");
    let params: HashMap<String, String> = final_url.query_pairs().into_owned().collect();
    assert!(!params.contains_key("redirect_to"));
    assert!(!params.contains_key("flow_type"));
    assert_eq!(
        params.get("prompt").map(String::as_str),
        Some("select_account")
    );
    assert_eq!(
        params.get("client_id").map(String::as_str),
        Some("google-client-id")
    );
    assert_eq!(
        params.get("redirect_uri").map(String::as_str),
        Some("https://example.supabase.co/auth/v1/callback")
    );
    assert_eq!(
        params.get("state").map(String::as_str),
        Some("supabase-flow-uuid")
    );
    task.abort();
}

#[tokio::test]
async fn oauth_callback_rejects_missing_unknown_and_expired_state_before_exchange() {
    let s = state().await;
    s.cache
        .set(
            "oauth_state:expired-fixture",
            json!({"app":"reports","code_verifier":"fixture"}),
            0,
            false,
        )
        .await
        .unwrap();
    for (body, message) in [
        (
            json!({"code":"fixture-code"}),
            "OAuth callback is missing code or state.",
        ),
        (
            json!({"state":"unknown-fixture"}),
            "OAuth callback is missing code or state.",
        ),
        (
            json!({"code":"fixture-code","state":"unknown-fixture"}),
            "OAuth state is missing or expired.",
        ),
        (
            json!({"code":"fixture-code","state":"expired-fixture"}),
            "OAuth state is missing or expired.",
        ),
    ] {
        let (status, response) =
            call(s.clone(), "POST", "/user/sync/v1/oauth/callback", body, &[]).await;
        assert_eq!(status, 400);
        assert_eq!(response["message"], message);
    }
}

#[tokio::test]
async fn documentation_assets_support_gzip_and_identity() {
    let h = axum::http::HeaderMap::new();
    let raw = presentation::docs::asset("/docs/assets/scalar-1.76.0.js", &h);
    assert_eq!(raw.status(), StatusCode::OK);
    assert!(!raw.headers().contains_key("content-encoding"));
    let raw = to_bytes(raw.into_body(), 8 * 1024 * 1024).await.unwrap();
    let mut h = h;
    h.insert("accept-encoding", "br, gzip".parse().unwrap());
    let compressed = presentation::docs::asset("/docs/assets/scalar-1.76.0.js", &h);
    assert_eq!(compressed.headers()["content-encoding"], "gzip");
    let compressed = to_bytes(compressed.into_body(), 8 * 1024 * 1024)
        .await
        .unwrap();
    use std::io::Read;
    let mut decoded = Vec::new();
    flate2::read::GzDecoder::new(compressed.as_ref())
        .read_to_end(&mut decoded)
        .unwrap();
    assert_eq!(raw.as_ref(), decoded);
    h.insert("accept-encoding", "gzip;q=0".parse().unwrap());
    assert!(
        !presentation::docs::asset("/docs/assets/scalar-1.76.0.js", &h)
            .headers()
            .contains_key("content-encoding")
    );
}

#[test]
fn packaged_oauth_spec_matches_gateway_release_and_runtime_description() {
    let spec: Value =
        serde_json::from_str(include_str!("presentation/assets/openapi.json")).unwrap();
    let descriptions: Value =
        serde_json::from_str(include_str!("presentation/assets/descriptions.json")).unwrap();
    assert_eq!(spec["info"]["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(
        spec["paths"]["/user/sync/v1/oauth/start"]["post"]["description"],
        descriptions["POST /user/sync/v1/oauth/start"]["description"]
    );
}

#[test]
fn annotations_app_distribution_routes_are_public_read_only() {
    let defaults: Value = serde_json::from_str(include_str!("core/defaults.json")).unwrap();
    let settings = core::settings::Settings {
        values: Arc::new(HashMap::new()),
        defaults: Arc::new(defaults),
    };
    for (method, path) in [
        ("GET", "/downloads/android"),
        ("GET", "/downloads/android/apk"),
        ("HEAD", "/downloads/android/apk"),
        ("GET", "/downloads/linux-x64"),
        ("GET", "/downloads/linux-x64/tar.gz"),
        ("HEAD", "/downloads/linux-x64/tar.gz"),
    ] {
        assert!(settings.matches("PUBLIC_PROXY_ROUTES", "annotations", method, path));
        assert!(!settings.matches("FORCE_AUTH_PROXY_ROUTES", "annotations", method, path));
    }
    for (method, path) in [
        ("HEAD", "/downloads/android"),
        ("POST", "/downloads/android/apk"),
        ("POST", "/downloads/linux-x64/tar.gz"),
    ] {
        assert!(!settings.matches("PUBLIC_PROXY_ROUTES", "annotations", method, path));
    }
}

#[tokio::test]
async fn annotations_boundary_forwards_public_requests_and_rejects_non_admin_writes() {
    use axum::{Router, extract::Request as Incoming, routing::any};
    let upstream = Router::new().fallback(any(|request: Incoming| async move {
        let ip = request
            .headers()
            .get("x-forwarded-for")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_string();
        let level = request
            .headers()
            .get("x-access-level")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_string();
        let path = request.uri().to_string();
        let bytes = to_bytes(request.into_body(), 51_000_000).await.unwrap();
        axum::Json(json!({"ip":ip,"level":level,"path":path,"bytes":bytes.len()}))
    }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let task = tokio::spawn(async move {
        axum::serve(listener, upstream).await.unwrap();
    });
    let mut s = state().await;
    Arc::make_mut(&mut s.settings.values)
        .insert("ANNOTATIONS_UPSTREAM".into(), format!("http://{address}"));
    // Environment policy tables from older deployments cannot override this boundary.
    Arc::make_mut(&mut s.settings.values).insert("PUBLIC_PROXY_ROUTES".into(), "{}".into());
    let (_, v) = call(
        s.clone(),
        "GET",
        "/apps/annotations/v1/public/notes?lang=th",
        json!({}),
        &[("cf-connecting-ip", "203.0.113.8"), ("x-access-level", "1")],
    )
    .await;
    assert_eq!(v["path"], "/public/notes?lang=th");
    assert_eq!(v["ip"], "203.0.113.8");
    assert_eq!(v["level"], "");
    // MVP routes are removed at v2 cutover.
    assert_eq!(
        call(
            s.clone(),
            "GET",
            "/apps/annotations/v1/posts",
            json!({}),
            &[]
        )
        .await
        .0,
        404
    );
    assert_eq!(
        call(
            s.clone(),
            "PUT",
            "/apps/annotations/v1/admin/posts/a",
            json!({}),
            &[("authorization", "test-admin")]
        )
        .await
        .0,
        404
    );
    assert_eq!(
        call(
            s.clone(),
            "GET",
            "/apps/annotations/v1/admin/images/a",
            json!({}),
            &[("authorization", "test-admin")]
        )
        .await
        .0,
        404
    );
    assert_eq!(
        call(
            s.clone(),
            "PUT",
            "/apps/annotations/v1/admin/notes/a",
            json!({}),
            &[]
        )
        .await
        .0,
        403
    );
    s.cache
        .set(
            "exchange_auth_app:ordinary",
            json!({"access_level":3,"csrf_token":"c"}),
            60,
            false,
        )
        .await
        .unwrap();
    assert_eq!(
        call(
            s.clone(),
            "PUT",
            "/apps/annotations/v1/admin/notes/a",
            json!({}),
            &[("cookie", "sid=ordinary; csrf=c"), ("x-csrf-token", "c")]
        )
        .await
        .0,
        403
    );
    let (status, admin) = call(
        s.clone(),
        "PUT",
        "/apps/annotations/v1/admin/notes/a",
        json!({}),
        &[("authorization", "test-admin")],
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(admin["level"], "1");
    assert_eq!(
        call(
            s.clone(),
            "POST",
            "/apps/annotations/v1/instant/phone/items",
            json!({"text":"hello"}),
            &[]
        )
        .await
        .0,
        200
    );
    assert_eq!(
        call(
            s,
            "PUT",
            "/apps/annotations/v1/instant/phone/files/f1/content",
            json!({}),
            &[("content-length", "51000000")]
        )
        .await
        .0,
        413
    );
    task.abort();
}

#[tokio::test]
async fn annotations_v2_session_streaming_range_and_feedback_limits() {
    use axum::{Router, body::Body, extract::Request as Incoming, http::Response, routing::any};
    let upstream = Router::new().fallback(any(|request: Incoming| async move {
        let path = request.uri().to_string();
        if path.ends_with("/content") && request.method() == "GET" {
            let range = request
                .headers()
                .get("range")
                .and_then(|v| v.to_str().ok())
                .unwrap_or("")
                .to_string();
            return Response::builder()
                .status(206)
                .header("content-range", format!("bytes 0-3/10 ({range})"))
                .header("accept-ranges", "bytes")
                .header("content-length", "4")
                .header("etag", "\"m1\"")
                .body(Body::from("abcd"))
                .unwrap();
        }
        if path.contains("/events") {
            return Response::builder()
                .status(200)
                .header("content-type", "text/event-stream")
                .body(Body::from("id: 2\ndata: ok\n\n"))
                .unwrap();
        }
        let uuid = request
            .headers()
            .get("x-uuid")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_string();
        let display = request
            .headers()
            .get("x-display-name")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_string();
        let bytes = to_bytes(request.into_body(), 10_000_000).await.unwrap();
        Response::builder()
            .status(200)
            .header("content-type", "application/json")
            .body(Body::from(
                json!({"uuid":uuid,"display":display,"path":path,"bytes":bytes.len()}).to_string(),
            ))
            .unwrap()
    }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let task = tokio::spawn(async move {
        axum::serve(listener, upstream).await.unwrap();
    });
    let mut s = state().await;
    Arc::make_mut(&mut s.settings.values)
        .insert("ANNOTATIONS_UPSTREAM".into(), format!("http://{address}"));

    // Anonymous and admin-key-without-user calls to session routes fail with 401.
    for path in [
        "/apps/annotations/v1/notes",
        "/apps/annotations/v1/models",
        "/apps/annotations/v1/models/v1",
    ] {
        assert_eq!(call(s.clone(), "GET", path, json!({}), &[]).await.0, 401);
        assert_eq!(
            call(
                s.clone(),
                "GET",
                path,
                json!({}),
                &[("authorization", "test-admin")]
            )
            .await
            .0,
            401
        );
    }

    s.cache
        .set(
            "exchange_auth_app:sess1",
            json!({
                "access_level": 3,
                "user_id": 42,
                "user_uuid_id": "uuid-42",
                "csrf_token": "c1"
            }),
            60,
            false,
        )
        .await
        .unwrap();
    s.db.insert(
        "defaultdb_user",
        &json!({"id":42,"uuid_id":"uuid-42","first_name":"Ana","last_name":"Silva"}),
    )
    .await
    .unwrap();

    // Session route forwards x-uuid and x-display-name, stripping spoofed headers.
    let (status, body) = call(
        s.clone(),
        "GET",
        "/apps/annotations/v1/notes",
        json!({}),
        &[
            ("cookie", "sid=sess1"),
            ("x-uuid", "spoofed"),
            ("x-display-name", "Spoofed"),
        ],
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(body["uuid"], "uuid-42");
    assert_eq!(body["display"], "Ana%20Silva");

    // Large binary PUT (> 2 MB) streams through /files/{id}/content.
    let app = crate::presentation::router(s.clone());
    let mut big_req = Request::builder()
        .method("PUT")
        .uri("/apps/annotations/v1/files/f1/content")
        .header("cookie", "sid=sess1; csrf=c1")
        .header("x-csrf-token", "c1")
        .body(Body::from(vec![b'x'; 2_500_000]))
        .unwrap();
    big_req
        .extensions_mut()
        .insert(ConnectInfo(std::net::SocketAddr::from(([127, 0, 0, 1], 1))));
    let big_res = app.clone().oneshot(big_req).await.unwrap();
    assert_eq!(big_res.status(), 200);
    let big_json: Value =
        serde_json::from_slice(&to_bytes(big_res.into_body(), 1024 * 1024).await.unwrap()).unwrap();
    assert_eq!(big_json["bytes"], 2_500_000);

    for (length, expected) in [(2_500_000usize, 200), (20_000_001, 413)] {
        let mut request = Request::post("/apps/annotations/v1/transcriptions/voice")
            .header("cookie", "sid=sess1; csrf=c1")
            .header("x-csrf-token", "c1")
            .header("x-uuid", "spoofed")
            .header("content-type", "audio/wav")
            .header("content-length", length)
            .body(if expected == 200 {
                Body::from(vec![0u8; length])
            } else {
                Body::empty()
            })
            .unwrap();
        request
            .extensions_mut()
            .insert(ConnectInfo(std::net::SocketAddr::from(([127, 0, 0, 1], 1))));
        let response = app.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), expected);
        if expected == 200 {
            let value: Value =
                serde_json::from_slice(&to_bytes(response.into_body(), 1024).await.unwrap())
                    .unwrap();
            assert_eq!(value["uuid"], "uuid-42");
            assert_eq!(value["bytes"], length);
        }
    }

    // Model download passes Range and preserves 206 + Content-Range/Accept-Ranges/Content-Length/ETag.
    let mut dl_req = Request::builder()
        .method("GET")
        .uri("/apps/annotations/v1/model_downloads/dl-1/content")
        .header("cookie", "sid=sess1")
        .header("range", "bytes=0-3")
        .body(Body::empty())
        .unwrap();
    dl_req
        .extensions_mut()
        .insert(ConnectInfo(std::net::SocketAddr::from(([127, 0, 0, 1], 1))));
    let dl_res = app.clone().oneshot(dl_req).await.unwrap();
    assert_eq!(dl_res.status(), 206);
    assert_eq!(
        dl_res.headers().get("content-range").unwrap(),
        "bytes 0-3/10 (bytes=0-3)"
    );
    assert_eq!(dl_res.headers().get("accept-ranges").unwrap(), "bytes");
    assert_eq!(dl_res.headers().get("etag").unwrap(), "\"m1\"");

    // SSE routes set x-accel-buffering: no.
    let mut sse_req = Request::builder()
        .method("GET")
        .uri("/apps/annotations/v1/transcriptions/r1/events?after=1")
        .header("cookie", "sid=sess1")
        .body(Body::empty())
        .unwrap();
    sse_req
        .extensions_mut()
        .insert(ConnectInfo(std::net::SocketAddr::from(([127, 0, 0, 1], 1))));
    let sse_res = app.clone().oneshot(sse_req).await.unwrap();
    assert_eq!(sse_res.status(), 200);
    assert_eq!(sse_res.headers().get("x-accel-buffering").unwrap(), "no");

    // Feedback route enforces per-account rate limit (429 after 30 calls).
    for i in 0..31 {
        let (st, _) = call(
            s.clone(),
            "POST",
            "/apps/annotations/v1/transcriptions/r1/feedback",
            json!({"events":[]}),
            &[("cookie", "sid=sess1; csrf=c1"), ("x-csrf-token", "c1")],
        )
        .await;
        if i < 30 {
            assert_eq!(st, 200);
        } else {
            assert_eq!(st, 429);
        }
    }
    task.abort();
}
#[tokio::test]
async fn user_list_requires_an_administrator() {
    let s = state().await;
    for (sid, level) in [("user", 3), ("admin", 1)] {
        s.cache
            .set(
                &format!("exchange_auth_app:{sid}"),
                json!({"user_uuid_id":sid,"access_level":level,"csrf_token":"c"}),
                60,
                false,
            )
            .await
            .unwrap();
    }
    let list = |sid: &'static str| {
        let s = s.clone();
        async move {
            call(
                s,
                "GET",
                "/user/info/v1/all",
                json!({}),
                &[("cookie", &format!("sid={sid}"))],
            )
            .await
            .0
        }
    };
    assert_eq!(list("user").await, 403);
    assert_eq!(list("admin").await, 200);
    assert_eq!(
        call(s.clone(), "GET", "/user/info/v1/all", json!({}), &[])
            .await
            .0,
        403
    );
}
#[tokio::test]
async fn proxied_backends_never_receive_client_credentials() {
    use axum::{Router, extract::Request as Incoming, routing::any};
    let upstream = Router::new().fallback(any(|request: Incoming| async move {
        let h = request.headers();
        axum::Json(json!({
            "authorization": h.contains_key("authorization"),
            "cookie": h.contains_key("cookie"),
            "forwarded": h.contains_key("x-forwarded-for"),
        }))
    }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let task = tokio::spawn(async move {
        axum::serve(listener, upstream).await.unwrap();
    });
    let mut s = state().await;
    Arc::make_mut(&mut s.settings.values)
        .insert("DOMAIN_UPSTREAM".into(), format!("http://{address}"));
    let (status, v) = call(
        s,
        "GET",
        "/apps/domain/v1/projects",
        json!({}),
        &[("authorization", "test-admin"), ("cookie", "sid=anything")],
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(
        v,
        json!({"authorization":false,"cookie":false,"forwarded":true})
    );
    task.abort();
}
#[test]
fn secret_comparison_is_exact() {
    use domain::auth::same_secret;
    assert!(same_secret("test-admin", "test-admin"));
    assert!(!same_secret("test-admin", "test-admiN"));
    assert!(!same_secret("test-admin", "test-admin "));
    assert!(!same_secret("", "test-admin"));
}

#[tokio::test]
async fn reports_public_parent_never_opens_protected_children() {
    use axum::{Router, extract::Request as Incoming, routing::any};
    let upstream = Router::new().fallback(any(|request: Incoming| async move {
        axum::Json(json!({"path": request.uri().to_string()}))
    }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let task = tokio::spawn(async move {
        axum::serve(listener, upstream).await.unwrap();
    });
    let mut s = state().await;
    Arc::make_mut(&mut s.settings.values)
        .insert("REPORTS_UPSTREAM".into(), format!("http://{address}"));
    // Guest routes under the public "/projects/*" rule reach the engine.
    for path in [
        "/catalog",
        "/projects/cortex",
        "/projects/cortex/theme",
        "/projects/cortex/reports",
        "/projects/cortex/showcase/model-usage",
        "/projects/cortex/showcase/model-usage/cards/tokens",
        "/projects/cortex/showcase/model-usage/cards/tokens/embed",
    ] {
        let (status, v) = call(
            s.clone(),
            "GET",
            &format!("/apps/reports/v1{path}"),
            json!({}),
            &[],
        )
        .await;
        assert_eq!(status, 200, "{path} is public");
        assert_eq!(v["path"], path);
    }
    // Carved-out children of the public parent need a session, also with faked identity headers.
    for path in [
        "/projects/cortex/reports/model-usage",
        "/projects/cortex/reports/model-usage/cards/tokens",
        "/projects/cortex/reports/model-usage/datasets/tokens",
        "/projects/cortex/datasets/tokens",
        "/me",
        "/admin/projects/cortex/grants",
    ] {
        let (status, v) = call(
            s.clone(),
            "GET",
            &format!("/apps/reports/v1{path}"),
            json!({}),
            &[
                ("x-access-level", "1"),
                ("x-uuid", "fake"),
                ("x-project-admin", "true"),
            ],
        )
        .await;
        assert_eq!(status, 403, "{path} needs a session");
        assert!(v.get("path").is_none(), "{path} never reaches the engine");
    }
    // Admin writes need the administrator rule.
    for (method, path) in [
        ("PUT", "/projects/cortex/admin/project"),
        ("POST", "/projects/cortex/admin/ingest/telemetry_event"),
        ("DELETE", "/admin/fixtures/sample-v1-cortex"),
    ] {
        let (status, _) = call(
            s.clone(),
            method,
            &format!("/apps/reports/v1{path}"),
            json!({}),
            &[],
        )
        .await;
        assert_eq!(status, 403, "{method} {path} is admin only");
    }
    task.abort();
}

async fn log_state() -> domain::State {
    let s = state().await;
    if let dal::database::Database::Sqlite(pool) = &s.db {
        sqlx::query("PRAGMA foreign_keys=ON")
            .execute(pool)
            .await
            .unwrap();
        let catalog = include_str!("../migrations/001_app_catalog.sql")
            .replace("public.defaultdb_app", "defaultdb_app");
        let logs = include_str!("../migrations/002_app_logs.sql")
            .replace("public.defaultdb_app", "defaultdb_app")
            .replace("BIGSERIAL PRIMARY KEY", "INTEGER PRIMARY KEY AUTOINCREMENT");
        sqlx::raw_sql(&format!("{catalog}\n{logs}"))
            .execute(pool)
            .await
            .unwrap();
    }
    s.db.sync_log_apps(&dal::remote::log_source::registered_apps())
        .await
        .unwrap();
    s
}
#[tokio::test]
async fn app_log_recording_is_admin_only_single_app_and_stop_preserves_streaming() {
    let s = log_state().await;
    for path in [
        "/apps/reports/v1/logs/stream",
        "/apps/annotations/v1/logs/stream",
        "/apps/api/v1/logs",
        "/apps/api/v1/logs/recordings",
    ] {
        assert_eq!(
            call(s.clone(), "GET", path, json!({}), &[]).await.0,
            403,
            "{path}"
        );
    }
    s.cache
        .set(
            "exchange_auth_app:regular",
            json!({"access_level":3,"csrf_token":"c"}),
            60,
            false,
        )
        .await
        .unwrap();
    assert_eq!(
        call(
            s.clone(),
            "POST",
            "/apps/api/v1/logs/recordings",
            json!({"app_id":"api_for_apps"}),
            &[("cookie", "sid=regular; csrf=c"), ("x-csrf-token", "c")]
        )
        .await
        .0,
        403
    );
    let admin = &[("authorization", "test-admin")][..];
    assert_eq!(
        call(
            s.clone(),
            "POST",
            "/apps/api/v1/logs/recordings",
            json!({"app_id":"not-registered"}),
            admin
        )
        .await
        .0,
        404
    );
    assert_eq!(
        call(
            s.clone(),
            "POST",
            "/apps/api/v1/logs/recordings",
            json!({"app_id":"api_for_apps"}),
            admin
        )
        .await
        .0,
        200
    );
    let mut live = s.logs.subscribe();
    assert_eq!(
        call(
            s.clone(),
            "POST",
            "/apps/api/v1/logs/recordings",
            json!({"app_id":"reports"}),
            admin
        )
        .await
        .0,
        409
    );
    s.logs
        .send("2026-10-27T00:00:00Z WARNING api_for_apps tests saved line".into())
        .unwrap();
    for _ in 0..30 {
        if !s
            .db
            .saved_logs(&Default::default())
            .await
            .unwrap()
            .is_empty()
        {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(5)).await;
    }
    let rows = s.db.saved_logs(&Default::default()).await.unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].level, "WARNING");
    assert_eq!(
        call(
            s.clone(),
            "DELETE",
            "/apps/api/v1/logs/recordings/api_for_apps",
            json!({}),
            admin
        )
        .await
        .0,
        200
    );
    s.logs.send("stream continues after stop".into()).unwrap();
    assert!(live.recv().await.unwrap().contains("saved line"));
    assert!(live.recv().await.unwrap().contains("continues"));
    assert_eq!(s.recordings.list()["recordings"], json!([]));
}
#[tokio::test]
async fn recordings_auto_stop_at_the_fixed_30_minute_deadline() {
    let s = log_state().await;
    // Startup queries SQLite on a worker thread. With paused time, Tokio can
    // auto-advance the pool timeout before that real worker answers.
    s.recordings.start(s.clone(), "api_for_apps").await.unwrap();
    tokio::time::pause();
    tokio::task::yield_now().await;
    tokio::time::advance(std::time::Duration::from_secs(
        core::logs::RECORDING_MAX_SECONDS - 1,
    ))
    .await;
    assert_eq!(
        s.recordings.list()["recordings"].as_array().unwrap().len(),
        1
    );
    // Tokio timers round to millisecond ticks. Cross that tick after the exact deadline.
    tokio::time::advance(std::time::Duration::from_millis(1001)).await;
    for _ in 0..5 {
        tokio::task::yield_now().await;
    }
    assert_eq!(s.recordings.list()["recordings"], json!([]));
}
#[tokio::test]
async fn saved_log_retention_removes_only_rows_older_than_15_days() {
    let s = log_state().await;
    let now = chrono::Utc::now();
    let cutoff = now - chrono::Duration::days(core::logs::SAVED_LOG_RETENTION_DAYS);
    s.db.insert_log(
        "reports",
        "INFO",
        "expired",
        cutoff - chrono::Duration::seconds(1),
    )
    .await
    .unwrap();
    s.db.insert_log("reports", "INFO", "boundary", cutoff)
        .await
        .unwrap();
    s.db.insert_log("annotations", "ERROR", "recent", now)
        .await
        .unwrap();
    let (_, visible) = call(
        s.clone(),
        "GET",
        "/apps/api/v1/logs",
        json!({}),
        &[("authorization", "test-admin")],
    )
    .await;
    assert!(
        visible["items"]
            .as_array()
            .unwrap()
            .iter()
            .all(|row| row["message"] != "expired")
    );
    assert_eq!(s.db.purge_logs_before(cutoff).await.unwrap(), 1);
    let rows = s.db.saved_logs(&Default::default()).await.unwrap();
    assert_eq!(rows.len(), 2);
    assert!(rows.iter().all(|r| r.message != "expired"));
    let (status, body) = call(
        s,
        "GET",
        "/apps/api/v1/logs?app_id=annotations&level=ERROR",
        json!({}),
        &[("authorization", "test-admin")],
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["items"].as_array().unwrap().len(), 1);
}
#[tokio::test]
async fn app_stream_proxy_preserves_utf8_split_frames_without_forwarding_credentials() {
    use axum::body::Bytes;
    use axum::{Router, routing::get};
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let app = Router::new().route(
        "/logs/stream",
        get(|headers: axum::http::HeaderMap| async move {
            assert!(!headers.contains_key("authorization"));
            assert!(!headers.contains_key("cookie"));
            let body =
                b"event: log\r\ndata: 2026-10-27T00:00:00Z INFO reports test ol\xc3\xa1\r\n\r\n";
            let chunks = vec![
                Ok::<_, std::io::Error>(Bytes::copy_from_slice(
                    &body[..body.iter().position(|byte| *byte == 0xc3).unwrap() + 1],
                )),
                Ok(Bytes::copy_from_slice(
                    &body[body.iter().position(|byte| *byte == 0xc3).unwrap() + 1..],
                )),
            ];
            (
                [("content-type", "text/event-stream")],
                Body::from_stream(futures_util::stream::iter(chunks)),
            )
        }),
    );
    let server = tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    let mut s = log_state().await;
    Arc::make_mut(&mut s.settings.values)
        .insert("REPORTS_UPSTREAM".into(), format!("http://{address}"));
    let mut req = Request::builder()
        .uri("/apps/reports/v1/logs/stream")
        .header("authorization", "test-admin")
        .body(Body::empty())
        .unwrap();
    req.extensions_mut().insert(ConnectInfo(
        "127.0.0.1:5000".parse::<std::net::SocketAddr>().unwrap(),
    ));
    let response = presentation::router(s).oneshot(req).await.unwrap();
    assert_eq!(response.status(), 200);
    assert_eq!(response.headers()["cache-control"], "no-store");
    let bytes = to_bytes(response.into_body(), 10000).await.unwrap();
    assert!(String::from_utf8(bytes.to_vec()).unwrap().contains("olá"));
    server.abort();
}

#[tokio::test]
async fn app_log_foreign_keys_levels_and_inactive_flags_are_enforced() {
    let s = log_state().await;
    assert!(
        s.db.insert_log("unknown-app", "INFO", "invalid", chrono::Utc::now())
            .await
            .is_err()
    );
    assert!(
        s.db.insert_log("reports", "TRACE", "invalid", chrono::Utc::now())
            .await
            .is_err()
    );
    if let dal::database::Database::Sqlite(pool) = &s.db {
        sqlx::query("UPDATE defaultdb_app SET is_active=FALSE WHERE id='reports'")
            .execute(pool)
            .await
            .unwrap();
    }
    s.db.sync_log_apps(&dal::remote::log_source::registered_apps())
        .await
        .unwrap();
    assert!(!s.db.log_app_active("reports").await.unwrap());
    assert_eq!(
        s.recordings
            .start(s.clone(), "reports")
            .await
            .unwrap_err()
            .0,
        404
    );
    let (status, _) = call(
        s,
        "GET",
        "/apps/api/v1/logs?level=TRACE",
        json!({}),
        &[("authorization", "test-admin")],
    )
    .await;
    assert_eq!(status, 422);
}

async fn telemetry_state() -> domain::State {
    let state = state().await;
    let dal::database::Database::Sqlite(pool) = &state.db else {
        unreachable!()
    };
    sqlx::query("CREATE UNIQUE INDEX user_uuid_fixture ON defaultdb_user(uuid_id)")
        .execute(pool)
        .await
        .unwrap();
    sqlx::raw_sql(
        include_str!("../migrations/001_app_catalog.sql")
            .replace("public.", "")
            .as_str(),
    )
    .execute(pool)
    .await
    .unwrap();
    let schema = include_str!("../migrations/003_client_telemetry.sql")
        .replace("public.", "")
        .replace("BIGSERIAL PRIMARY KEY", "INTEGER PRIMARY KEY AUTOINCREMENT");
    sqlx::raw_sql(&schema).execute(pool).await.unwrap();
    state
        .db
        .sync_log_apps(&[("annotations".into(), "Annotations".into())])
        .await
        .unwrap();
    state
}
fn event_batch() -> Value {
    json!({"app_id":"annotations","session_id":"22222222-2222-4222-8222-222222222222","locale":"en","theme":"dark","viewport_width":1280,"viewport_height":800,"events":[{"seq":0,"event_type":"input","screen":"article","route":"/article/:slug","path":"/article/example?token=should-not-store","element_id":"article.search.input","element_label":"Search articles","element_path":"article > content > search","value":"RAG study"}]})
}
#[tokio::test]
async fn telemetry_is_relational_idempotent_and_admin_only() {
    let s = telemetry_state().await;
    let batch = event_batch();
    let (status, first) = call(
        s.clone(),
        "POST",
        "/apps/api/v1/telemetry/events",
        batch.clone(),
        &[
            ("User-Agent", "Fixture browser"),
            ("CF-Connecting-IP", "203.0.113.9"),
        ],
    )
    .await;
    assert_eq!(status, 202);
    assert_eq!(first["accepted"], 1);
    let (_, again) = call(
        s.clone(),
        "POST",
        "/apps/api/v1/telemetry/events",
        batch,
        &[],
    )
    .await;
    assert_eq!(again["accepted"], 0);
    for kind in ["events", "errors", "sessions"] {
        assert_eq!(
            call(
                s.clone(),
                "GET",
                &format!("/apps/api/v1/telemetry/{kind}"),
                json!({}),
                &[]
            )
            .await
            .0,
            403
        );
    }
    let (status, events) = call(
        s.clone(),
        "GET",
        "/apps/api/v1/telemetry/events",
        json!({}),
        &[("Authorization", "test-admin")],
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(events["items"].as_array().unwrap().len(), 1);
    assert_eq!(events["items"][0]["value"], "RAG study");
    assert_eq!(events["items"][0]["path"], "/article/example");
    let (_, sessions) = call(
        s.clone(),
        "GET",
        "/apps/api/v1/telemetry/sessions",
        json!({}),
        &[("Authorization", "test-admin")],
    )
    .await;
    assert_eq!(sessions["items"][0]["ip"], "203.0.113.9");
    assert_eq!(sessions["items"][0]["user_id"], Value::Null);
    let mut bad = event_batch();
    bad["user_id"] = json!("forged");
    assert_eq!(
        call(s.clone(), "POST", "/apps/api/v1/telemetry/events", bad, &[])
            .await
            .0,
        422
    );
    let mut bad = event_batch();
    bad["ip"] = json!("1.1.1.1");
    assert_eq!(
        call(s.clone(), "POST", "/apps/api/v1/telemetry/events", bad, &[])
            .await
            .0,
        422
    );
    let mut bad = event_batch();
    bad["events"][0]["element_id"] = json!("RenderObject#99");
    assert_eq!(
        call(s, "POST", "/apps/api/v1/telemetry/events", bad, &[])
            .await
            .0,
        422
    );
}
#[tokio::test]
async fn telemetry_drops_sensitive_values_and_derives_user() {
    let s = telemetry_state().await;
    let dal::database::Database::Sqlite(pool) = &s.db else {
        unreachable!()
    };
    sqlx::query("INSERT INTO defaultdb_user(id,uuid_id) VALUES(10,'real-user')")
        .execute(pool)
        .await
        .unwrap();
    s.cache
        .set(
            "exchange_auth_app:real",
            json!({"user_uuid_id":"real-user","access_level":3}),
            60,
            false,
        )
        .await
        .unwrap();
    let mut batch = event_batch();
    batch["events"][0]["sensitive"] = json!(true);
    batch["events"][0]["value"] = json!("must-not-leave-device");
    let headers = [("Cookie", "sid=real")];
    assert_eq!(
        call(
            s.clone(),
            "POST",
            "/apps/api/v1/telemetry/events",
            batch.clone(),
            &headers
        )
        .await
        .0,
        202
    );
    let (_, sessions) = call(
        s.clone(),
        "GET",
        "/apps/api/v1/telemetry/sessions",
        json!({}),
        &[("Authorization", "test-admin")],
    )
    .await;
    assert_eq!(sessions["items"][0]["user_id"], "real-user");
    let (_, events) = call(
        s.clone(),
        "GET",
        "/apps/api/v1/telemetry/events",
        json!({}),
        &[("Authorization", "test-admin")],
    )
    .await;
    assert_eq!(events["items"][0]["value"], Value::Null);
    assert_eq!(
        call(
            s.clone(),
            "POST",
            "/apps/api/v1/telemetry/events",
            batch,
            &[]
        )
        .await
        .0,
        409
    );
    let mut batch = event_batch();
    batch["session_id"] = json!("33333333-3333-4333-8333-333333333333");
    batch["events"][0]["element_id"] = json!("login.password.input");
    batch["events"][0]["value"] = json!("password-value");
    assert_eq!(
        call(
            s.clone(),
            "POST",
            "/apps/api/v1/telemetry/events",
            batch,
            &[]
        )
        .await
        .0,
        202
    );
    let (_, events) = call(
        s,
        "GET",
        "/apps/api/v1/telemetry/events",
        json!({}),
        &[("Authorization", "test-admin")],
    )
    .await;
    assert_eq!(events["items"][0]["value"], Value::Null);
}
#[tokio::test]
async fn telemetry_limits_and_errors_use_sql_including_legacy() {
    let s = telemetry_state().await;
    let error = json!({"app_id":"annotations","session_id":"22222222-2222-4222-8222-222222222222","route":"/notes?secret=never","error_type":"FlutterError","message":"Bearer sensitive-value","stack":"trace","build_version":"1.1.0"});
    assert_eq!(
        call(
            s.clone(),
            "POST",
            "/apps/api/v1/telemetry/errors",
            error.clone(),
            &[]
        )
        .await
        .0,
        202
    );
    let (_, errors) = call(
        s.clone(),
        "GET",
        "/apps/api/v1/telemetry/errors",
        json!({}),
        &[("Authorization", "test-admin")],
    )
    .await;
    assert!(!errors.to_string().contains("sensitive-value"));
    assert_eq!(errors["items"][0]["route"], "/notes");
    let mut bad = error.clone();
    bad["user_id"] = json!("fake");
    assert_eq!(
        call(s.clone(), "POST", "/apps/api/v1/telemetry/errors", bad, &[])
            .await
            .0,
        422
    );
    let mut bad = error.clone();
    bad["message"] = json!("x".repeat(70_000));
    assert_eq!(
        call(s.clone(), "POST", "/apps/api/v1/telemetry/errors", bad, &[])
            .await
            .0,
        413
    );
    let mut bad = event_batch();
    bad["events"] = json!(vec![bad["events"][0].clone(); 51]);
    assert_eq!(
        call(s.clone(), "POST", "/apps/api/v1/telemetry/events", bad, &[])
            .await
            .0,
        422
    );
    let mut bad = event_batch();
    bad["app_id"] = json!("unknown");
    assert_eq!(
        call(s.clone(), "POST", "/apps/api/v1/telemetry/events", bad, &[])
            .await
            .0,
        422
    );
    assert_eq!(call(s.clone(),"POST","/apps/api/v1/client-error",json!({"app_name":"Annotations","error_title":"Legacy error","error_message":"Compatibility"}),&[]).await.0,202);
    assert_eq!(
        call(
            s.clone(),
            "GET",
            "/apps/api/v1/telemetry/errors?limit=201",
            json!({}),
            &[("Authorization", "test-admin")]
        )
        .await
        .0,
        422
    );
    for _ in 0..120 {
        s.cache
            .increment("ratelimit:tracking:198.51.100.5", 60)
            .await
            .unwrap();
    }
    assert_eq!(
        call(
            s,
            "POST",
            "/apps/api/v1/telemetry/errors",
            error,
            &[("CF-Connecting-IP", "198.51.100.5")]
        )
        .await
        .0,
        429
    );
}
#[test]
fn telemetry_does_not_trust_forwarded_ip_from_direct_peers() {
    let mut headers = axum::http::HeaderMap::new();
    headers.insert("cf-connecting-ip", "1.2.3.4".parse().unwrap());
    assert_eq!(
        domain::services::telemetry::client_ip(&headers, "198.51.100.6".parse().unwrap()),
        "198.51.100.6"
    );
}

#[tokio::test]
async fn telemetry_retry_after_is_browser_readable_without_relaxing_limits_or_origins() {
    use domain::services::telemetry::{RATE_WINDOW_SECONDS, REQUESTS_PER_MINUTE};
    let s = telemetry_state().await;
    for _ in 0..REQUESTS_PER_MINUTE {
        s.cache
            .increment("ratelimit:tracking:198.51.100.77", RATE_WINDOW_SECONDS)
            .await
            .unwrap();
    }
    let mut request = Request::builder()
        .method("POST")
        .uri("/apps/api/v1/telemetry/events")
        .header("origin", "https://annotations.asodya.com")
        .header("cf-connecting-ip", "198.51.100.77")
        .body(Body::from(serde_json::to_vec(&event_batch()).unwrap()))
        .unwrap();
    request.extensions_mut().insert(ConnectInfo(
        "127.0.0.1:5000".parse::<std::net::SocketAddr>().unwrap(),
    ));
    let response = presentation::router(s.clone())
        .oneshot(request)
        .await
        .unwrap();
    assert_eq!(response.status(), 429);
    assert_eq!(
        response.headers()["retry-after"],
        RATE_WINDOW_SECONDS.to_string()
    );
    assert_eq!(
        response.headers()["access-control-expose-headers"],
        "Retry-After"
    );
    assert_eq!(
        response.headers()["access-control-allow-origin"],
        "https://annotations.asodya.com"
    );
    let mut request = Request::builder()
        .method("POST")
        .uri("/apps/api/v1/telemetry/events")
        .header("origin", "https://untrusted.invalid")
        .body(Body::from("{}"))
        .unwrap();
    request.extensions_mut().insert(ConnectInfo(
        "127.0.0.1:5000".parse::<std::net::SocketAddr>().unwrap(),
    ));
    let response = presentation::router(s).oneshot(request).await.unwrap();
    assert_eq!(response.status(), 403);
    assert!(
        !response
            .headers()
            .contains_key("access-control-expose-headers")
    );
}

#[tokio::test]
async fn cortex_log_source_reads_sse_without_websocket_upgrade() {
    use axum::{Router, http::HeaderMap, routing::get};
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let upstream = Router::new().route(
        "/logs/stream",
        get(|headers: HeaderMap| async move {
            assert!(!headers.contains_key("upgrade"));
            assert!(!headers.contains_key("authorization"));
            assert!(!headers.contains_key("cookie"));
            assert_eq!(headers["accept"], "text/event-stream");
            (
                [("content-type", "text/event-stream")],
                "event: log\ndata: ready\n\nevent: gap\ndata: 3 missed\n\n",
            )
        }),
    );
    let task = tokio::spawn(async move { axum::serve(listener, upstream).await.unwrap() });
    let mut s = state().await;
    let mut values = (*s.settings.values).clone();
    values.insert("CORTEX_UPSTREAM".into(), format!("http://{address}"));
    s.settings.values = Arc::new(values);
    let mut source = dal::remote::log_source::open(&s, "cortex").await.unwrap();
    assert!(matches!(
        source,
        dal::remote::log_source::Source::Sse { .. }
    ));
    let first = source.next().await.unwrap().unwrap();
    assert!(!first.gap);
    assert_eq!(first.line, "ready");
    let second = source.next().await.unwrap().unwrap();
    assert!(second.gap);
    assert_eq!(second.line, "3 missed");
    assert!(source.next().await.unwrap().is_none());
    task.abort();
}

// Installed-app login handoff (FINAL v2). Local Supabase double and the memory cache only.
mod native_handoff {
    use super::*;
    use crate::domain::auth;
    use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
    use sha2::{Digest, Sha256};
    use std::sync::atomic::{AtomicUsize, Ordering};
    static REQUESTS: AtomicUsize = AtomicUsize::new(0);
    const DAY: i64 = 24 * 60 * 60;

    async fn native_state(extra: &[(&str, &str)]) -> (domain::State, tokio::task::JoinHandle<()>) {
        use axum::routing::{get, post};
        let provider = axum::Router::new()
            .route(
                "/auth/v1/token",
                post(|| async { axum::Json(json!({"access_token":"native-access"})) }),
            )
            .route(
                "/auth/v1/user",
                get(|| async {
                    axum::Json(json!({"id":"native-provider-user","email":"native@example.test","user_metadata":{}}))
                }),
            );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let task = tokio::spawn(async move { axum::serve(listener, provider).await.unwrap() });
        let mut s = state().await;
        let mut values = (*s.settings.values).clone();
        values.insert("SUPABASE_URL".into(), format!("http://{address}"));
        values.insert("SUPABASE_SECRET_KEY".into(), "fixture".into());
        for (k, v) in extra {
            values.insert((*k).into(), (*v).into());
        }
        s.settings.values = Arc::new(values);
        (s, task)
    }
    /// handoff_id, secret, challenge = base64url(SHA256(raw secret bytes)).
    fn device() -> (String, String, String) {
        let secret: [u8; 32] = rand::random();
        (
            URL_SAFE_NO_PAD.encode(rand::random::<[u8; 32]>()),
            URL_SAFE_NO_PAD.encode(secret),
            URL_SAFE_NO_PAD.encode(Sha256::digest(secret)),
        )
    }
    /// The browser or app address comes from cf-connecting-ip behind the local tunnel.
    /// The same address is the per-IP rate key, so the network match and the limiter agree.
    async fn send(
        s: &domain::State,
        method: &str,
        path: &str,
        body: Value,
        network_ip: &str,
        cookie: Option<&str>,
    ) -> (StatusCode, Value) {
        let mut headers = vec![("cf-connecting-ip", network_ip)];
        let csrf;
        if let Some(cookie) = cookie {
            headers.push(("cookie", cookie));
            csrf = cookie.split("csrf=").nth(1).unwrap_or("").to_owned();
            headers.push(("x-csrf-token", csrf.as_str()));
        }
        call(s.clone(), method, path, body, &headers).await
    }
    async fn login(
        s: &domain::State,
        app: &str,
        id: &str,
        challenge: &str,
        platform: &str,
        ip: &str,
    ) -> (StatusCode, Value) {
        let n = REQUESTS.fetch_add(1, Ordering::Relaxed);
        let body = json!({"email":format!("native-{n}@example.test"),"password":"fixture","app":app,"handoff_id":id,"challenge":challenge,"platform":platform});
        send(s, "PATCH", "/user/sync/v1/log-in", body, ip, None).await
    }
    async fn finish(
        s: &domain::State,
        app: &str,
        id: &str,
        secret: &str,
        ip: &str,
    ) -> (StatusCode, Value) {
        send(
            s,
            "POST",
            "/apps/api/v1/exchange",
            json!({"app":app,"handoff_id":id,"secret":secret}),
            ip,
            None,
        )
        .await
    }
    fn code(r: &(StatusCode, Value)) -> (u16, String) {
        (
            r.0.as_u16(),
            r.1["data"]["code"].as_str().unwrap_or("").to_owned(),
        )
    }
    async fn record(s: &domain::State, id: &str) -> Value {
        s.cache
            .get(&format!("handoff:{id}"), false)
            .await
            .unwrap()
            .unwrap()
    }

    #[tokio::test]
    async fn trusted_browser_location_survives_finish_and_retry() {
        let (s, task) = native_state(&[]).await;
        for (peer, city, country, expected) in [
            (
                "127.0.0.1",
                Some("Bangkok"),
                Some("TH"),
                json!({"city":"Bangkok","country":"TH"}),
            ),
            ("::1", None, Some("BR"), json!({"country":"BR"})),
            ("198.51.100.1", Some("spoof"), Some("US"), Value::Null),
            ("127.0.0.1", None, None, Value::Null),
        ] {
            let (id, secret, challenge) = device();
            let mut headers = axum::http::HeaderMap::new();
            if let Some(city) = city {
                headers.insert("cf-ipcity", city.parse().unwrap());
            }
            if let Some(country) = country {
                headers.insert("cf-ipcountry", country.parse().unwrap());
            }
            let handoff = auth::HandoffRequest {
                id: id.clone(),
                challenge,
                platform: "linux".into(),
            };
            auth::complete_login(
                &s,
                "native-access",
                "annotations",
                Some(&handoff),
                &headers,
                peer,
            )
            .await
            .unwrap();
            let v = json!({"app":"annotations","handoff_id":id,"secret":secret});
            for _ in 0..2 {
                let result = auth::finish_handoff(&s, &v, &axum::http::HeaderMap::new(), peer)
                    .await
                    .unwrap();
                assert_eq!(result["location"], expected);
                let message = auth::handoff_success_message(&result, &v);
                assert_eq!(
                    message,
                    if expected.is_null() {
                        "Logged in"
                    } else if expected["city"].is_null() {
                        "Logged in from BR"
                    } else {
                        "Logged in from Bangkok, TH"
                    }
                );
            }
        }
        task.abort();
    }

    #[tokio::test]
    async fn app_cancel_blocks_late_browser_login_and_finish() {
        for before_login in [true, false] {
            let (s, task) = native_state(&[]).await;
            let (id, secret, challenge) = device();
            if !before_login {
                assert_eq!(
                    login(&s, "annotations", &id, &challenge, "linux", "203.0.113.1")
                        .await
                        .0,
                    200
                );
            }
            let cancel = json!({"app":"annotations","handoff_id":id,"secret":secret,"cancel":true});
            let mut wrong = cancel.clone();
            wrong["secret"] = json!(device().1);
            if !before_login {
                assert_eq!(
                    code(
                        &send(
                            &s,
                            "POST",
                            "/apps/api/v1/exchange",
                            wrong,
                            "203.0.113.1",
                            None
                        )
                        .await
                    )
                    .1,
                    "INVALID_HANDOFF"
                );
                assert_eq!(record(&s, &id).await["status"], "done");
            }
            for _ in 0..2 {
                let r = send(
                    &s,
                    "POST",
                    "/apps/api/v1/exchange",
                    cancel.clone(),
                    "203.0.113.1",
                    None,
                )
                .await;
                assert_eq!(r.0, 200);
                assert_eq!(r.1["data"], json!({"status":"cancelled"}));
            }
            assert_eq!(
                code(&finish(&s, "annotations", &id, &secret, "203.0.113.1").await).1,
                "HANDOFF_CANCELLED"
            );
            assert_eq!(
                code(&login(&s, "annotations", &id, &challenge, "linux", "203.0.113.1").await).1,
                "HANDOFF_CANCELLED"
            );
            let status =
                json!({"app":"annotations","handoff_id":id,"challenge":challenge,"status":true});
            let e = auth::finish_handoff(&s, &status, &axum::http::HeaderMap::new(), "127.0.0.1")
                .await
                .unwrap_err();
            assert_eq!(
                e.downcast_ref::<auth::HandoffFailure>(),
                Some(&auth::HandoffFailure::Cancelled)
            );
            task.abort();
        }
    }

    #[tokio::test]
    async fn browser_status_contains_no_credentials_and_requires_matching_challenge() {
        let (s, task) = native_state(&[]).await;
        let (id, secret, challenge) = device();
        assert_eq!(
            login(&s, "annotations", &id, &challenge, "linux", "203.0.113.1")
                .await
                .0,
            200
        );
        let status =
            json!({"app":"annotations","handoff_id":id,"challenge":challenge,"status":true});
        let r = send(
            &s,
            "POST",
            "/apps/api/v1/exchange",
            status.clone(),
            "203.0.113.1",
            None,
        )
        .await;
        assert_eq!(r.0, 200);
        assert_eq!(r.1["data"].as_object().unwrap().len(), 2);
        assert_eq!(r.1["data"]["status"], "done");
        let mut wrong = status.clone();
        wrong["challenge"] = json!(device().2);
        assert_eq!(
            code(
                &send(
                    &s,
                    "POST",
                    "/apps/api/v1/exchange",
                    wrong,
                    "203.0.113.1",
                    None
                )
                .await
            )
            .1,
            "INVALID_HANDOFF"
        );
        let r = finish(&s, "annotations", &id, &secret, "203.0.113.1").await;
        assert_eq!(r.0, 200);
        let r = send(
            &s,
            "POST",
            "/apps/api/v1/exchange",
            status,
            "203.0.113.1",
            None,
        )
        .await;
        assert_eq!(r.0, 200);
        assert_eq!(r.1["data"]["status"], "used");
        assert!(r.1["data"].get("session_id").is_none());
        task.abort();
    }

    #[tokio::test]
    async fn cancel_and_finish_race_has_one_terminal_outcome() {
        let s = state().await;
        for _ in 0..16 {
            let (id, secret, challenge) = device();
            let h = auth::HandoffRequest {
                id: id.clone(),
                challenge,
                platform: "linux".into(),
            };
            auth::store_handoff(
                &s,
                "annotations",
                &h,
                json!({"id":1}),
                "127.0.0.1".parse().unwrap(),
                Value::Null,
            )
            .await
            .unwrap();
            let v = json!({"app":"annotations","handoff_id":id,"secret":secret});
            let mut cancel = v.clone();
            cancel["cancel"] = json!(true);
            let headers = axum::http::HeaderMap::new();
            let (finish, cancel) = tokio::join!(
                auth::finish_handoff(&s, &v, &headers, "127.0.0.1"),
                auth::finish_handoff(&s, &cancel, &headers, "127.0.0.1")
            );
            assert_ne!(finish.is_ok(), cancel.is_ok());
            let saved = record(&s, &id).await;
            if cancel.is_ok() {
                assert_eq!(saved["status"], "cancelled");
                assert!(saved["session_id"].is_null());
            } else {
                assert_eq!(saved["status"], "used");
            }
        }
    }

    #[tokio::test]
    async fn login_stores_handoff_and_finish_returns_one_device_session() {
        let (s, task) = native_state(&[]).await;
        let (id, secret, challenge) = device();
        let r = login(&s, "annotations", &id, &challenge, "linux", "203.0.113.10").await;
        assert_eq!(r.0, 200, "{}", r.1);
        assert_eq!(r.1["message"], "Login complete. Return to the app.");
        let expires = r.1["data"]["expires_at"].as_i64().unwrap();
        assert!((expires - domain::auth::now() - 300).abs() <= 2);
        assert_eq!(
            r.1["data"].as_object().unwrap().len(),
            1,
            "no token in handoff mode"
        );
        let stored = record(&s, &id).await;
        assert_eq!(stored["status"], "done");
        assert_eq!(stored["network"], "203.0.113.0/24");
        assert_eq!(stored["ip"], "203.0.113.10");
        assert_eq!(stored["platform"], "linux");
        assert_eq!(stored["app"], "annotations");
        assert!(stored["session_id"].is_null() && stored["user"]["email"] == "native@example.test");

        // The same handoff_id cannot log in twice.
        let (_, _, other_challenge) = device();
        assert_eq!(
            code(
                &login(
                    &s,
                    "annotations",
                    &id,
                    &other_challenge,
                    "linux",
                    "203.0.113.10"
                )
                .await
            ),
            (409, "HANDOFF_USED".into())
        );

        // Finish from the same /24, without any Origin header.
        let r = finish(&s, "annotations", &id, &secret, "203.0.113.77").await;
        assert_eq!(r.0, 200, "{}", r.1);
        assert_eq!(r.1["message"], "Logged in");
        let sid = r.1["data"]["session_id"].as_str().unwrap().to_owned();
        let csrf = r.1["data"]["csrf_token"].as_str().unwrap().to_owned();
        assert_eq!(r.1["data"]["expires_in"], 30 * DAY);
        let stored = record(&s, &id).await;
        assert_eq!(stored["status"], "used");
        assert_eq!(stored["session_id"], sid.as_str());
        assert!(stored["used_at"].is_i64());

        // The current session code accepts the cookie pair from the app.
        let cookie = format!("sid={sid}; csrf={csrf}");
        let me = send(
            &s,
            "GET",
            "/user/info/v1/",
            json!({}),
            "203.0.113.77",
            Some(&cookie),
        )
        .await;
        assert_eq!(me.0, 200, "{}", me.1);
        assert_eq!(me.1["data"]["email"], "native@example.test");

        // Retry within 2 minutes: same secret and network give the same session.
        let again = finish(&s, "annotations", &id, &secret, "203.0.113.5").await;
        assert_eq!(again.0, 200);
        assert_eq!(again.1["data"]["session_id"], sid.as_str());
        assert_eq!(again.1["data"]["csrf_token"], csrf.as_str());
        // A retry with a wrong secret, wrong network or wrong app is refused and changes nothing.
        let (_, wrong_secret, _) = device();
        assert_eq!(
            code(&finish(&s, "annotations", &id, &wrong_secret, "203.0.113.5").await),
            (409, "HANDOFF_USED".into())
        );
        assert_eq!(
            code(&finish(&s, "annotations", &id, &secret, "198.51.100.5").await),
            (409, "HANDOFF_USED".into())
        );
        assert_eq!(
            code(&finish(&s, "cortex", &id, &secret, "203.0.113.5").await),
            (409, "HANDOFF_USED".into())
        );
        assert_eq!(
            finish(&s, "annotations", &id, &secret, "203.0.113.5")
                .await
                .1["data"]["session_id"],
            sid.as_str()
        );

        // Log out ends this device session; the retry never restores it.
        let out = send(
            &s,
            "POST",
            "/user/sync/v1/log-out",
            json!({}),
            "203.0.113.77",
            Some(&cookie),
        )
        .await;
        assert_eq!(out.0, 200, "{}", out.1);
        assert_eq!(
            code(&finish(&s, "annotations", &id, &secret, "203.0.113.5").await),
            (409, "HANDOFF_USED".into())
        );
        assert!(
            s.cache
                .get(&format!("exchange_auth_app:{sid}"), false)
                .await
                .unwrap()
                .is_none()
        );
        task.abort();
    }

    #[tokio::test]
    async fn finish_answers_not_finished_expired_used_and_retry_window() {
        // Not finished: no record yet; the answer does not create one.
        let (s, task) = native_state(&[]).await;
        let (id, secret, challenge) = device();
        assert_eq!(
            code(&finish(&s, "annotations", &id, &secret, "203.0.113.1").await),
            (409, "HANDOFF_NOT_FINISHED".into())
        );
        assert_eq!(
            code(&finish(&s, "annotations", &id, &secret, "203.0.113.1").await),
            (409, "HANDOFF_NOT_FINISHED".into())
        );
        assert_eq!(
            login(&s, "annotations", &id, &challenge, "macos", "203.0.113.1")
                .await
                .0,
            200
        );
        assert_eq!(
            finish(&s, "annotations", &id, &secret, "203.0.113.1")
                .await
                .0,
            200
        );
        task.abort();

        // Expired: past expires_at the status becomes expired and stays expired.
        let (s, task) = native_state(&[("HANDOFF_VALID_SECONDS", "0")]).await;
        let (id, secret, challenge) = device();
        assert_eq!(
            login(&s, "annotations", &id, &challenge, "android", "203.0.113.1")
                .await
                .0,
            200
        );
        assert_eq!(
            code(&finish(&s, "annotations", &id, &secret, "203.0.113.1").await),
            (410, "HANDOFF_EXPIRED".into())
        );
        assert_eq!(record(&s, &id).await["status"], "expired");
        assert_eq!(
            code(&finish(&s, "annotations", &id, &secret, "203.0.113.1").await),
            (410, "HANDOFF_EXPIRED".into())
        );
        task.abort();

        // Used outside the retry window.
        let (s, task) = native_state(&[("HANDOFF_RETRY_SECONDS", "0")]).await;
        let (id, secret, challenge) = device();
        assert_eq!(
            login(&s, "cortex", &id, &challenge, "cli", "203.0.113.1")
                .await
                .0,
            200
        );
        assert_eq!(
            finish(&s, "cortex", &id, &secret, "203.0.113.1").await.0,
            200
        );
        assert_eq!(
            code(&finish(&s, "cortex", &id, &secret, "203.0.113.1").await),
            (409, "HANDOFF_USED".into())
        );
        task.abort();
    }

    #[tokio::test]
    async fn wrong_secret_network_or_app_burn_the_handoff() {
        let (s, task) = native_state(&[]).await;
        // Wrong secret: used, and the real secret cannot finish afterwards.
        let (id, secret, challenge) = device();
        assert_eq!(
            login(&s, "annotations", &id, &challenge, "ios", "203.0.113.1")
                .await
                .0,
            200
        );
        let (_, wrong, _) = device();
        assert_eq!(
            code(&finish(&s, "annotations", &id, &wrong, "203.0.113.1").await),
            (409, "HANDOFF_USED".into())
        );
        assert_eq!(
            code(&finish(&s, "annotations", &id, &secret, "203.0.113.1").await),
            (409, "HANDOFF_USED".into())
        );
        assert!(record(&s, &id).await["session_id"].is_null());
        // Wrong IPv4 network (/24).
        let (id, secret, challenge) = device();
        assert_eq!(
            login(&s, "annotations", &id, &challenge, "ipados", "203.0.113.1")
                .await
                .0,
            200
        );
        // Section 4.3: the first finish that fails only on the network says why.
        let refused = finish(&s, "annotations", &id, &secret, "203.0.114.1").await;
        assert_eq!(code(&refused), (403, "LOGIN_REFUSED_NETWORK".into()));
        assert_eq!(
            refused.1["message"],
            "Login refused. The login came from a different location."
        );
        assert_eq!(record(&s, &id).await["status"], "used");
        assert!(record(&s, &id).await["session_id"].is_null());
        // Later finishes on that record answer used, from any network.
        assert_eq!(
            code(&finish(&s, "annotations", &id, &secret, "203.0.114.1").await),
            (409, "HANDOFF_USED".into())
        );
        assert_eq!(
            code(&finish(&s, "annotations", &id, &secret, "203.0.113.1").await),
            (409, "HANDOFF_USED".into())
        );
        // Wrong secret from a wrong network proves nothing about the caller: plain used.
        let (id, _, challenge) = device();
        assert_eq!(
            login(&s, "annotations", &id, &challenge, "linux", "203.0.113.1")
                .await
                .0,
            200
        );
        let (_, wrong, _) = device();
        assert_eq!(
            code(&finish(&s, "annotations", &id, &wrong, "203.0.114.1").await),
            (409, "HANDOFF_USED".into())
        );
        // Wrong application.
        let (id, secret, challenge) = device();
        assert_eq!(
            login(&s, "annotations", &id, &challenge, "android", "203.0.113.1")
                .await
                .0,
            200
        );
        assert_eq!(
            code(&finish(&s, "cortex", &id, &secret, "203.0.113.1").await),
            (409, "HANDOFF_USED".into())
        );
        // IPv6 compares the /64.
        let (id, secret, challenge) = device();
        assert_eq!(
            login(
                &s,
                "annotations",
                &id,
                &challenge,
                "linux",
                "2001:db8:1:2::1"
            )
            .await
            .0,
            200
        );
        assert_eq!(record(&s, &id).await["network"], "2001:db8:1:2::/64");
        assert_eq!(
            finish(&s, "annotations", &id, &secret, "2001:db8:1:2:aaaa::9")
                .await
                .0,
            200
        );
        let (id, secret, challenge) = device();
        assert_eq!(
            login(
                &s,
                "annotations",
                &id,
                &challenge,
                "linux",
                "2001:db8:1:2::1"
            )
            .await
            .0,
            200
        );
        assert_eq!(
            code(&finish(&s, "annotations", &id, &secret, "2001:db8:1:3::1").await),
            (403, "LOGIN_REFUSED_NETWORK".into())
        );
        assert_eq!(
            code(&finish(&s, "annotations", &id, &secret, "2001:db8:1:2::1").await),
            (409, "HANDOFF_USED".into())
        );
        // A direct client cannot pick its network: cf-connecting-ip counts only from the local tunnel.
        assert_eq!(
            domain::auth::client_ip(
                &{
                    let mut h = axum::http::HeaderMap::new();
                    h.insert("cf-connecting-ip", "203.0.113.1".parse().unwrap());
                    h
                },
                "198.51.100.6"
            )
            .unwrap()
            .to_string(),
            "198.51.100.6"
        );
        task.abort();
    }

    #[tokio::test]
    async fn invalid_fields_are_refused_and_web_login_is_unchanged() {
        let (s, task) = native_state(&[]).await;
        let (id, secret, challenge) = device();
        for (app, id, challenge, platform) in [
            ("annotations", "short", challenge.as_str(), "linux"),
            ("annotations", id.as_str(), "short", "linux"),
            ("annotations", id.as_str(), challenge.as_str(), "windows"),
            ("annotations", id.as_str(), challenge.as_str(), "cli"),
            ("cortex", id.as_str(), challenge.as_str(), "windows"),
            ("cortex", id.as_str(), challenge.as_str(), "ipados"),
            ("reports", id.as_str(), challenge.as_str(), "linux"),
            ("unknown", id.as_str(), challenge.as_str(), "linux"),
        ] {
            assert_eq!(
                code(&login(&s, app, id, challenge, platform, "203.0.113.1").await),
                (400, "INVALID_HANDOFF".into()),
                "{app} {platform}"
            );
        }
        let missing = send(
            &s,
            "PATCH",
            "/user/sync/v1/log-in",
            json!({"email":"m@example.test","password":"x","app":"annotations","handoff_id":id}),
            "203.0.113.1",
            None,
        )
        .await;
        assert_eq!(code(&missing), (400, "INVALID_HANDOFF".into()));
        assert_eq!(
            code(&finish(&s, "annotations", &id, "short", "203.0.113.1").await),
            (400, "INVALID_HANDOFF".into())
        );
        assert_eq!(
            code(
                &send(
                    &s,
                    "POST",
                    "/apps/api/v1/exchange",
                    json!({"app":"annotations","handoff_id":id}),
                    "203.0.113.1",
                    None
                )
                .await
            ),
            (400, "INVALID_HANDOFF".into())
        );
        assert!(
            s.cache
                .get(&format!("handoff:{id}"), false)
                .await
                .unwrap()
                .is_none()
        );
        let _ = secret;
        // Web login without handoff_id still returns the exchange artifact as before.
        let web = send(&s, "PATCH", "/user/sync/v1/log-in", json!({"email":"web@example.test","password":"fixture","app":"reports","platform":"linux"}), "203.0.113.1", None).await;
        assert_eq!(web.0, 200);
        assert_eq!(web.1["message"], "User logged in successfully.");
        assert!(web.1["data"].is_string());
        // Asodya apps send the application as `app_id`; `app_id` wins over the
        // `app` that installed clients built before the rename still send.
        for (body, ip) in [
            (
                json!({"email":"web@example.test","password":"fixture","app_id":"reports","platform":"linux"}),
                "203.0.113.41",
            ),
            (
                json!({"email":"web@example.test","password":"fixture","app":"unknown","app_id":"reports","platform":"linux"}),
                "203.0.113.42",
            ),
        ] {
            let named = send(&s, "PATCH", "/user/sync/v1/log-in", body, ip, None).await;
            assert_eq!(named.0, 200, "{}", named.1);
            assert!(named.1["data"].is_string());
        }
        let unknown = send(&s, "PATCH", "/user/sync/v1/log-in", json!({"email":"web@example.test","password":"fixture","app":"reports","app_id":"unknown","platform":"linux"}), "203.0.113.43", None).await;
        assert_ne!(unknown.0, 200, "{}", unknown.1);
        task.abort();
    }

    #[tokio::test]
    async fn cortex_default_native_platforms_are_scoped_to_requested_targets() {
        let s = state().await;
        let platforms = s.settings.value("NATIVE_APP_PLATFORMS");
        assert_eq!(
            platforms["cortex"],
            json!(["android", "cli", "linux", "macos", "ios"])
        );
        assert_eq!(
            platforms["annotations"],
            json!(["linux", "macos", "android", "ios", "ipados"])
        );
        assert_eq!(
            platforms["tasks"],
            json!(["cli", "linux", "macos", "android", "ios", "ipados"])
        );
        {
            let (id, _secret, challenge) = device();
            let req = auth::handoff_request(
                &s,
                "tasks",
                &json!({"handoff_id":id,"challenge":challenge,"platform":"cli"}),
            )
            .unwrap()
            .unwrap();
            assert_eq!(req.platform, "cli");
        }
        for platform in ["linux", "macos", "ios"] {
            let (id, _secret, challenge) = device();
            let request = auth::handoff_request(
                &s,
                "cortex",
                &json!({"handoff_id":id,"challenge":challenge,"platform":platform}),
            )
            .unwrap()
            .unwrap();
            assert_eq!(request.platform, platform);
        }
        for platform in ["windows", "ipados"] {
            let (id, _secret, challenge) = device();
            assert!(
                auth::handoff_request(
                    &s,
                    "cortex",
                    &json!({"handoff_id":id,"challenge":challenge,"platform":platform}),
                )
                .is_err()
            );
        }
    }

    #[tokio::test]
    async fn disabled_setting_turns_the_native_path_off() {
        let (s, task) = native_state(&[("NATIVE_HANDOFF_ENABLED", "false")]).await;
        let (id, secret, challenge) = device();
        assert_eq!(
            code(&login(&s, "annotations", &id, &challenge, "linux", "203.0.113.1").await),
            (403, "NATIVE_HANDOFF_DISABLED".into())
        );
        assert_eq!(
            code(&finish(&s, "annotations", &id, &secret, "203.0.113.1").await),
            (403, "NATIVE_HANDOFF_DISABLED".into())
        );
        let start = send(&s, "POST", "/user/sync/v1/oauth/start", json!({"provider":"google","app":"annotations","handoff_id":id,"challenge":challenge,"platform":"linux"}), "203.0.113.1", None).await;
        assert_eq!(code(&start), (403, "NATIVE_HANDOFF_DISABLED".into()));
        assert!(
            s.cache
                .get(&format!("handoff:{id}"), false)
                .await
                .unwrap()
                .is_none()
        );
        // Existing native sessions stop working; web sessions do not change.
        let at = domain::auth::now();
        s.cache.set("exchange_auth_app:native", json!({"user_id":1,"csrf_token":"c","native":true,"created_at":at,"last_used_at":at}), 60, false).await.unwrap();
        s.cache
            .set(
                "exchange_auth_app:web",
                json!({"user_id":1,"csrf_token":"c"}),
                60,
                false,
            )
            .await
            .unwrap();
        let mut h = axum::http::HeaderMap::new();
        h.insert("cookie", "sid=native".parse().unwrap());
        assert!(domain::auth::session(&s, &h).await.unwrap().is_none());
        h.insert("cookie", "sid=web".parse().unwrap());
        assert!(domain::auth::session(&s, &h).await.unwrap().is_some());
        let web = send(
            &s,
            "PATCH",
            "/user/sync/v1/log-in",
            json!({"email":"web@example.test","password":"fixture","app":"reports"}),
            "203.0.113.1",
            None,
        )
        .await;
        assert_eq!(web.0, 200);
        assert!(web.1["data"].is_string());
        task.abort();
    }

    #[tokio::test]
    async fn native_session_slides_30_days_and_ends_at_90_days() {
        let s = state().await;
        let at = domain::auth::now();
        let put = |sid: &'static str, created: i64, last: i64| {
            let s = s.clone();
            async move {
                s.cache.set(&format!("exchange_auth_app:{sid}"), json!({"user_id":1,"csrf_token":"c","native":true,"created_at":created,"last_used_at":last}), 60, false).await.unwrap();
            }
        };
        let get = |sid: &str| {
            let mut h = axum::http::HeaderMap::new();
            h.insert("cookie", format!("sid={sid}").parse().unwrap());
            let s = s.clone();
            async move { domain::auth::session(&s, &h).await.unwrap() }
        };
        let expiry = |sid: &str| {
            let dal::cache::Cache::Memory(m) = &s.cache else {
                unreachable!()
            };
            let m = m.clone();
            let key = format!("exchange_auth_app:{sid}");
            async move {
                m.lock()
                    .await
                    .get(&key)
                    .map(|x| x.1.duration_since(std::time::Instant::now()).as_secs())
            }
        };
        // Use renews the idle window to 30 days.
        put("active", at - 10 * DAY, at - 29 * DAY).await;
        let u = get("active").await.unwrap();
        assert_eq!(u["last_used_at"], at);
        assert!(expiry("active").await.unwrap() > (30 * DAY - 5) as u64);
        assert_eq!(get("active").await.unwrap()["created_at"], at - 10 * DAY);
        // Idle more than 30 days: ended and removed.
        put("idle", at - 40 * DAY, at - 30 * DAY - 1).await;
        assert!(get("idle").await.is_none());
        assert!(expiry("idle").await.is_none());
        // The renewal never passes the 90 day absolute limit.
        put("near", at - 90 * DAY + 100, at - DAY).await;
        assert!(get("near").await.is_some());
        assert!(expiry("near").await.unwrap() <= 100);
        // After 90 days: ended even when used recently.
        put("old", at - 90 * DAY - 1, at - 60).await;
        assert!(get("old").await.is_none());
        // Web sessions keep the current fixed TTL and record.
        s.cache
            .set(
                "exchange_auth_app:web",
                json!({"user_id":1,"csrf_token":"c"}),
                90000,
                false,
            )
            .await
            .unwrap();
        let web = get("web").await.unwrap();
        assert!(web.get("last_used_at").is_none());
    }

    #[tokio::test]
    async fn oauth_keeps_handoff_in_state_and_callback_finishes_without_token() {
        let (s, task) = native_state(&[]).await;
        let (id, secret, challenge) = device();
        let start = send(&s, "POST", "/user/sync/v1/oauth/start", json!({"provider":"google","app":"annotations","handoff_id":id,"challenge":challenge,"platform":"android"}), "203.0.113.1", None).await;
        assert_eq!(start.0, 200, "{}", start.1);
        let url = url::Url::parse(start.1["data"]["authorization_url"].as_str().unwrap()).unwrap();
        let redirect_to = url
            .query_pairs()
            .find(|(k, _)| k == "redirect_to")
            .unwrap()
            .1
            .into_owned();
        let state = url::Url::parse(&redirect_to)
            .unwrap()
            .query_pairs()
            .find(|(k, _)| k == "state")
            .unwrap()
            .1
            .into_owned();
        let stored = s
            .cache
            .get(&format!("oauth_state:{state}"), false)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(stored["handoff_id"], id.as_str());
        assert_eq!(stored["challenge"], challenge.as_str());
        assert_eq!(stored["platform"], "android");
        let cb = send(
            &s,
            "POST",
            "/user/sync/v1/oauth/callback",
            json!({"code":"fixture","state":state}),
            "203.0.113.1",
            None,
        )
        .await;
        assert_eq!(cb.0, 200, "{}", cb.1);
        assert_eq!(cb.1["message"], "Login complete. Return to the app.");
        assert!(cb.1["data"]["expires_at"].is_i64());
        assert_eq!(cb.1["data"].as_object().unwrap().len(), 1);
        assert_eq!(
            send(
                &s,
                "POST",
                "/user/sync/v1/oauth/callback",
                json!({"code":"fixture","state":state}),
                "203.0.113.1",
                None
            )
            .await
            .0,
            400
        );
        assert_eq!(
            finish(&s, "annotations", &id, &secret, "203.0.113.9")
                .await
                .0,
            200
        );
        task.abort();
    }

    #[tokio::test]
    async fn cache_compare_and_swap_is_conditional_and_msgpack_stable() {
        let c = dal::cache::Cache::new("memory://", "").await.unwrap();
        let v = json!({"status":"done","expires_at":1_800_000_000i64,"used_at":null,"user":{"id":3,"email":"a@b.c"}});
        c.set("h", v.clone(), 60, true).await.unwrap();
        let mut next = v.clone();
        next["status"] = json!("used");
        assert!(
            !c.compare_and_swap("h", &next, v.clone(), None, None)
                .await
                .unwrap()
        );
        assert!(
            c.compare_and_swap("h", &v, next.clone(), None, Some(("s", json!(1), 60)))
                .await
                .unwrap()
        );
        assert_eq!(c.get("s", false).await.unwrap(), Some(json!(1)));
        // A second swap from the old value loses, and an existing second key blocks the swap.
        assert!(
            !c.compare_and_swap("h", &v, next.clone(), None, None)
                .await
                .unwrap()
        );
        assert!(
            !c.compare_and_swap("h", &next, v.clone(), None, Some(("s", json!(2), 60)))
                .await
                .unwrap()
        );
        assert!(
            !c.compare_and_swap("missing", &v, next.clone(), None, None)
                .await
                .unwrap()
        );
        // The Valkey adapter compares encoded bytes: decoding and encoding again must not change them.
        let bytes = rmp_serde::to_vec_named(&v).unwrap();
        let back: Value = rmp_serde::from_slice(&bytes).unwrap();
        assert_eq!(rmp_serde::to_vec_named(&back).unwrap(), bytes);
    }
}

// Real Valkey check of the EVAL compare-and-swap path. Runs only when TEST_VALKEY_URL points
// at a disposable loopback instance (never the services' Valkey or Redis on port 6379).
mod valkey_handoff {
    use super::*;
    use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
    use domain::auth::{self, HandoffFailure, HandoffRequest};
    use sha2::{Digest, Sha256};

    fn test_url() -> Option<String> {
        let url = std::env::var("TEST_VALKEY_URL").ok()?;
        let parsed = url::Url::parse(&url).expect("TEST_VALKEY_URL");
        assert_eq!(
            parsed.host_str(),
            Some("127.0.0.1"),
            "loopback test instance only"
        );
        assert_ne!(
            parsed.port(),
            Some(6379),
            "never the services' Valkey or Redis"
        );
        Some(url)
    }
    struct Valkey {
        s: domain::State,
        raw: redis::aio::ConnectionManager,
        ns: String,
    }
    async fn valkey(url: &str, extra: &[(&str, &str)]) -> Valkey {
        let mut s = state().await;
        let ns = format!("test64:{}:", auth::token(8));
        s.cache = dal::cache::Cache::new(url, &ns).await.unwrap();
        let mut values = (*s.settings.values).clone();
        for (k, v) in extra {
            values.insert((*k).into(), (*v).into());
        }
        s.settings.values = Arc::new(values);
        let raw = redis::Client::open(url)
            .unwrap()
            .get_connection_manager()
            .await
            .unwrap();
        Valkey { s, raw, ns }
    }
    impl Valkey {
        async fn ttl(&self, key: &str) -> i64 {
            let mut c = self.raw.clone();
            redis::cmd("TTL")
                .arg(format!("{}{key}", self.ns))
                .query_async(&mut c)
                .await
                .unwrap()
        }
        async fn sessions(&self) -> Vec<String> {
            let mut c = self.raw.clone();
            redis::cmd("KEYS")
                .arg(format!("{}exchange_auth_app:*", self.ns))
                .query_async(&mut c)
                .await
                .unwrap()
        }
        async fn record(&self, id: &str) -> Value {
            self.s
                .cache
                .get(&format!("handoff:{id}"), false)
                .await
                .unwrap()
                .unwrap()
        }
        async fn cleanup(&self) {
            let mut c = self.raw.clone();
            let keys: Vec<String> = redis::cmd("KEYS")
                .arg(format!("{}*", self.ns))
                .query_async(&mut c)
                .await
                .unwrap();
            if !keys.is_empty() {
                let _: u64 = redis::cmd("DEL")
                    .arg(keys)
                    .query_async(&mut c)
                    .await
                    .unwrap();
            }
        }
    }
    fn device() -> (HandoffRequest, String) {
        let secret: [u8; 32] = rand::random();
        (
            HandoffRequest {
                id: URL_SAFE_NO_PAD.encode(rand::random::<[u8; 32]>()),
                challenge: URL_SAFE_NO_PAD.encode(Sha256::digest(secret)),
                platform: "linux".into(),
            },
            URL_SAFE_NO_PAD.encode(secret),
        )
    }
    fn user() -> Value {
        json!({"app":"annotations","provider":"supabase","id":7,"uuid_id":"u7","email":"valkey@example.test","access_level":3,"is_active":true,"provider_user_id":"p7"})
    }
    async fn store(v: &Valkey, h: &HandoffRequest, ip: &str) -> anyhow::Result<i64> {
        auth::store_handoff(
            &v.s,
            "annotations",
            h,
            user(),
            ip.parse().unwrap(),
            Value::Null,
        )
        .await
    }
    async fn finish(
        v: &Valkey,
        h: &HandoffRequest,
        secret: &str,
        ip: &str,
    ) -> Result<Value, HandoffFailure> {
        let mut headers = axum::http::HeaderMap::new();
        headers.insert("cf-connecting-ip", ip.parse().unwrap());
        auth::finish_handoff(
            &v.s,
            &json!({"app":"annotations","handoff_id":h.id,"secret":secret}),
            &headers,
            "127.0.0.1",
        )
        .await
        .map_err(|e| *e.downcast_ref::<HandoffFailure>().expect("handoff answer"))
    }

    #[tokio::test]
    async fn valkey_store_finish_retry_and_session_renewal() {
        let Some(url) = test_url() else {
            eprintln!("TEST_VALKEY_URL not set: Valkey integration test skipped");
            return;
        };
        let v = valkey(&url, &[]).await;
        let (h, secret) = device();
        // SET NX handoff store with the 30 minute record TTL.
        assert!(store(&v, &h, "203.0.113.10").await.is_ok());
        let ttl = v.ttl(&format!("handoff:{}", h.id)).await;
        assert!((1795..=1800).contains(&ttl), "record ttl {ttl}");
        assert_eq!(
            store(&v, &h, "203.0.113.10")
                .await
                .unwrap_err()
                .downcast_ref::<HandoffFailure>(),
            Some(&HandoffFailure::Used)
        );
        assert_eq!(v.record(&h.id).await["status"], "done");
        // Finish success through EVAL: status used, record TTL kept, session created.
        let done = finish(&v, &h, &secret, "203.0.113.99").await.unwrap();
        let sid = done["session_id"].as_str().unwrap().to_owned();
        let record = v.record(&h.id).await;
        assert_eq!(record["status"], "used");
        assert_eq!(record["session_id"], sid.as_str());
        let ttl = v.ttl(&format!("handoff:{}", h.id)).await;
        assert!((1790..=1800).contains(&ttl), "KEEPTTL kept {ttl}");
        let session_ttl = v.ttl(&format!("exchange_auth_app:{sid}")).await;
        assert!(session_ttl > 30 * 86400 - 10, "session ttl {session_ttl}");
        // Retry window: same secret and network give the same session; wrong network is used.
        assert_eq!(
            finish(&v, &h, &secret, "203.0.113.5").await.unwrap()["session_id"],
            sid.as_str()
        );
        assert_eq!(
            finish(&v, &h, &secret, "198.51.100.5").await,
            Err(HandoffFailure::Used)
        );
        assert_eq!(v.sessions().await.len(), 1);
        // Native session renewal through EVAL with a new TTL.
        let key = format!("exchange_auth_app:{sid}");
        let mut u = v.s.cache.get(&key, false).await.unwrap().unwrap();
        let at = auth::now();
        u["last_used_at"] = json!(at - 86400);
        v.s.cache.set(&key, u, 60, false).await.unwrap();
        let mut hm = axum::http::HeaderMap::new();
        hm.insert("cookie", format!("sid={sid}").parse().unwrap());
        let renewed = auth::session(&v.s, &hm).await.unwrap().unwrap();
        assert!(renewed["last_used_at"].as_i64().unwrap() >= at);
        assert!(v.ttl(&key).await > 30 * 86400 - 10);
        // Revoked session: the retry answers used and never restores it.
        v.s.cache.delete(&key).await.unwrap();
        assert_eq!(
            finish(&v, &h, &secret, "203.0.113.5").await,
            Err(HandoffFailure::Used)
        );
        assert!(v.sessions().await.is_empty());
        v.cleanup().await;
    }

    #[tokio::test]
    async fn valkey_concurrent_finishes_create_one_session() {
        let Some(url) = test_url() else {
            eprintln!("TEST_VALKEY_URL not set: Valkey integration test skipped");
            return;
        };
        // Without a retry window exactly one concurrent finish wins.
        let v = valkey(&url, &[("HANDOFF_RETRY_SECONDS", "0")]).await;
        let (h, secret) = device();
        store(&v, &h, "203.0.113.10").await.unwrap();
        let results = futures_util::future::join_all(
            (0..16).map(|_| finish(&v, &h, &secret, "203.0.113.10")),
        )
        .await;
        assert_eq!(
            results.iter().filter(|r| r.is_ok()).count(),
            1,
            "{results:?}"
        );
        assert!(
            results
                .iter()
                .all(|r| r.is_ok() || *r == Err(HandoffFailure::Used))
        );
        assert_eq!(v.sessions().await.len(), 1);
        v.cleanup().await;
        // With the retry window the losers get the winner's session, still only one session.
        let v = valkey(&url, &[]).await;
        let (h, secret) = device();
        store(&v, &h, "203.0.113.10").await.unwrap();
        let results = futures_util::future::join_all(
            (0..16).map(|_| finish(&v, &h, &secret, "203.0.113.10")),
        )
        .await;
        let ids: std::collections::HashSet<String> = results
            .iter()
            .map(|r| {
                r.as_ref().unwrap()["session_id"]
                    .as_str()
                    .unwrap()
                    .to_owned()
            })
            .collect();
        assert_eq!(ids.len(), 1);
        assert_eq!(v.sessions().await.len(), 1);
        v.cleanup().await;
    }

    #[tokio::test]
    async fn valkey_expired_and_network_refusal_keep_the_record() {
        let Some(url) = test_url() else {
            eprintln!("TEST_VALKEY_URL not set: Valkey integration test skipped");
            return;
        };
        let v = valkey(&url, &[("HANDOFF_VALID_SECONDS", "0")]).await;
        let (h, secret) = device();
        store(&v, &h, "203.0.113.10").await.unwrap();
        assert_eq!(
            finish(&v, &h, &secret, "203.0.113.10").await,
            Err(HandoffFailure::Expired)
        );
        assert_eq!(v.record(&h.id).await["status"], "expired");
        assert!(v.ttl(&format!("handoff:{}", h.id)).await > 1790);
        assert_eq!(
            finish(&v, &h, &secret, "203.0.113.10").await,
            Err(HandoffFailure::Expired)
        );
        assert!(v.sessions().await.is_empty());
        v.cleanup().await;
        let v = valkey(&url, &[]).await;
        let (h, secret) = device();
        store(&v, &h, "203.0.113.10").await.unwrap();
        assert_eq!(
            finish(&v, &h, &secret, "198.51.100.10").await,
            Err(HandoffFailure::RefusedNetwork)
        );
        assert_eq!(v.record(&h.id).await["status"], "used");
        assert_eq!(
            finish(&v, &h, &secret, "198.51.100.10").await,
            Err(HandoffFailure::Used)
        );
        assert_eq!(
            finish(&v, &h, &secret, "203.0.113.10").await,
            Err(HandoffFailure::Used)
        );
        assert!(v.sessions().await.is_empty());
        v.cleanup().await;
    }
}

mod browser_continuation {
    use super::*;
    use axum::http::HeaderMap;
    use domain::services::browser_handoff::{self, Failure};
    const ORIGIN: &str = "https://auth.asodya.com";
    const CSRF: &str = "source-csrf";
    fn headers(sid: Option<&str>, csrf: Option<&str>) -> HeaderMap {
        let mut h = HeaderMap::new();
        h.insert("origin", ORIGIN.parse().unwrap());
        let mut cookie = String::new();
        if let Some(sid) = sid {
            cookie.push_str(&format!("sid={sid}; "));
        }
        if let Some(csrf) = csrf {
            cookie.push_str(&format!("csrf={csrf}; "));
            h.insert("x-csrf-token", csrf.parse().unwrap());
        }
        h.insert("cookie", cookie.parse().unwrap());
        h
    }
    async fn setup() -> domain::State {
        let mut s = state().await;
        let mut values = (*s.settings.values).clone();
        values.insert("ENVIRONMENT".into(), "production".into());
        s.settings.values = Arc::new(values);
        let at = domain::auth::now();
        s.cache.set("exchange_auth_app:native-a", json!({"session_id":"native-a","native":true,"created_at":at,"last_used_at":at,"user_id":1,"user_uuid_id":"user-a","email":"a@example.test","provider_user_id":"provider-a","access_level":3,"csrf_token":CSRF}), 90000, false).await.unwrap();
        s
    }
    async fn web(s: &domain::State, user: &str) {
        s.cache.set("exchange_auth_app:web", json!({"session_id":"web","user_id":2,"user_uuid_id":user,"email":"browser@example.test","provider_user_id":"provider-web","access_level":3,"csrf_token":"web-csrf"}), 90000, false).await.unwrap();
    }
    async fn create(s: &domain::State) -> (String, Value) {
        let result = browser_handoff::create(s, &headers(Some("native-a"), Some(CSRF)), &json!({"action":"create_browser_handoff","target_app":"certifications","study_id":"prepared-study"})).await.unwrap();
        let url = url::Url::parse(result["launch_url"].as_str().unwrap()).unwrap();
        assert_eq!(url.path(), "/continue");
        assert_eq!(url.query_pairs().count(), 1);
        let (name, handoff) = url.query_pairs().next().unwrap();
        assert_eq!(name, "handoff_id");
        assert!(url.fragment().is_none());
        assert!(!result.to_string().contains("native-a"));
        (handoff.into_owned(), result)
    }
    fn browser_headers(preview: &browser_handoff::Preview, initial: &HeaderMap) -> HeaderMap {
        let mut h = initial.clone();
        h.insert(
            "cookie",
            format!(
                "{}; browser_handoff={}; csrf={}",
                domain::auth::header(initial, "cookie"),
                preview.browser_cookie,
                preview.csrf_cookie
            )
            .parse()
            .unwrap(),
        );
        h.insert("x-csrf-token", preview.csrf_cookie.parse().unwrap());
        h
    }
    fn redeem(id: &str, preview: &browser_handoff::Preview) -> Value {
        json!({"action":"redeem_browser_handoff","handoff_id":id,"browser_state":preview.data["browser_state"]})
    }
    fn failed(error: anyhow::Error, failure: Failure) {
        assert_eq!(error.downcast_ref::<Failure>(), Some(&failure), "{error}");
    }
    async fn mutate(s: &domain::State, id: &str, field: &str, value: Value) {
        let key = format!("handoff:browser:{id}");
        let mut record = s.cache.get(&key, false).await.unwrap().unwrap();
        record[field] = value;
        s.cache.set(&key, record, 1800, false).await.unwrap();
    }

    #[tokio::test]
    async fn anonymous_preview_then_one_use_normal_web_session() {
        let s = setup().await;
        let (id, created) = create(&s).await;
        assert!(created["expires_at"].as_i64().unwrap() <= domain::auth::now() + 300);
        let initial = headers(None, None);
        let preview = browser_handoff::preview(&s, &initial, &id).await.unwrap();
        assert_eq!(preview.data["account"]["email"], "a@example.test");
        assert_eq!(preview.data["account_mismatch"], false);
        assert!(preview.data["current_account"].is_null());
        for forbidden in ["session_id", "csrf_token", "source_session", "sources"] {
            assert!(preview.data.get(forbidden).is_none());
        }
        let h = browser_headers(&preview, &initial);
        let body = redeem(&id, &preview);
        let result = browser_handoff::redeem(&s, &h, &body).await.unwrap();
        assert_eq!(
            result.target_url,
            "https://certifications.asodya.com/studies/prepared-study"
        );
        let u = result.session.unwrap();
        assert_eq!(u["user_uuid_id"], "user-a");
        assert!(u.get("native").is_none());
        assert!(
            s.cache
                .get(
                    &format!("exchange_auth_app:{}", u["session_id"].as_str().unwrap()),
                    false
                )
                .await
                .unwrap()
                .is_some()
        );
        failed(
            browser_handoff::redeem(&s, &h, &body).await.err().unwrap(),
            Failure::Used,
        );
        assert!(
            s.cache
                .get("exchange_auth_app:native-a", false)
                .await
                .unwrap()
                .is_some()
        );
    }
    #[tokio::test]
    async fn same_account_reuses_browser_session_and_different_account_requires_confirmation() {
        let s = setup().await;
        for (user, mismatch) in [("user-a", false), ("user-b", true)] {
            web(&s, user).await;
            let (id, _) = create(&s).await;
            let initial = headers(Some("web"), Some("web-csrf"));
            let preview = browser_handoff::preview(&s, &initial, &id).await.unwrap();
            assert_eq!(preview.data["account_mismatch"], mismatch);
            let h = browser_headers(&preview, &initial);
            let mut body = redeem(&id, &preview);
            if mismatch {
                failed(
                    browser_handoff::redeem(&s, &h, &body).await.err().unwrap(),
                    Failure::AccountMismatch,
                );
                assert_eq!(
                    s.cache
                        .get("exchange_auth_app:web", false)
                        .await
                        .unwrap()
                        .unwrap()["user_uuid_id"],
                    "user-b"
                );
                body["confirm_account_switch"] = json!(true);
            }
            let result = browser_handoff::redeem(&s, &h, &body).await.unwrap();
            assert_eq!(result.session.is_some(), mismatch);
            if mismatch {
                assert_eq!(result.session.unwrap()["user_uuid_id"], "user-a");
            }
        }
    }
    #[tokio::test]
    async fn source_session_csrf_native_type_and_request_bindings_are_required() {
        let s = setup().await;
        let body =
            json!({"action":"create_browser_handoff","target_app":"certifications","study_id":"s"});
        failed(
            browser_handoff::create(&s, &headers(None, None), &body)
                .await
                .err()
                .unwrap(),
            Failure::Authentication,
        );
        failed(
            browser_handoff::create(&s, &headers(Some("native-a"), None), &body)
                .await
                .err()
                .unwrap(),
            Failure::Authentication,
        );
        web(&s, "user-a").await;
        failed(
            browser_handoff::create(&s, &headers(Some("web"), Some("web-csrf")), &body)
                .await
                .err()
                .unwrap(),
            Failure::Authentication,
        );
        for (field, value) in [
            ("target_app", json!("reports")),
            ("study_id", json!("../other?owner=attacker")),
            ("user_id", json!(99)),
        ] {
            let mut changed = body.clone();
            changed[field] = value;
            failed(
                browser_handoff::create(&s, &headers(Some("native-a"), Some(CSRF)), &changed)
                    .await
                    .err()
                    .unwrap(),
                Failure::Invalid,
            );
        }
        let (id, _) = create(&s).await;
        let initial = headers(None, None);
        let preview = browser_handoff::preview(&s, &initial, &id).await.unwrap();
        let good = browser_headers(&preview, &initial);
        let body = redeem(&id, &preview);
        let mut bad = good.clone();
        bad.insert("origin", "https://reports.asodya.com".parse().unwrap());
        failed(
            browser_handoff::redeem(&s, &bad, &body)
                .await
                .err()
                .unwrap(),
            Failure::Origin,
        );
        let mut bad = good.clone();
        bad.remove("x-csrf-token");
        failed(
            browser_handoff::redeem(&s, &bad, &body)
                .await
                .err()
                .unwrap(),
            Failure::Binding,
        );
        let mut bad = good.clone();
        bad.insert(
            "cookie",
            format!("csrf={}", preview.csrf_cookie).parse().unwrap(),
        );
        failed(
            browser_handoff::redeem(&s, &bad, &body)
                .await
                .err()
                .unwrap(),
            Failure::Binding,
        );
        let mut bad_body = body.clone();
        bad_body["browser_state"] = json!(domain::auth::token(32));
        failed(
            browser_handoff::redeem(&s, &good, &bad_body)
                .await
                .err()
                .unwrap(),
            Failure::Binding,
        );
        bad_body = body.clone();
        bad_body["target_app"] = json!("reports");
        failed(
            browser_handoff::redeem(&s, &good, &bad_body)
                .await
                .err()
                .unwrap(),
            Failure::Invalid,
        );
        // Preview may refresh a binding only in the same cookie store.
        failed(
            browser_handoff::preview(&s, &initial, &id)
                .await
                .err()
                .unwrap(),
            Failure::Binding,
        );
        let renewed = browser_handoff::preview(&s, &good, &id).await.unwrap();
        failed(
            browser_handoff::redeem(&s, &good, &body)
                .await
                .err()
                .unwrap(),
            Failure::Binding,
        );
        let h = browser_headers(&renewed, &initial);
        assert!(
            browser_handoff::redeem(&s, &h, &redeem(&id, &renewed))
                .await
                .is_ok()
        );
    }
    #[tokio::test]
    async fn revoked_source_expiry_purpose_and_target_changes_are_refused() {
        let s = setup().await;
        for (field, value, expected) in [
            ("expires_at", json!(0), Failure::Expired),
            ("purpose", json!("native_login"), Failure::Invalid),
            ("target_app", json!("reports"), Failure::Invalid),
            (
                "target_url",
                json!("https://evil.example/"),
                Failure::Invalid,
            ),
            ("user_uuid_id", json!("wrong-user"), Failure::Authentication),
        ] {
            let (id, _) = create(&s).await;
            mutate(&s, &id, field, value).await;
            failed(
                browser_handoff::preview(&s, &headers(None, None), &id)
                    .await
                    .err()
                    .unwrap(),
                expected,
            );
        }
        let (id, _) = create(&s).await;
        let initial = headers(None, None);
        let preview = browser_handoff::preview(&s, &initial, &id).await.unwrap();
        s.cache.delete("exchange_auth_app:native-a").await.unwrap();
        failed(
            browser_handoff::redeem(
                &s,
                &browser_headers(&preview, &initial),
                &redeem(&id, &preview),
            )
            .await
            .err()
            .unwrap(),
            Failure::Authentication,
        );
    }
    #[tokio::test]
    async fn native_and_bound_browser_cancellation_are_terminal_and_user_scoped() {
        let s = setup().await;
        for from_browser in [false, true] {
            let (id, _) = create(&s).await;
            let initial = headers(None, None);
            let preview = browser_handoff::preview(&s, &initial, &id).await.unwrap();
            let h = browser_headers(&preview, &initial);
            let mut cancel = json!({"action":"cancel_browser_handoff","handoff_id":id});
            if from_browser {
                cancel["browser_state"] = preview.data["browser_state"].clone();
            }
            let native_headers = headers(Some("native-a"), Some(CSRF));
            browser_handoff::cancel(&s, if from_browser { &h } else { &native_headers }, &cancel)
                .await
                .unwrap();
            failed(
                browser_handoff::redeem(&s, &h, &redeem(&id, &preview))
                    .await
                    .err()
                    .unwrap(),
                Failure::Cancelled,
            );
        }
        let (id, _) = create(&s).await;
        web(&s, "wrong-user").await;
        failed(
            browser_handoff::cancel(
                &s,
                &headers(Some("web"), Some("web-csrf")),
                &json!({"action":"cancel_browser_handoff","handoff_id":id}),
            )
            .await
            .err()
            .unwrap(),
            Failure::Authentication,
        );
    }
    #[tokio::test]
    async fn changed_browser_identity_needs_a_fresh_preview_and_concurrent_redeem_has_one_winner() {
        let s = setup().await;
        let (id, _) = create(&s).await;
        let initial = headers(None, None);
        let preview = browser_handoff::preview(&s, &initial, &id).await.unwrap();
        let mut h = browser_headers(&preview, &initial);
        web(&s, "user-b").await;
        h.insert(
            "cookie",
            format!(
                "sid=web; browser_handoff={}; csrf={}",
                preview.browser_cookie, preview.csrf_cookie
            )
            .parse()
            .unwrap(),
        );
        failed(
            browser_handoff::redeem(&s, &h, &redeem(&id, &preview))
                .await
                .err()
                .unwrap(),
            Failure::Binding,
        );
        let h = browser_headers(&preview, &initial);
        let body = redeem(&id, &preview);
        let (a, b) = tokio::join!(
            browser_handoff::redeem(&s, &h, &body),
            browser_handoff::redeem(&s, &h, &body)
        );
        assert_ne!(a.is_ok(), b.is_ok());
    }
    #[tokio::test]
    async fn disabled_flag_and_native_artifact_namespace_do_not_fall_through() {
        let mut s = setup().await;
        let (id, _) = create(&s).await;
        let initial = headers(None, None);
        let preview = browser_handoff::preview(&s, &initial, &id).await.unwrap();
        let mut values = (*s.settings.values).clone();
        values.insert("NATIVE_HANDOFF_ENABLED".into(), "false".into());
        s.settings.values = Arc::new(values);
        failed(
            browser_handoff::preview(&s, &initial, &id)
                .await
                .err()
                .unwrap(),
            Failure::Disabled,
        );
        failed(
            browser_handoff::redeem(
                &s,
                &browser_headers(&preview, &initial),
                &redeem(&id, &preview),
            )
            .await
            .err()
            .unwrap(),
            Failure::Disabled,
        );
        failed(
            browser_handoff::cancel(
                &s,
                &headers(Some("native-a"), Some(CSRF)),
                &json!({"action":"cancel_browser_handoff","handoff_id":id}),
            )
            .await
            .err()
            .unwrap(),
            Failure::Disabled,
        );
        let s = setup().await;
        let native_id = domain::auth::token(32);
        s.cache
            .set(
                &format!("handoff:{native_id}"),
                json!({"status":"done","purpose":"native_login"}),
                1800,
                false,
            )
            .await
            .unwrap();
        failed(
            browser_handoff::preview(&s, &initial, &native_id)
                .await
                .err()
                .unwrap(),
            Failure::Expired,
        );
        // The delivered native Finish still reads only its own namespace.
        let (browser_id, _) = create(&s).await;
        let result = domain::auth::finish_handoff(
            &s,
            &json!({"app":"annotations","handoff_id":browser_id,"secret":domain::auth::token(32)}),
            &HeaderMap::new(),
            "127.0.0.1",
        )
        .await
        .err()
        .unwrap();
        assert_eq!(
            result.downcast_ref::<domain::auth::HandoffFailure>(),
            Some(&domain::auth::HandoffFailure::NotFinished)
        );
    }

    #[tokio::test]
    async fn browser_continuation_valkey_atomic_redeem_and_original_ttl() {
        let Ok(url) = std::env::var("TEST_VALKEY_URL") else {
            return;
        };
        let parsed = url::Url::parse(&url).unwrap();
        assert_eq!(parsed.host_str(), Some("127.0.0.1"));
        assert!(
            parsed
                .port()
                .is_some_and(|port| port >= 1024 && port != 6379)
        );
        let mut s = setup().await;
        let source = s
            .cache
            .get("exchange_auth_app:native-a", false)
            .await
            .unwrap()
            .unwrap();
        let namespace = format!("test65:{}:", domain::auth::token(12));
        s.cache = dal::cache::Cache::new(&url, &namespace).await.unwrap();
        s.cache
            .set("exchange_auth_app:native-a", source, 90000, true)
            .await
            .unwrap();
        let mut raw = redis::Client::open(url)
            .unwrap()
            .get_connection_manager()
            .await
            .unwrap();
        let (id, _) = create(&s).await;
        let handoff_key = format!("{namespace}handoff:browser:{id}");
        let before: i64 = redis::cmd("TTL")
            .arg(&handoff_key)
            .query_async(&mut raw)
            .await
            .unwrap();
        assert!((1790..=1800).contains(&before));
        let initial = headers(None, None);
        let preview = browser_handoff::preview(&s, &initial, &id).await.unwrap();
        let h = browser_headers(&preview, &initial);
        let body = redeem(&id, &preview);
        let mut tasks = tokio::task::JoinSet::new();
        for _ in 0..16 {
            let (s, h, body) = (s.clone(), h.clone(), body.clone());
            tasks.spawn(async move { browser_handoff::redeem(&s, &h, &body).await });
        }
        let mut winners = 0;
        while let Some(result) = tasks.join_next().await {
            match result.unwrap() {
                Ok(_) => winners += 1,
                Err(error) => failed(error, Failure::Used),
            }
        }
        assert_eq!(winners, 1);
        let after: i64 = redis::cmd("TTL")
            .arg(&handoff_key)
            .query_async(&mut raw)
            .await
            .unwrap();
        assert!(after <= before && after >= before - 5);
        let keys: Vec<String> = redis::cmd("KEYS")
            .arg(format!("{namespace}exchange_auth_app:*"))
            .query_async(&mut raw)
            .await
            .unwrap();
        assert_eq!(keys.len(), 2, "one native and one new browser session");
        let record = s
            .cache
            .get(&format!("handoff:browser:{id}"), false)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(record["status"], "used");
        // Remove only this test's unique namespace; never flush the instance.
        let keys: Vec<String> = redis::cmd("KEYS")
            .arg(format!("{namespace}*"))
            .query_async(&mut raw)
            .await
            .unwrap();
        let _: u64 = redis::cmd("DEL")
            .arg(keys)
            .query_async(&mut raw)
            .await
            .unwrap();
    }

    async fn request(
        s: domain::State,
        method: &str,
        path: &str,
        body: Value,
        h: &HeaderMap,
    ) -> (StatusCode, HeaderMap, Value) {
        let mut req = Request::builder()
            .method(method)
            .uri(path)
            .header("host", "api.asodya.com")
            .header("x-forwarded-proto", "https");
        for (k, v) in h {
            req = req.header(k, v);
        }
        let mut req = req
            .body(Body::from(serde_json::to_vec(&body).unwrap()))
            .unwrap();
        req.extensions_mut().insert(ConnectInfo(
            "127.0.0.1:5000".parse::<std::net::SocketAddr>().unwrap(),
        ));
        let r = presentation::router(s).oneshot(req).await.unwrap();
        let status = r.status();
        let headers = r.headers().clone();
        let body: Value =
            serde_json::from_slice(&to_bytes(r.into_body(), 65536).await.unwrap()).unwrap();
        (status, headers, body)
    }
    #[tokio::test]
    async fn http_preview_sets_binding_cookies_and_redeem_sets_only_web_credentials_in_cookies() {
        let s = setup().await;
        let (status,_,created)=request(s.clone(),"POST","/apps/api/v1/exchange",json!({"action":"create_browser_handoff","target_app":"certifications","study_id":"study"}),&headers(Some("native-a"),Some(CSRF))).await;
        assert_eq!(status, 200);
        let launch = url::Url::parse(created["data"]["launch_url"].as_str().unwrap()).unwrap();
        let query = launch.query().unwrap();
        let path = format!("/apps/api/v1/exchange?{query}");
        let (status, response_headers, preview) =
            request(s.clone(), "GET", &path, Value::Null, &headers(None, None)).await;
        assert_eq!(status, 200, "{preview}");
        assert_eq!(response_headers["cache-control"], "no-store");
        assert_eq!(response_headers["referrer-policy"], "no-referrer");
        let cookies: Vec<&str> = response_headers
            .get_all("set-cookie")
            .iter()
            .map(|v| v.to_str().unwrap())
            .collect();
        assert!(cookies.iter().any(|c| c.starts_with("browser_handoff=")
            && c.contains("HttpOnly")
            && c.contains("Secure")));
        assert!(
            cookies
                .iter()
                .any(|c| c.starts_with("csrf=") && !c.contains("HttpOnly"))
        );
        let mut h = headers(None, None);
        let cookie = cookies
            .iter()
            .map(|c| c.split(';').next().unwrap())
            .collect::<Vec<_>>()
            .join("; ");
        h.insert("cookie", cookie.parse().unwrap());
        let csrf = domain::auth::cookie(&h, "csrf").unwrap();
        h.insert("x-csrf-token", csrf.parse().unwrap());
        let id = launch.query_pairs().next().unwrap().1.into_owned();
        let (status,response_headers,result)=request(s,"POST","/apps/api/v1/exchange",json!({"action":"redeem_browser_handoff","handoff_id":id,"browser_state":preview["data"]["browser_state"]}),&h).await;
        assert_eq!(status, 200, "{result}");
        assert_eq!(
            result["data"]["target_url"],
            "https://certifications.asodya.com/studies/study"
        );
        assert_eq!(result["data"].as_object().unwrap().len(), 1);
        let cookies: Vec<&str> = response_headers
            .get_all("set-cookie")
            .iter()
            .map(|v| v.to_str().unwrap())
            .collect();
        assert!(
            cookies
                .iter()
                .any(|c| c.starts_with("sid=") && c.contains("HttpOnly"))
        );
        assert_eq!(response_headers["cache-control"], "no-store");
    }
}

mod central_plans {
    use super::*;
    use domain::{
        models::plans::{Membership, Update},
        services::plans,
    };
    const PUBLIC: &str = "/apps/api/v1/plans?app_id=certifications";
    const ADMIN: &str = "/apps/api/v1/admin";
    const ADMIN_HEADERS: &[(&str, &str)] = &[("authorization", "test-admin")];
    async fn setup() -> domain::State {
        let s = state().await;
        let dal::database::Database::Sqlite(pool) = &s.db else {
            unreachable!()
        };
        sqlx::raw_sql(&include_str!("../migrations/001_app_catalog.sql").replace("public.", ""))
            .execute(pool)
            .await
            .unwrap();
        let schema = include_str!("../migrations/004_app_plans.sql").replace("public.", "");
        sqlx::raw_sql(&schema).execute(pool).await.unwrap();
        sqlx::raw_sql(&schema).execute(pool).await.unwrap();
        assert_eq!(
            sqlx::query_scalar::<_, i64>("SELECT count(*) FROM app_plans")
                .fetch_one(pool)
                .await
                .unwrap(),
            0
        );
        sqlx::query("INSERT INTO defaultdb_app(id,name,is_active) VALUES('certifications','Certifications',true),('annotations','Annotations',true),('inactive','Inactive',false)").execute(pool).await.unwrap();
        s
    }
    fn plan(app: &str, code: &str, active: bool) -> Value {
        json!({"app_id":app,"code":code,"name":"Public display name","description":"Description","is_active":active})
    }
    async fn create(s: &domain::State, kind: &str, body: Value) -> Value {
        let (status, result) = call(
            s.clone(),
            "POST",
            &format!("{ADMIN}/{kind}"),
            body,
            ADMIN_HEADERS,
        )
        .await;
        assert_eq!(status, 201, "{result}");
        result["data"].clone()
    }
    #[tokio::test]
    async fn public_returns_only_active_free_plans_of_active_app_and_live_features() {
        let s = setup().await;
        assert_eq!(
            call(s.clone(), "GET", PUBLIC, json!({}), &[]).await.1["data"],
            json!([])
        );
        let free = create(&s, "plans", plan("certifications", "free", true)).await;
        create(&s, "plans", plan("certifications", "future", false)).await;
        create(&s, "plans", plan("annotations", "free", true)).await;
        create(&s, "plans", plan("inactive", "free", true)).await;
        let feature = create(&s, "features", plan("certifications", "search", true)).await;
        let hidden = create(&s, "features", plan("certifications", "draft", false)).await;
        for feature in [&feature, &hidden] {
            create(
                &s,
                "plan-features",
                json!({"plan_id":free["id"],"feature_id":feature["id"]}),
            )
            .await;
        }
        let (status, result) = call(s.clone(), "GET", PUBLIC, json!({}), &[]).await;
        assert_eq!(status, 200);
        assert_eq!(result["data"].as_array().unwrap().len(), 1);
        assert_eq!(result["data"][0]["code"], "free");
        assert_eq!(result["data"][0]["name"], "Public display name");
        assert_eq!(result["data"][0]["features"].as_array().unwrap().len(), 1);
        assert_eq!(result["data"][0]["features"][0]["id"], feature["id"]);
        let path = format!("{ADMIN}/features/{}", feature["id"].as_str().unwrap());
        assert_eq!(
            call(
                s.clone(),
                "PATCH",
                &path,
                json!({"is_active":false}),
                ADMIN_HEADERS
            )
            .await
            .0,
            200
        );
        assert_eq!(
            call(s.clone(), "GET", PUBLIC, json!({}), &[]).await.1["data"][0]["features"],
            json!([])
        );
        let path = format!("{ADMIN}/plans/{}", free["id"].as_str().unwrap());
        assert_eq!(
            call(
                s.clone(),
                "PATCH",
                &path,
                json!({"is_active":false}),
                ADMIN_HEADERS
            )
            .await
            .0,
            200
        );
        assert_eq!(
            call(s.clone(), "GET", PUBLIC, json!({}), &[]).await.1["data"],
            json!([])
        );
        assert_eq!(
            call(
                s.clone(),
                "GET",
                "/apps/api/v1/plans?app_id=inactive",
                json!({}),
                &[]
            )
            .await
            .1["data"],
            json!([])
        );
        let (_, admin) = call(
            s,
            "GET",
            &format!("{ADMIN}/plans?app_id=certifications"),
            json!({}),
            ADMIN_HEADERS,
        )
        .await;
        assert_eq!(admin["data"].as_array().unwrap().len(), 2);
    }
    #[tokio::test]
    async fn only_stable_free_code_can_be_active_and_invalid_authority_fields_are_rejected() {
        let s = setup().await;
        let (status, error) = call(
            s.clone(),
            "POST",
            &format!("{ADMIN}/plans"),
            plan("certifications", "paid", true),
            ADMIN_HEADERS,
        )
        .await;
        assert_eq!(status, 400);
        assert_eq!(error["data"]["code"], "ONLY_FREE_PLAN_ACTIVE");
        let future = create(&s, "plans", plan("certifications", "future", false)).await;
        let path = format!("{ADMIN}/plans/{}", future["id"].as_str().unwrap());
        assert_eq!(
            call(
                s.clone(),
                "PATCH",
                &path,
                json!({"is_active":true}),
                ADMIN_HEADERS
            )
            .await
            .1["data"]["code"],
            "ONLY_FREE_PLAN_ACTIVE"
        );
        for payload in [
            json!({"app_id":"annotations"}),
            json!({"code":"free"}),
            json!({"owner_id":"someone"}),
            json!({}),
            json!({"name":"   "}),
        ] {
            assert_eq!(
                call(s.clone(), "PATCH", &path, payload, ADMIN_HEADERS)
                    .await
                    .0,
                400
            );
        }
        let mut claimed = plan("certifications", "free", true);
        claimed["access_level"] = json!(1);
        assert_eq!(
            call(
                s.clone(),
                "POST",
                &format!("{ADMIN}/plans"),
                claimed,
                ADMIN_HEADERS
            )
            .await
            .0,
            400
        );
        let unknown = call(
            s.clone(),
            "POST",
            &format!("{ADMIN}/plans"),
            plan("missing", "free", true),
            ADMIN_HEADERS,
        )
        .await;
        assert_eq!(unknown.0, 404);
        assert_eq!(unknown.1["data"]["code"], "PLAN_APP_NOT_FOUND");
        let free = create(&s, "plans", plan("certifications", "free", true)).await;
        assert_eq!(
            call(
                s.clone(),
                "POST",
                &format!("{ADMIN}/plans"),
                plan("certifications", "free", true),
                ADMIN_HEADERS
            )
            .await
            .0,
            409
        );
        let path = format!("{ADMIN}/plans/{}", free["id"].as_str().unwrap());
        let (_, renamed) = call(
            s.clone(),
            "PATCH",
            &path,
            json!({"name":"Gratuito"}),
            ADMIN_HEADERS,
        )
        .await;
        assert_eq!(renamed["data"]["code"], "free");
        assert_eq!(renamed["data"]["is_active"], true);
        for query in [
            "",
            "?app_id=",
            "?app_id=certifications&app_id=annotations",
            "?app_id=certifications&owner_id=other",
        ] {
            assert_eq!(
                call(
                    s.clone(),
                    "GET",
                    &format!("/apps/api/v1/plans{query}"),
                    json!({}),
                    &[]
                )
                .await
                .0,
                400
            );
        }
    }
    #[tokio::test]
    async fn cross_app_memberships_are_refused_and_deletes_remove_only_related_rows() {
        let s = setup().await;
        let free = create(&s, "plans", plan("certifications", "free", true)).await;
        let local = create(&s, "features", plan("certifications", "search", true)).await;
        let other = create(&s, "features", plan("annotations", "search", true)).await;
        let pair = json!({"plan_id":free["id"],"feature_id":local["id"]});
        let path = format!("{ADMIN}/plan-features");
        let (status, error) = call(
            s.clone(),
            "POST",
            &path,
            json!({"plan_id":free["id"],"feature_id":other["id"]}),
            ADMIN_HEADERS,
        )
        .await;
        assert_eq!(status, 400);
        assert_eq!(error["data"]["code"], "PLAN_FEATURE_APP_MISMATCH");
        create(&s, "plan-features", pair.clone()).await;
        assert_eq!(
            call(s.clone(), "POST", &path, pair, ADMIN_HEADERS).await.0,
            409
        );
        let pair_path = format!(
            "{ADMIN}/plan-features/{}/{}",
            free["id"].as_str().unwrap(),
            local["id"].as_str().unwrap()
        );
        assert_eq!(
            call(s.clone(), "DELETE", &pair_path, json!({}), ADMIN_HEADERS)
                .await
                .0,
            200
        );
        assert_eq!(
            call(s.clone(), "DELETE", &pair_path, json!({}), ADMIN_HEADERS)
                .await
                .0,
            404
        );
        create(
            &s,
            "plan-features",
            json!({"plan_id":free["id"],"feature_id":local["id"]}),
        )
        .await;
        let feature_path = format!("{ADMIN}/features/{}", local["id"].as_str().unwrap());
        assert_eq!(
            call(s.clone(), "DELETE", &feature_path, json!({}), ADMIN_HEADERS)
                .await
                .0,
            200
        );
        assert_eq!(
            call(s.clone(), "GET", PUBLIC, json!({}), &[]).await.1["data"][0]["features"],
            json!([])
        );
        let plan_path = format!("{ADMIN}/plans/{}", free["id"].as_str().unwrap());
        assert_eq!(
            call(s.clone(), "DELETE", &plan_path, json!({}), ADMIN_HEADERS)
                .await
                .0,
            200
        );
        assert_eq!(
            call(s.clone(), "GET", PUBLIC, json!({}), &[]).await.1["data"],
            json!([])
        );
        let (_, result) = call(
            s,
            "GET",
            &format!("{ADMIN}/features?app_id=annotations"),
            json!({}),
            ADMIN_HEADERS,
        )
        .await;
        assert_eq!(result["data"][0]["id"], other["id"]);
    }
    #[tokio::test]
    async fn central_admin_level_and_mutation_csrf_precede_body_validation() {
        let s = setup().await;
        s.cache
            .set(
                "exchange_auth_app:normal",
                json!({"session_id":"normal","access_level":3,"csrf_token":"c"}),
                60,
                false,
            )
            .await
            .unwrap();
        s.cache
            .set(
                "exchange_auth_app:admin",
                json!({"session_id":"admin","access_level":1,"csrf_token":"c"}),
                60,
                false,
            )
            .await
            .unwrap();
        let normal = &[("cookie", "sid=normal; csrf=c"), ("x-csrf-token", "c")];
        for (method, path) in [
            ("GET", format!("{ADMIN}/plans?app_id=certifications")),
            ("POST", format!("{ADMIN}/plans")),
            ("PATCH", format!("{ADMIN}/plans/invalid")),
            ("DELETE", format!("{ADMIN}/features/invalid")),
            ("POST", format!("{ADMIN}/plan-features")),
        ] {
            assert_eq!(
                call(s.clone(), method, &path, json!({"access_level":1}), normal)
                    .await
                    .0,
                403
            );
            assert_eq!(call(s.clone(), method, &path, json!({}), &[]).await.0, 403);
        }
        let path = format!("{ADMIN}/plans");
        assert_eq!(
            call(
                s.clone(),
                "POST",
                &path,
                plan("certifications", "free", true),
                &[("cookie", "sid=admin; csrf=c")]
            )
            .await
            .0,
            403
        );
        assert_eq!(
            call(
                s.clone(),
                "POST",
                &path,
                plan("certifications", "free", true),
                &[("cookie", "sid=admin; csrf=c"), ("x-csrf-token", "c")]
            )
            .await
            .0,
            201
        );
        assert_eq!(call(s, "GET", PUBLIC, json!({}), &[]).await.0, 200);
    }
    #[tokio::test]
    async fn unavailable_schema_does_not_create_or_seed_it_at_request_time() {
        let s = state().await;
        let (status, error) = call(s.clone(), "GET", PUBLIC, json!({}), &[]).await;
        assert_eq!(status, 503);
        assert_eq!(error["data"]["code"], "PLAN_SERVICE_UNAVAILABLE");
        assert!(!error.to_string().contains("SELECT"));
        let dal::database::Database::Sqlite(pool) = &s.db else {
            unreachable!()
        };
        assert_eq!(
            sqlx::query_scalar::<_, i64>(
                "SELECT count(*) FROM sqlite_master WHERE name='app_plans'"
            )
            .fetch_one(pool)
            .await
            .unwrap(),
            0
        );
    }
    #[tokio::test]
    async fn postgres_plans_schema_and_queries_on_disposable_test_database() {
        let Ok(connection) = std::env::var("TEST_PLANS_PG_URL") else {
            return;
        };
        let parsed = url::Url::parse(&connection).unwrap();
        assert_eq!(parsed.host_str(), Some("127.0.0.1"));
        assert!(
            parsed
                .port()
                .is_some_and(|port| port >= 1024 && port != 5432)
        );
        assert_eq!(
            parsed.path(),
            "/gateway66_test",
            "disposable named test database only"
        );
        let pool = sqlx::PgPool::connect(&connection).await.unwrap();
        for _ in 0..2 {
            sqlx::raw_sql(include_str!("../migrations/001_app_catalog.sql"))
                .execute(&pool)
                .await
                .unwrap();
            sqlx::raw_sql(include_str!("../migrations/004_app_plans.sql"))
                .execute(&pool)
                .await
                .unwrap();
        }
        let app = format!("plan-test-{}", uuid::Uuid::new_v4().simple());
        sqlx::query("INSERT INTO defaultdb_app(id,name,is_active) VALUES($1,'Test',true)")
            .bind(&app)
            .execute(&pool)
            .await
            .unwrap();
        let mut s = state().await;
        s.db = dal::database::Database::Pg(pool.clone());
        let free = plans::create_plan(
            &s,
            serde_json::from_value(plan(&app, "free", true)).unwrap(),
        )
        .await
        .unwrap();
        let feature = plans::create_feature(
            &s,
            serde_json::from_value(plan(&app, "search", true)).unwrap(),
        )
        .await
        .unwrap();
        plans::attach(
            &s,
            &Membership {
                plan_id: free.id.clone(),
                feature_id: feature.id.clone(),
            },
        )
        .await
        .unwrap();
        let result = plans::plans(&s, &app, true).await.unwrap();
        assert_eq!(result.len(), 1);
        assert_eq!(result[0].features[0].id, feature.id);
        assert!(sqlx::query("INSERT INTO app_plans(id,app_id,code,name,is_active) VALUES('bad',$1,'paid','Paid',true)").bind(&app).execute(&pool).await.is_err());
        plans::update_plan(
            &s,
            &free.id,
            Update {
                is_active: Some(false),
                ..Default::default()
            },
        )
        .await
        .unwrap();
        assert!(plans::plans(&s, &app, true).await.unwrap().is_empty());
        plans::delete_feature(&s, &feature.id).await.unwrap();
        plans::delete_plan(&s, &free.id).await.unwrap();
        sqlx::query("DELETE FROM defaultdb_app WHERE id=$1")
            .bind(&app)
            .execute(&pool)
            .await
            .unwrap();
        let forbidden:i64=sqlx::query_scalar("SELECT count(*) FROM information_schema.columns WHERE table_schema='public' AND table_name IN ('app_plans','app_features','plan_features') AND (data_type IN ('json','jsonb','ARRAY'))").fetch_one(&pool).await.unwrap();
        assert_eq!(forbidden, 0);
    }
}
mod central_waitlist {
    use super::*;
    use domain::{
        models::waitlist::{Filter, Join, StatusUpdate},
        services::waitlist,
    };
    const PUBLIC: &str = "/apps/api/v1/waitlist";
    const ADMIN: &str = "/apps/api/v1/admin/waitlist";
    const ADMIN_HEADERS: &[(&str, &str)] = &[("authorization", "test-admin")];
    const PLAN: &str = "11111111-1111-4111-8111-111111111111";
    async fn setup() -> domain::State {
        let s = state().await;
        let dal::database::Database::Sqlite(pool) = &s.db else {
            unreachable!()
        };
        sqlx::query("CREATE UNIQUE INDEX user_uuid_fixture ON defaultdb_user(uuid_id)")
            .execute(pool)
            .await
            .unwrap();
        for schema in [
            include_str!("../migrations/001_app_catalog.sql"),
            include_str!("../migrations/004_app_plans.sql"),
            include_str!("../migrations/005_central_waitlist.sql"),
            include_str!("../migrations/005_central_waitlist.sql"),
        ] {
            sqlx::raw_sql(&schema.replace("public.", ""))
                .execute(pool)
                .await
                .unwrap();
        }
        sqlx::raw_sql(&format!("INSERT INTO defaultdb_app(id,name,is_active) VALUES('certifications','Certifications',true),('annotations','Annotations',true),('inactive','Inactive',false);
            INSERT INTO app_plans(id,app_id,code,name,is_active) VALUES('{PLAN}','certifications','free','Free',true),('other-plan','annotations','pro','Pro',false),('future','certifications','pro','Pro',false);
            INSERT INTO app_features(id,app_id,code,name) VALUES('feature','certifications','search','Search');
            INSERT INTO defaultdb_user(id,uuid_id,email,access_level,is_active) VALUES(1,'user-1','person@example.test',3,1);")).execute(pool).await.unwrap();
        s
    }
    fn join(app: &str, kind: &str, target: &str, email: &str) -> Value {
        json!({"app_id":app,"target_type":kind,"target":target,"email":email})
    }
    async fn post(
        s: &domain::State,
        body: Value,
        ip: &str,
        extra: &[(&str, &str)],
    ) -> (StatusCode, Value) {
        let mut headers = vec![("cf-connecting-ip", ip)];
        headers.extend_from_slice(extra);
        call(s.clone(), "POST", PUBLIC, body, &headers).await
    }
    async fn rows(s: &domain::State) -> Vec<(String, String, Option<String>)> {
        let dal::database::Database::Sqlite(pool) = &s.db else {
            unreachable!()
        };
        sqlx::query_as(
            "SELECT email,target_type,user_id FROM app_waitlist_entries ORDER BY email,target_type",
        )
        .fetch_all(pool)
        .await
        .unwrap()
    }
    #[tokio::test]
    async fn public_join_is_duplicate_safe_and_never_hints_at_existing_emails() {
        let s = setup().await;
        let first = post(
            &s,
            join("certifications", "plan", "free", "Person@Example.test"),
            "192.0.2.1",
            &[],
        )
        .await;
        assert_eq!(first.0, 202, "{}", first.1);
        let again = post(
            &s,
            join("certifications", "plan", "free", " person@example.TEST "),
            "192.0.2.2",
            &[],
        )
        .await;
        assert_eq!((again.0, &again.1), (first.0, &first.1));
        assert_eq!(
            first.1,
            json!({"message":"Waitlist request received.","data":null})
        );
        let other = post(
            &s,
            join("certifications", "plan", "free", "new@example.test"),
            "192.0.2.3",
            &[],
        )
        .await;
        assert_eq!((other.0, &other.1), (first.0, &first.1));
        for (body, ip) in [
            (
                join("certifications", "plan", "pro", "other@example.test"),
                "192.0.2.4",
            ),
            (
                join("certifications", "feature", "search", "person@example.test"),
                "192.0.2.5",
            ),
            (
                join(
                    "certifications",
                    "interest",
                    "launch-news",
                    "other@example.test",
                ),
                "192.0.2.6",
            ),
        ] {
            assert_eq!(post(&s, body, ip, &[]).await.0, 202);
        }
        let stored = rows(&s).await;
        assert_eq!(stored.len(), 5);
        assert_eq!(
            stored
                .iter()
                .filter(|r| r.0 == "person@example.test")
                .count(),
            2
        );
        assert!(stored.iter().all(|r| r.2.is_none()));
        let cache_header = Request::builder()
            .method("POST")
            .uri(PUBLIC)
            .header("x-forwarded-for", "192.0.2.7")
            .body(Body::from(
                join("certifications", "plan", "free", "z@example.test").to_string(),
            ))
            .map(|mut r| {
                r.extensions_mut().insert(ConnectInfo(
                    "127.0.0.1:5000".parse::<std::net::SocketAddr>().unwrap(),
                ));
                r
            })
            .unwrap();
        let r = presentation::router(s.clone())
            .oneshot(cache_header)
            .await
            .unwrap();
        assert_eq!(r.headers()["cache-control"], "no-store");
    }
    #[tokio::test]
    async fn public_join_validates_app_target_and_fields() {
        let s = setup().await;
        let cases = [
            (
                join("missing", "plan", "free", "a@example.test"),
                404,
                "WAITLIST_APP_NOT_FOUND",
            ),
            (
                join("inactive", "interest", "news", "a@example.test"),
                404,
                "WAITLIST_APP_NOT_FOUND",
            ),
            (
                join("certifications", "plan", "missing", "a@example.test"),
                404,
                "WAITLIST_TARGET_NOT_FOUND",
            ),
            (
                join("annotations", "plan", "free", "a@example.test"),
                404,
                "WAITLIST_TARGET_NOT_FOUND",
            ),
            (
                join("annotations", "feature", "search", "a@example.test"),
                404,
                "WAITLIST_TARGET_NOT_FOUND",
            ),
            (
                join("certifications", "plan", "free", "not-an-email"),
                400,
                "INVALID_WAITLIST_DATA",
            ),
            (
                join("certifications", "billing", "free", "a@example.test"),
                400,
                "INVALID_WAITLIST_DATA",
            ),
            (
                join("certifications", "interest", "Bad Code", "a@example.test"),
                400,
                "INVALID_WAITLIST_DATA",
            ),
            (
                json!({"app_id":"certifications","target_type":"plan","target":"free","email":"a@example.test","user_id":"user-1"}),
                400,
                "INVALID_WAITLIST_DATA",
            ),
            (
                json!({"app_id":"certifications","email":"a@example.test"}),
                400,
                "INVALID_WAITLIST_DATA",
            ),
        ];
        for (n, (mut body, status, code)) in cases.into_iter().enumerate() {
            if body["email"] == "a@example.test" {
                body["email"] = json!(format!("a{n}@example.test"));
            }
            let (got, result) = post(&s, body, &format!("198.51.100.{n}"), &[]).await;
            assert_eq!(
                (got.as_u16(), result["data"]["code"].as_str()),
                (status, Some(code)),
                "{result}"
            );
        }
        assert!(rows(&s).await.is_empty());
        assert_eq!(call(s.clone(), "GET", PUBLIC, json!({}), &[]).await.0, 405);
    }
    #[tokio::test]
    async fn public_join_uses_the_gateway_rate_limit_per_email_and_ip() {
        let s = setup().await;
        for n in 0..3 {
            let ip = format!("203.0.113.{n}");
            assert_eq!(
                post(
                    &s,
                    join("certifications", "interest", "news", "busy@example.test"),
                    &ip,
                    &[]
                )
                .await
                .0,
                202
            );
        }
        let (status, result) = post(
            &s,
            join("certifications", "interest", "news", "busy@example.test"),
            "203.0.113.9",
            &[],
        )
        .await;
        assert_eq!(status, 429);
        assert_eq!(result["data"]["code"], "WAITLIST_RATE_LIMITED");
        for n in 0..5 {
            let email = format!("ip{n}@example.test");
            assert_eq!(
                post(
                    &s,
                    join("certifications", "interest", "news", &email),
                    "203.0.113.50",
                    &[]
                )
                .await
                .0,
                202
            );
        }
        assert_eq!(
            post(
                &s,
                join("certifications", "interest", "news", "ip9@example.test"),
                "203.0.113.50",
                &[]
            )
            .await
            .0,
            429
        );
    }
    /// Sends a public join from a chosen socket peer, so the trusted client IP rule is tested.
    async fn post_from(
        s: &domain::State,
        email: &str,
        peer: &str,
        headers: &[(&str, &str)],
    ) -> (StatusCode, Value) {
        let mut req = Request::builder().method("POST").uri(PUBLIC);
        for (k, v) in headers {
            req = req.header(*k, *v)
        }
        let mut req = req
            .body(Body::from(
                join("certifications", "interest", "news", email).to_string(),
            ))
            .unwrap();
        req.extensions_mut()
            .insert(ConnectInfo(std::net::SocketAddr::new(
                peer.parse().unwrap(),
                5000,
            )));
        let r = presentation::router(s.clone()).oneshot(req).await.unwrap();
        let status = r.status();
        let b = to_bytes(r.into_body(), 65536).await.unwrap();
        (status, serde_json::from_slice(&b).unwrap_or(Value::Null))
    }
    #[tokio::test]
    async fn direct_client_cannot_escape_the_ip_limit_with_x_forwarded_for() {
        let s = setup().await;
        for n in 0..5 {
            let forwarded = format!("192.0.2.{n}");
            let (status, body) = post_from(
                &s,
                &format!("direct{n}@example.test"),
                "198.51.100.20",
                &[("x-forwarded-for", forwarded.as_str())],
            )
            .await;
            assert_eq!(status, 202, "{body}");
        }
        let (status, body) = post_from(
            &s,
            "direct9@example.test",
            "198.51.100.20",
            &[("x-forwarded-for", "192.0.2.99")],
        )
        .await;
        assert_eq!(status, 429);
        assert_eq!(body["data"]["code"], "WAITLIST_RATE_LIMITED");
        // The same spoofed header from the local tunnel is ignored too.
        for n in 0..5 {
            let forwarded = format!("192.0.2.{}", 100 + n);
            let email = format!("tunnel{n}@example.test");
            let headers = [("x-forwarded-for", forwarded.as_str())];
            assert_eq!(post_from(&s, &email, "127.0.0.1", &headers).await.0, 202);
        }
        let headers = [("x-forwarded-for", "192.0.2.200")];
        let blocked = post_from(&s, "tunnel9@example.test", "127.0.0.1", &headers).await;
        assert_eq!(blocked.0, 429);
    }
    #[tokio::test]
    async fn loopback_proxy_keys_the_limit_by_cf_connecting_ip() {
        let s = setup().await;
        for n in 0..5 {
            let email = format!("proxied{n}@example.test");
            let headers = [("cf-connecting-ip", "203.0.113.60")];
            assert_eq!(post_from(&s, &email, "127.0.0.1", &headers).await.0, 202);
        }
        let headers = [("cf-connecting-ip", "203.0.113.60")];
        let blocked = post_from(&s, "proxied9@example.test", "127.0.0.1", &headers).await;
        assert_eq!(blocked.0, 429);
        assert_eq!(blocked.1["data"]["code"], "WAITLIST_RATE_LIMITED");
        // Another client behind the same tunnel has its own key.
        let headers = [("cf-connecting-ip", "203.0.113.61")];
        let other = post_from(&s, "other-client@example.test", "127.0.0.1", &headers).await;
        assert_eq!(other.0, 202, "{}", other.1);
        let ipv6 = [("cf-connecting-ip", "2001:db8::61")];
        let other = post_from(&s, "ipv6-client@example.test", "::1", &ipv6).await;
        assert_eq!(other.0, 202, "{}", other.1);
    }
    #[tokio::test]
    async fn non_loopback_peer_is_keyed_by_its_socket_address() {
        let s = setup().await;
        for n in 0..5 {
            let claimed = format!("203.0.113.{}", 70 + n);
            let email = format!("remote{n}@example.test");
            let headers = [("cf-connecting-ip", claimed.as_str())];
            let (status, body) = post_from(&s, &email, "198.51.100.30", &headers).await;
            assert_eq!(status, 202, "{body}");
        }
        let headers = [("cf-connecting-ip", "203.0.113.99")];
        let blocked = post_from(&s, "remote9@example.test", "198.51.100.30", &headers).await;
        assert_eq!(blocked.0, 429);
        assert_eq!(blocked.1["data"]["code"], "WAITLIST_RATE_LIMITED");
        // A different socket peer still has its own budget.
        let other = post_from(&s, "remote-other@example.test", "198.51.100.31", &headers).await;
        assert_eq!(other.0, 202, "{}", other.1);
    }
    #[tokio::test]
    async fn sign_in_rate_key_uses_the_trusted_client_ip() {
        use axum::http::HeaderMap;
        let s = state().await;
        let mut spoofed = HeaderMap::new();
        for n in 0..5 {
            spoofed.insert("x-forwarded-for", format!("192.0.2.{n}").parse().unwrap());
            domain::auth::rate(&s, &spoofed, "198.51.100.40", "login", None, false)
                .await
                .unwrap();
        }
        spoofed.insert("x-forwarded-for", "192.0.2.77".parse().unwrap());
        let error = domain::auth::rate(&s, &spoofed, "198.51.100.40", "login", None, false)
            .await
            .unwrap_err();
        assert!(error.to_string().starts_with("Too many login"));
        let mut tunnel = HeaderMap::new();
        tunnel.insert("cf-connecting-ip", "203.0.113.80".parse().unwrap());
        domain::auth::rate(&s, &tunnel, "127.0.0.1", "login", None, false)
            .await
            .unwrap();
        assert_eq!(
            domain::auth::request_ip(&tunnel, "127.0.0.1".parse().unwrap()).to_string(),
            "203.0.113.80"
        );
        assert_eq!(
            domain::auth::request_ip(&tunnel, "198.51.100.40".parse().unwrap()).to_string(),
            "198.51.100.40"
        );
        assert_eq!(
            domain::auth::request_ip(&spoofed, "127.0.0.1".parse().unwrap()).to_string(),
            "127.0.0.1"
        );
    }
    #[tokio::test]
    async fn session_user_is_linked_only_to_their_own_email() {
        let s = setup().await;
        s.cache
            .set(
                "exchange_auth_app:person",
                json!({"user_uuid_id":"user-1","email":"Person@example.test","access_level":3,"csrf_token":"c"}),
                60,
                false,
            )
            .await
            .unwrap();
        let session = [("cookie", "sid=person")];
        assert_eq!(
            post(
                &s,
                join("certifications", "interest", "news", "person@example.test"),
                "192.0.2.10",
                &[]
            )
            .await
            .0,
            202
        );
        assert_eq!(
            post(
                &s,
                join("certifications", "interest", "news", "person@example.test"),
                "192.0.2.11",
                &session
            )
            .await
            .0,
            202
        );
        assert_eq!(
            post(
                &s,
                join("certifications", "plan", "free", "someone@example.test"),
                "192.0.2.12",
                &session
            )
            .await
            .0,
            202
        );
        assert_eq!(
            post(
                &s,
                join("certifications", "plan", "free", "person@example.test"),
                "192.0.2.13",
                &session
            )
            .await
            .0,
            202
        );
        let stored = rows(&s).await;
        assert_eq!(stored.len(), 3);
        for (email, _, user) in stored {
            assert_eq!(user.is_some(), email == "person@example.test", "{email}");
        }
    }
    #[tokio::test]
    async fn admin_lists_with_bounded_filters_and_updates_status() {
        let s = setup().await;
        for (n, body) in [
            join("certifications", "plan", "free", "a@example.test"),
            join("certifications", "plan", "free", "b@example.test"),
            join("certifications", "feature", "search", "a@example.test"),
            join("annotations", "interest", "news", "a@example.test"),
        ]
        .into_iter()
        .enumerate()
        {
            assert_eq!(post(&s, body, &format!("192.0.2.{n}"), &[]).await.0, 202);
        }
        let list = |query: &str| {
            let s = s.clone();
            let path = format!("{ADMIN}{query}");
            async move { call(s, "GET", &path, json!({}), ADMIN_HEADERS).await }
        };
        let (status, all) = list("").await;
        assert_eq!(status, 200);
        assert_eq!(all["data"].as_array().unwrap().len(), 4);
        let free = list("?app_id=certifications&target_type=plan&target=free&status=pending")
            .await
            .1;
        assert_eq!(free["data"].as_array().unwrap().len(), 2);
        assert_eq!(free["data"][0]["plan_id"], PLAN);
        assert_eq!(free["data"][0]["target"], "free");
        assert_eq!(
            list("?target=news").await.1["data"][0]["app_id"],
            "annotations"
        );
        assert_eq!(
            list("?limit=1&offset=1").await.1["data"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        assert_eq!(list("?offset=4").await.1["data"], json!([]));
        for query in [
            "?limit=0",
            "?limit=101",
            "?offset=-1",
            "?offset=10001",
            "?status=open",
            "?target_type=billing",
            "?owner=x",
            "?limit=x",
        ] {
            let (status, error) = list(query).await;
            assert_eq!(status, 400, "{query}");
            assert_eq!(error["data"]["code"], "INVALID_WAITLIST_DATA");
        }
        let id = free["data"][0]["id"].as_str().unwrap().to_owned();
        let path = format!("{ADMIN}/{id}");
        let (status, updated) = call(
            s.clone(),
            "PATCH",
            &path,
            json!({"status":"contacted"}),
            ADMIN_HEADERS,
        )
        .await;
        assert_eq!(status, 200, "{updated}");
        assert_eq!(updated["data"]["status"], "contacted");
        assert_eq!(updated["data"]["email"], free["data"][0]["email"]);
        assert_eq!(
            list("?status=contacted").await.1["data"]
                .as_array()
                .unwrap()
                .len(),
            1
        );
        for body in [
            json!({"status":"deleted"}),
            json!({"status":"pending","email":"x@example.test"}),
            json!({}),
        ] {
            assert_eq!(
                call(s.clone(), "PATCH", &path, body, ADMIN_HEADERS).await.0,
                400
            );
        }
        let missing = call(
            s.clone(),
            "PATCH",
            &format!("{ADMIN}/{}", uuid::Uuid::new_v4()),
            json!({"status":"declined"}),
            ADMIN_HEADERS,
        )
        .await;
        assert_eq!(
            (missing.0.as_u16(), missing.1["data"]["code"].as_str()),
            (404, Some("WAITLIST_ENTRY_NOT_FOUND"))
        );
        assert_eq!(
            call(s.clone(), "PUT", &path, json!({}), ADMIN_HEADERS)
                .await
                .0,
            405
        );
        let (status, conflict) = call(
            s.clone(),
            "DELETE",
            &format!("/apps/api/v1/admin/plans/{PLAN}"),
            json!({}),
            ADMIN_HEADERS,
        )
        .await;
        assert_eq!(
            (status.as_u16(), conflict["data"]["code"].as_str()),
            (409, Some("PLAN_RECORD_CONFLICT"))
        );
        assert_eq!(list("").await.1["data"].as_array().unwrap().len(), 4);
    }
    #[tokio::test]
    async fn admin_routes_use_the_central_administrator_guard_and_csrf() {
        let s = setup().await;
        for (sid, level) in [("user", 3), ("admin", 1)] {
            s.cache
                .set(
                    &format!("exchange_auth_app:{sid}"),
                    json!({"user_uuid_id":sid,"access_level":level,"csrf_token":"c"}),
                    60,
                    false,
                )
                .await
                .unwrap();
        }
        let path = format!("{ADMIN}/{}", uuid::Uuid::new_v4());
        let (status, error) = call(s.clone(), "GET", ADMIN, json!({}), &[]).await;
        assert_eq!(
            (status.as_u16(), error["data"]["code"].as_str()),
            (403, Some("AUTH_REQUIRED"))
        );
        let (status, error) = call(
            s.clone(),
            "GET",
            ADMIN,
            json!({}),
            &[("cookie", "sid=user")],
        )
        .await;
        assert_eq!(
            (status.as_u16(), error["data"]["code"].as_str()),
            (403, Some("ADMIN_REQUIRED"))
        );
        assert_eq!(
            call(
                s.clone(),
                "PATCH",
                &path,
                json!({"status":"declined"}),
                &[("cookie", "sid=user; csrf=c"), ("x-csrf-token", "c")]
            )
            .await
            .0,
            403
        );
        assert_eq!(
            call(
                s.clone(),
                "GET",
                ADMIN,
                json!({}),
                &[("cookie", "sid=admin")]
            )
            .await
            .0,
            200
        );
        let (status, error) = call(
            s.clone(),
            "PATCH",
            &path,
            json!({"status":"declined"}),
            &[("cookie", "sid=admin; csrf=c")],
        )
        .await;
        assert_eq!(
            (status.as_u16(), error["data"]["code"].as_str()),
            (403, Some("AUTH_REQUIRED"))
        );
        assert_eq!(
            call(
                s.clone(),
                "PATCH",
                &path,
                json!({"status":"declined"}),
                &[("cookie", "sid=admin; csrf=c"), ("x-csrf-token", "c")]
            )
            .await
            .0,
            404
        );
        assert_eq!(
            call(s.clone(), "PATCH", &path, json!("not an object"), &[])
                .await
                .0,
            403
        );
    }
    #[tokio::test]
    async fn schema_rejects_cross_app_mismatched_and_invalid_rows() {
        let s = setup().await;
        let dal::database::Database::Sqlite(pool) = &s.db else {
            unreachable!()
        };
        let insert = "INSERT INTO app_waitlist_entries(id,app_id,target_type,plan_id,feature_id,interest,email,status) VALUES";
        sqlx::query(&format!(
            "{insert}('ok','certifications','plan','{PLAN}',NULL,NULL,'a@example.test','pending')"
        ))
        .execute(pool)
        .await
        .unwrap();
        for values in [
            "('x1','annotations','plan','{PLAN}',NULL,NULL,'b@example.test','pending')",
            "('x2','certifications','plan','other-plan',NULL,NULL,'b@example.test','pending')",
            "('x3','certifications','feature',NULL,NULL,'news','b@example.test','pending')",
            "('x4','certifications','plan','{PLAN}','feature',NULL,'b@example.test','pending')",
            "('x5','certifications','interest',NULL,NULL,'news','b@example.test','open')",
            "('x6','certifications','interest',NULL,NULL,'news','B@example.test','pending')",
            "('x7','missing','interest',NULL,NULL,'news','b@example.test','pending')",
            "('x8','certifications','plan','{PLAN}',NULL,NULL,'a@example.test','pending')",
            "('x9','certifications','billing',NULL,NULL,'news','b@example.test','pending')",
        ] {
            let sql = format!("{insert}{}", values.replace("{PLAN}", PLAN));
            assert!(sqlx::query(&sql).execute(pool).await.is_err(), "{sql}");
        }
        assert!(sqlx::query("INSERT INTO app_waitlist_entries(id,app_id,target_type,interest,email,user_id) VALUES('x10','certifications','interest','news','c@example.test','nobody')").execute(pool).await.is_err());
        for column in sqlx::query_as::<_, (i64, String, String)>(
            "SELECT cid,name,type FROM pragma_table_info('app_waitlist_entries')",
        )
        .fetch_all(pool)
        .await
        .unwrap()
        {
            assert!(
                !["JSON", "JSONB", "ARRAY"].contains(&column.2.to_uppercase().as_str()),
                "{}",
                column.1
            );
        }
    }
    #[tokio::test]
    async fn missing_schema_is_not_created_at_request_time() {
        let s = state().await;
        let (status, error) = post(
            &s,
            join("certifications", "plan", "free", "a@example.test"),
            "192.0.2.1",
            &[],
        )
        .await;
        assert_eq!(status, 503);
        assert_eq!(error["data"]["code"], "WAITLIST_SERVICE_UNAVAILABLE");
        assert!(!error.to_string().contains("SELECT"));
        let (status, _) = call(s.clone(), "GET", ADMIN, json!({}), ADMIN_HEADERS).await;
        assert_eq!(status, 503);
        let dal::database::Database::Sqlite(pool) = &s.db else {
            unreachable!()
        };
        assert_eq!(
            sqlx::query_scalar::<_, i64>(
                "SELECT count(*) FROM sqlite_master WHERE name='app_waitlist_entries'"
            )
            .fetch_one(pool)
            .await
            .unwrap(),
            0
        );
    }
    #[tokio::test]
    async fn support_listing_is_filtered_paginated_and_owner_scoped_in_sql() {
        let s = state().await;
        let dal::database::Database::Sqlite(pool) = &s.db else {
            unreachable!()
        };
        sqlx::raw_sql(&include_str!("../migrations/001_app_catalog.sql").replace("public.", ""))
            .execute(pool)
            .await
            .unwrap();
        sqlx::raw_sql("INSERT INTO defaultdb_app(id,name) VALUES('reports','Reports'),('certifications','Certifications');
            INSERT INTO defaultdb_support_ticket(id,user_id,source_app,status,created_at,updated_at) VALUES('t1','a','reports','open','2026-01-01T00:00:00Z','2026-01-01T00:00:01Z'),('t2','a','certifications','closed','2026-01-01T00:00:00Z','2026-01-01T00:00:03Z'),('t3','b','reports','open','2026-01-01T00:00:00Z','2026-01-01T00:00:02Z')").execute(pool).await.unwrap();
        for (sid, user, level) in [("a", "a", 3), ("root", "root", 1)] {
            s.cache
                .set(
                    &format!("exchange_auth_app:{sid}"),
                    json!({"user_uuid_id":user,"access_level":level,"csrf_token":"c"}),
                    60,
                    false,
                )
                .await
                .unwrap();
        }
        let ids = |v: &Value| {
            v["data"]
                .as_array()
                .unwrap()
                .iter()
                .map(|t| t["id"].as_str().unwrap().to_owned())
                .collect::<Vec<_>>()
        };
        let get = |sid: &str, query: &str| {
            let cookie = format!("sid={sid}");
            let s = s.clone();
            let path = format!("/apps/support/v1/tickets{query}");
            async move { call(s, "GET", &path, json!({}), &[("cookie", cookie.as_str())]).await }
        };
        assert_eq!(ids(&get("a", "").await.1), ["t2", "t1"]);
        assert_eq!(ids(&get("root", "").await.1), ["t2", "t3", "t1"]);
        assert_eq!(
            ids(&get("root", "?source_app=%20Reports&status=open").await.1),
            ["t3", "t1"]
        );
        assert_eq!(ids(&get("root", "?limit=1&offset=1").await.1), ["t3"]);
        assert_eq!(ids(&get("a", "?status=closed").await.1), ["t2"]);
        assert_eq!(ids(&get("a", "?status=").await.1), ["t2", "t1"]);
        for query in ["?limit=0", "?limit=101", "?offset=10001", "?limit=x"] {
            assert_eq!(get("a", query).await.0, 422, "{query}");
        }
        assert_eq!(get("a", "?status=other").await.0, 400);
        s.cache
            .set(
                "exchange_auth_app:w",
                json!({"user_uuid_id":"a","access_level":3,"csrf_token":"c"}),
                60,
                false,
            )
            .await
            .unwrap();
        let (status, result) = call(
            s.clone(),
            "POST",
            "/apps/support/v1/tickets",
            json!({"source_app":"unknown","body":"Hello"}),
            &[
                ("content-type", "application/json"),
                ("cookie", "sid=w; csrf=c"),
                ("x-csrf-token", "c"),
            ],
        )
        .await;
        assert_eq!(status, 422, "{result}");
        assert_eq!(ids(&get("a", "").await.1).len(), 2);
    }
    #[tokio::test]
    async fn postgres_waitlist_and_support_constraints_on_disposable_test_database() {
        let Ok(connection) = std::env::var("TEST_WAITLIST_PG_URL") else {
            return;
        };
        let parsed = url::Url::parse(&connection).unwrap();
        assert_eq!(parsed.host_str(), Some("127.0.0.1"));
        assert!(
            parsed
                .port()
                .is_some_and(|port| port >= 1024 && port != 5432)
        );
        assert_eq!(
            parsed.path(),
            "/gateway57_test",
            "disposable named test database only"
        );
        let pool = sqlx::PgPool::connect(&connection).await.unwrap();
        sqlx::raw_sql("CREATE TABLE IF NOT EXISTS defaultdb_user(id SERIAL PRIMARY KEY,uuid_id VARCHAR(64) NOT NULL UNIQUE,email VARCHAR(320) NOT NULL UNIQUE,access_level INTEGER NOT NULL DEFAULT 3);
            CREATE TABLE IF NOT EXISTS defaultdb_support_ticket(id UUID PRIMARY KEY,user_id VARCHAR(64) NOT NULL,source_app VARCHAR(64) NOT NULL,status VARCHAR(32) NOT NULL DEFAULT 'open',created_at TIMESTAMPTZ NOT NULL DEFAULT now(),updated_at TIMESTAMPTZ NOT NULL DEFAULT now())").execute(&pool).await.unwrap();
        for _ in 0..2 {
            for schema in [
                include_str!("../migrations/001_app_catalog.sql"),
                include_str!("../migrations/004_app_plans.sql"),
                include_str!("../migrations/005_central_waitlist.sql"),
                include_str!("../migrations/006_support_ticket_constraints.sql"),
                include_str!("../migrations/008_support_ticket_metadata.sql"),
            ] {
                sqlx::raw_sql(schema).execute(&pool).await.unwrap();
            }
        }
        let app = format!("wl-{}", uuid::Uuid::new_v4().simple());
        let other = format!("wl-{}", uuid::Uuid::new_v4().simple());
        let user = uuid::Uuid::new_v4().simple().to_string();
        let email = format!("{user}@example.test");
        sqlx::query(
            "INSERT INTO defaultdb_app(id,name,is_active) VALUES($1,'Test',true),($2,'Other',true)",
        )
        .bind(&app)
        .bind(&other)
        .execute(&pool)
        .await
        .unwrap();
        sqlx::query("INSERT INTO defaultdb_user(uuid_id,email) VALUES($1,$2)")
            .bind(&user)
            .bind(&email)
            .execute(&pool)
            .await
            .unwrap();
        let plan = uuid::Uuid::new_v4().to_string();
        sqlx::query(
            "INSERT INTO app_plans(id,app_id,code,name,is_active) VALUES($1,$2,'free','Free',true)",
        )
        .bind(&plan)
        .bind(&app)
        .execute(&pool)
        .await
        .unwrap();
        let mut s = state().await;
        s.db = dal::database::Database::Pg(pool.clone());
        let request = |kind: &str, target: &str, mail: &str| Join {
            app_id: app.clone(),
            target_type: kind.into(),
            target: target.into(),
            email: mail.into(),
        };
        waitlist::join(
            &s,
            waitlist::validate(request("plan", "free", &email)).unwrap(),
            None,
        )
        .await
        .unwrap();
        waitlist::join(
            &s,
            waitlist::validate(request("plan", "free", &email.to_uppercase())).unwrap(),
            Some(user.clone()),
        )
        .await
        .unwrap();
        waitlist::join(
            &s,
            waitlist::validate(request("interest", "news", &email)).unwrap(),
            None,
        )
        .await
        .unwrap();
        let filter = |target: Option<&str>| Filter {
            app_id: Some(app.clone()),
            target: target.map(Into::into),
            ..Default::default()
        };
        let entries = waitlist::entries(&s, filter(None)).await.unwrap();
        assert_eq!(entries.len(), 2);
        let planned = waitlist::entries(&s, filter(Some("free"))).await.unwrap();
        assert_eq!(planned.len(), 1);
        assert_eq!(planned[0].user_id.as_deref(), Some(user.as_str()));
        assert_eq!(planned[0].plan_id.as_deref(), Some(plan.as_str()));
        let updated = waitlist::update(
            &s,
            &planned[0].id,
            StatusUpdate {
                status: "converted".into(),
            },
        )
        .await
        .unwrap();
        assert_eq!(updated.status, "converted");
        assert!(updated.updated_at >= updated.created_at);
        assert!(sqlx::query("INSERT INTO app_waitlist_entries(id,app_id,target_type,plan_id,email) VALUES('cross',$1,'plan',$2,'x@example.test')").bind(&other).bind(&plan).execute(&pool).await.is_err());
        assert!(
            sqlx::query("UPDATE app_waitlist_entries SET status='open' WHERE app_id=$1")
                .bind(&app)
                .execute(&pool)
                .await
                .is_err()
        );
        assert!(
            sqlx::query("DELETE FROM app_plans WHERE id=$1")
                .bind(&plan)
                .execute(&pool)
                .await
                .is_err()
        );
        let ticket = |source: &str, status: &str| {
            sqlx::query("INSERT INTO defaultdb_support_ticket(id,user_id,source_app,status) VALUES(CAST($1 AS UUID),$2,$3,$4)")
                .bind(uuid::Uuid::new_v4().to_string())
                .bind(user.clone())
                .bind(source.to_owned())
                .bind(status.to_owned())
        };
        ticket(&app, "open").execute(&pool).await.unwrap();
        ticket(&other, "closed").execute(&pool).await.unwrap();
        assert!(
            ticket("unregistered-app", "open")
                .execute(&pool)
                .await
                .is_err()
        );
        assert!(ticket(&app, "archived").execute(&pool).await.is_err());
        assert!(
            sqlx::query("INSERT INTO defaultdb_support_ticket(id,user_id,source_app,status) VALUES(CAST($1 AS UUID),'missing-user',$2,'open')")
                .bind(uuid::Uuid::new_v4().to_string())
                .bind(&app)
                .execute(&pool)
                .await
                .is_err()
        );
        let page =
            s.db.support_tickets(Some(&user), Some(&app), Some("open"), 50, 0)
                .await
                .unwrap();
        assert_eq!(page.len(), 1);
        assert_eq!(page[0]["source_app"], app.as_str());
        assert_eq!(
            s.db.support_tickets(Some(&user), None, None, 1, 1)
                .await
                .unwrap()
                .len(),
            1
        );
        assert!(
            s.db.support_tickets(Some("nobody"), None, None, 50, 0)
                .await
                .unwrap()
                .is_empty()
        );
        let forbidden: i64 = sqlx::query_scalar("SELECT count(*) FROM information_schema.columns WHERE table_schema='public' AND table_name IN ('app_waitlist_entries','defaultdb_support_ticket') AND data_type IN ('json','jsonb','ARRAY')").fetch_one(&pool).await.unwrap();
        assert_eq!(forbidden, 0);
        sqlx::query("DELETE FROM defaultdb_support_ticket WHERE user_id=$1")
            .bind(&user)
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query("DELETE FROM app_waitlist_entries WHERE app_id=$1")
            .bind(&app)
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query("DELETE FROM app_plans WHERE app_id=$1")
            .bind(&app)
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query("DELETE FROM defaultdb_app WHERE id IN ($1,$2)")
            .bind(&app)
            .bind(&other)
            .execute(&pool)
            .await
            .unwrap();
        sqlx::query("DELETE FROM defaultdb_user WHERE uuid_id=$1")
            .bind(&user)
            .execute(&pool)
            .await
            .unwrap();
    }
}

#[tokio::test]
async fn proxy_display_name_uses_current_account_and_strips_spoofed_headers() {
    use axum::{Router, extract::Request as Incoming, routing::any};
    let upstream = Router::new().fallback(any(|request: Incoming| async move {
        axum::Json(
            json!({"name": request.headers().get("x-display-name").map(|v| v.to_str().unwrap())}),
        )
    }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let task = tokio::spawn(async move {
        axum::serve(listener, upstream).await.unwrap();
    });
    let mut s = state().await;
    for app in ["CORTEX_UPSTREAM", "ANNOTATIONS_UPSTREAM", "DOMAIN_UPSTREAM"] {
        Arc::make_mut(&mut s.settings.values).insert(app.into(), format!("http://{address}"));
    }
    s.db.insert("defaultdb_user", &json!({"id":1,"uuid_id":"account"}))
        .await
        .unwrap();
    s.cache
        .set(
            "exchange_auth_app:named",
            json!({"user_id":1,"user_uuid_id":"account","access_level":1}),
            60,
            false,
        )
        .await
        .unwrap();
    for (first, last, expected) in [
        (json!("สมชาย"), json!("ใจดี"), Some("สมชาย ใจดี")),
        (json!("José"), json!("Gonçalves"), Some("José Gonçalves")),
        (json!(" A+%\r\n"), Value::Null, Some(" A+%\r\n")),
        (Value::Null, json!("Silva"), Some("Silva")),
        (json!(" "), Value::Null, None),
    ] {
        s.db.update(
            "defaultdb_user",
            &json!(1),
            &json!({"first_name":first,"last_name":last}),
        )
        .await
        .unwrap();
        for path in [
            "/apps/cortex/v1/private",
            "/apps/annotations/v1/admin/notes",
        ] {
            let (status, value) = call(
                s.clone(),
                "GET",
                path,
                json!({}),
                &[
                    ("cookie", "sid=named"),
                    ("x-display-name", "spoofed"),
                    ("X-Display-Name", "another-spoof"),
                ],
            )
            .await;
            assert_eq!(status, 200, "{path}");
            let decoded = value["name"].as_str().map(|v| {
                percent_encoding::percent_decode_str(v)
                    .decode_utf8()
                    .unwrap()
                    .into_owned()
            });
            assert_eq!(decoded.as_deref(), expected, "{path}");
        }
    }
    for path in ["/apps/domain/v1/projects", "/apps/annotations/v1/catalog"] {
        let (status, value) = call(
            s.clone(),
            "GET",
            path,
            json!({}),
            &[("x-display-name", "spoofed")],
        )
        .await;
        assert_eq!(status, 200, "{path}");
        assert!(value["name"].is_null(), "{path}");
    }
    task.abort();
}

#[tokio::test]
async fn generic_proxy_permission_headers_are_gateway_owned() {
    use axum::{Router, extract::Request as Incoming, routing::any};
    let upstream = Router::new().fallback(any(|request: Incoming| async move {
        let h=request.headers();
        axum::Json(json!({"access":h.get("x-access-level").map(|v|v.to_str().unwrap()),"admin":h.get("x-project-admin").map(|v|v.to_str().unwrap())}))
    }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let task = tokio::spawn(async move {
        axum::serve(listener, upstream).await.unwrap();
    });
    let mut s = state().await;
    Arc::make_mut(&mut s.settings.values)
        .insert("DOMAIN_UPSTREAM".into(), format!("http://{address}"));
    let fake = [
        ("x-access-level", "1"),
        ("X-Access-Level", "2"),
        ("x-project-admin", "true"),
        ("X-Project-Admin", "true"),
    ];
    let (status, value) = call(
        s.clone(),
        "GET",
        "/apps/domain/v1/projects",
        json!({}),
        &fake,
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(value, json!({"access":null,"admin":null}));
    let mut api_key = fake.to_vec();
    api_key.push(("authorization", "test-admin"));
    let (status, value) = call(
        s.clone(),
        "POST",
        "/apps/domain/v1/projects",
        json!({}),
        &api_key,
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(value, json!({"access":null,"admin":null}));
    s.cache
        .set(
            "exchange_auth_app:permissions",
            json!({"user_uuid_id":"account","access_level":3,"is_project_admin":false}),
            60,
            false,
        )
        .await
        .unwrap();
    let mut session = fake.to_vec();
    session.push(("cookie", "sid=permissions"));
    let (status, value) = call(
        s,
        "GET",
        "/apps/domain/v1/legal/status",
        json!({}),
        &session,
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(value, json!({"access":"3","admin":"false"}));
    task.abort();
}

#[tokio::test]
async fn cortex_apk_public_routes_proxy_availability_and_binary_contract() {
    use axum::{
        Router,
        extract::Request as Incoming,
        http::{Method, Response},
        response::IntoResponse,
        routing::get,
    };
    use std::sync::atomic::{AtomicBool, Ordering};

    let apk = b"PK\x03\x04apk-bytes".to_vec();
    let apk_for_fsm = apk.clone();
    let fsm_methods = Arc::new(std::sync::Mutex::new(Vec::<Method>::new()));
    let fsm_methods_for_handler = fsm_methods.clone();
    let fsm = Router::new().route(
        "/cortex/media/release-key",
        get(move |request: Incoming| {
            let apk = apk_for_fsm.clone();
            let fsm_methods = fsm_methods_for_handler.clone();
            async move {
                assert_eq!(request.method(), &Method::GET);
                fsm_methods.lock().unwrap().push(request.method().clone());
                assert_eq!(request.uri().path(), "/cortex/media/release-key");
                assert_eq!(
                    request.headers().get("authorization").unwrap(),
                    "Bearer cortex-fsm-test"
                );
                Response::builder()
                    .status(StatusCode::OK)
                    .header("content-type", "application/vnd.android.package-archive")
                    .header(
                        "content-disposition",
                        "attachment; filename=\"asodya-2.3.2.apk\"",
                    )
                    .header("content-length", apk.len().to_string())
                    .header(
                        "etag",
                        "\"d36ca291f8247b63404ce462f80ff04c6b650906605483370ddd02cd53e3aebd\"",
                    )
                    .body(Body::from(apk))
                    .unwrap()
            }
        })
        .head(|| async { StatusCode::METHOD_NOT_ALLOWED }),
    );
    let fsm_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let fsm_address = fsm_listener.local_addr().unwrap();
    let fsm_task = tokio::spawn(async move {
        axum::serve(fsm_listener, fsm).await.unwrap();
    });

    let probe_blocked = Arc::new(AtomicBool::new(false));
    let artifact_missing = Arc::new(AtomicBool::new(false));
    let cortex_head_seen = Arc::new(AtomicBool::new(false));
    let apk_for_cortex = apk.clone();
    let availability_handler = {
        let probe_blocked = probe_blocked.clone();
        move |request: Incoming| {
            let probe_blocked = probe_blocked.clone();
            async move {
                assert!(!request.headers().contains_key("authorization"));
                assert!(!request.headers().contains_key("cookie"));
                assert!(request.method() == Method::GET || request.method() == Method::HEAD);
                if probe_blocked.load(Ordering::SeqCst) {
                    return (
                        StatusCode::SERVICE_UNAVAILABLE,
                        axum::Json(json!({"message":"probe unavailable","data":null})),
                    )
                        .into_response();
                }
                axum::Json(json!({
                    "message": "Android APK availability",
                    "data": {
                        "available": true,
                        "version": "2.3.2",
                        "filename": "asodya-2.3.2.apk",
                        "size_bytes": 13,
                        "sha256": "d36ca291f8247b63404ce462f80ff04c6b650906605483370ddd02cd53e3aebd",
                        "download_path": "/apps/cortex/v1/downloads/android/apk"
                    }
                }))
                .into_response()
            }
        }
    };
    let download_handler = {
        let artifact_missing = artifact_missing.clone();
        let cortex_head_seen = cortex_head_seen.clone();
        let apk = apk_for_cortex.clone();
        move |request: Incoming| {
            let artifact_missing = artifact_missing.clone();
            let cortex_head_seen = cortex_head_seen.clone();
            let apk = apk.clone();
            async move {
                assert!(!request.headers().contains_key("authorization"));
                assert!(!request.headers().contains_key("cookie"));
                let is_head = request.method() == Method::HEAD;
                assert!(is_head || request.method() == Method::GET);
                if is_head {
                    cortex_head_seen.store(true, Ordering::SeqCst);
                }
                if artifact_missing.load(Ordering::SeqCst) {
                    return (
                        StatusCode::NOT_FOUND,
                        axum::Json(json!({"message":"APK unavailable","data":null})),
                    )
                        .into_response();
                }
                // FSM exposes authenticated GET only. Cortex resolves a gateway HEAD
                // with a backend GET probe and returns the same headers without a body.
                let fsm_method = Method::GET;
                let fsm_url = format!("http://{fsm_address}/cortex/media/release-key");
                let upstream = reqwest::Client::new()
                    .request(fsm_method, fsm_url)
                    .header("authorization", "Bearer cortex-fsm-test")
                    .send()
                    .await
                    .unwrap();
                let status = upstream.status();
                let headers = upstream.headers().clone();
                let body = if is_head {
                    assert_eq!(upstream.bytes().await.unwrap().as_ref(), apk.as_slice());
                    Body::empty()
                } else {
                    Body::from_stream(upstream.bytes_stream())
                };
                let mut response = Response::new(body);
                *response.status_mut() = status;
                *response.headers_mut() = headers;
                response
                    .headers_mut()
                    .insert("x-content-type-options", "nosniff".parse().unwrap());
                response.headers_mut().insert(
                    "content-security-policy",
                    "sandbox; default-src 'none'".parse().unwrap(),
                );
                response
                    .headers_mut()
                    .insert("cache-control", "no-store".parse().unwrap());
                response.into_response()
            }
        }
    };
    let cortex = Router::new()
        .route(
            "/downloads/android",
            get(availability_handler.clone()).head(|| async { StatusCode::OK }),
        )
        .route(
            "/downloads/android/apk",
            get(download_handler.clone()).head(download_handler),
        );
    let cortex_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let cortex_address = cortex_listener.local_addr().unwrap();
    let cortex_task = tokio::spawn(async move {
        axum::serve(cortex_listener, cortex).await.unwrap();
    });

    let mut s = state().await;
    Arc::make_mut(&mut s.settings.values)
        .insert("CORTEX_UPSTREAM".into(), format!("http://{cortex_address}"));
    let app = presentation::router(s);
    let mut availability_request = Request::builder()
        .method("GET")
        .uri("/apps/cortex/v1/downloads/android")
        .body(Body::empty())
        .unwrap();
    availability_request.extensions_mut().insert(ConnectInfo(
        "127.0.0.1:5000".parse::<std::net::SocketAddr>().unwrap(),
    ));
    let availability = app.clone().oneshot(availability_request).await.unwrap();
    assert_eq!(availability.status(), StatusCode::OK);
    let availability_body = to_bytes(availability.into_body(), 1024).await.unwrap();
    let availability_json: Value = serde_json::from_slice(&availability_body).unwrap();
    assert_eq!(availability_json["data"]["available"], true);
    assert_eq!(
        availability_json["data"]["download_path"],
        "/apps/cortex/v1/downloads/android/apk"
    );

    let mut request = Request::builder()
        .method("GET")
        .uri("/apps/cortex/v1/downloads/android/apk")
        .body(Body::empty())
        .unwrap();
    request.extensions_mut().insert(ConnectInfo(
        "127.0.0.1:5000".parse::<std::net::SocketAddr>().unwrap(),
    ));
    let response = app.clone().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers()["content-type"],
        "application/vnd.android.package-archive"
    );
    assert_eq!(
        response.headers()["content-disposition"],
        "attachment; filename=\"asodya-2.3.2.apk\""
    );
    assert_eq!(response.headers()["content-length"], "13");
    assert_eq!(
        response.headers()["etag"],
        "\"d36ca291f8247b63404ce462f80ff04c6b650906605483370ddd02cd53e3aebd\""
    );
    assert_eq!(response.headers()["x-content-type-options"], "nosniff");
    assert_eq!(
        response.headers()["content-security-policy"],
        "sandbox; default-src 'none'"
    );
    assert_eq!(response.headers()["cache-control"], "no-store");
    assert_eq!(to_bytes(response.into_body(), 1024).await.unwrap(), apk);

    // Client credentials are synthetic fixtures. The public gateway must strip
    // them before Cortex; the backend-owned FSM bearer is added only by Cortex.
    let mut credentialed_request = Request::builder()
        .method("GET")
        .uri("/apps/cortex/v1/downloads/android/apk")
        .header("authorization", "Bearer synthetic-client-only")
        .header("cookie", "session=synthetic-client-only")
        .body(Body::empty())
        .unwrap();
    credentialed_request.extensions_mut().insert(ConnectInfo(
        "127.0.0.1:5000".parse::<std::net::SocketAddr>().unwrap(),
    ));
    let credentialed_response = app.clone().oneshot(credentialed_request).await.unwrap();
    assert_eq!(credentialed_response.status(), StatusCode::OK);
    assert_eq!(
        to_bytes(credentialed_response.into_body(), 1024)
            .await
            .unwrap(),
        apk
    );

    let mut head_request = Request::builder()
        .method("HEAD")
        .uri("/apps/cortex/v1/downloads/android/apk")
        .body(Body::empty())
        .unwrap();
    head_request.extensions_mut().insert(ConnectInfo(
        "127.0.0.1:5000".parse::<std::net::SocketAddr>().unwrap(),
    ));
    let head_response = app.clone().oneshot(head_request).await.unwrap();
    assert_eq!(head_response.status(), StatusCode::OK);
    assert_eq!(
        head_response.headers()["content-type"],
        "application/vnd.android.package-archive"
    );
    assert_eq!(
        head_response.headers()["content-disposition"],
        "attachment; filename=\"asodya-2.3.2.apk\""
    );
    assert_eq!(head_response.headers()["content-length"], "13");
    assert_eq!(
        head_response.headers()["etag"],
        "\"d36ca291f8247b63404ce462f80ff04c6b650906605483370ddd02cd53e3aebd\""
    );
    assert_eq!(
        to_bytes(head_response.into_body(), 1024)
            .await
            .unwrap()
            .len(),
        0
    );
    assert!(cortex_head_seen.load(Ordering::SeqCst));
    assert_eq!(
        *fsm_methods.lock().unwrap(),
        vec![Method::GET, Method::GET, Method::GET]
    );

    probe_blocked.store(true, Ordering::SeqCst);
    let mut blocked_probe = Request::builder()
        .method("GET")
        .uri("/apps/cortex/v1/downloads/android")
        .body(Body::empty())
        .unwrap();
    blocked_probe.extensions_mut().insert(ConnectInfo(
        "127.0.0.1:5000".parse::<std::net::SocketAddr>().unwrap(),
    ));
    assert_eq!(
        app.clone().oneshot(blocked_probe).await.unwrap().status(),
        StatusCode::SERVICE_UNAVAILABLE
    );

    artifact_missing.store(true, Ordering::SeqCst);
    let mut missing_artifact = Request::builder()
        .method("GET")
        .uri("/apps/cortex/v1/downloads/android/apk")
        .body(Body::empty())
        .unwrap();
    missing_artifact.extensions_mut().insert(ConnectInfo(
        "127.0.0.1:5000".parse::<std::net::SocketAddr>().unwrap(),
    ));
    assert_eq!(
        app.oneshot(missing_artifact).await.unwrap().status(),
        StatusCode::NOT_FOUND
    );

    cortex_task.abort();
    fsm_task.abort();
}

#[tokio::test]
async fn annotations_app_release_routes_proxy_read_methods_ranges_and_safe_metadata() {
    use axum::{
        Router,
        extract::Request as Incoming,
        http::{HeaderValue, Method},
        response::{IntoResponse, Response},
    };
    use std::sync::Mutex;

    let apk = b"android-apk-fixture".to_vec();
    let archive = b"linux-archive-fixture".to_vec();
    let apk_for_handler = apk.clone();
    let archive_for_handler = archive.clone();
    let seen = Arc::new(Mutex::new(Vec::<(Method, String, String)>::new()));
    let upstream = Router::new().fallback({
        let seen = seen.clone();
        move |request: Incoming| {
            let apk = apk_for_handler.clone();
            let archive = archive_for_handler.clone();
            let seen = seen.clone();
            async move {
                assert!(request.headers().get("authorization").is_none());
                assert!(request.headers().get("cookie").is_none());
                assert!(request.headers().get("x-uuid").is_none());
                let method = request.method().clone();
                let path = request.uri().path().to_owned();
                let range = request
                    .headers()
                    .get("range")
                    .and_then(|value| value.to_str().ok())
                    .unwrap_or("")
                    .to_owned();
                seen.lock().unwrap().push((method.clone(), path.clone(), range.clone()));
                if path == "/downloads/android" || path == "/downloads/linux-x64" {
                    let download_path = if path.ends_with("android") {
                        "/downloads/android/apk"
                    } else {
                        "/downloads/linux-x64/tar.gz"
                    };
                    return axum::Json(json!({
                        "available": true,
                        "version": "2.3.0+4",
                        "filename": if path.ends_with("android") { "annotations.apk" } else { "annotations-linux-x64.tar.gz" },
                        "size_bytes": if path.ends_with("android") { apk.len() } else { archive.len() },
                        "sha256": "safe-public-digest",
                        "download_path": download_path
                    })).into_response();
                }
                let bytes = if path.ends_with("/apk") { apk } else { archive };
                let is_head = method == Method::HEAD;
                let (status, body, content_range) = if range == "bytes=2-5" {
                    (StatusCode::PARTIAL_CONTENT, bytes[2..=5].to_vec(), Some(format!("bytes 2-5/{}", bytes.len())))
                } else {
                    (StatusCode::OK, Vec::new(), None)
                };
                let body = if is_head { Vec::new() } else if range.is_empty() { bytes.clone() } else { body };
                let content_type = if path.ends_with("/apk") {
                    "application/vnd.android.package-archive"
                } else {
                    "application/gzip"
                };
                let mut response = Response::new(Body::from(body.clone()));
                *response.status_mut() = status;
                let headers = response.headers_mut();
                headers.insert("content-type", HeaderValue::from_static(content_type));
                headers.insert("content-disposition", HeaderValue::from_static("attachment; filename=\"safe-artifact\""));
                let content_length = if is_head { bytes.len() } else { body.len() };
                headers.insert("content-length", HeaderValue::from(content_length as u64));
                headers.insert("etag", HeaderValue::from_static("\"safe-public-digest\""));
                if let Some(content_range) = content_range {
                    headers.insert("content-range", HeaderValue::from_str(&content_range).unwrap());
                }
                response
            }
        }
    });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let task = tokio::spawn(async move {
        axum::serve(listener, upstream).await.unwrap();
    });
    let mut s = state().await;
    Arc::make_mut(&mut s.settings.values)
        .insert("ANNOTATIONS_UPSTREAM".into(), format!("http://{address}"));
    let app = presentation::router(s);

    async fn send(
        app: &axum::Router,
        method: &str,
        path: &str,
        range: Option<&str>,
        credentials: bool,
    ) -> Response {
        let mut request = Request::builder().method(method).uri(path);
        if let Some(range) = range {
            request = request.header("range", range);
        }
        if credentials {
            request = request
                .header("authorization", "Bearer synthetic-client")
                .header("cookie", "session=synthetic-client")
                .header("x-uuid", "spoofed");
        }
        let mut request = request.body(Body::empty()).unwrap();
        request.extensions_mut().insert(ConnectInfo(
            "127.0.0.1:5000".parse::<std::net::SocketAddr>().unwrap(),
        ));
        app.clone().oneshot(request).await.unwrap()
    }

    let android_metadata = send(
        &app,
        "GET",
        "/apps/annotations/v1/downloads/android",
        None,
        false,
    )
    .await;
    assert_eq!(android_metadata.status(), StatusCode::OK);
    let android_json: Value =
        serde_json::from_slice(&to_bytes(android_metadata.into_body(), 1024).await.unwrap())
            .unwrap();
    assert_eq!(android_json["download_path"], "/downloads/android/apk");
    assert!(!android_json.to_string().contains("fsm"));

    let range = send(
        &app,
        "GET",
        "/apps/annotations/v1/downloads/android/apk",
        Some("bytes=2-5"),
        true,
    )
    .await;
    assert_eq!(range.status(), StatusCode::PARTIAL_CONTENT);
    assert_eq!(
        range.headers()["content-range"],
        format!("bytes 2-5/{}", apk.len())
    );
    assert_eq!(range.headers()["content-length"], "4");
    assert_eq!(range.headers()["etag"], "\"safe-public-digest\"");
    assert_eq!(
        range.headers()["content-disposition"],
        "attachment; filename=\"safe-artifact\""
    );
    assert_eq!(
        to_bytes(range.into_body(), 1024).await.unwrap(),
        &apk[2..=5]
    );

    let android_get = send(
        &app,
        "GET",
        "/apps/annotations/v1/downloads/android/apk",
        None,
        false,
    )
    .await;
    assert_eq!(android_get.status(), StatusCode::OK);
    assert_eq!(
        android_get.headers()["content-type"],
        "application/vnd.android.package-archive"
    );
    assert_eq!(android_get.headers()["etag"], "\"safe-public-digest\"");
    assert!(android_get.headers().get("authorization").is_none());
    assert!(android_get.headers().get("x-fsm-api-key").is_none());
    assert_eq!(to_bytes(android_get.into_body(), 1024).await.unwrap(), apk);

    let head = send(
        &app,
        "HEAD",
        "/apps/annotations/v1/downloads/android/apk",
        None,
        true,
    )
    .await;
    assert_eq!(head.status(), StatusCode::OK);
    assert_eq!(head.headers()["content-length"], apk.len().to_string());
    assert!(head.headers().get("authorization").is_none());
    assert!(head.headers().get("x-fsm-api-key").is_none());
    assert_eq!(to_bytes(head.into_body(), 1024).await.unwrap().len(), 0);

    let linux_metadata = send(
        &app,
        "GET",
        "/apps/annotations/v1/downloads/linux-x64",
        None,
        false,
    )
    .await;
    assert_eq!(linux_metadata.status(), StatusCode::OK);
    let linux_json: Value =
        serde_json::from_slice(&to_bytes(linux_metadata.into_body(), 1024).await.unwrap()).unwrap();
    assert_eq!(linux_json["download_path"], "/downloads/linux-x64/tar.gz");

    let linux_head = send(
        &app,
        "HEAD",
        "/apps/annotations/v1/downloads/linux-x64/tar.gz",
        None,
        false,
    )
    .await;
    assert_eq!(linux_head.status(), StatusCode::OK);
    assert_eq!(
        linux_head.headers()["content-length"],
        archive.len().to_string()
    );
    assert_eq!(
        to_bytes(linux_head.into_body(), 1024).await.unwrap().len(),
        0
    );

    let linux_get = send(
        &app,
        "GET",
        "/apps/annotations/v1/downloads/linux-x64/tar.gz",
        None,
        false,
    )
    .await;
    assert_eq!(linux_get.status(), StatusCode::OK);
    assert_eq!(
        to_bytes(linux_get.into_body(), 1024).await.unwrap(),
        archive
    );

    let denied_head_metadata = send(
        &app,
        "HEAD",
        "/apps/annotations/v1/downloads/android",
        None,
        false,
    )
    .await;
    assert_eq!(denied_head_metadata.status(), StatusCode::NOT_FOUND);
    let denied_write = send(
        &app,
        "POST",
        "/apps/annotations/v1/downloads/android/apk",
        None,
        false,
    )
    .await;
    assert_eq!(denied_write.status(), StatusCode::NOT_FOUND);

    let observed = seen.lock().unwrap().clone();
    assert_eq!(observed.len(), 7);
    assert_eq!(observed[0].1, "/downloads/android");
    assert_eq!(
        observed[1],
        (
            Method::GET,
            "/downloads/android/apk".into(),
            "bytes=2-5".into()
        )
    );
    assert_eq!(
        observed[2],
        (Method::GET, "/downloads/android/apk".into(), String::new())
    );
    assert_eq!(
        observed[3],
        (Method::HEAD, "/downloads/android/apk".into(), String::new())
    );
    assert_eq!(observed[4].1, "/downloads/linux-x64");
    assert_eq!(
        observed[5],
        (
            Method::HEAD,
            "/downloads/linux-x64/tar.gz".into(),
            String::new()
        )
    );
    assert_eq!(
        observed[6],
        (
            Method::GET,
            "/downloads/linux-x64/tar.gz".into(),
            String::new()
        )
    );
    task.abort();
}

#[tokio::test]
async fn certifications_admin_proxy_derives_trusted_access_level_and_preserves_boundaries() {
    use axum::{Router, extract::Request as Incoming, routing::any};
    let upstream = Router::new().fallback(any(|request: Incoming| async move {
        let h = request.headers();
        axum::Json(json!({
            "access": h.get("x-access-level").and_then(|v| v.to_str().ok()),
            "uuid": h.get("x-uuid").and_then(|v| v.to_str().ok()),
            "auth": h.get("authorization").and_then(|v| v.to_str().ok()),
            "display": h.get("x-display-name").and_then(|v| v.to_str().ok()),
        }))
    }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let task = tokio::spawn(async move {
        axum::serve(listener, upstream).await.unwrap();
    });
    let mut s = state().await;
    Arc::make_mut(&mut s.settings.values).insert(
        "CERTIFICATIONS_UPSTREAM".into(),
        format!("http://{address}"),
    );

    // 1. Key-only admin reaches upstream with derived x-access-level: 1, no uuid, no caller Authorization
    let (status, value) = call(
        s.clone(),
        "GET",
        "/apps/certifications/v1/admin/settings",
        json!({}),
        &[("authorization", "test-admin")],
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(
        value,
        json!({"access":"1","uuid":null,"auth":null,"display":null})
    );

    // Also on mutating POST key-only schema publish
    let (status, value) = call(
        s.clone(),
        "POST",
        "/apps/certifications/v1/admin/settings/schema",
        json!({"publish": true}),
        &[("authorization", "test-admin")],
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(
        value,
        json!({"access":"1","uuid":null,"auth":null,"display":null})
    );

    // 2. Browser admin retains identity headers
    s.db.insert(
        "defaultdb_user",
        &json!({"id": 10, "uuid_id": "admin-account", "first_name": "Cert", "last_name": "Admin"}),
    )
    .await
    .unwrap();
    s.cache
        .set(
            "exchange_auth_app:cert-admin",
            json!({"user_id": 10, "user_uuid_id": "admin-account", "access_level": 1, "is_project_admin": true}),
            60,
            false,
        )
        .await
        .unwrap();
    let (status, value) = call(
        s.clone(),
        "GET",
        "/apps/certifications/v1/admin/settings",
        json!({}),
        &[("cookie", "sid=cert-admin")],
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(
        value,
        json!({"access":"1","uuid":"admin-account","auth":null,"display":"Cert%20Admin"})
    );

    // 3. Valid key + non-admin session: authoritative verify accepts, derives x-access-level 1
    s.db.insert(
        "defaultdb_user",
        &json!({"id": 11, "uuid_id": "user-account", "first_name": "Normal", "last_name": "User"}),
    )
    .await
    .unwrap();
    s.cache
        .set(
            "exchange_auth_app:cert-user",
            json!({"user_id": 11, "user_uuid_id": "user-account", "access_level": 3, "is_project_admin": false}),
            60,
            false,
        )
        .await
        .unwrap();
    let (status, value) = call(
        s.clone(),
        "GET",
        "/apps/certifications/v1/admin/settings",
        json!({}),
        &[("authorization", "test-admin"), ("cookie", "sid=cert-user")],
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(value["access"], "1");

    // 4. Guest / non-admin / invalid key / forged headers denied or stripped
    let (status, _) = call(
        s.clone(),
        "GET",
        "/apps/certifications/v1/admin/settings",
        json!({}),
        &[("x-access-level", "1")],
    )
    .await;
    assert_eq!(status, 403);

    let (status, _) = call(
        s.clone(),
        "GET",
        "/apps/certifications/v1/admin/settings",
        json!({}),
        &[("cookie", "sid=cert-user"), ("x-access-level", "1")],
    )
    .await;
    assert_eq!(status, 403);

    let (status, _) = call(
        s.clone(),
        "GET",
        "/apps/certifications/v1/admin/settings",
        json!({}),
        &[("authorization", "invalid-key")],
    )
    .await;
    assert_eq!(status, 403);

    task.abort();
}

#[tokio::test]
async fn cortex_admin_proxy_derives_trusted_access_level_and_preserves_boundaries() {
    use axum::{Router, extract::Request as Incoming, routing::any};
    let upstream = Router::new().fallback(any(|request: Incoming| async move {
        let h = request.headers();
        axum::Json(json!({
            "access": h.get("x-access-level").and_then(|v| v.to_str().ok()),
            "uuid": h.get("x-uuid").and_then(|v| v.to_str().ok()),
            "auth": h.get("authorization").and_then(|v| v.to_str().ok()),
        }))
    }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let task = tokio::spawn(async move {
        axum::serve(listener, upstream).await.unwrap();
    });
    let mut s = state().await;
    Arc::make_mut(&mut s.settings.values)
        .insert("CORTEX_UPSTREAM".into(), format!("http://{address}"));

    for (method, path) in [
        ("GET", "/apps/cortex/v1/admin/downloads/android"),
        ("POST", "/apps/cortex/v1/admin/downloads/android"),
        (
            "PATCH",
            "/apps/cortex/v1/admin/downloads/android/00000000-0000-0000-0000-000000000001",
        ),
        (
            "DELETE",
            "/apps/cortex/v1/admin/downloads/android/00000000-0000-0000-0000-000000000001",
        ),
    ] {
        let (status, value) = call(
            s.clone(),
            method,
            path,
            json!({}),
            &[("authorization", "test-admin")],
        )
        .await;
        assert_eq!(status, 200, "key-only admin {method} {path}");
        assert_eq!(value, json!({"access":"1","uuid":null,"auth":null}));

        let (status, _) = call(
            s.clone(),
            method,
            path,
            json!({}),
            &[("x-access-level", "1")],
        )
        .await;
        assert_eq!(status, 403, "forged header rejected on {method} {path}");
    }

    s.db.insert(
        "defaultdb_user",
        &json!({"id": 12, "uuid_id": "cortex-user", "first_name": "Normal", "last_name": "User"}),
    )
    .await
    .unwrap();
    s.cache
        .set(
            "exchange_auth_app:cortex-user",
            json!({"user_id": 12, "user_uuid_id": "cortex-user", "access_level": 3, "is_project_admin": false}),
            60,
            false,
        )
        .await
        .unwrap();
    let (status, _) = call(
        s.clone(),
        "GET",
        "/apps/cortex/v1/admin/downloads/android",
        json!({}),
        &[("cookie", "sid=cortex-user")],
    )
    .await;
    assert_eq!(status, 403);

    task.abort();
}

#[tokio::test]
async fn annotations_exchange_defaults_exclude_private_networks_and_support_runtime_override() {
    let base = state().await;
    let exchange_origins = base.settings.value("APP_EXCHANGE_ORIGINS");
    let default_origins = exchange_origins["annotations"]
        .as_array()
        .expect("annotations default exchange origins")
        .iter()
        .filter_map(|v| v.as_str())
        .collect::<Vec<_>>();
    assert!(default_origins.contains(&"https://annotations.asodya.com"));
    for entry in &default_origins {
        let parsed = url::Url::parse(entry).expect("valid origin url");
        if let Some(host) = parsed.host_str()
            && let Ok(ipv4) = host.parse::<std::net::Ipv4Addr>()
        {
            let octets = ipv4.octets();
            let is_cgnat = octets[0] == 100 && (64..=127).contains(&octets[1]);
            assert!(
                ipv4.is_loopback(),
                "annotations default origin must not contain non-loopback IPv4: {entry}"
            );
            assert!(
                !ipv4.is_private() && !ipv4.is_link_local() && !is_cgnat,
                "annotations default origin must not expose private/CGNAT addresses: {entry}"
            );
        }
    }

    let mut values = (*base.settings.values).clone();
    values.insert(
        "APP_EXCHANGE_ORIGINS".into(),
        serde_json::to_string(&json!({
            "annotations": [
                "https://annotations.asodya.com",
                "https://preview.example.test",
                "http://198.51.100.10:8112"
            ]
        }))
        .unwrap(),
    );
    let override_settings = core::settings::Settings {
        values: Arc::new(values),
        defaults: base.settings.defaults.clone(),
    };
    let s = domain::State {
        settings: override_settings,
        ..base
    };
    let fernet = fernet::Fernet::new(&s.settings.get("FERNET_KEY_SECRET")).unwrap();

    for allowed_origin in [
        "https://annotations.asodya.com",
        "https://preview.example.test",
        "http://198.51.100.10:8112",
    ] {
        let jti = format!("jti-override-{}", uuid::Uuid::new_v4());
        let payload = json!({
            "jti": jti,
            "app": "annotations",
            "uuid_id": "ann-override-1",
            "email": "ann@example.test",
            "access_level": 3,
            "is_active": true,
            "id": 43,
            "provider_user_id": "sub-ann-override",
            "provider": "supabase",
            "exp": domain::auth::now() + 60,
        });
        let artifact = fernet.encrypt(&serde_json::to_vec(&payload).unwrap());
        s.cache
            .set(
                &format!("exchange_artifact:{jti}"),
                json!({"app": "annotations"}),
                60,
                true,
            )
            .await
            .unwrap();

        let mut bad_req = Request::builder()
            .method("POST")
            .uri("/apps/api/v1/exchange")
            .header("content-type", "application/json")
            .header("origin", "https://not-configured.example.test")
            .body(Body::from(
                serde_json::to_vec(&json!({"auth_exchange_token": artifact, "app": "annotations"}))
                    .unwrap(),
            ))
            .unwrap();
        bad_req.extensions_mut().insert(ConnectInfo(
            "127.0.0.1:5000".parse::<std::net::SocketAddr>().unwrap(),
        ));
        let bad_res = presentation::router(s.clone())
            .oneshot(bad_req)
            .await
            .unwrap();
        assert_eq!(bad_res.status(), StatusCode::BAD_REQUEST);

        let mut ok_req = Request::builder()
            .method("POST")
            .uri("/apps/api/v1/exchange")
            .header("content-type", "application/json")
            .header("origin", allowed_origin)
            .body(Body::from(
                serde_json::to_vec(&json!({"auth_exchange_token": artifact, "app": "annotations"}))
                    .unwrap(),
            ))
            .unwrap();
        ok_req.extensions_mut().insert(ConnectInfo(
            "127.0.0.1:5000".parse::<std::net::SocketAddr>().unwrap(),
        ));
        let ok_res = presentation::router(s.clone())
            .oneshot(ok_req)
            .await
            .unwrap();
        assert_eq!(
            ok_res.status(),
            StatusCode::OK,
            "failed for {allowed_origin}"
        );
        assert_eq!(
            ok_res
                .headers()
                .get("access-control-allow-origin")
                .and_then(|v| v.to_str().ok()),
            Some(allowed_origin)
        );
    }
}

#[tokio::test]
async fn annotations_web_exchange_sets_session_cookies_and_rejects_unregistered_origin() {
    let s = state().await;
    let fernet = fernet::Fernet::new(&s.settings.get("FERNET_KEY_SECRET")).unwrap();

    for origin in ["https://annotations.asodya.com", "http://localhost:8112"] {
        let jti = format!("jti-{}", uuid::Uuid::new_v4());
        let payload = json!({
            "jti": jti,
            "app": "annotations",
            "uuid_id": "ann-user-1",
            "email": "ann@example.test",
            "access_level": 3,
            "is_active": true,
            "id": 42,
            "provider_user_id": "sub-ann-1",
            "provider": "supabase",
            "exp": domain::auth::now() + 60,
        });
        let artifact = fernet.encrypt(&serde_json::to_vec(&payload).unwrap());
        s.cache
            .set(
                &format!("exchange_artifact:{jti}"),
                json!({"app": "annotations"}),
                60,
                true,
            )
            .await
            .unwrap();

        let send_exchange = |req_origin: &str, body: Value| {
            let state_clone = s.clone();
            let req_origin = req_origin.to_owned();
            async move {
                let mut req = Request::builder()
                    .method("POST")
                    .uri("/apps/api/v1/exchange")
                    .header("content-type", "application/json")
                    .header("origin", req_origin)
                    .body(Body::from(serde_json::to_vec(&body).unwrap()))
                    .unwrap();
                req.extensions_mut().insert(ConnectInfo(
                    "127.0.0.1:5000".parse::<std::net::SocketAddr>().unwrap(),
                ));
                let res = presentation::router(state_clone)
                    .oneshot(req)
                    .await
                    .unwrap();
                let status = res.status();
                let headers = res.headers().clone();
                let body_json: Value =
                    serde_json::from_slice(&to_bytes(res.into_body(), 65536).await.unwrap())
                        .unwrap();
                (status, headers, body_json)
            }
        };

        let (bad_status, bad_headers, bad_body) = send_exchange(
            "https://unregistered.example.com",
            json!({"auth_exchange_token": artifact, "app": "annotations"}),
        )
        .await;
        assert_eq!(bad_status, StatusCode::BAD_REQUEST, "{bad_body}");
        assert_eq!(
            bad_body["message"],
            "Exchange origin is not registered for an application"
        );
        assert_eq!(bad_headers.get_all("set-cookie").iter().count(), 0);

        let (mismatch_status, mismatch_headers, mismatch_body) = send_exchange(
            origin,
            json!({"auth_exchange_token": artifact, "app": "reports"}),
        )
        .await;
        assert_eq!(mismatch_status, StatusCode::BAD_REQUEST, "{mismatch_body}");
        assert_eq!(mismatch_headers.get_all("set-cookie").iter().count(), 0);

        let (ok_status, ok_headers, ok_body) = send_exchange(
            origin,
            json!({"auth_exchange_token": artifact, "app": "annotations"}),
        )
        .await;
        assert_eq!(ok_status, StatusCode::OK, "{origin}: {ok_body}");
        assert_eq!(
            ok_headers
                .get("access-control-allow-origin")
                .and_then(|v| v.to_str().ok()),
            Some(origin)
        );
        assert_eq!(
            ok_headers
                .get("access-control-allow-credentials")
                .and_then(|v| v.to_str().ok()),
            Some("true")
        );
        let cookies: Vec<&str> = ok_headers
            .get_all("set-cookie")
            .iter()
            .map(|v| v.to_str().unwrap())
            .collect();
        assert!(
            cookies
                .iter()
                .any(|c| c.starts_with("sid=") && c.contains("HttpOnly")),
            "missing HttpOnly sid cookie for {origin}: {cookies:?}"
        );
        assert!(
            cookies
                .iter()
                .any(|c| c.starts_with("csrf=") && !c.contains("HttpOnly")),
            "missing readable csrf cookie for {origin}: {cookies:?}"
        );

        let (replay_status, _, _) = send_exchange(
            origin,
            json!({"auth_exchange_token": artifact, "app": "annotations"}),
        )
        .await;
        assert_eq!(replay_status, StatusCode::BAD_REQUEST);
    }
}

#[tokio::test]
async fn reports_gateway_v2_route_access_boundaries() {
    let upstream = axum::Router::new().fallback(|request: axum::extract::Request| async move {
        let path = request.uri().to_string();
        axum::Json(json!({"ok": true, "path": path}))
    });
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let task = tokio::spawn(async move {
        axum::serve(listener, upstream).await.unwrap();
    });
    let mut s = state().await;
    Arc::make_mut(&mut s.settings.values)
        .insert("REPORTS_UPSTREAM".into(), format!("http://{address}"));
    // Guest can list public templates.
    let (status, body) = call(
        s.clone(),
        "GET",
        "/apps/reports/v1/templates",
        json!({}),
        &[],
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["path"], "/templates");
    // Session-protected owner routes reject anonymous callers.
    assert_eq!(
        call(s.clone(), "GET", "/apps/reports/v1/me", json!({}), &[])
            .await
            .0,
        403
    );
    assert_eq!(
        call(
            s.clone(),
            "POST",
            "/apps/reports/v1/projects/p/items",
            json!({}),
            &[]
        )
        .await
        .0,
        403
    );
    // User render_jobs rejects anonymous/admin-key-only callers; admin route is under /admin/render_jobs.
    assert_eq!(
        call(
            s.clone(),
            "POST",
            "/apps/reports/v1/render_jobs",
            json!({}),
            &[]
        )
        .await
        .0,
        403
    );
    assert_eq!(
        call(
            s.clone(),
            "GET",
            "/apps/reports/v1/admin/operations",
            json!({}),
            &[]
        )
        .await
        .0,
        403
    );
    assert_eq!(
        call(
            s.clone(),
            "POST",
            "/apps/reports/v1/admin/render_jobs",
            json!({}),
            &[("authorization", "test-admin")]
        )
        .await
        .0,
        200
    );
    assert_eq!(
        call(
            s.clone(),
            "GET",
            "/apps/reports/v1/admin/operations",
            json!({}),
            &[("authorization", "test-admin")]
        )
        .await
        .0,
        200
    );
    task.abort();
}

#[tokio::test]
async fn support_upload_uses_its_own_credential_and_authenticated_user_album() {
    async fn receive(
        headers: axum::http::HeaderMap,
        mut form: axum::extract::Multipart,
    ) -> axum::Json<Value> {
        assert_eq!(headers["authorization"], "Bearer support-only");
        let mut album = None;
        while let Some(field) = form.next_field().await.unwrap() {
            if field.name() == Some("album") {
                album = Some(field.text().await.unwrap());
            }
        }
        assert_eq!(album.as_deref(), Some("user-fixture-owner"));
        axum::Json(json!({"item":{"key":"preserved-file-key"}}))
    }
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let endpoint = format!("http://{}", listener.local_addr().unwrap());
    let upstream = axum::Router::new().route("/support/media", axum::routing::post(receive));
    let server = tokio::spawn(async move { axum::serve(listener, upstream).await.unwrap() });
    let mut s = state().await;
    let values = Arc::make_mut(&mut s.settings.values);
    values.insert("FSM_MEDIA_ENDPOINT".into(), endpoint);
    values.insert("FSM_APP_KEY".into(), "gateway-only".into());
    s.cache
        .set(
            "exchange_auth_app:owner",
            json!({"user_uuid_id":"fixture-owner","access_level":3,"csrf_token":"c"}),
            60,
            false,
        )
        .await
        .unwrap();
    for expected in [StatusCode::SERVICE_UNAVAILABLE, StatusCode::CREATED] {
        if expected == StatusCode::CREATED {
            Arc::make_mut(&mut s.settings.values)
                .insert("SUPPORT_FSM_APP_KEY".into(), "support-only".into());
        }
        let mut req = Request::post("/apps/support/v1/attachments")
            .header("content-type","multipart/form-data; boundary=fileboundary")
            .header("cookie","sid=owner; csrf=c")
            .header("x-csrf-token","c")
            .body(Body::from("--fileboundary\r\nContent-Disposition: form-data; name=\"file\"; filename=\"note.txt\"\r\nContent-Type: text/plain\r\n\r\nhello\r\n--fileboundary--\r\n")).unwrap();
        req.extensions_mut().insert(ConnectInfo(
            "127.0.0.1:5000".parse::<std::net::SocketAddr>().unwrap(),
        ));
        let response = presentation::router(s.clone()).oneshot(req).await.unwrap();
        assert_eq!(response.status(), expected);
        if expected == StatusCode::CREATED {
            let value: Value =
                serde_json::from_slice(&to_bytes(response.into_body(), 4096).await.unwrap())
                    .unwrap();
            assert_eq!(value["data"]["attachment_reference"], "preserved-file-key");
        }
    }
    server.abort();
}

#[tokio::test]
async fn instant_visitors_read_only_projection_has_exact_room_lifetime_filters_and_masking() {
    use crate::dal::local::instant_visitors::{Query, mask_email};
    let s = telemetry_state().await;
    let dal::database::Database::Sqlite(pool) = &s.db else {
        unreachable!()
    };
    sqlx::query(
        "INSERT INTO defaultdb_user(id,uuid_id,email) VALUES(1,'visitor-a','matilda@example.com')",
    )
    .execute(pool)
    .await
    .unwrap();
    let from = chrono::DateTime::from_timestamp(1000, 0).unwrap();
    let to = chrono::DateTime::from_timestamp(1900, 0).unwrap();
    for (index, path, stamp, user) in [
        (0, "/v1/instant/room", 1001, Some("visitor-a")),
        (1, "/v1/instant/other", 1002, None),
        (2, "/v1/instant/:code", 1003, None),
        (3, "/v1/instant/room", 999, None),
        (4, "/v1/instant/room", 1900, None),
        (5, "/v1/instant/room", 1005, None),
    ] {
        let id = format!("00000000-0000-4000-8000-{index:012}");
        sqlx::query("INSERT INTO defaultdb_usage_session(id,app_id,user_id,started_at,user_agent,ip,locale,theme,viewport_width,viewport_height) VALUES($1,'annotations',$2,$3,'Synthetic QA','192.0.2.1','en','light',100,100)").bind(&id).bind(user).bind(from).execute(pool).await.unwrap();
        sqlx::query("INSERT INTO defaultdb_usage_event(session_id,seq,event_type,screen,route,path,element_id,element_label,element_path,created_at) VALUES($1,0,'view','instant','/v1/instant/:code',$2,'instant.room.open','Open','instant > room',$3)").bind(&id).bind(path).bind(chrono::DateTime::from_timestamp(stamp,0).unwrap()).execute(pool).await.unwrap();
    }
    let q = Query::default();
    let rows = s.db.instant_visitors("room", from, to, &q).await.unwrap();
    assert_eq!(rows.len(), 2);
    assert!(rows[0].user_id.is_none());
    assert_eq!(
        mask_email(rows[1].email.as_deref().unwrap()),
        "mat***@example.com"
    );
    assert_eq!(mask_email("a@example.com"), "***@example.com");
    assert_eq!(mask_email("broken"), "***");
    let q = Query {
        account: Some("signed_in".into()),
        ..Query::default()
    };
    assert_eq!(
        s.db.instant_visitors("room", from, to, &q)
            .await
            .unwrap()
            .len(),
        1
    );
    let q = Query {
        account: Some("anonymous".into()),
        ..Query::default()
    };
    assert_eq!(
        s.db.instant_visitors("room", from, to, &q)
            .await
            .unwrap()
            .len(),
        1
    );
    let q = Query {
        limit: Some(1),
        page: Some(2),
        sort: Some("oldest".into()),
        ..Query::default()
    };
    let rows = s.db.instant_visitors("room", from, to, &q).await.unwrap();
    assert_eq!(rows.len(), 1);
    assert!(rows[0].user_id.is_none());
    let (status, _) = call(
        s,
        "GET",
        "/apps/annotations/v1/instant/room/visitors",
        json!({}),
        &[("x-uuid", "owner-a")],
    )
    .await;
    assert_eq!(status, 401);
}

#[tokio::test]
async fn instant_history_checks_room_manager_before_reading_and_never_forwards_spoofed_identity() {
    let mut s = telemetry_state().await;
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let upstream = axum::Router::new().route(
        "/instant/{code}/manager",
        axum::routing::get(|h: axum::http::HeaderMap| async move {
            assert_eq!(h["x-uuid"], "owner-real");
            (
                StatusCode::FORBIDDEN,
                axum::Json(json!({"error":"room_manager_required"})),
            )
        }),
    );
    let server = tokio::spawn(async move { axum::serve(listener, upstream).await.unwrap() });
    Arc::make_mut(&mut s.settings.values)
        .insert("ANNOTATIONS_UPSTREAM".into(), format!("http://{addr}"));
    // Existing auth prefix is resolved from settings instead of assuming the production prefix.
    let key = format!("{}:manager", s.settings.get("CACHE_AUTH_PREFIX"));
    s.cache
        .set(
            &key,
            json!({"user_uuid_id":"owner-real","access_level":3}),
            60,
            false,
        )
        .await
        .unwrap();
    let cookie = format!("{}=manager", s.settings.get("HTTP_ONLY_COOKIE_KEY_NAME"));
    let (status, _) = call(
        s.clone(),
        "GET",
        "/apps/annotations/v1/instant/qa/visitors",
        json!({}),
        &[("cookie", &cookie), ("x-uuid", "spoofed")],
    )
    .await;
    assert_eq!(status, 403);
    let (status, _) = call(
        s,
        "GET",
        "/apps/annotations/v1/instant/qa/visitors?page=0",
        json!({}),
        &[("cookie", &cookie)],
    )
    .await;
    assert_eq!(status, 422);
    server.abort();
}

#[tokio::test]
async fn instant_public_create_attaches_only_verified_creator_with_csrf() {
    let mut s = state().await;
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let upstream = axum::Router::new().route(
        "/instant/{code}",
        axum::routing::put(|h: axum::http::HeaderMap| async move {
            axum::Json(json!({"identity":h.get("x-uuid").and_then(|v|v.to_str().ok())}))
        }),
    );
    let server = tokio::spawn(async move { axum::serve(listener, upstream).await.unwrap() });
    Arc::make_mut(&mut s.settings.values)
        .insert("ANNOTATIONS_UPSTREAM".into(), format!("http://{addr}"));
    let (status, value) = call(
        s.clone(),
        "PUT",
        "/apps/annotations/v1/instant/qa",
        json!({}),
        &[("x-uuid", "spoofed")],
    )
    .await;
    assert_eq!(status, 200);
    assert!(value["identity"].is_null());
    let key = format!("{}:creator", s.settings.get("CACHE_AUTH_PREFIX"));
    s.cache
        .set(
            &key,
            json!({"user_uuid_id":"creator-real","access_level":3,"csrf_token":"qa-csrf"}),
            60,
            false,
        )
        .await
        .unwrap();
    let cookie = format!(
        "{}=creator; {}=qa-csrf",
        s.settings.get("HTTP_ONLY_COOKIE_KEY_NAME"),
        s.settings.get("CSRF_COOKIE_KEY_NAME")
    );
    let (status, _) = call(
        s.clone(),
        "PUT",
        "/apps/annotations/v1/instant/qa",
        json!({}),
        &[("cookie", &cookie)],
    )
    .await;
    assert_eq!(status, 403);
    let (status, value) = call(
        s,
        "PUT",
        "/apps/annotations/v1/instant/qa",
        json!({}),
        &[
            ("cookie", &cookie),
            ("x-csrf-token", "qa-csrf"),
            ("x-uuid", "spoofed"),
        ],
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(value["identity"], "creator-real");
    server.abort();
}

fn room_view_batch(seq: i64) -> crate::domain::services::telemetry::EventBatch {
    let mut v = event_batch();
    v["events"][0]["seq"] = json!(seq);
    v["events"][0]["event_type"] = json!("view");
    v["events"][0]["path"] = json!("/v1/instant/:code");
    v["events"][0]["route"] = json!("/v1/instant/:code");
    serde_json::from_value(v).unwrap()
}
#[tokio::test]
async fn instant_private_fresh_events_never_borrow_session_profile_and_replays_do_not_link() {
    use crate::domain::services::instant_visit_links::{self, LinkContext, RoomRef};
    let s = telemetry_state().await;
    let now = chrono::Utc::now().timestamp();
    let room = RoomRef {
        code: "private-room".into(),
        created_at: now - 5,
        expires_at: now + 60,
    };
    let mut ctx = LinkContext {
        cache: s.cache.clone(),
        entries: HashMap::from([(0, room.clone())]),
        masked_email: None,
        incomplete_rooms: vec![],
    };
    let old = room_view_batch(0);
    s.db.insert_event_batch(&old, None, "203.0.113.8", "past-profile-agent")
        .await
        .unwrap();
    assert_eq!(
        s.db.insert_event_batch_linked(&old, None, "198.51.100.9", "current-agent", Some(&ctx))
            .await
            .unwrap(),
        0
    );
    assert!(
        instant_visit_links::read(&s, &room)
            .await
            .unwrap()
            .0
            .is_empty()
    );
    ctx.entries = HashMap::from([(1, room.clone())]);
    let fresh = room_view_batch(1);
    assert_eq!(
        s.db.insert_event_batch_linked(&fresh, None, "198.51.100.9", "current-agent", Some(&ctx))
            .await
            .unwrap(),
        1
    );
    let rows = instant_visit_links::read(&s, &room).await.unwrap().0;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].ip, "198.51.100.9");
    assert_eq!(rows[0].user_agent, "current-agent");
    assert!(!rows[0].signed_in);
    assert_eq!(
        s.db.insert_event_batch_linked(&fresh, None, "192.0.2.55", "replayed-agent", Some(&ctx))
            .await
            .unwrap(),
        0
    );
    let retry = instant_visit_links::read(&s, &room).await.unwrap().0;
    assert_eq!(retry.len(), 1);
    assert_eq!(retry[0].ip, "198.51.100.9");
    let other = RoomRef {
        code: "another-room".into(),
        ..room.clone()
    };
    assert!(
        instant_visit_links::read(&s, &other)
            .await
            .unwrap()
            .0
            .is_empty()
    );
    let replacement = RoomRef {
        created_at: now + 1,
        expires_at: now + 61,
        ..room.clone()
    };
    assert!(
        instant_visit_links::read(&s, &replacement)
            .await
            .unwrap()
            .0
            .is_empty()
    );
    let expired = RoomRef {
        expires_at: now - 1,
        ..room
    };
    assert!(
        instant_visit_links::read(&s, &expired)
            .await
            .unwrap()
            .0
            .is_empty()
    );
}
#[tokio::test]
async fn instant_private_precommit_orphan_cannot_match_another_rolled_back_event() {
    use crate::domain::services::instant_visit_links::{self, FreshEvent, LinkContext, RoomRef};
    let s = telemetry_state().await;
    let now = chrono::Utc::now();
    let room = RoomRef {
        code: "rollback-room".into(),
        created_at: now.timestamp() - 5,
        expires_at: now.timestamp() + 60,
    };
    let seed = room_view_batch(0);
    s.db.insert_event_batch(&seed, None, "203.0.113.8", "seed")
        .await
        .unwrap();
    let dal::database::Database::Sqlite(pool) = &s.db else {
        unreachable!()
    };
    let at = chrono::DateTime::from_timestamp_micros(now.timestamp_micros()).unwrap();
    let mut tx = pool.begin().await.unwrap();
    let id:i64=sqlx::query_scalar("INSERT INTO defaultdb_usage_event(session_id,seq,event_type,screen,route,path,element_id,element_label,element_path,created_at) VALUES($1,9,'view','room','/v1/instant/:code','/v1/instant/:code','room.view','Room','room', $2) RETURNING id").bind(&seed.session_id).bind(at).fetch_one(&mut *tx).await.unwrap();
    let batch = room_view_batch(9);
    let ctx = LinkContext {
        cache: s.cache.clone(),
        entries: HashMap::from([(9, room.clone())]),
        masked_email: None,
        incomplete_rooms: vec![],
    };
    ctx.publish(
        &[FreshEvent {
            id,
            seq: 9,
            collected_at: at,
        }],
        &batch,
        None,
        "192.0.2.1",
        "aborted",
    )
    .await
    .unwrap();
    tx.rollback().await.unwrap();
    assert!(
        instant_visit_links::read(&s, &room)
            .await
            .unwrap()
            .0
            .is_empty()
    );
    sqlx::query("INSERT INTO defaultdb_usage_event(id,session_id,seq,event_type,screen,route,path,element_id,element_label,element_path,created_at) VALUES($1,$2,9,'view','room','/v1/instant/:code','/v1/instant/:code','room.view','Room','room',$3)").bind(id).bind(&seed.session_id).bind(at+chrono::Duration::seconds(1)).execute(pool).await.unwrap();
    assert!(
        instant_visit_links::read(&s, &room)
            .await
            .unwrap()
            .0
            .is_empty()
    );
}
#[tokio::test]
async fn instant_private_capacity_and_bad_hints_do_not_block_unrelated_telemetry() {
    use crate::domain::services::instant_visit_links::{self, LinkContext, LinkedVisit, RoomRef};
    let s = telemetry_state().await;
    let now = chrono::Utc::now();
    let room = RoomRef {
        code: "capacity-room".into(),
        created_at: now.timestamp() - 5,
        expires_at: now.timestamp() + 60,
    };
    let fake = LinkedVisit {
        event_id: -1,
        session_id: "uncommitted".into(),
        seq: 0,
        collected_at: now,
        ip: "192.0.2.1".into(),
        signed_in: false,
        masked_email: None,
        user_agent: "synthetic".into(),
        locale: "en".into(),
    };
    s.cache
        .set(
            &room.key(),
            json!({"entries":vec![fake;5000],"incomplete":false}),
            60,
            false,
        )
        .await
        .unwrap();
    let ctx = LinkContext {
        cache: s.cache.clone(),
        entries: HashMap::from([(0, room.clone())]),
        masked_email: None,
        incomplete_rooms: vec![],
    };
    assert_eq!(
        s.db.insert_event_batch_linked(
            &room_view_batch(0),
            None,
            "192.0.2.2",
            "current",
            Some(&ctx)
        )
        .await
        .unwrap(),
        1
    );
    let (rows, complete) = instant_visit_links::read(&s, &room).await.unwrap();
    assert!(rows.is_empty());
    assert!(!complete);
    let mut batch = event_batch();
    batch["events"][0]["seq"] = json!(1);
    let (status, body) = call(
        s,
        "POST",
        "/apps/api/v1/telemetry/events",
        batch,
        &[("x-instant-entries", "malformed")],
    )
    .await;
    assert_eq!(status, 202, "{body}");
    assert_eq!(body["accepted"], 1);
}
#[tokio::test]
async fn instant_private_manager_guard_forwards_generation_and_client_paths_stay_redacted() {
    let mut s = telemetry_state().await;
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let upstream = axum::Router::new().route(
        "/instant/{code}/manager",
        axum::routing::get(|h: axum::http::HeaderMap| async move {
            assert_eq!(h["x-uuid"], "manager");
            assert_eq!(h["x-room-expires-at"], "123");
            (
                StatusCode::GONE,
                axum::Json(json!({"error":"room_generation_changed"})),
            )
        }),
    );
    let server = tokio::spawn(async move { axum::serve(listener, upstream).await.unwrap() });
    Arc::make_mut(&mut s.settings.values)
        .insert("ANNOTATIONS_UPSTREAM".into(), format!("http://{addr}"));
    s.cache
        .set(
            &format!("{}:manager", s.settings.get("CACHE_AUTH_PREFIX")),
            json!({"user_uuid_id":"manager","access_level":3}),
            60,
            false,
        )
        .await
        .unwrap();
    let cookie = format!("{}=manager", s.settings.get("HTTP_ONLY_COOKIE_KEY_NAME"));
    let (status, _) = call(
        s.clone(),
        "GET",
        "/apps/annotations/v1/instant/test/visitors",
        json!({}),
        &[("cookie", &cookie), ("x-room-expires-at", "123")],
    )
    .await;
    assert_eq!(status, 410);
    server.abort();
    let mut event = room_view_batch(0);
    event.events[0].path = "/v1/instant/private-name".into();
    event.events[0].route = event.events[0].path.clone();
    assert!(event.validate(&crate::core::logs::Redactor::new(&s.settings)));
    assert_eq!(event.events[0].path, "/v1/instant/:code");
    assert!(
        !crate::core::logs::Redactor::new(&s.settings)
            .clean("GET /v1/instant/private-name")
            .contains("private-name")
    );
}

#[tokio::test]
async fn instant_private_encrypted_generation_is_validated_once_and_expired_hints_are_ignored() {
    use crate::domain::services::instant_visit_links::{self, RoomRef};
    use std::sync::atomic::{AtomicUsize, Ordering};
    let mut s = telemetry_state().await;
    Arc::make_mut(&mut s.settings.values).insert(
        "SERVER_FERNET_KEY_SECRET".into(),
        "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=".into(),
    );
    let now = chrono::Utc::now().timestamp();
    let room = json!({"created_at":now-5,"expires_at":now+60});
    let calls = Arc::new(AtomicUsize::new(0));
    let seen = calls.clone();
    let upstream = axum::Router::new().route(
        "/instant/{code}",
        axum::routing::get(move |h: axum::http::HeaderMap| {
            let seen = seen.clone();
            async move {
                seen.fetch_add(1, Ordering::SeqCst);
                assert_eq!(h["x-room-expires-at"], (now + 60).to_string());
                axum::Json(json!({"created_at":now-5,"expires_at":now+60}))
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = tokio::spawn(async move { axum::serve(listener, upstream).await.unwrap() });
    Arc::make_mut(&mut s.settings.values)
        .insert("ANNOTATIONS_UPSTREAM".into(), format!("http://{addr}"));
    let token = instant_visit_links::issue(&s, "ordinary-name", &room).unwrap();
    assert!(!token.contains("ordinary-name"));
    let expired = fernet::Fernet::new(&s.settings.get("SERVER_FERNET_KEY_SECRET"))
        .unwrap()
        .encrypt(
            &serde_json::to_vec(&RoomRef {
                code: "old".into(),
                created_at: now - 60,
                expires_at: now - 1,
            })
            .unwrap(),
        );
    let header = json!({"0":token,"1":token,"2":expired,"3":"malformed"}).to_string();
    let ctx = instant_visit_links::context(&s, Some(&header), None)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(ctx.entries.len(), 2);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert!(ctx.masked_email.is_none());
    assert!(
        instant_visit_links::issue(&s, "old", &json!({"created_at":now-60,"expires_at":now-1}))
            .is_none()
    );
    // A signed reference for an earlier lifetime cannot attach to the active one.
    let stale = fernet::Fernet::new(&s.settings.get("SERVER_FERNET_KEY_SECRET"))
        .unwrap()
        .encrypt(
            &serde_json::to_vec(&RoomRef {
                code: "ordinary-name".into(),
                created_at: now - 6,
                expires_at: now + 60,
            })
            .unwrap(),
        );
    let stale_header = json!({"4":stale}).to_string();
    assert!(
        instant_visit_links::context(&s, Some(&stale_header), None)
            .await
            .unwrap()
            .unwrap()
            .entries
            .is_empty()
    );
    server.abort();
}

#[test]
fn certifications_distribution_routes_are_public_read_only() {
    let settings = core::settings::Settings {
        values: Arc::new(HashMap::new()),
        defaults: Arc::new(serde_json::from_str(include_str!("core/defaults.json")).unwrap()),
    };
    for path in [
        "/downloads/android",
        "/downloads/android/apk",
        "/downloads/linux-x64",
        "/downloads/linux-x64/tar.gz",
    ] {
        assert!(settings.matches("PUBLIC_PROXY_ROUTES", "certifications", "GET", path));
        assert!(!settings.matches("FORCE_AUTH_PROXY_ROUTES", "certifications", "GET", path));
        for method in ["POST", "PUT", "PATCH", "DELETE"] {
            assert!(!settings.matches("PUBLIC_PROXY_ROUTES", "certifications", method, path));
        }
    }
    for path in ["/downloads/android/apk", "/downloads/linux-x64/tar.gz"] {
        assert!(settings.matches("PUBLIC_PROXY_ROUTES", "certifications", "HEAD", path));
    }
    for path in [
        "/downloads/android",
        "/downloads/linux-x64",
        "/downloads/windows",
        "/admin/downloads/android",
    ] {
        assert!(!settings.matches("PUBLIC_PROXY_ROUTES", "certifications", "HEAD", path));
    }
}

#[tokio::test]
async fn certifications_native_handoff_accepts_supported_native_platforms() {
    use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
    let s = state().await;
    let id = URL_SAFE_NO_PAD.encode([1_u8; 32]);
    let challenge = URL_SAFE_NO_PAD.encode([2_u8; 32]);
    for platform in ["android", "linux", "macos", "ios"] {
        assert!(
            domain::services::auth::handoff_request(
                &s,
                "certifications",
                &json!({"handoff_id":id,"challenge":challenge,"platform":platform})
            )
            .unwrap()
            .is_some()
        );
    }
    for platform in ["ipados", "windows", "cli", ""] {
        assert!(
            domain::services::auth::handoff_request(
                &s,
                "certifications",
                &json!({"handoff_id":id,"challenge":challenge,"platform":platform})
            )
            .is_err()
        );
    }
}

#[tokio::test]
async fn certifications_public_download_boundary_does_not_require_or_forward_identity() {
    use axum::{Router, extract::Request as Incoming, routing::any};
    let upstream = Router::new().fallback(any(|request: Incoming| async move {
        axum::Json(json!({"path":request.uri().path(),
            "user":request.headers().get("x-uuid").is_some(),
            "admin":request.headers().get("x-access-level").is_some()}))
    }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let task = tokio::spawn(async move {
        axum::serve(listener, upstream).await.unwrap();
    });
    let mut s = state().await;
    Arc::make_mut(&mut s.settings.values).insert(
        "CERTIFICATIONS_UPSTREAM".into(),
        format!("http://{address}"),
    );
    for path in ["/downloads/android", "/downloads/linux-x64"] {
        let (status, body) = call(
            s.clone(),
            "GET",
            &format!("/apps/certifications/v1{path}"),
            json!({}),
            &[("x-uuid", "forged-user"), ("x-access-level", "1")],
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["path"], path);
        assert_eq!(body["user"], false);
        assert_eq!(body["admin"], false);
    }
    for path in ["/downloads/android/apk", "/downloads/linux-x64/tar.gz"] {
        let (status, body) = call(
            s.clone(),
            "HEAD",
            &format!("/apps/certifications/v1{path}"),
            json!({}),
            &[],
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body, Value::Null);
    }
    for (method, path) in [
        ("POST", "/downloads/android/apk"),
        ("POST", "/admin/downloads/android"),
        ("HEAD", "/downloads/android"),
    ] {
        assert_eq!(
            call(
                s.clone(),
                method,
                &format!("/apps/certifications/v1{path}"),
                json!({}),
                &[]
            )
            .await
            .0,
            StatusCode::FORBIDDEN
        );
    }
    task.abort();
}

#[tokio::test]
async fn reports_user_render_jobs_use_session_identity_and_mutation_csrf() {
    use axum::{Router, extract::Request as Incoming, routing::any};
    let upstream = Router::new().fallback(any(|request: Incoming| async move {
        axum::Json(json!({
            "path": request.uri().to_string(),
            "uuid": request.headers().get("x-uuid").and_then(|v|v.to_str().ok()),
            "level": request.headers().get("x-access-level").and_then(|v|v.to_str().ok()),
            "project_admin": request.headers().get("x-project-admin").is_some(),
            "service_key": request.headers().get("x-reports-service-key").is_some(),
            "cookie": request.headers().get("cookie").is_some(),
            "authorization": request.headers().get("authorization").is_some(),
        }))
    }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let server = tokio::spawn(async move { axum::serve(listener, upstream).await.unwrap() });
    let mut s = state().await;
    Arc::make_mut(&mut s.settings.values)
        .insert("REPORTS_UPSTREAM".into(), format!("http://{address}"));
    // A stale environment policy cannot turn these session-only routes public.
    Arc::make_mut(&mut s.settings.values).insert(
        "PUBLIC_PROXY_ROUTES".into(),
        json!({"reports":{"POST":["/render_jobs"],"GET":["/render_jobs/*"]}}).to_string(),
    );
    let owner = "00000000-0000-4000-8000-000000000078";
    s.cache
        .set(
            "exchange_auth_app:reports-user",
            json!({"user_uuid_id":owner,"access_level":3,"csrf_token":"valid-csrf"}),
            60,
            false,
        )
        .await
        .unwrap();
    let base = "/apps/reports/v1/render_jobs";
    for headers in [
        vec![],
        vec![("authorization", "test-admin"), ("x-uuid", "forged")],
        vec![("cookie", "sid=reports-user; csrf=valid-csrf")],
        vec![
            ("cookie", "sid=reports-user; csrf=valid-csrf"),
            ("authorization", "test-admin"),
        ],
        vec![
            ("cookie", "sid=reports-user; csrf=valid-csrf"),
            ("x-csrf-token", "wrong"),
        ],
    ] {
        assert_eq!(
            call(s.clone(), "POST", base, json!({}), &headers).await.0,
            StatusCode::FORBIDDEN
        );
    }
    for path in [
        "/apps/reports/v1/./render_jobs",
        "/apps/reports/v1/%2e/render_jobs",
        "/apps/reports/v1/foo/../render_jobs/cleanup",
    ] {
        assert_eq!(
            call(
                s.clone(),
                "POST",
                path,
                json!({}),
                &[
                    ("cookie", "sid=reports-user; csrf=valid-csrf"),
                    ("authorization", "test-admin"),
                    ("x-reports-service-key", "forged-service"),
                ]
            )
            .await
            .0,
            StatusCode::BAD_REQUEST
        );
    }
    let headers = [
        ("cookie", "sid=reports-user; csrf=valid-csrf"),
        ("x-csrf-token", "valid-csrf"),
        ("x-uuid", "forged"),
        ("x-access-level", "1"),
        ("x-project-admin", "true"),
        ("x-reports-service-key", "forged-service"),
        ("authorization", "test-admin"),
    ];
    let (status, body) = call(
        s.clone(),
        "POST",
        base,
        json!({"source":{"project":"p","report":"r","dataset":"d"}}),
        &headers,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["uuid"], owner);
    assert_eq!(body["level"], "3");
    for field in ["project_admin", "service_key", "cookie", "authorization"] {
        assert_eq!(body[field], false, "{field}");
    }
    let item = format!("{base}/job-1");
    let (status, body) = call(
        s.clone(),
        "GET",
        &item,
        json!({}),
        &[("cookie", "sid=reports-user")],
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["uuid"], owner);
    assert_eq!(
        call(
            s.clone(),
            "DELETE",
            &item,
            json!({}),
            &[("cookie", "sid=reports-user")]
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );
    let confirmed = format!("{item}?confirmed=true");
    let (status, body) = call(s.clone(), "DELETE", &confirmed, json!({}), &headers).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["path"], "/render_jobs/job-1?confirmed=true");
    assert_eq!(
        call(s.clone(), "PUT", &item, json!({}), &headers).await.0,
        StatusCode::METHOD_NOT_ALLOWED
    );
    assert_eq!(
        call(
            s.clone(),
            "POST",
            &format!("{base}/cleanup"),
            json!({}),
            &headers
        )
        .await
        .0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        call(
            s.clone(),
            "POST",
            "/apps/reports/v1/admin/render_jobs/cleanup",
            json!({}),
            &[
                ("cookie", "sid=reports-user; csrf=valid-csrf"),
                ("x-csrf-token", "valid-csrf")
            ]
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );
    // Existing operator access remains on its separate administrator route.
    let (status, body) = call(
        s,
        "POST",
        "/apps/reports/v1/admin/render_jobs/cleanup",
        json!({}),
        &[
            ("authorization", "test-admin"),
            ("x-reports-service-key", "operator-fixture"),
        ],
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["service_key"], true);
    server.abort();
}

#[tokio::test]
async fn certifications_earned_collection_requires_and_forwards_real_session_owner() {
    use axum::{Router, extract::Request as Incoming, routing::any};
    let upstream = Router::new().fallback(any(|request: Incoming| async move {
        let uuid = request
            .headers()
            .get("x-uuid")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_owned();
        axum::Json(json!({"uuid":uuid,"path":request.uri().path()}))
    }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let task = tokio::spawn(async move { axum::serve(listener, upstream).await.unwrap() });
    let mut s = state().await;
    Arc::make_mut(&mut s.settings.values).insert(
        "CERTIFICATIONS_UPSTREAM".into(),
        format!("http://{address}"),
    );
    assert!(s.settings.matches(
        "FORCE_AUTH_PROXY_ROUTES",
        "certifications",
        "GET",
        "/certificates"
    ));
    assert!(!s.settings.matches(
        "PUBLIC_PROXY_ROUTES",
        "certifications",
        "GET",
        "/certificates"
    ));
    let (status, _) = call(
        s.clone(),
        "GET",
        "/apps/certifications/v1/certificates",
        json!({}),
        &[("x-uuid", "forged")],
    )
    .await;
    assert_eq!(status, 403);
    s.db.insert(
        "defaultdb_user",
        &json!({"id":91,"uuid_id":"earned-owner","first_name":"Fixture","last_name":"Owner"}),
    )
    .await
    .unwrap();
    s.cache.set("exchange_auth_app:earned-session",json!({"user_id":91,"user_uuid_id":"earned-owner","access_level":3,"is_project_admin":false}),60,false).await.unwrap();
    let (status, body) = call(
        s.clone(),
        "GET",
        "/apps/certifications/v1/certificates?limit=1&offset=0",
        json!({}),
        &[("cookie", "sid=earned-session"), ("x-uuid", "forged")],
    )
    .await;
    assert_eq!(status, 200);
    assert_eq!(body["uuid"], "earned-owner");
    assert_eq!(body["path"], "/certificates");
    task.abort();
}

async fn call_with_headers(
    s: domain::State,
    method: &str,
    path: &str,
    body: Value,
    headers: &[(&str, &str)],
) -> (StatusCode, axum::http::HeaderMap, Value) {
    let mut req = Request::builder().method(method).uri(path);
    for (k, v) in headers {
        req = req.header(*k, *v);
    }
    let mut req = req
        .body(Body::from(serde_json::to_vec(&body).unwrap()))
        .unwrap();
    req.extensions_mut().insert(ConnectInfo(
        "127.0.0.1:5000".parse::<std::net::SocketAddr>().unwrap(),
    ));
    let res = presentation::router(s).oneshot(req).await.unwrap();
    let status = res.status();
    let res_headers = res.headers().clone();
    let body_bytes = to_bytes(res.into_body(), 4 * 1024 * 1024).await.unwrap();
    (
        status,
        res_headers,
        serde_json::from_slice(&body_bytes).unwrap_or(Value::Null),
    )
}

fn cookie_max_age(header: &str) -> u64 {
    header
        .split(';')
        .map(str::trim)
        .find_map(|part| part.strip_prefix("Max-Age="))
        .unwrap()
        .parse()
        .unwrap()
}

#[tokio::test]
async fn web_exchange_csrf_cookie_max_age_is_at_least_session_ttl() {
    for (session_ttl, csrf_ttl, expected_sid, expected_csrf) in [
        (None, None, 90000_u64, 90000_u64),
        (Some("90000"), Some("86400"), 90000_u64, 90000_u64),
        (Some("90000"), Some("100000"), 90000_u64, 100000_u64),
    ] {
        let mut s = state().await;
        if let Some(v) = session_ttl {
            Arc::make_mut(&mut s.settings.values).insert("SESSION_TTL_SECONDS".into(), v.into());
        }
        if let Some(v) = csrf_ttl {
            Arc::make_mut(&mut s.settings.values).insert("CSRF_TTL_SECONDS".into(), v.into());
        }
        let fernet = fernet::Fernet::new(&s.settings.get("FERNET_KEY_SECRET")).unwrap();
        let jti = format!("jti-{}", uuid::Uuid::new_v4());
        let payload = json!({
            "jti": jti,
            "app": "annotations",
            "uuid_id": "csrf-parity-user",
            "email": "parity@example.test",
            "access_level": 3,
            "is_active": true,
            "id": 77,
            "provider_user_id": "sub-parity-1",
            "provider": "supabase",
            "exp": domain::auth::now() + 60,
        });
        let artifact = fernet.encrypt(&serde_json::to_vec(&payload).unwrap());
        s.cache
            .set(
                &format!("exchange_artifact:{jti}"),
                json!({"app": "annotations"}),
                60,
                true,
            )
            .await
            .unwrap();

        let (status, headers, body) = call_with_headers(
            s,
            "POST",
            "/apps/api/v1/exchange",
            json!({"auth_exchange_token": artifact, "app": "annotations"}),
            &[
                ("content-type", "application/json"),
                ("origin", "https://annotations.asodya.com"),
                ("x-forwarded-host", "api.asodya.com"),
                ("x-forwarded-proto", "https"),
            ],
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");

        let cookies: Vec<&str> = headers
            .get_all("set-cookie")
            .iter()
            .map(|v| v.to_str().unwrap())
            .collect();
        let sid_cookie = cookies.iter().find(|c| c.starts_with("sid=")).unwrap();
        let csrf_cookie = cookies.iter().find(|c| c.starts_with("csrf=")).unwrap();
        assert!(sid_cookie.contains("; HttpOnly"));
        assert!(!csrf_cookie.contains("HttpOnly"));
        let sid_age = cookie_max_age(sid_cookie);
        let csrf_age = cookie_max_age(csrf_cookie);
        assert_eq!(sid_age, expected_sid);
        assert_eq!(csrf_age, expected_csrf);
        assert!(csrf_age >= sid_age);
    }
}

#[tokio::test]
async fn user_info_recovers_missing_or_mismatched_csrf_cookie_for_browser_session() {
    let mut s = state().await;
    Arc::make_mut(&mut s.settings.values).insert("SESSION_TTL_SECONDS".into(), "90000".into());
    Arc::make_mut(&mut s.settings.values).insert("CSRF_TTL_SECONDS".into(), "86400".into());
    s.db.insert(
        "defaultdb_user",
        &json!({
            "id": 101,
            "uuid_id": "browser-csrf-user",
            "email": "browser@example.test",
            "first_name": "Browser",
            "last_name": "User",
            "access_level": 3,
            "is_active": true
        }),
    )
    .await
    .unwrap();
    let session_key = "exchange_auth_app:browser-sid-1";
    s.cache
        .set(
            session_key,
            json!({
                "session_id": "browser-sid-1",
                "user_id": 101,
                "user_uuid_id": "browser-csrf-user",
                "email": "browser@example.test",
                "access_level": 3,
                "csrf_token": "session-csrf-token-1"
            }),
            90000,
            false,
        )
        .await
        .unwrap();

    for cookie_header in [
        "sid=browser-sid-1",
        "sid=browser-sid-1; csrf=stale-csrf-token",
    ] {
        let (status, headers, body) = call_with_headers(
            s.clone(),
            "GET",
            "/user/info/v1/",
            json!({}),
            &[
                ("cookie", cookie_header),
                ("x-forwarded-host", "api.asodya.com"),
                ("x-forwarded-proto", "https"),
            ],
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["data"]["email"], "browser@example.test");

        let set_cookies: Vec<&str> = headers
            .get_all("set-cookie")
            .iter()
            .map(|v| v.to_str().unwrap())
            .collect();
        assert_eq!(set_cookies.len(), 1, "{set_cookies:?}");
        let csrf_cookie = set_cookies[0];
        assert!(csrf_cookie.starts_with("csrf=session-csrf-token-1; Path=/; Max-Age=90000; SameSite=lax; Domain=.asodya.com; Secure"));
        assert!(!csrf_cookie.contains("HttpOnly"));

        // Verify the cached session CSRF token was not rotated.
        let stored = s.cache.get(session_key, false).await.unwrap().unwrap();
        assert_eq!(stored["csrf_token"], "session-csrf-token-1");
    }
}

#[tokio::test]
async fn user_info_does_not_emit_set_cookie_when_csrf_matches() {
    let s = state().await;
    s.db.insert(
        "defaultdb_user",
        &json!({
            "id": 102,
            "uuid_id": "matching-csrf-user",
            "email": "match@example.test",
            "access_level": 3,
            "is_active": true
        }),
    )
    .await
    .unwrap();
    s.cache
        .set(
            "exchange_auth_app:match-sid-1",
            json!({
                "session_id": "match-sid-1",
                "user_id": 102,
                "user_uuid_id": "matching-csrf-user",
                "email": "match@example.test",
                "access_level": 3,
                "csrf_token": "matching-csrf-token"
            }),
            90000,
            false,
        )
        .await
        .unwrap();

    let (status, headers, body) = call_with_headers(
        s,
        "GET",
        "/user/info/v1/",
        json!({}),
        &[("cookie", "sid=match-sid-1; csrf=matching-csrf-token")],
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(headers.get_all("set-cookie").iter().count(), 0);
}

#[tokio::test]
async fn user_info_does_not_emit_csrf_cookie_for_native_session() {
    let s = state().await;
    s.db.insert(
        "defaultdb_user",
        &json!({
            "id": 103,
            "uuid_id": "native-csrf-user",
            "email": "native@example.test",
            "access_level": 3,
            "is_active": true
        }),
    )
    .await
    .unwrap();
    let now = domain::auth::now();
    s.cache
        .set(
            "exchange_auth_app:native-sid-1",
            json!({
                "session_id": "native-sid-1",
                "user_id": 103,
                "user_uuid_id": "native-csrf-user",
                "email": "native@example.test",
                "access_level": 3,
                "csrf_token": "native-csrf-token",
                "native": true,
                "created_at": now,
                "last_used_at": now
            }),
            90000,
            false,
        )
        .await
        .unwrap();

    let (status, headers, body) = call_with_headers(
        s,
        "GET",
        "/user/info/v1/",
        json!({}),
        &[("cookie", "sid=native-sid-1")],
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(headers.get_all("set-cookie").iter().count(), 0);
}

#[tokio::test]
async fn apple_download_public_methods_are_exact() {
    let state = state().await;
    let settings = &state.settings;
    for app in ["cortex", "certifications"] {
        for platform in ["macos-arm64", "macos-x64", "ios"] {
            let path = format!("/downloads/{platform}");
            assert!(settings.matches("PUBLIC_PROXY_ROUTES", app, "GET", &path));
            assert!(settings.matches("PUBLIC_PROXY_ROUTES", app, "OPTIONS", &path));
            for method in ["HEAD", "POST", "PUT", "DELETE"] {
                assert!(!settings.matches("PUBLIC_PROXY_ROUTES", app, method, &path));
            }
        }
        for platform in ["macos-arm64", "macos-x64"] {
            let path = format!("/downloads/{platform}/zip");
            for method in ["GET", "HEAD", "OPTIONS"] {
                assert!(settings.matches("PUBLIC_PROXY_ROUTES", app, method, &path));
            }
            for method in ["POST", "PUT", "DELETE"] {
                assert!(!settings.matches("PUBLIC_PROXY_ROUTES", app, method, &path));
            }
        }
        for path in [
            "/downloads/ios/ipa",
            "/downloads/ios/zip",
            "/admin/downloads/macos-arm64",
            "/downloads/macos-arm64/zip/extra",
        ] {
            assert!(!settings.matches("PUBLIC_PROXY_ROUTES", app, "GET", path));
        }
        if app == "certifications" {
            for (method, path) in [
                ("GET", "/downloads/macos"),
                ("GET", "/downloads/macos/development.zip"),
                ("HEAD", "/downloads/macos/development.zip"),
                ("GET", "/downloads/ios/manual.ipa"),
                ("HEAD", "/downloads/ios/manual.ipa"),
            ] {
                assert!(settings.matches("PUBLIC_PROXY_ROUTES", app, method, path));
                assert!(!settings.matches("FORCE_AUTH_PROXY_ROUTES", app, method, path));
            }
        } else {
            assert!(!settings.matches("PUBLIC_PROXY_ROUTES", app, "GET", "/downloads/macos"));
        }
    }
}

#[tokio::test]
async fn cortex_version_is_an_exact_read_only_public_route() {
    let state = state().await;
    assert!(
        state
            .settings
            .matches("PUBLIC_PROXY_ROUTES", "cortex", "GET", "/version")
    );
    for method in ["HEAD", "POST", "PUT", "DELETE"] {
        assert!(
            !state
                .settings
                .matches("PUBLIC_PROXY_ROUTES", "cortex", method, "/version")
        );
    }
    assert!(
        !state
            .settings
            .matches("PUBLIC_PROXY_ROUTES", "cortex", "GET", "/version/extra")
    );
}

#[tokio::test]
async fn gateway_and_registered_apps_expose_public_version_endpoints() {
    let s = state().await;
    let (status, body) = call(s.clone(), "GET", "/apps/api/v1/version", json!({}), &[]).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["message"]["code"], "version_retrieved");
    assert_eq!(body["message"]["text"], "API gateway version retrieved.");
    assert_eq!(body["data"]["app_id"], "api_for_apps");
    assert_eq!(body["data"]["version"], env!("CARGO_PKG_VERSION"));
    let deployed = body["data"]["deployed_at"].as_str().unwrap();
    assert!(
        deployed.ends_with("+07:00"),
        "unexpected deployed_at: {deployed}"
    );

    for app in [
        "certifications",
        "cortex",
        "domain",
        "wilson_borba",
        "reports",
        "annotations",
        "autodroid",
    ] {
        assert!(
            s.settings
                .matches("PUBLIC_PROXY_ROUTES", app, "GET", "/version"),
            "{app} GET /version must be public"
        );
        assert!(
            !s.settings
                .matches("FORCE_AUTH_PROXY_ROUTES", app, "GET", "/version"),
            "{app} GET /version must not require auth"
        );
    }

    let spec: Value =
        serde_json::from_str(include_str!("presentation/assets/openapi.json")).unwrap();
    assert!(spec["paths"]["/apps/api/v1/version"]["get"].is_object());
}

#[tokio::test]
async fn dynamic_cortex_release_routes_and_backend_proxied_apple_downloads() {
    use axum::{Router, routing::any};

    let upstream = Router::new().fallback(any(|req: axum::extract::Request| async move {
        if req.uri().path() == "/downloads/macos/installer.dmg"
            && req
                .headers()
                .get("range")
                .is_some_and(|range| range == "bytes=1-3")
        {
            return axum::response::Response::builder()
                .status(206)
                .header("content-type", "application/x-apple-diskimage")
                .header("content-range", "bytes 1-3/6")
                .header("accept-ranges", "bytes")
                .header(
                    "content-disposition",
                    "attachment; filename=annotations.dmg",
                )
                .body(Body::from("bcd"))
                .unwrap();
        }
        axum::response::IntoResponse::into_response(axum::Json(json!({
            "method": req.method().as_str(),
            "path": req.uri().path(),
            "x_uuid": req.headers().get("x-uuid").and_then(|v| v.to_str().ok()),
        })))
    }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = tokio::spawn(async move { axum::serve(listener, upstream).await.unwrap() });

    let mut s = state().await;
    let values = Arc::make_mut(&mut s.settings.values);
    values.insert("CERTIFICATIONS_UPSTREAM".into(), format!("http://{addr}"));
    values.insert("ANNOTATIONS_UPSTREAM".into(), format!("http://{addr}"));

    // Certifications and Annotations Apple downloads now proxy directly to their backends publicly.
    for (prefix, expected_prefix) in [
        ("/apps/certifications/v1", ""),
        ("/apps/annotations/v1", ""),
    ] {
        for path in [
            "/downloads/macos",
            "/downloads/ios",
            "/downloads/macos/development.zip",
            "/downloads/ios/manual.ipa",
        ] {
            let full = format!("{prefix}{path}");
            assert!(!presentation::release_downloads::route(&full));
            let (status, body) =
                call(s.clone(), "GET", &full, json!({}), &[("x-uuid", "spoof")]).await;
            assert_eq!(status, 200, "{full}: {body}");
            assert_eq!(body["path"], format!("{expected_prefix}{path}"));
            assert!(body["x_uuid"].is_null());
        }
        for path in [
            "/downloads/macos/development.zip",
            "/downloads/ios/manual.ipa",
        ] {
            let full = format!("{prefix}{path}");
            let (status, _) = call(s.clone(), "HEAD", &full, json!({}), &[]).await;
            assert_eq!(status, 200, "HEAD {full}");
        }
    }

    let annotations = "/apps/annotations/v1/downloads/macos";
    for (method, suffix) in [
        ("GET", "installer"),
        ("GET", "installer.dmg"),
        ("HEAD", "installer.dmg"),
    ] {
        let (status, body) = call(
            s.clone(),
            method,
            &format!("{annotations}/{suffix}"),
            json!({}),
            &[],
        )
        .await;
        assert_eq!(status, 200, "{method} {suffix}");
        if method == "GET" {
            assert_eq!(body["path"], format!("/downloads/macos/{suffix}"));
        }
    }
    for (method, suffix) in [
        ("HEAD", "installer"),
        ("POST", "installer.dmg"),
        ("GET", "installer.dmg/extra"),
    ] {
        let (status, _) = call(
            s.clone(),
            method,
            &format!("{annotations}/{suffix}"),
            json!({}),
            &[],
        )
        .await;
        assert_eq!(status, 404, "{method} {suffix}");
    }

    let request = Request::builder()
        .uri(format!("{annotations}/installer.dmg"))
        .header("range", "bytes=1-3")
        .extension(ConnectInfo(
            "127.0.0.1:18999".parse::<std::net::SocketAddr>().unwrap(),
        ))
        .body(Body::empty())
        .unwrap();
    let response = presentation::router(s.clone())
        .oneshot(request)
        .await
        .unwrap();
    assert_eq!(response.status(), 206);
    assert_eq!(
        response.headers()["content-type"],
        "application/x-apple-diskimage"
    );
    assert_eq!(response.headers()["content-range"], "bytes 1-3/6");
    assert_eq!(
        response.headers()["content-disposition"],
        "attachment; filename=annotations.dmg"
    );
    assert_eq!(
        axum::body::to_bytes(response.into_body(), 6).await.unwrap(),
        "bcd"
    );

    // Desktop metadata is GET-only. File endpoints also accept HEAD.
    let app = presentation::router(s);
    for path in [
        "/apps/parallax/v1/downloads/android",
        "/apps/parallax/v1/downloads/android/apk",
        "/apps/parallax/v1/downloads/linux-x64",
        "/apps/parallax/v1/downloads/linux-x64/tar.gz",
        "/apps/parallax/v1/downloads/macos",
        "/apps/parallax/v1/downloads/macos/installer.dmg",
        "/apps/parallax/v1/downloads/linux-amd64",
        "/apps/parallax/v1/downloads/linux-amd64/deb",
        "/apps/parallax/v1/downloads/macos-arm64",
        "/apps/parallax/v1/downloads/macos-arm64/tar.gz",
        "/apps/parallax/v1/downloads/macos-x64",
        "/apps/parallax/v1/downloads/macos-x64/tar.gz",
        "/apps/parallax/v1/downloads/quest",
        "/apps/parallax/v1/downloads/quest/apk",
    ] {
        assert!(!presentation::release_downloads::route(path));
    }
    for path in [
        "/apps/cortex/v1/downloads/ios/manual.ipa",
        "/apps/cortex/v1/downloads/linux-x64",
        "/apps/cortex/v1/downloads/linux-x64/tar.gz",
        "/apps/cortex/v1/downloads/macos",
        "/apps/cortex/v1/downloads/macos/development.zip",
        "/apps/cortex/v1/downloads/cli/linux-arm64/tar.gz",
    ] {
        assert!(presentation::release_downloads::route(path));
        let request = Request::builder()
            .method("GET")
            .uri(format!("{path}?url=https://not-an-origin.example/file"))
            .header("origin", "https://certifications.asodya.com")
            .extension(ConnectInfo(
                "127.0.0.1:18999".parse::<std::net::SocketAddr>().unwrap(),
            ))
            .body(Body::empty())
            .unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), 400);
        assert_eq!(
            response.headers()["access-control-allow-origin"],
            "https://certifications.asodya.com"
        );
        let request = Request::builder()
            .method("POST")
            .uri(path)
            .extension(ConnectInfo(
                "127.0.0.1:18999".parse::<std::net::SocketAddr>().unwrap(),
            ))
            .body(Body::empty())
            .unwrap();
        let response = app.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), 405);
        let catalog = path.ends_with("/macos") || path.ends_with("/linux-x64");
        assert_eq!(
            response.headers()["allow"],
            if catalog { "GET" } else { "GET, HEAD" }
        );
    }
    server.abort();
}

#[tokio::test]
async fn autodroid_gateway_boundaries_and_openapi() {
    use axum::http::HeaderMap;
    use axum::routing::{any, get};

    let logs_query = Arc::new(std::sync::Mutex::new(None::<String>));
    let captured_logs_query = logs_query.clone();
    let upstream = axum::Router::new()
        .route(
            "/logs/stream",
            get(move |uri: axum::http::Uri| {
                let captured_logs_query = captured_logs_query.clone();
                async move {
                    *captured_logs_query.lock().unwrap() = uri.query().map(str::to_owned);
                    axum::response::Response::builder()
                        .status(200)
                        .header("content-type", "text/event-stream")
                        .body(Body::from(
                            "data: {\"level\":\"INFO\",\"app\":\"autodroid\"}\n\n",
                        ))
                        .unwrap()
                }
            }),
        )
        .fallback(any(
            |method: axum::http::Method, uri: axum::http::Uri, headers: HeaderMap| async move {
                let captured = json!({
                    "method": method.as_str(),
                    "path": uri.path(),
                    "x_uuid": headers.get("x-uuid").and_then(|v| v.to_str().ok()),
                    "x_access_level": headers.get("x-access-level").and_then(|v| v.to_str().ok()),
                    "x_display_name": headers.get("x-display-name").and_then(|v| v.to_str().ok()),
                    "authorization": headers.get("authorization").and_then(|v| v.to_str().ok()),
                    "cookie": headers.get("cookie").and_then(|v| v.to_str().ok()),
                });
                axum::Json(json!({
                    "message": { "code": "ok", "text": "echoed" },
                    "data": captured
                }))
            },
        ));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = tokio::spawn(async move { axum::serve(listener, upstream).await.unwrap() });

    let mut s = state().await;
    assert_eq!(
        s.settings.target("autodroid").as_deref(),
        Some("http://localhost:8113")
    );
    assert!(s.settings.allowed_app("autodroid"));
    assert_eq!(
        s.settings.value("NATIVE_APP_PLATFORMS")["autodroid"],
        json!(["linux", "macos", "freebsd"])
    );

    let mut values = (*s.settings.values).clone();
    values.insert("AUTODROID_UPSTREAM".into(), format!("http://{addr}"));
    s.settings.values = Arc::new(values);

    // Public read-only routes pass without session and strip forged identity headers.
    for path in [
        "/apps/autodroid/v1/health",
        "/apps/autodroid/v1/ready",
        "/apps/autodroid/v1/version",
    ] {
        let (status, body) = call(
            s.clone(),
            "GET",
            path,
            json!({}),
            &[("x-uuid", "forged-user"), ("x-access-level", "1")],
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{path}: {body}");
        assert!(body["data"]["x_uuid"].is_null());
        assert!(body["data"]["x_access_level"].is_null());
    }

    // Wrong method on public route returns 404.
    assert_eq!(
        call(
            s.clone(),
            "POST",
            "/apps/autodroid/v1/health",
            json!({}),
            &[]
        )
        .await
        .0,
        StatusCode::NOT_FOUND
    );

    // Legacy /me/engines path is removed (404).
    assert_eq!(
        call(
            s.clone(),
            "GET",
            "/apps/autodroid/v1/me/engines",
            json!({}),
            &[]
        )
        .await
        .0,
        StatusCode::NOT_FOUND
    );

    // /engines returns 401 without session and rejects forged x-uuid.
    assert_eq!(
        call(
            s.clone(),
            "GET",
            "/apps/autodroid/v1/engines",
            json!({}),
            &[("x-uuid", "forged-owner")]
        )
        .await
        .0,
        StatusCode::UNAUTHORIZED
    );

    // /engines with valid session injects verified x-uuid and strips forged headers.
    s.db.insert(
        "defaultdb_user",
        &json!({
            "id": 701,
            "uuid_id": "real-owner-uuid",
            "email": "owner@example.test",
            "first_name": "Ada",
            "last_name": "Lovelace",
            "access_level": 3,
            "is_active": true
        }),
    )
    .await
    .unwrap();
    s.cache
        .set(
            "exchange_auth_app:owner-sid",
            json!({
                "user_id": 701,
                "user_uuid_id": "real-owner-uuid",
                "access_level": 3,
                "csrf_token": "owner-csrf"
            }),
            60,
            false,
        )
        .await
        .unwrap();

    let (status, body) = call(
        s.clone(),
        "GET",
        "/apps/autodroid/v1/engines",
        json!({}),
        &[
            ("cookie", "sid=owner-sid"),
            ("x-uuid", "forged-owner"),
            ("x-display-name", "Forged%20User"),
            ("authorization", "Bearer forged"),
        ],
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["data"]["x_uuid"], "real-owner-uuid");
    assert_eq!(body["data"]["x_display_name"], "Ada%20Lovelace");
    assert!(body["data"]["authorization"].is_null());
    assert!(body["data"]["cookie"].is_null());

    // /engines/enroll mutation without session returns 401; with valid session and missing/bad CSRF returns 403.
    assert_eq!(
        call(
            s.clone(),
            "POST",
            "/apps/autodroid/v1/engines/enroll",
            json!({}),
            &[]
        )
        .await
        .0,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        call(
            s.clone(),
            "POST",
            "/apps/autodroid/v1/engines/enroll",
            json!({}),
            &[("cookie", "sid=owner-sid; csrf=owner-csrf")]
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        call(
            s.clone(),
            "POST",
            "/apps/autodroid/v1/engines/enroll",
            json!({}),
            &[
                ("cookie", "sid=owner-sid; csrf=owner-csrf"),
                ("x-csrf-token", "wrong-csrf"),
            ]
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );
    let (status, body) = call(
        s.clone(),
        "POST",
        "/apps/autodroid/v1/engines/enroll",
        json!({}),
        &[
            ("cookie", "sid=owner-sid; csrf=owner-csrf"),
            ("x-csrf-token", "owner-csrf"),
            ("x-uuid", "forged-owner"),
        ],
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["data"]["x_uuid"], "real-owner-uuid");

    // Engine-only bearer transport routes require non-empty Bearer token and strip forged identity headers.
    for path in [
        "/apps/autodroid/v1/engines/eng-1/heartbeat",
        "/apps/autodroid/v1/engines/eng-1/commands/cmd-1/result",
    ] {
        assert_eq!(
            call(s.clone(), "POST", path, json!({}), &[]).await.0,
            StatusCode::UNAUTHORIZED,
            "missing auth must be 401 on {path}"
        );
        assert_eq!(
            call(
                s.clone(),
                "POST",
                path,
                json!({}),
                &[("authorization", "Bearer   ")]
            )
            .await
            .0,
            StatusCode::UNAUTHORIZED,
            "empty bearer must be 401 on {path}"
        );
        let (status, body) = call(
            s.clone(),
            "POST",
            path,
            json!({}),
            &[
                ("authorization", "Bearer engine-secret-token"),
                ("x-uuid", "forged-uuid"),
                ("x-access-level", "1"),
                ("x-display-name", "Forged"),
                ("cookie", "sid=owner-sid"),
            ],
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{path}: {body}");
        assert_eq!(body["data"]["authorization"], "Bearer engine-secret-token");
        assert!(body["data"]["x_uuid"].is_null());
        assert!(body["data"]["x_access_level"].is_null());
        assert!(body["data"]["x_display_name"].is_null());
        assert!(body["data"]["cookie"].is_null());
    }

    // Dual-auth POST /engines/{id}/disconnect:
    // 1. With Bearer header -> engine transport auth (401 on empty bearer, passthrough when non-empty).
    assert_eq!(
        call(
            s.clone(),
            "POST",
            "/apps/autodroid/v1/engines/eng-1/disconnect",
            json!({}),
            &[("authorization", "Bearer   ")]
        )
        .await
        .0,
        StatusCode::UNAUTHORIZED
    );
    let (status, body) = call(
        s.clone(),
        "POST",
        "/apps/autodroid/v1/engines/eng-1/disconnect",
        json!({}),
        &[
            ("authorization", "Bearer engine-secret-token"),
            ("x-uuid", "forged-uuid"),
            ("cookie", "sid=owner-sid"),
        ],
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["data"]["authorization"], "Bearer engine-secret-token");
    assert!(body["data"]["x_uuid"].is_null());
    assert!(body["data"]["cookie"].is_null());
    // 2. Without Bearer header -> owner session auth + CSRF + verified x-uuid.
    assert_eq!(
        call(
            s.clone(),
            "POST",
            "/apps/autodroid/v1/engines/eng-1/disconnect",
            json!({}),
            &[]
        )
        .await
        .0,
        StatusCode::UNAUTHORIZED
    );
    assert_eq!(
        call(
            s.clone(),
            "POST",
            "/apps/autodroid/v1/engines/eng-1/disconnect",
            json!({}),
            &[("cookie", "sid=owner-sid; csrf=owner-csrf")]
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );
    let (status, body) = call(
        s.clone(),
        "POST",
        "/apps/autodroid/v1/engines/eng-1/disconnect",
        json!({}),
        &[
            ("cookie", "sid=owner-sid; csrf=owner-csrf"),
            ("x-csrf-token", "owner-csrf"),
            ("x-uuid", "forged-uuid"),
        ],
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["data"]["x_uuid"], "real-owner-uuid");
    assert!(body["data"]["authorization"].is_null());

    // /logs/stream requires admin access.
    assert_eq!(
        call(
            s.clone(),
            "GET",
            "/apps/autodroid/v1/logs/stream",
            json!({}),
            &[]
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        call(
            s.clone(),
            "GET",
            "/apps/autodroid/v1/logs/stream",
            json!({}),
            &[("cookie", "sid=owner-sid")]
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );
    s.cache
        .set(
            "exchange_auth_app:admin-sid",
            json!({"user_uuid_id":"admin-uuid","access_level":1,"csrf_token":"admin-csrf"}),
            60,
            false,
        )
        .await
        .unwrap();
    let req = Request::builder()
        .method("GET")
        .uri("/apps/autodroid/v1/logs/stream?limit=12")
        .header("cookie", "sid=admin-sid")
        .extension(ConnectInfo(
            "127.0.0.1:5000".parse::<std::net::SocketAddr>().unwrap(),
        ))
        .body(Body::empty())
        .unwrap();
    let resp = presentation::router(s.clone()).oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    assert!(
        resp.headers()["content-type"]
            .to_str()
            .unwrap()
            .starts_with("text/event-stream")
    );
    assert_eq!(logs_query.lock().unwrap().as_deref(), Some("limit=12"));
    drop(resp);

    for bad_query in ["limit=257", "limit=abc", "limit=-1"] {
        assert_eq!(
            call(
                s.clone(),
                "GET",
                &format!("/apps/autodroid/v1/logs/stream?{bad_query}"),
                json!({}),
                &[("cookie", "sid=admin-sid")]
            )
            .await
            .0,
            StatusCode::UNPROCESSABLE_ENTITY,
            "expected 422 for {bad_query}"
        );
    }

    // Unknown and traversal routes return 404.
    for path in [
        "/apps/autodroid/v1/unknown",
        "/apps/autodroid/v1/admin/secret",
        "/apps/autodroid/v1/engines/../health",
        "/apps/autodroid/v1/engines/%2e%2e/health",
        "/apps/autodroid/v1//health",
        "/apps/autodroid/v1/me/engines",
    ] {
        assert_eq!(
            call(s.clone(), "GET", path, json!({}), &[]).await.0,
            StatusCode::NOT_FOUND,
            "expected 404 for {path}"
        );
    }

    // OpenAPI spec contains typed autodroid routes, autodroid-cloud const, and EngineBearer scheme.
    let spec: Value =
        serde_json::from_str(include_str!("presentation/assets/openapi.json")).unwrap();
    for path in [
        "/apps/autodroid/v1/health",
        "/apps/autodroid/v1/ready",
        "/apps/autodroid/v1/version",
        "/apps/autodroid/v1/logs/stream",
        "/apps/autodroid/v1/engines",
        "/apps/autodroid/v1/engines/enroll",
        "/apps/autodroid/v1/engines/{engine_id}/devices/discover",
        "/apps/autodroid/v1/engines/{engine_id}/emulators",
        "/apps/autodroid/v1/engines/{engine_id}/flows",
        "/apps/autodroid/v1/engines/{engine_id}/routes/plan",
        "/apps/autodroid/v1/engines/{engine_id}/runs/{run_id}/progress",
        "/apps/autodroid/v1/engines/{engine_id}/runs/{run_id}/sign-in",
        "/apps/autodroid/v1/engines/{engine_id}/queue/settings",
        "/apps/autodroid/v1/engines/{engine_id}/input-sets",
        "/apps/autodroid/v1/engines/{engine_id}/feedback",
        "/apps/autodroid/v1/engines/{engine_id}/commands/{command_id}",
        "/apps/autodroid/v1/engines/{engine_id}/heartbeat",
        "/apps/autodroid/v1/engines/{engine_id}/commands/{command_id}/result",
        "/apps/autodroid/v1/engines/{engine_id}/disconnect",
    ] {
        assert!(
            spec["paths"][path].is_object(),
            "missing openapi path {path}"
        );
    }
    for schema_name in [
        "AutodroidHealthData",
        "AutodroidReadyData",
        "AutodroidVersionData",
    ] {
        assert_eq!(
            spec["components"]["schemas"][schema_name]["properties"]["service"]["const"],
            "autodroid-cloud"
        );
    }
    assert!(
        spec["components"]["schemas"]
            .get("AutodroidGenericData")
            .is_none()
    );
    assert!(
        spec["components"]["schemas"]
            .get("AutodroidGenericList")
            .is_none()
    );
    assert!(
        spec["paths"]["/apps/autodroid/v1/engines/{engine_id}/decisions"]["get"]["parameters"]
            .as_array()
            .unwrap()
            .iter()
            .any(|p| p["name"] == "status" && p["in"] == "query")
    );
    assert!(
        spec["paths"]["/apps/autodroid/v1/engines/{engine_id}/runs/{run_id}/decisions/{decision_id}/answer"]["post"]["responses"]["409"]
            .is_object()
    );
    assert!(spec["components"]["securitySchemes"]["EngineBearer"].is_object());

    // Confirm zero /me/ operational routes remain in OpenAPI (only profile/identity/settings).
    let remaining_me: Vec<&str> = spec["paths"]
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .filter(|p| p.ends_with("/me") || p.contains("/me/"))
        .collect();
    assert_eq!(
        remaining_me,
        vec![
            "/apps/certifications/v1/me/identity",
            "/apps/parallax/v1/me/settings",
            "/apps/reports/v1/me",
        ]
    );

    server.abort();
}

#[tokio::test]
async fn optional_auth_proxy_routes_strip_spoofed_headers_and_attach_verified_sessions() {
    use axum::{Router, extract::Request as Incoming, routing::any};

    let upstream = Router::new().fallback(any(|req: Incoming| async move {
        let uuid = req
            .headers()
            .get("x-uuid")
            .and_then(|v| v.to_str().ok())
            .map(str::to_owned);
        axum::Json(json!({"uuid": uuid, "path": req.uri().path()}))
    }));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = tokio::spawn(async move { axum::serve(listener, upstream).await.unwrap() });

    let mut s = state().await;
    let values = Arc::make_mut(&mut s.settings.values);
    values.insert("REPORTS_UPSTREAM".into(), format!("http://{addr}"));
    values.insert("CERTIFICATIONS_UPSTREAM".into(), format!("http://{addr}"));
    s.cache
        .set(
            "exchange_auth_app:opt-user",
            json!({"user_uuid_id":"verified-opt-user","access_level":3,"csrf_token":"c"}),
            60,
            false,
        )
        .await
        .unwrap();

    for path in [
        "/apps/reports/v1/projects/demo/reports",
        "/apps/certifications/v1/quizzes/q1/statistics",
    ] {
        // Anonymous with spoofed x-uuid forwards without x-uuid.
        let (status, body) =
            call(s.clone(), "GET", path, json!({}), &[("x-uuid", "spoofed")]).await;
        assert_eq!(status, StatusCode::OK, "{path}: {body}");
        assert!(body["uuid"].is_null(), "spoofed uuid leaked on {path}");

        // Invalid/expired sid cookie forwards anonymously without x-uuid.
        let (status, body) = call(
            s.clone(),
            "GET",
            path,
            json!({}),
            &[("cookie", "sid=expired-sid"), ("x-uuid", "spoofed")],
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{path}: {body}");
        assert!(body["uuid"].is_null(), "expired sid leaked uuid on {path}");

        // Valid sid cookie attaches verified x-uuid and overrides spoofed value.
        let (status, body) = call(
            s.clone(),
            "GET",
            path,
            json!({}),
            &[("cookie", "sid=opt-user"), ("x-uuid", "spoofed")],
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{path}: {body}");
        assert_eq!(body["uuid"], "verified-opt-user");
    }

    // Certifications /quizzes/{id}/summary requires auth; /quizzes/{id} stays public.
    assert_eq!(
        call(
            s.clone(),
            "GET",
            "/apps/certifications/v1/quizzes/q1/summary",
            json!({}),
            &[]
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );
    let (status, body) = call(
        s.clone(),
        "GET",
        "/apps/certifications/v1/quizzes/q1/summary",
        json!({}),
        &[("cookie", "sid=opt-user")],
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["uuid"], "verified-opt-user");
    assert_eq!(
        call(
            s,
            "GET",
            "/apps/certifications/v1/quizzes/q1",
            json!({}),
            &[]
        )
        .await
        .0,
        StatusCode::OK
    );

    server.abort();
}

#[tokio::test]
async fn tasks_gateway_proxy_auth_public_logs_and_openapi() {
    use axum::{
        Router,
        extract::Request as Incoming,
        response::{IntoResponse, Response},
        routing::any,
    };
    use std::sync::Mutex as StdMutex;

    let logs_query = Arc::new(StdMutex::new(None::<String>));
    let logs_query_ref = logs_query.clone();

    let upstream = Router::new().fallback(any(move |req: Incoming| {
        let logs_query_ref = logs_query_ref.clone();
        async move {
            let path = req.uri().path().to_owned();
            if path == "/logs/stream" {
                *logs_query_ref.lock().unwrap() = req.uri().query().map(str::to_owned);
                return Response::builder()
                    .status(StatusCode::OK)
                    .header("content-type", "text/event-stream")
                    .body(Body::from(
                        "event: log\ndata: 2026-12-26T09:00:00Z INFO tasks main ready\n\n",
                    ))
                    .unwrap();
            }
            let x_uuid = req
                .headers()
                .get("x-uuid")
                .and_then(|v| v.to_str().ok())
                .map(str::to_owned);
            let x_access_level = req
                .headers()
                .get("x-access-level")
                .and_then(|v| v.to_str().ok())
                .map(str::to_owned);
            let has_cookie = req.headers().contains_key("cookie");
            let has_auth = req.headers().contains_key("authorization");
            axum::Json(json!({
                "message": { "code": "ok", "text": "Upstream ok." },
                "data": {
                    "app_id": "tasks",
                    "path": path,
                    "x_uuid": x_uuid,
                    "x_access_level": x_access_level,
                    "has_cookie": has_cookie,
                    "has_auth": has_auth
                }
            }))
            .into_response()
        }
    }));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = tokio::spawn(async move { axum::serve(listener, upstream).await.unwrap() });

    let mut s = state().await;
    assert!(s.settings.allowed_app("tasks"));
    assert_eq!(
        s.settings.origin_app("https://tasks.asodya.com").as_deref(),
        Some("tasks")
    );
    let values = Arc::make_mut(&mut s.settings.values);
    values.insert("TASKS_UPSTREAM".into(), format!("http://{addr}"));

    // Public routes succeed without auth and strip spoofed identity headers.
    for path in [
        "/apps/tasks/v1/health",
        "/apps/tasks/v1/ready",
        "/apps/tasks/v1/version",
        "/apps/tasks/v1/public/tasks/share-abc-123",
        "/apps/tasks/v1/downloads/android",
        "/apps/tasks/v1/downloads/android/apk",
        "/apps/tasks/v1/downloads/linux-x64",
        "/apps/tasks/v1/downloads/linux-x64/tar.gz",
        "/apps/tasks/v1/downloads/macos",
        "/apps/tasks/v1/downloads/macos/installer",
        "/apps/tasks/v1/downloads/macos/installer.dmg",
        "/apps/tasks/v1/downloads/macos/development.zip",
        "/apps/tasks/v1/downloads/ios",
        "/apps/tasks/v1/downloads/ios/manual.ipa",
    ] {
        let (status, body) = call(
            s.clone(),
            "GET",
            path,
            json!({}),
            &[("x-uuid", "forged-uuid")],
        )
        .await;
        assert_eq!(status, StatusCode::OK, "expected 200 on {path}: {body}");
        assert!(body["data"]["x_uuid"].is_null(), "spoofed uuid on {path}");
        assert!(!body["data"]["has_auth"].as_bool().unwrap());
    }

    // Public HEAD checks on download binary routes succeed without auth.
    for path in [
        "/apps/tasks/v1/downloads/android/apk",
        "/apps/tasks/v1/downloads/linux-x64/tar.gz",
        "/apps/tasks/v1/downloads/macos/installer.dmg",
        "/apps/tasks/v1/downloads/macos/development.zip",
        "/apps/tasks/v1/downloads/ios/manual.ipa",
    ] {
        let req = Request::builder()
            .method("HEAD")
            .uri(path)
            .header("x-uuid", "forged-uuid")
            .extension(ConnectInfo(
                "127.0.0.1:5000".parse::<std::net::SocketAddr>().unwrap(),
            ))
            .body(Body::empty())
            .unwrap();
        let resp = presentation::router(s.clone()).oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK, "expected HEAD 200 on {path}");
    }

    // Protected routes require authenticated session and enforce CSRF on mutations.
    for (method, path) in [
        ("GET", "/apps/tasks/v1/workspaces"),
        ("POST", "/apps/tasks/v1/workspaces"),
        ("GET", "/apps/tasks/v1/tasks"),
        ("PATCH", "/apps/tasks/v1/tasks/t1/visibility"),
        ("GET", "/apps/tasks/v1/roles"),
        ("GET", "/apps/tasks/v1/goals"),
        ("GET", "/apps/tasks/v1/drafts"),
        ("POST", "/apps/tasks/v1/invites/tok123/accept"),
        ("GET", "/apps/tasks/v1/workspaces/ws1/views/v1/execute"),
    ] {
        assert_eq!(
            call(
                s.clone(),
                method,
                path,
                json!({}),
                &[("x-uuid", "forged-uuid")]
            )
            .await
            .0,
            StatusCode::FORBIDDEN,
            "anonymous caller must be rejected on {method} {path}"
        );
    }

    s.cache
        .set(
            "exchange_auth_app:tasks-user-sid",
            json!({"user_uuid_id":"tasks-user-uuid","access_level":3,"csrf_token":"tasks-csrf"}),
            60,
            false,
        )
        .await
        .unwrap();
    s.cache
        .set(
            "exchange_auth_app:tasks-admin-sid",
            json!({"user_uuid_id":"tasks-admin-uuid","access_level":1,"csrf_token":"admin-csrf"}),
            60,
            false,
        )
        .await
        .unwrap();

    // Missing CSRF header rejected on authenticated POST.
    assert_eq!(
        call(
            s.clone(),
            "POST",
            "/apps/tasks/v1/workspaces",
            json!({"name": "Team"}),
            &[("cookie", "sid=tasks-user-sid; csrf=tasks-csrf")]
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );

    // Valid authenticated GET + POST inject verified x-uuid and strip cookie/forged x-uuid.
    let (status, body) = call(
        s.clone(),
        "GET",
        "/apps/tasks/v1/tasks",
        json!({}),
        &[("cookie", "sid=tasks-user-sid"), ("x-uuid", "forged-uuid")],
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["data"]["x_uuid"], "tasks-user-uuid");
    assert_eq!(body["data"]["x_access_level"], "3");
    assert!(!body["data"]["has_cookie"].as_bool().unwrap());

    let (status, body) = call(
        s.clone(),
        "POST",
        "/apps/tasks/v1/workspaces",
        json!({"name": "Team"}),
        &[
            ("cookie", "sid=tasks-user-sid; csrf=tasks-csrf"),
            ("x-csrf-token", "tasks-csrf"),
            ("x-uuid", "forged-uuid"),
        ],
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["data"]["x_uuid"], "tasks-user-uuid");

    // Admin routes and /logs/stream deny anonymous and standard users, allow admin.
    assert_eq!(
        call(
            s.clone(),
            "GET",
            "/apps/tasks/v1/logs/stream",
            json!({}),
            &[]
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        call(
            s.clone(),
            "GET",
            "/apps/tasks/v1/logs/stream",
            json!({}),
            &[("cookie", "sid=tasks-user-sid")]
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        call(
            s.clone(),
            "GET",
            "/apps/tasks/v1/admin/status",
            json!({}),
            &[("cookie", "sid=tasks-user-sid")]
        )
        .await
        .0,
        StatusCode::FORBIDDEN
    );
    for (method, path) in [
        ("GET", "/apps/tasks/v1/admin/downloads/android"),
        ("POST", "/apps/tasks/v1/admin/downloads/macos"),
        ("DELETE", "/apps/tasks/v1/admin/downloads/ios/rel-1"),
    ] {
        assert_eq!(
            call(s.clone(), method, path, json!({}), &[]).await.0,
            StatusCode::FORBIDDEN,
            "anonymous caller must be rejected on {method} {path}"
        );
        assert_eq!(
            call(
                s.clone(),
                method,
                path,
                json!({}),
                &[
                    ("cookie", "sid=tasks-user-sid; csrf=tasks-csrf"),
                    ("x-csrf-token", "tasks-csrf")
                ]
            )
            .await
            .0,
            StatusCode::FORBIDDEN,
            "non-admin caller must be rejected on {method} {path}"
        );
    }
    assert_eq!(
        call(
            s.clone(),
            "GET",
            "/apps/tasks/v1/admin/downloads/android",
            json!({}),
            &[("cookie", "sid=tasks-admin-sid")]
        )
        .await
        .0,
        StatusCode::OK
    );

    let req = Request::builder()
        .method("GET")
        .uri("/apps/tasks/v1/logs/stream?limit=15")
        .header("cookie", "sid=tasks-admin-sid")
        .extension(ConnectInfo(
            "127.0.0.1:5000".parse::<std::net::SocketAddr>().unwrap(),
        ))
        .body(Body::empty())
        .unwrap();
    let resp = presentation::router(s.clone()).oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    assert!(
        resp.headers()["content-type"]
            .to_str()
            .unwrap()
            .starts_with("text/event-stream")
    );
    assert_eq!(logs_query.lock().unwrap().as_deref(), Some("limit=15"));
    drop(resp);

    // Central OpenAPI contract includes Tasks operations, TasksVersionData app_id const, and zero /me/ routes.
    let spec: Value =
        serde_json::from_str(include_str!("presentation/assets/openapi.json")).unwrap();
    for path in [
        "/apps/tasks/v1/health",
        "/apps/tasks/v1/ready",
        "/apps/tasks/v1/version",
        "/apps/tasks/v1/logs/stream",
        "/apps/tasks/v1/public/tasks/{public_share_id}",
        "/apps/tasks/v1/workspaces",
        "/apps/tasks/v1/tasks",
        "/apps/tasks/v1/cycles/{cycle_id}/tasks",
        "/apps/tasks/v1/milestones/{milestone_id}/tasks",
        "/apps/tasks/v1/workspaces/{workspace_id}/views/{view_id}/execute",
        "/apps/tasks/v1/workspaces/{workspace_id}/webhooks",
        "/apps/tasks/v1/downloads/android",
        "/apps/tasks/v1/downloads/android/apk",
        "/apps/tasks/v1/downloads/linux-x64",
        "/apps/tasks/v1/downloads/linux-x64/tar.gz",
        "/apps/tasks/v1/downloads/macos",
        "/apps/tasks/v1/downloads/macos/installer",
        "/apps/tasks/v1/downloads/macos/installer.dmg",
        "/apps/tasks/v1/downloads/macos/development.zip",
        "/apps/tasks/v1/downloads/ios",
        "/apps/tasks/v1/downloads/ios/manual.ipa",
        "/apps/tasks/v1/admin/downloads/{platform}",
    ] {
        assert!(
            spec["paths"][path].is_object(),
            "missing tasks openapi path {path}"
        );
    }
    assert_eq!(
        spec["paths"]["/apps/tasks/v1/downloads/linux-x64"]["get"]["security"],
        json!([])
    );
    assert_eq!(
        spec["paths"]["/apps/tasks/v1/admin/downloads/{platform}"]["get"]["x-access-level"],
        "administrator"
    );
    assert_eq!(
        spec["components"]["schemas"]["TasksVersionData"]["properties"]["app_id"]["const"],
        "tasks"
    );
    assert_eq!(
        spec["paths"]["/apps/tasks/v1/public/tasks/{public_share_id}"]["get"]["security"],
        json!([])
    );
    assert!(
        !spec["paths"]
            .as_object()
            .unwrap()
            .keys()
            .any(|p| p.starts_with("/apps/tasks/v1/") && (p.ends_with("/me") || p.contains("/me/")))
    );

    server.abort();
}

#[tokio::test]
async fn parallax_gateway_proxy_auth_public_logs_and_openapi() {
    use axum::{
        Router,
        extract::Request as Incoming,
        http::Method,
        response::{IntoResponse, Response},
        routing::any,
    };
    use futures_util::StreamExt;
    use std::sync::Mutex as StdMutex;

    let logs_capture = Arc::new(StdMutex::new((
        None::<String>,
        None::<String>,
        None::<String>,
    )));
    let logs_capture_ref = logs_capture.clone();

    let upstream = Router::new().fallback(any(move |req: Incoming| {
        let logs_capture_ref = logs_capture_ref.clone();
        async move {
            let path = req.uri().path().to_owned();
            let method = req.method().clone();
            let x_uuid = req
                .headers()
                .get("x-uuid")
                .and_then(|v| v.to_str().ok())
                .map(str::to_owned);
            let x_display_name = req
                .headers()
                .get("x-display-name")
                .and_then(|v| v.to_str().ok())
                .map(str::to_owned);
            let x_access_level = req
                .headers()
                .get("x-access-level")
                .and_then(|v| v.to_str().ok())
                .map(str::to_owned);
            let has_cookie = req.headers().contains_key("cookie");
            let has_auth = req.headers().contains_key("authorization");

            if path == "/logs/stream" {
                *logs_capture_ref.lock().unwrap() = (
                    req.uri().query().map(str::to_owned),
                    x_uuid.clone(),
                    x_access_level.clone(),
                );
                // Enforce parallax_api AdminIdentity contract (valid UUID + access_level 1).
                let valid_admin = x_uuid
                    .as_deref()
                    .is_some_and(|u| uuid::Uuid::parse_str(u).is_ok())
                    && x_access_level.as_deref() == Some("1");
                if !valid_admin {
                    return Response::builder()
                        .status(StatusCode::UNAUTHORIZED)
                        .body(Body::from("admin auth required"))
                        .unwrap();
                }
                return Response::builder()
                    .status(StatusCode::OK)
                    .header("content-type", "text/event-stream")
                    .header("cache-control", "no-store")
                    .header("x-accel-buffering", "no")
                    .body(Body::from(
                        "event: log\ndata: 2026-12-30T12:00:00Z INFO parallax main ready\n\n",
                    ))
                    .unwrap();
            }

            if path == "/devices/dev-1/events" && method == Method::GET {
                let event_stream = async_stream::stream! {
                    yield Ok::<_, std::convert::Infallible>(axum::body::Bytes::from(
                        format!(
                            "event: session_requested\ndata: {{\"x_uuid\":\"{}\",\"x_display_name\":\"{}\",\"x_access_level\":\"{}\"}}\n\n",
                            x_uuid.clone().unwrap_or_default(),
                            x_display_name.clone().unwrap_or_default(),
                            x_access_level.clone().unwrap_or_default(),
                        ),
                    ));
                    // Keep stream alive briefly to confirm zero response-body buffering.
                    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
                    yield Ok::<_, std::convert::Infallible>(axum::body::Bytes::from(
                        "event: signal\ndata: {\"signal_type\":\"offer\"}\n\n",
                    ));
                };
                return Response::builder()
                    .status(StatusCode::OK)
                    .header("content-type", "text/event-stream")
                    .header("cache-control", "no-store")
                    .header("x-accel-buffering", "no")
                    .body(Body::from_stream(event_stream))
                    .unwrap();
            }

            if path == "/downloads/android/apk" && matches!(method, Method::GET | Method::HEAD) {
                let full = b"PARALLAX-APK-BYTES";
                let etag = "\"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef\"";
                let sha = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
                let if_range_ok = req
                    .headers()
                    .get("if-range")
                    .is_none_or(|v| v.as_bytes() == etag.as_bytes());
                let range_hdr = req.headers().get("range").and_then(|v| v.to_str().ok());
                if if_range_ok && range_hdr == Some("bytes=0-7") {
                    let body = if method == Method::HEAD {
                        Body::empty()
                    } else {
                        Body::from(&full[0..8])
                    };
                    return Response::builder()
                        .status(StatusCode::PARTIAL_CONTENT)
                        .header("content-type", "application/vnd.android.package-archive")
                        .header("content-length", "8")
                        .header("content-range", format!("bytes 0-7/{}", full.len()))
                        .header("accept-ranges", "bytes")
                        .header("etag", etag)
                        .header("x-content-sha256", sha)
                        .header(
                            "content-disposition",
                            "attachment; filename=\"parallax-android-2.0.0.apk\"",
                        )
                        .body(body)
                        .unwrap();
                }
                let body = if method == Method::HEAD {
                    Body::empty()
                } else {
                    Body::from(&full[..])
                };
                return Response::builder()
                    .status(StatusCode::OK)
                    .header("content-type", "application/vnd.android.package-archive")
                    .header("content-length", full.len().to_string())
                    .header("accept-ranges", "bytes")
                    .header("etag", etag)
                    .header("x-content-sha256", sha)
                    .header(
                        "content-disposition",
                        "attachment; filename=\"parallax-android-2.0.0.apk\"",
                    )
                    .body(body)
                    .unwrap();
            }

            if path.starts_with("/admin/") {
                let valid_admin = x_uuid
                    .as_deref()
                    .is_some_and(|u| uuid::Uuid::parse_str(u).is_ok())
                    && x_access_level.as_deref() == Some("1");
                if !valid_admin {
                    return Response::builder()
                        .status(StatusCode::UNAUTHORIZED)
                        .body(Body::from("admin auth required"))
                        .unwrap();
                }
            }

            axum::Json(json!({
                "message": { "code": "ok", "text": "Upstream ok." },
                "data": {
                    "app_id": "parallax",
                    "method": method.as_str(),
                    "path": path,
                    "x_uuid": x_uuid,
                    "x_display_name": x_display_name,
                    "x_access_level": x_access_level,
                    "has_cookie": has_cookie,
                    "has_auth": has_auth
                }
            }))
            .into_response()
        }
    }));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = tokio::spawn(async move { axum::serve(listener, upstream).await.unwrap() });

    let mut s = state().await;
    assert!(s.settings.allowed_app("parallax"));
    assert_eq!(
        s.settings.target("parallax").as_deref(),
        Some("http://localhost:8115")
    );
    for origin in [
        "https://parallax.asodya.com",
        "http://localhost:8116",
        "http://127.0.0.1:8116",
    ] {
        assert_eq!(
            s.settings.origin_app(origin).as_deref(),
            Some("parallax"),
            "missing parallax origin {origin}"
        );
    }
    let values = Arc::make_mut(&mut s.settings.values);
    values.insert("PARALLAX_UPSTREAM".into(), format!("http://{addr}"));

    if let dal::database::Database::Sqlite(pool) = &s.db {
        sqlx::query(
            "INSERT INTO defaultdb_user (id, uuid_id, email, access_level, is_active, username, first_name, last_name) VALUES (42, '11111111-1111-4111-8111-111111111111', 'ada@asodya.com', 3, 1, 'ada', 'Ada', 'Lovelace')",
        )
        .execute(pool)
        .await
        .unwrap();
    }

    let public_paths = [
        "/apps/parallax/v1/health",
        "/apps/parallax/v1/ready",
        "/apps/parallax/v1/version",
        "/apps/parallax/v1/downloads/android",
        "/apps/parallax/v1/downloads/android/apk",
        "/apps/parallax/v1/downloads/linux-x64",
        "/apps/parallax/v1/downloads/linux-x64/tar.gz",
        "/apps/parallax/v1/downloads/macos",
        "/apps/parallax/v1/downloads/macos/installer.dmg",
        "/apps/parallax/v1/downloads/macos-arm64",
        "/apps/parallax/v1/downloads/macos-arm64/tar.gz",
        "/apps/parallax/v1/downloads/macos-x64",
        "/apps/parallax/v1/downloads/macos-x64/tar.gz",
        "/apps/parallax/v1/downloads/linux-amd64",
        "/apps/parallax/v1/downloads/linux-amd64/deb",
        "/apps/parallax/v1/downloads/quest",
        "/apps/parallax/v1/downloads/quest/apk",
    ];

    // None of the Parallax download routes are handled by legacy direct-GitHub release_downloads.
    for path in public_paths {
        assert!(!presentation::release_downloads::route(path));
    }

    // Public GET, HEAD, and OPTIONS routes succeed without auth and strip spoofed headers.
    for path in public_paths {
        if path != "/apps/parallax/v1/downloads/android/apk" {
            let (status, body) = call(
                s.clone(),
                "GET",
                path,
                json!({}),
                &[
                    ("x-uuid", "forged-uuid"),
                    ("x-display-name", "Forged"),
                    ("x-access-level", "1"),
                ],
            )
            .await;
            assert_eq!(status, StatusCode::OK, "expected GET 200 on {path}: {body}");
            assert!(body["data"]["x_uuid"].is_null(), "spoofed uuid on {path}");
            assert!(
                body["data"]["x_display_name"].is_null(),
                "spoofed display name on {path}"
            );
            assert!(
                body["data"]["x_access_level"].is_null(),
                "spoofed access level on {path}"
            );
            assert!(!body["data"]["has_auth"].as_bool().unwrap());
        }

        let head_req = Request::builder()
            .method("HEAD")
            .uri(path)
            .header("x-uuid", "forged-uuid")
            .extension(ConnectInfo(
                "127.0.0.1:5000".parse::<std::net::SocketAddr>().unwrap(),
            ))
            .body(Body::empty())
            .unwrap();
        let head_resp = presentation::router(s.clone())
            .oneshot(head_req)
            .await
            .unwrap();
        assert_eq!(
            head_resp.status(),
            StatusCode::OK,
            "expected HEAD 200 on {path}"
        );
        assert!(
            to_bytes(head_resp.into_body(), 1024)
                .await
                .unwrap()
                .is_empty()
        );

        let opt_req = Request::builder()
            .method("OPTIONS")
            .uri(path)
            .extension(ConnectInfo(
                "127.0.0.1:5000".parse::<std::net::SocketAddr>().unwrap(),
            ))
            .body(Body::empty())
            .unwrap();
        let opt_resp = presentation::router(s.clone())
            .oneshot(opt_req)
            .await
            .unwrap();
        assert_eq!(
            opt_resp.status(),
            StatusCode::NO_CONTENT,
            "expected OPTIONS 204 on {path}"
        );
    }

    // Binary download proxies Range, If-Range, 206 Partial Content, HEAD, and ETag/SHA256 cleanly.
    let etag = "\"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef\"";
    let partial_req = Request::builder()
        .method("GET")
        .uri("/apps/parallax/v1/downloads/android/apk")
        .header("range", "bytes=0-7")
        .header("if-range", etag)
        .extension(ConnectInfo(
            "127.0.0.1:5000".parse::<std::net::SocketAddr>().unwrap(),
        ))
        .body(Body::empty())
        .unwrap();
    let partial_resp = presentation::router(s.clone())
        .oneshot(partial_req)
        .await
        .unwrap();
    assert_eq!(partial_resp.status(), StatusCode::PARTIAL_CONTENT);
    assert_eq!(partial_resp.headers()["content-range"], "bytes 0-7/18");
    assert_eq!(partial_resp.headers()["etag"], etag);
    assert_eq!(
        partial_resp.headers()["x-content-sha256"],
        "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
    );
    assert_eq!(
        to_bytes(partial_resp.into_body(), 1024).await.unwrap(),
        "PARALLAX"
    );

    let mismatch_req = Request::builder()
        .method("GET")
        .uri("/apps/parallax/v1/downloads/android/apk")
        .header("range", "bytes=0-7")
        .header("if-range", "\"stale-etag\"")
        .extension(ConnectInfo(
            "127.0.0.1:5000".parse::<std::net::SocketAddr>().unwrap(),
        ))
        .body(Body::empty())
        .unwrap();
    let mismatch_resp = presentation::router(s.clone())
        .oneshot(mismatch_req)
        .await
        .unwrap();
    assert_eq!(mismatch_resp.status(), StatusCode::OK);
    assert_eq!(
        to_bytes(mismatch_resp.into_body(), 1024).await.unwrap(),
        "PARALLAX-APK-BYTES"
    );

    // Unauthenticated callers are rejected on devices, sessions, me/settings, logs, and admin routes.
    for (method, path) in [
        ("GET", "/apps/parallax/v1/devices"),
        ("POST", "/apps/parallax/v1/devices"),
        ("PATCH", "/apps/parallax/v1/devices/dev-1"),
        ("DELETE", "/apps/parallax/v1/devices/dev-1"),
        ("POST", "/apps/parallax/v1/devices/dev-1/heartbeat"),
        ("GET", "/apps/parallax/v1/devices/dev-1/events"),
        ("GET", "/apps/parallax/v1/sessions"),
        ("POST", "/apps/parallax/v1/sessions"),
        ("POST", "/apps/parallax/v1/sessions/sess-1/signals"),
        ("POST", "/apps/parallax/v1/sessions/sess-1/close"),
        ("GET", "/apps/parallax/v1/me/settings"),
        ("PATCH", "/apps/parallax/v1/me/settings"),
        ("GET", "/apps/parallax/v1/logs/stream"),
        ("GET", "/apps/parallax/v1/admin/releases"),
        ("POST", "/apps/parallax/v1/admin/releases"),
        ("POST", "/apps/parallax/v1/admin/releases/rel-1/activate"),
        ("DELETE", "/apps/parallax/v1/admin/releases/rel-1"),
    ] {
        assert_eq!(
            call(
                s.clone(),
                method,
                path,
                json!({}),
                &[("x-uuid", "forged-uuid"), ("x-access-level", "1")]
            )
            .await
            .0,
            StatusCode::FORBIDDEN,
            "anonymous caller must be rejected on {method} {path}"
        );
    }

    s.cache
        .set(
            "exchange_auth_app:parallax-user-sid",
            json!({
                "user_id": 42,
                "user_uuid_id": "11111111-1111-4111-8111-111111111111",
                "access_level": 3,
                "csrf_token": "parallax-csrf"
            }),
            60,
            false,
        )
        .await
        .unwrap();
    s.cache
        .set(
            "exchange_auth_app:parallax-admin-sid",
            json!({
                "user_uuid_id": "22222222-2222-4222-8222-222222222222",
                "access_level": 1,
                "csrf_token": "parallax-admin-csrf"
            }),
            60,
            false,
        )
        .await
        .unwrap();

    // Missing CSRF header rejected on authenticated mutations.
    for (method, path) in [
        ("POST", "/apps/parallax/v1/devices"),
        ("PATCH", "/apps/parallax/v1/devices/dev-1"),
        ("DELETE", "/apps/parallax/v1/devices/dev-1"),
        ("POST", "/apps/parallax/v1/devices/dev-1/heartbeat"),
        ("POST", "/apps/parallax/v1/sessions"),
        ("POST", "/apps/parallax/v1/sessions/sess-1/signals"),
        ("POST", "/apps/parallax/v1/sessions/sess-1/close"),
        ("PATCH", "/apps/parallax/v1/me/settings"),
    ] {
        assert_eq!(
            call(
                s.clone(),
                method,
                path,
                json!({}),
                &[("cookie", "sid=parallax-user-sid; csrf=parallax-csrf")]
            )
            .await
            .0,
            StatusCode::FORBIDDEN,
            "missing CSRF must fail on {method} {path}"
        );
    }

    // Authenticated GET and mutation forward verified identity headers and strip spoofed copies.
    let (status, body) = call(
        s.clone(),
        "GET",
        "/apps/parallax/v1/devices",
        json!({}),
        &[
            ("cookie", "sid=parallax-user-sid"),
            ("x-uuid", "forged-uuid"),
            ("x-display-name", "Forged"),
            ("x-access-level", "1"),
        ],
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(
        body["data"]["x_uuid"],
        "11111111-1111-4111-8111-111111111111"
    );
    assert_eq!(body["data"]["x_display_name"], "Ada%20Lovelace");
    assert_eq!(body["data"]["x_access_level"], "3");
    assert!(!body["data"]["has_cookie"].as_bool().unwrap());

    for (method, path) in [
        ("POST", "/apps/parallax/v1/devices"),
        ("POST", "/apps/parallax/v1/sessions"),
        ("GET", "/apps/parallax/v1/me/settings"),
        ("PATCH", "/apps/parallax/v1/me/settings"),
    ] {
        let (status, body) = call(
            s.clone(),
            method,
            path,
            json!({}),
            &[
                ("cookie", "sid=parallax-user-sid; csrf=parallax-csrf"),
                ("x-csrf-token", "parallax-csrf"),
                ("x-uuid", "forged-uuid"),
                ("x-display-name", "Forged"),
                ("x-access-level", "1"),
            ],
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{method} {path}: {body}");
        assert_eq!(
            body["data"]["x_uuid"],
            "11111111-1111-4111-8111-111111111111"
        );
        assert_eq!(body["data"]["x_display_name"], "Ada%20Lovelace");
        assert_eq!(body["data"]["x_access_level"], "3");
    }

    // Authenticated SSE GET /devices/{id}/events streams immediately without buffering timeout.
    let sse_req = Request::builder()
        .method("GET")
        .uri("/apps/parallax/v1/devices/dev-1/events")
        .header("cookie", "sid=parallax-user-sid")
        .header("x-uuid", "forged-uuid")
        .header("x-display-name", "Forged")
        .header("x-access-level", "1")
        .extension(ConnectInfo(
            "127.0.0.1:5000".parse::<std::net::SocketAddr>().unwrap(),
        ))
        .body(Body::empty())
        .unwrap();
    let sse_resp = presentation::router(s.clone())
        .oneshot(sse_req)
        .await
        .unwrap();
    assert_eq!(sse_resp.status(), StatusCode::OK);
    assert!(
        sse_resp.headers()["content-type"]
            .to_str()
            .unwrap()
            .starts_with("text/event-stream")
    );
    assert_eq!(sse_resp.headers()["cache-control"], "no-store");
    assert_eq!(sse_resp.headers()["x-accel-buffering"], "no");
    let mut sse_stream = sse_resp.into_body().into_data_stream();
    let first_chunk = sse_stream.next().await.unwrap().unwrap();
    let first_text = String::from_utf8(first_chunk.to_vec()).unwrap();
    assert!(first_text.contains("event: session_requested"));
    assert!(first_text.contains("11111111-1111-4111-8111-111111111111"));
    assert!(first_text.contains("Ada%20Lovelace"));
    let second_chunk = sse_stream.next().await.unwrap().unwrap();
    let second_text = String::from_utf8(second_chunk.to_vec()).unwrap();
    assert!(second_text.contains("event: signal"));

    // Standard users are rejected on /logs/stream and /admin/releases*.
    for (method, path) in [
        ("GET", "/apps/parallax/v1/logs/stream"),
        ("GET", "/apps/parallax/v1/admin/releases"),
        ("POST", "/apps/parallax/v1/admin/releases"),
        ("POST", "/apps/parallax/v1/admin/releases/rel-1/activate"),
        ("DELETE", "/apps/parallax/v1/admin/releases/rel-1"),
    ] {
        assert_eq!(
            call(
                s.clone(),
                method,
                path,
                json!({}),
                &[
                    ("cookie", "sid=parallax-user-sid; csrf=parallax-csrf"),
                    ("x-csrf-token", "parallax-csrf"),
                ],
            )
            .await
            .0,
            StatusCode::FORBIDDEN,
            "standard user must be rejected on {method} {path}"
        );
    }

    // Admin session and gateway admin API key succeed on /admin/releases*.
    let (status, body) = call(
        s.clone(),
        "GET",
        "/apps/parallax/v1/admin/releases",
        json!({}),
        &[("cookie", "sid=parallax-admin-sid")],
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(
        body["data"]["x_uuid"],
        "22222222-2222-4222-8222-222222222222"
    );
    assert_eq!(body["data"]["x_access_level"], "1");

    let (status, body) = call(
        s.clone(),
        "POST",
        "/apps/parallax/v1/admin/releases/rel-1/activate",
        json!({}),
        &[("authorization", "test-admin")],
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(
        body["data"]["x_uuid"],
        "00000000-0000-0000-0000-000000000000"
    );
    assert_eq!(body["data"]["x_access_level"], "1");

    // Admin session and admin API key succeed on /logs/stream with AdminIdentity headers.
    let logs_req = Request::builder()
        .method("GET")
        .uri("/apps/parallax/v1/logs/stream?limit=15")
        .header("cookie", "sid=parallax-admin-sid")
        .extension(ConnectInfo(
            "127.0.0.1:5000".parse::<std::net::SocketAddr>().unwrap(),
        ))
        .body(Body::empty())
        .unwrap();
    let logs_resp = presentation::router(s.clone())
        .oneshot(logs_req)
        .await
        .unwrap();
    assert_eq!(logs_resp.status(), StatusCode::OK);
    assert!(
        logs_resp.headers()["content-type"]
            .to_str()
            .unwrap()
            .starts_with("text/event-stream")
    );
    assert_eq!(
        *logs_capture.lock().unwrap(),
        (
            Some("limit=15".into()),
            Some("22222222-2222-4222-8222-222222222222".into()),
            Some("1".into()),
        )
    );
    drop(logs_resp);

    let key_logs_req = Request::builder()
        .method("GET")
        .uri("/apps/parallax/v1/logs/stream?limit=5")
        .header("authorization", "test-admin")
        .extension(ConnectInfo(
            "127.0.0.1:5000".parse::<std::net::SocketAddr>().unwrap(),
        ))
        .body(Body::empty())
        .unwrap();
    let key_logs_resp = presentation::router(s.clone())
        .oneshot(key_logs_req)
        .await
        .unwrap();
    assert_eq!(key_logs_resp.status(), StatusCode::OK);
    assert_eq!(
        *logs_capture.lock().unwrap(),
        (
            Some("limit=5".into()),
            Some("00000000-0000-0000-0000-000000000000".into()),
            Some("1".into()),
        )
    );
    drop(key_logs_resp);

    // Central OpenAPI contract includes all Parallax operations, app_id const, and zero operational /me/ paths.
    let spec: Value =
        serde_json::from_str(include_str!("presentation/assets/openapi.json")).unwrap();
    for path in [
        "/apps/parallax/v1/health",
        "/apps/parallax/v1/ready",
        "/apps/parallax/v1/version",
        "/apps/parallax/v1/logs/stream",
        "/apps/parallax/v1/downloads/android",
        "/apps/parallax/v1/downloads/android/apk",
        "/apps/parallax/v1/downloads/linux-x64",
        "/apps/parallax/v1/downloads/linux-x64/tar.gz",
        "/apps/parallax/v1/downloads/macos",
        "/apps/parallax/v1/downloads/macos/installer.dmg",
        "/apps/parallax/v1/downloads/macos-arm64",
        "/apps/parallax/v1/downloads/macos-arm64/tar.gz",
        "/apps/parallax/v1/downloads/macos-x64",
        "/apps/parallax/v1/downloads/macos-x64/tar.gz",
        "/apps/parallax/v1/downloads/linux-amd64",
        "/apps/parallax/v1/downloads/linux-amd64/deb",
        "/apps/parallax/v1/downloads/quest",
        "/apps/parallax/v1/downloads/quest/apk",
        "/apps/parallax/v1/admin/releases",
        "/apps/parallax/v1/admin/releases/{release_id}",
        "/apps/parallax/v1/admin/releases/{release_id}/activate",
        "/apps/parallax/v1/devices",
        "/apps/parallax/v1/devices/{device_id}",
        "/apps/parallax/v1/devices/{device_id}/heartbeat",
        "/apps/parallax/v1/devices/{device_id}/events",
        "/apps/parallax/v1/sessions",
        "/apps/parallax/v1/sessions/{session_id}/signals",
        "/apps/parallax/v1/sessions/{session_id}/close",
        "/apps/parallax/v1/me/settings",
    ] {
        assert!(
            spec["paths"][path].is_object(),
            "missing parallax openapi path {path}"
        );
    }
    assert_eq!(
        spec["paths"]["/apps/parallax/v1/downloads/android/apk"]["get"]["security"],
        json!([])
    );
    assert_eq!(
        spec["paths"]["/apps/parallax/v1/downloads/android/apk"]["head"]["security"],
        json!([])
    );
    assert_eq!(
        spec["paths"]["/apps/parallax/v1/downloads/android/apk"]["options"]["security"],
        json!([])
    );
    assert_eq!(
        spec["paths"]["/apps/parallax/v1/devices/{device_id}/events"]["get"]["x-access-level"],
        "session"
    );
    assert_eq!(
        spec["paths"]["/apps/parallax/v1/admin/releases"]["post"]["x-access-level"],
        "administrator"
    );
    assert_eq!(
        spec["paths"]["/apps/parallax/v1/logs/stream"]["get"]["x-access-level"],
        "administrator"
    );
    assert_eq!(
        spec["components"]["schemas"]["ParallaxVersionData"]["properties"]["app_id"]["const"],
        "parallax"
    );
    assert!(
        !spec["paths"]
            .as_object()
            .unwrap()
            .keys()
            .any(|p| p.starts_with("/apps/parallax/v1/me") && p != "/apps/parallax/v1/me/settings")
    );

    // Runtime source discovery resolves grouped parallax/parallax_api cleanly.
    let temp_ws = std::env::temp_dir().join(format!(
        "asodya-parallax-discovery-{}",
        uuid::Uuid::new_v4()
    ));
    let parallax_src = temp_ws.join("parallax/parallax_api/src/presentation/api");
    std::fs::create_dir_all(&parallax_src).unwrap();
    std::fs::write(
        parallax_src.join("mod.rs"),
        r#"pub fn router() -> Router {
    Router::new()
        .route("/version", get(system::version))
        .route("/devices", get(devices::list_devices).post(devices::enroll_device))
}
"#,
    )
    .unwrap();
    let refreshed = domain::documentation::refresh(json!({"paths":{}}), &temp_ws);
    assert!(refreshed["paths"]["/apps/parallax/v1/version"]["get"].is_object());
    assert_eq!(
        refreshed["paths"]["/apps/parallax/v1/version"]["get"]["security"],
        json!([])
    );
    assert!(refreshed["paths"]["/apps/parallax/v1/devices"]["post"].is_object());
    assert!(
        refreshed["paths"]["/apps/parallax/v1/devices"]["post"]["security"]
            .as_array()
            .is_some_and(|a| !a.is_empty())
    );
    let _ = std::fs::remove_dir_all(&temp_ws);

    server.abort();
}

#[tokio::test]
async fn annotations_tasks_post_subroutes_require_auth_and_sync_openapi() {
    use axum::response::IntoResponse;

    let upstream =
        axum::Router::new().fallback(axum::routing::any(|req: Request<Body>| async move {
            let path = req.uri().path().to_owned();
            let x_uuid = req
                .headers()
                .get("x-uuid")
                .and_then(|v| v.to_str().ok())
                .map(str::to_owned);
            let has_cookie = req.headers().contains_key("cookie");
            axum::Json(json!({
                "path": path,
                "x_uuid": x_uuid,
                "has_cookie": has_cookie,
            }))
            .into_response()
        }));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = tokio::spawn(async move { axum::serve(listener, upstream).await.unwrap() });

    let mut s = state().await;
    Arc::make_mut(&mut s.settings.values)
        .insert("ANNOTATIONS_UPSTREAM".into(), format!("http://{addr}"));

    for path in [
        "/apps/annotations/v1/tasks/ai-extract",
        "/apps/annotations/v1/tasks/drafts/draft-1/apply",
        "/apps/annotations/v1/tasks/drafts/draft-1/discard",
    ] {
        assert_eq!(
            call(
                s.clone(),
                "POST",
                path,
                json!({ "selection_text": "Buy milk" }),
                &[("x-uuid", "forged-uuid")],
            )
            .await
            .0,
            StatusCode::UNAUTHORIZED,
            "anonymous POST must be rejected on {path}"
        );
    }

    s.cache
        .set(
            "exchange_auth_app:ann-user-sid",
            json!({"user_uuid_id":"ann-user-uuid","access_level":3,"csrf_token":"ann-csrf"}),
            60,
            false,
        )
        .await
        .unwrap();

    // Missing CSRF token is denied on POST mutations.
    assert_eq!(
        call(
            s.clone(),
            "POST",
            "/apps/annotations/v1/tasks/ai-extract",
            json!({ "selection_text": "Buy milk" }),
            &[("cookie", "sid=ann-user-sid; csrf=ann-csrf")],
        )
        .await
        .0,
        StatusCode::UNAUTHORIZED
    );

    for (path, expected_upstream_path) in [
        ("/apps/annotations/v1/tasks/ai-extract", "/tasks/ai-extract"),
        (
            "/apps/annotations/v1/tasks/drafts/draft-1/apply",
            "/tasks/drafts/draft-1/apply",
        ),
        (
            "/apps/annotations/v1/tasks/drafts/draft-1/discard",
            "/tasks/drafts/draft-1/discard",
        ),
    ] {
        let (status, body) = call(
            s.clone(),
            "POST",
            path,
            json!({ "selection_text": "Buy milk" }),
            &[
                ("cookie", "sid=ann-user-sid; csrf=ann-csrf"),
                ("x-csrf-token", "ann-csrf"),
                ("x-uuid", "forged-uuid"),
            ],
        )
        .await;
        assert_eq!(status, StatusCode::OK, "expected 200 on {path}: {body}");
        assert_eq!(body["path"], expected_upstream_path);
        assert_eq!(body["x_uuid"], "ann-user-uuid");
        assert!(!body["has_cookie"].as_bool().unwrap());
    }

    let spec: Value =
        serde_json::from_str(include_str!("presentation/assets/openapi.json")).unwrap();
    for (path, method) in [
        ("/apps/annotations/v1/tasks/ai-extract", "post"),
        ("/apps/annotations/v1/tasks/drafts", "get"),
        ("/apps/annotations/v1/tasks/drafts/{draft_id}", "get"),
        ("/apps/annotations/v1/tasks/drafts/{draft_id}", "patch"),
        ("/apps/annotations/v1/tasks/drafts/{draft_id}/apply", "post"),
        (
            "/apps/annotations/v1/tasks/drafts/{draft_id}/discard",
            "post",
        ),
    ] {
        let op = &spec["paths"][path][method];
        assert!(op.is_object(), "missing openapi {method} {path}");
        assert_eq!(op["security"], json!([{"SessionCookie": []}]));
    }

    server.abort();
}

async fn seed_support_apps_and_sessions(s: &domain::State) {
    let dal::database::Database::Sqlite(pool) = &s.db else {
        unreachable!()
    };
    sqlx::raw_sql(&include_str!("../migrations/001_app_catalog.sql").replace("public.", ""))
        .execute(pool)
        .await
        .unwrap();
    sqlx::query("INSERT INTO defaultdb_app(id,name) VALUES('reports','Reports')")
        .execute(pool)
        .await
        .unwrap();
    for (sid, user, level, csrf) in [
        ("owner-sid", "owner-a", 3, "csrf-owner"),
        ("other-sid", "owner-b", 3, "csrf-other"),
        ("admin-sid", "root-admin", 1, "csrf-admin"),
    ] {
        s.cache
            .set(
                &format!("exchange_auth_app:{sid}"),
                json!({"user_uuid_id": user, "access_level": level, "csrf_token": csrf}),
                60,
                false,
            )
            .await
            .unwrap();
    }
}

fn assert_option2_envelope(v: &Value, expected_code: &str) {
    assert_eq!(
        v["message"]["code"].as_str(),
        Some(expected_code),
        "unexpected Option 2 code in {v}"
    );
    assert!(
        v["message"]["text"].as_str().is_some_and(|t| !t.is_empty()),
        "missing Option 2 message.text in {v}"
    );
    assert!(v.get("data").is_some(), "missing Option 2 data key in {v}");
}

#[test]
fn support_migration_008_metadata_has_safe_columns_constraints_and_zero_jsonb_or_array() {
    let sql = include_str!("../migrations/008_support_ticket_metadata.sql");
    let upper = sql.to_uppercase();
    for forbidden in ["JSONB", "JSON", "ARRAY", "DROP ", "TRUNCATE", "DELETE FROM"] {
        assert!(
            !upper.contains(forbidden),
            "migration 008 must not contain {forbidden}"
        );
    }
    for required in [
        "ALTER TABLE public.defaultdb_support_ticket",
        "ADD COLUMN IF NOT EXISTS category VARCHAR(32) NOT NULL DEFAULT 'general'",
        "ADD COLUMN IF NOT EXISTS priority VARCHAR(16) NOT NULL DEFAULT 'normal'",
        "ADD COLUMN IF NOT EXISTS assigned_admin_id VARCHAR(64)",
        "ADD COLUMN IF NOT EXISTS resolved_at TIMESTAMPTZ",
        "support_ticket_category_check",
        "CHECK (category IN ('bug', 'account', 'feature', 'general')) NOT VALID",
        "support_ticket_priority_check",
        "CHECK (priority IN ('low', 'normal', 'high', 'urgent')) NOT VALID",
    ] {
        assert!(sql.contains(required), "migration 008 missing: {required}");
    }
}

#[tokio::test]
async fn support_attachment_download_enforces_owner_or_admin_and_sanitizes_headers() {
    use axum::response::IntoResponse;
    use std::sync::atomic::{AtomicUsize, Ordering};

    let hits = Arc::new(AtomicUsize::new(0));
    let hits_clone = hits.clone();
    let upstream = axum::Router::new().route(
        "/support/media/{key}",
        axum::routing::get(
            move |axum::extract::Path(key): axum::extract::Path<String>,
                  headers: axum::http::HeaderMap| {
                let hits = hits_clone.clone();
                async move {
                    hits.fetch_add(1, Ordering::SeqCst);
                    assert_eq!(headers["authorization"], "Bearer support-only");
                    match key.as_str() {
                        "att-safe" => axum::http::Response::builder()
                            .status(StatusCode::OK)
                            .header("content-type", "image/png")
                            .header("content-disposition", "attachment; filename=\"shot.png\"")
                            .header("etag", "\"sha256-safe\"")
                            .body(Body::from(b"PNGDATA".to_vec()))
                            .unwrap(),
                        "att-html" => axum::http::Response::builder()
                            .status(StatusCode::OK)
                            .header("content-type", "text/html; charset=utf-8")
                            .header(
                                "content-disposition",
                                "inline; filename=\"../../evil.html\"",
                            )
                            .body(Body::from(b"<script>alert(1)</script>".to_vec()))
                            .unwrap(),
                        _ => (StatusCode::NOT_FOUND, "missing").into_response(),
                    }
                }
            },
        ),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let endpoint = format!("http://{}", listener.local_addr().unwrap());
    let server = tokio::spawn(async move { axum::serve(listener, upstream).await.unwrap() });

    let mut s = state().await;
    seed_support_apps_and_sessions(&s).await;
    {
        let values = Arc::make_mut(&mut s.settings.values);
        values.insert("FSM_MEDIA_ENDPOINT".into(), endpoint);
        values.insert("SUPPORT_FSM_APP_KEY".into(), "support-only".into());
    }

    // Owner creates a ticket referencing att-safe and posts a reply referencing att-html.
    let (st, created) = call(
        s.clone(),
        "POST",
        "/apps/support/v1/tickets",
        json!({
            "source_app": "reports",
            "subject": "Screenshot attached",
            "body": "Initial report",
            "attachment_reference": "att-safe"
        }),
        &[
            ("content-type", "application/json"),
            ("cookie", "sid=owner-sid; csrf=csrf-owner"),
            ("x-csrf-token", "csrf-owner"),
        ],
    )
    .await;
    assert_eq!(st, StatusCode::CREATED, "{created}");
    let ticket_id = created["data"]["id"].as_str().unwrap().to_owned();

    let (st, _) = call(
        s.clone(),
        "POST",
        &format!("/apps/support/v1/tickets/{ticket_id}/messages"),
        json!({"body": "HTML sample", "attachment_reference": "att-html"}),
        &[
            ("content-type", "application/json"),
            ("cookie", "sid=owner-sid; csrf=csrf-owner"),
            ("x-csrf-token", "csrf-owner"),
        ],
    )
    .await;
    assert_eq!(st, StatusCode::CREATED);

    let raw_get = |s: domain::State, path: &str, cookie: Option<&str>| {
        let mut req = Request::builder().method("GET").uri(path);
        if let Some(c) = cookie {
            req = req.header("cookie", c);
        }
        let mut req = req.body(Body::empty()).unwrap();
        req.extensions_mut().insert(ConnectInfo(
            "127.0.0.1:5000".parse::<std::net::SocketAddr>().unwrap(),
        ));
        async move { presentation::router(s).oneshot(req).await.unwrap() }
    };

    // Unauthenticated call is denied with Option 2 envelope.
    let resp = raw_get(s.clone(), "/apps/support/v1/attachments/att-safe", None).await;
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);
    let body: Value =
        serde_json::from_slice(&to_bytes(resp.into_body(), 4096).await.unwrap()).unwrap();
    assert_option2_envelope(&body, "authentication_required");
    assert_eq!(hits.load(Ordering::SeqCst), 0);

    // Non-owner is denied with 403 Option 2 envelope and FSM is never contacted.
    let resp = raw_get(
        s.clone(),
        "/apps/support/v1/attachments/att-safe",
        Some("sid=other-sid"),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);
    let body: Value =
        serde_json::from_slice(&to_bytes(resp.into_body(), 4096).await.unwrap()).unwrap();
    assert_option2_envelope(&body, "support_attachment_forbidden");
    assert_eq!(hits.load(Ordering::SeqCst), 0);

    // Path traversal reference is rejected with 422 before hitting FSM.
    let resp = raw_get(
        s.clone(),
        "/apps/support/v1/attachments/..%2Fother%2Fsecret",
        Some("sid=admin-sid"),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let body: Value =
        serde_json::from_slice(&to_bytes(resp.into_body(), 4096).await.unwrap()).unwrap();
    assert_option2_envelope(&body, "invalid_attachment_reference");
    assert_eq!(hits.load(Ordering::SeqCst), 0);

    // Ticket owner downloads att-safe cleanly with safe headers.
    let resp = raw_get(
        s.clone(),
        "/apps/support/v1/attachments/att-safe",
        Some("sid=owner-sid"),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::OK);
    assert_eq!(resp.headers()["content-type"], "image/png");
    assert_eq!(
        resp.headers()["content-disposition"],
        "attachment; filename=\"shot.png\""
    );
    assert_eq!(resp.headers()["x-content-type-options"], "nosniff");
    assert_eq!(resp.headers()["cache-control"], "private, no-store");
    assert_eq!(resp.headers()["etag"], "\"sha256-safe\"");
    assert_eq!(
        to_bytes(resp.into_body(), 4096).await.unwrap().as_ref(),
        b"PNGDATA"
    );

    // Active HTML attachment is downgraded to application/octet-stream and forced attachment.
    let resp = raw_get(
        s.clone(),
        "/apps/support/v1/attachments/att-html",
        Some("sid=owner-sid"),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::OK);
    assert_eq!(resp.headers()["content-type"], "application/octet-stream");
    assert_eq!(
        resp.headers()["content-disposition"],
        "attachment; filename=\"evil.html\""
    );
    assert_eq!(resp.headers()["x-content-type-options"], "nosniff");

    // Admin can download any attachment; missing key returns 404 Option 2 envelope.
    let resp = raw_get(
        s.clone(),
        "/apps/support/v1/attachments/att-safe",
        Some("sid=admin-sid"),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::OK);
    assert_eq!(
        to_bytes(resp.into_body(), 4096).await.unwrap().as_ref(),
        b"PNGDATA"
    );

    let resp = raw_get(
        s.clone(),
        "/apps/support/v1/attachments/att-missing",
        Some("sid=admin-sid"),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    let body: Value =
        serde_json::from_slice(&to_bytes(resp.into_body(), 4096).await.unwrap()).unwrap();
    assert_option2_envelope(&body, "attachment_not_found");

    // Missing SUPPORT_FSM_APP_KEY returns 503 Option 2 envelope.
    let mut unconfigured = s.clone();
    Arc::make_mut(&mut unconfigured.settings.values).remove("SUPPORT_FSM_APP_KEY");
    let resp = raw_get(
        unconfigured,
        "/apps/support/v1/attachments/att-safe",
        Some("sid=admin-sid"),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::SERVICE_UNAVAILABLE);
    let body: Value =
        serde_json::from_slice(&to_bytes(resp.into_body(), 4096).await.unwrap()).unwrap();
    assert_option2_envelope(&body, "attachment_storage_not_configured");

    server.abort();
}

#[tokio::test]
async fn support_status_transitions_enforce_csrf_admin_vs_owner_and_resolved_at() {
    let s = state().await;
    seed_support_apps_and_sessions(&s).await;

    let (st, created) = call(
        s.clone(),
        "POST",
        "/apps/support/v1/tickets",
        json!({"source_app": "reports", "subject": "Bug", "body": "Something broke"}),
        &[
            ("content-type", "application/json"),
            ("cookie", "sid=owner-sid; csrf=csrf-owner"),
            ("x-csrf-token", "csrf-owner"),
        ],
    )
    .await;
    assert_eq!(st, StatusCode::CREATED);
    let id = created["data"]["id"].as_str().unwrap().to_owned();
    let status_path = format!("/apps/support/v1/tickets/{id}/status");

    // Missing CSRF header is denied with 403 Option 2 envelope.
    let (st, v) = call(
        s.clone(),
        "PATCH",
        &status_path,
        json!({"status": "closed"}),
        &[
            ("content-type", "application/json"),
            ("cookie", "sid=owner-sid; csrf=csrf-owner"),
        ],
    )
    .await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    assert_option2_envelope(&v, "authentication_required");

    // Non-owner receives 404 Option 2 envelope.
    let (st, v) = call(
        s.clone(),
        "PATCH",
        &status_path,
        json!({"status": "closed"}),
        &[
            ("content-type", "application/json"),
            ("cookie", "sid=other-sid; csrf=csrf-other"),
            ("x-csrf-token", "csrf-other"),
        ],
    )
    .await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    assert_option2_envelope(&v, "support_ticket_not_found");

    // Owner cannot transition to pending or resolved (403 Option 2 envelope).
    for disallowed in ["pending", "resolved"] {
        let (st, v) = call(
            s.clone(),
            "PATCH",
            &status_path,
            json!({"status": disallowed}),
            &[
                ("content-type", "application/json"),
                ("cookie", "sid=owner-sid; csrf=csrf-owner"),
                ("x-csrf-token", "csrf-owner"),
            ],
        )
        .await;
        assert_eq!(st, StatusCode::FORBIDDEN, "disallowed={disallowed}");
        assert_option2_envelope(&v, "status_transition_forbidden");
    }

    // Admin transitions open -> pending -> resolved (sets resolved_at).
    let (st, v) = call(
        s.clone(),
        "PATCH",
        &status_path,
        json!({"status": "pending"}),
        &[
            ("content-type", "application/json"),
            ("cookie", "sid=admin-sid; csrf=csrf-admin"),
            ("x-csrf-token", "csrf-admin"),
        ],
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_option2_envelope(&v, "support_ticket_status_updated");
    assert_eq!(v["data"]["status"], "pending");
    assert!(v["data"]["resolved_at"].is_null());

    let (st, v) = call(
        s.clone(),
        "PATCH",
        &status_path,
        json!({"status": "resolved"}),
        &[
            ("content-type", "application/json"),
            ("cookie", "sid=admin-sid; csrf=csrf-admin"),
            ("x-csrf-token", "csrf-admin"),
        ],
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_option2_envelope(&v, "support_ticket_status_updated");
    assert_eq!(v["data"]["status"], "resolved");
    assert_eq!(v["data"]["user_uuid_id"], "owner-a");
    let first_resolved = v["data"]["resolved_at"]
        .as_str()
        .expect("resolved_at set when resolved")
        .to_owned();
    assert!(!first_resolved.is_empty());

    // Owner reopens own ticket -> clears resolved_at.
    let (st, v) = call(
        s.clone(),
        "PATCH",
        &status_path,
        json!({"status": "open"}),
        &[
            ("content-type", "application/json"),
            ("cookie", "sid=owner-sid; csrf=csrf-owner"),
            ("x-csrf-token", "csrf-owner"),
        ],
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_option2_envelope(&v, "support_ticket_status_updated");
    assert_eq!(v["data"]["status"], "open");
    assert!(v["data"]["resolved_at"].is_null());

    // Admin resolves again, then closes -> resolved_at is preserved across close.
    let (st, v) = call(
        s.clone(),
        "PATCH",
        &status_path,
        json!({"status": "resolved"}),
        &[
            ("content-type", "application/json"),
            ("cookie", "sid=admin-sid; csrf=csrf-admin"),
            ("x-csrf-token", "csrf-admin"),
        ],
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let second_resolved = v["data"]["resolved_at"].as_str().unwrap().to_owned();

    let (st, v) = call(
        s.clone(),
        "PATCH",
        &status_path,
        json!({"status": "closed"}),
        &[
            ("content-type", "application/json"),
            ("cookie", "sid=owner-sid; csrf=csrf-owner"),
            ("x-csrf-token", "csrf-owner"),
        ],
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_option2_envelope(&v, "support_ticket_status_updated");
    assert_eq!(v["data"]["status"], "closed");
    assert_eq!(v["data"]["resolved_at"], second_resolved);

    // Invalid status returns 422 Option 2 envelope.
    let (st, v) = call(
        s,
        "PATCH",
        &status_path,
        json!({"status": "archived"}),
        &[
            ("content-type", "application/json"),
            ("cookie", "sid=admin-sid; csrf=csrf-admin"),
            ("x-csrf-token", "csrf-admin"),
        ],
    )
    .await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY);
    assert_option2_envelope(&v, "invalid_support_status");
}

#[tokio::test]
async fn support_metadata_patch_is_admin_only_csrf_protected_and_validates_fields() {
    let s = state().await;
    seed_support_apps_and_sessions(&s).await;

    let (st, created) = call(
        s.clone(),
        "POST",
        "/apps/support/v1/tickets",
        json!({"source_app": "reports", "body": "Need help"}),
        &[
            ("content-type", "application/json"),
            ("cookie", "sid=owner-sid; csrf=csrf-owner"),
            ("x-csrf-token", "csrf-owner"),
        ],
    )
    .await;
    assert_eq!(st, StatusCode::CREATED);
    assert_eq!(created["data"]["category"], "general");
    assert_eq!(created["data"]["priority"], "normal");
    let id = created["data"]["id"].as_str().unwrap().to_owned();
    let ticket_path = format!("/apps/support/v1/tickets/{id}");

    // Missing CSRF header is denied.
    let (st, v) = call(
        s.clone(),
        "PATCH",
        &ticket_path,
        json!({"priority": "high"}),
        &[
            ("content-type", "application/json"),
            ("cookie", "sid=admin-sid; csrf=csrf-admin"),
        ],
    )
    .await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    assert_option2_envelope(&v, "authentication_required");

    // Non-admin owner is rejected with 403 admin_required even on empty body.
    let (st, v) = call(
        s.clone(),
        "PATCH",
        &ticket_path,
        json!({}),
        &[
            ("content-type", "application/json"),
            ("cookie", "sid=owner-sid; csrf=csrf-owner"),
            ("x-csrf-token", "csrf-owner"),
        ],
    )
    .await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    assert_option2_envelope(&v, "admin_required");

    // Admin updates category, priority, and assigned_admin_id.
    let (st, v) = call(
        s.clone(),
        "PATCH",
        &ticket_path,
        json!({
            "category": "bug",
            "priority": "urgent",
            "assigned_admin_id": "root-admin"
        }),
        &[
            ("content-type", "application/json"),
            ("cookie", "sid=admin-sid; csrf=csrf-admin"),
            ("x-csrf-token", "csrf-admin"),
        ],
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_option2_envelope(&v, "support_ticket_updated");
    assert_eq!(v["data"]["category"], "bug");
    assert_eq!(v["data"]["priority"], "urgent");
    assert_eq!(v["data"]["assigned_admin_id"], "root-admin");

    // Partial update preserves omitted fields; explicit null unassigns assigned_admin_id.
    let (st, v) = call(
        s.clone(),
        "PATCH",
        &ticket_path,
        json!({"priority": "low", "assigned_admin_id": null}),
        &[
            ("content-type", "application/json"),
            ("cookie", "sid=admin-sid; csrf=csrf-admin"),
            ("x-csrf-token", "csrf-admin"),
        ],
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_option2_envelope(&v, "support_ticket_updated");
    assert_eq!(v["data"]["category"], "bug");
    assert_eq!(v["data"]["priority"], "low");
    assert!(v["data"]["assigned_admin_id"].is_null());

    // Invalid payloads return 422 Option 2 envelopes.
    for (payload, expected_code) in [
        (json!({}), "empty_ticket_metadata_update"),
        (json!({"status": "closed"}), "unsupported_metadata_field"),
        (json!({"category": "billing"}), "invalid_support_category"),
        (json!({"priority": "critical"}), "invalid_support_priority"),
        (
            json!({"assigned_admin_id": ""}),
            "invalid_assigned_admin_id",
        ),
    ] {
        let (st, v) = call(
            s.clone(),
            "PATCH",
            &ticket_path,
            payload,
            &[
                ("content-type", "application/json"),
                ("cookie", "sid=admin-sid; csrf=csrf-admin"),
                ("x-csrf-token", "csrf-admin"),
            ],
        )
        .await;
        assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY, "{expected_code}");
        assert_option2_envelope(&v, expected_code);
    }

    // Missing ticket returns 404 Option 2 envelope.
    let (st, v) = call(
        s,
        "PATCH",
        "/apps/support/v1/tickets/missing-ticket-id",
        json!({"category": "account"}),
        &[
            ("content-type", "application/json"),
            ("cookie", "sid=admin-sid; csrf=csrf-admin"),
            ("x-csrf-token", "csrf-admin"),
        ],
    )
    .await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    assert_option2_envelope(&v, "support_ticket_not_found");
}

#[tokio::test]
async fn support_internal_notes_are_admin_only_and_never_leak_to_non_admin_reads() {
    let s = state().await;
    seed_support_apps_and_sessions(&s).await;

    let (st, created) = call(
        s.clone(),
        "POST",
        "/apps/support/v1/tickets",
        json!({"source_app": "reports", "subject": "Access issue", "body": "Cannot open report"}),
        &[
            ("content-type", "application/json"),
            ("cookie", "sid=owner-sid; csrf=csrf-owner"),
            ("x-csrf-token", "csrf-owner"),
        ],
    )
    .await;
    assert_eq!(st, StatusCode::CREATED);
    let id = created["data"]["id"].as_str().unwrap().to_owned();
    let notes_path = format!("/apps/support/v1/tickets/{id}/internal-notes");

    // Missing CSRF is rejected.
    let (st, v) = call(
        s.clone(),
        "POST",
        &notes_path,
        json!({"body": "Secret note"}),
        &[
            ("content-type", "application/json"),
            ("cookie", "sid=admin-sid; csrf=csrf-admin"),
        ],
    )
    .await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    assert_option2_envelope(&v, "authentication_required");

    // Owner (non-admin) cannot create internal notes.
    let (st, v) = call(
        s.clone(),
        "POST",
        &notes_path,
        json!({"body": "Sneaky note"}),
        &[
            ("content-type", "application/json"),
            ("cookie", "sid=owner-sid; csrf=csrf-owner"),
            ("x-csrf-token", "csrf-owner"),
        ],
    )
    .await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    assert_option2_envelope(&v, "admin_required");

    // Admin adds a private staff note.
    let (st, v) = call(
        s.clone(),
        "POST",
        &notes_path,
        json!({"body": "Escalated to DB ops; suspected permission cache."}),
        &[
            ("content-type", "application/json"),
            ("cookie", "sid=admin-sid; csrf=csrf-admin"),
            ("x-csrf-token", "csrf-admin"),
        ],
    )
    .await;
    assert_eq!(st, StatusCode::CREATED, "{v}");
    assert_option2_envelope(&v, "internal_note_created");
    assert_eq!(v["data"]["author_user_uuid_id"], "root-admin");
    assert_eq!(
        v["data"]["body"],
        "Escalated to DB ops; suspected permission cache."
    );
    assert!(v["data"]["id"].as_str().is_some_and(|x| !x.is_empty()));
    assert!(
        v["data"]["created_at"]
            .as_str()
            .is_some_and(|x| !x.is_empty())
    );

    // Blank note body is rejected with 422 Option 2 envelope.
    let (st, v) = call(
        s.clone(),
        "POST",
        &notes_path,
        json!({"body": "   "}),
        &[
            ("content-type", "application/json"),
            ("cookie", "sid=admin-sid; csrf=csrf-admin"),
            ("x-csrf-token", "csrf-admin"),
        ],
    )
    .await;
    assert_eq!(st, StatusCode::UNPROCESSABLE_ENTITY);
    assert_option2_envelope(&v, "invalid_internal_note");

    // Even if extra somehow held an internal_notes field, non-admin read strips it completely.
    let mut doc = s.support.get(&id).await.unwrap();
    doc["extra"] = json!({"internal_notes": ["leaked"], "safe": true});
    assert!(s.support.put(&id, doc).await);

    // Owner reply preserves internal_notes in storage.
    let (st, _) = call(
        s.clone(),
        "POST",
        &format!("/apps/support/v1/tickets/{id}/messages"),
        json!({"body": "Any update?"}),
        &[
            ("content-type", "application/json"),
            ("cookie", "sid=owner-sid; csrf=csrf-owner"),
            ("x-csrf-token", "csrf-owner"),
        ],
    )
    .await;
    assert_eq!(st, StatusCode::CREATED);

    // Owner GET strictly strips internal_notes from top-level and extra.
    let (st, owner_view) = call(
        s.clone(),
        "GET",
        &format!("/apps/support/v1/tickets/{id}"),
        json!({}),
        &[("cookie", "sid=owner-sid")],
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert!(
        owner_view["data"].get("internal_notes").is_none(),
        "internal_notes leaked to non-admin: {owner_view}"
    );
    assert!(
        owner_view["data"]["extra"].get("internal_notes").is_none(),
        "extra.internal_notes leaked to non-admin: {owner_view}"
    );
    assert_eq!(owner_view["data"]["extra"]["safe"], true);

    // Ticket listing never contains internal_notes.
    let (st, list_view) = call(
        s.clone(),
        "GET",
        "/apps/support/v1/tickets",
        json!({}),
        &[("cookie", "sid=owner-sid")],
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert!(list_view["data"][0].get("internal_notes").is_none());

    // Admin GET sees the preserved internal_notes array.
    let (st, admin_view) = call(
        s,
        "GET",
        &format!("/apps/support/v1/tickets/{id}"),
        json!({}),
        &[("cookie", "sid=admin-sid")],
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let notes = admin_view["data"]["internal_notes"].as_array().unwrap();
    assert_eq!(notes.len(), 1);
    assert_eq!(
        notes[0]["body"],
        "Escalated to DB ops; suspected permission cache."
    );
}

#[tokio::test]
async fn support_lifecycle_events_emit_to_reports_ingest_and_ignore_when_unconfigured() {
    let captured = Arc::new(tokio::sync::Mutex::new(
        Vec::<(Option<String>, Value)>::new(),
    ));
    let captured_clone = captured.clone();
    let upstream = axum::Router::new().route(
        "/projects/support/admin/ingest/support_ticket_event",
        axum::routing::post(
            move |headers: axum::http::HeaderMap, axum::Json(payload): axum::Json<Value>| {
                let captured = captured_clone.clone();
                async move {
                    let key = headers
                        .get("x-reports-service-key")
                        .and_then(|v| v.to_str().ok())
                        .map(str::to_owned);
                    captured.lock().await.push((key, payload));
                    (
                        StatusCode::CREATED,
                        axum::Json(json!({"outcome": {"created": 1, "duplicates": 0}})),
                    )
                }
            },
        ),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = tokio::spawn(async move { axum::serve(listener, upstream).await.unwrap() });

    let mut s = state().await;
    seed_support_apps_and_sessions(&s).await;
    {
        let values = Arc::make_mut(&mut s.settings.values);
        values.insert("REPORTS_UPSTREAM".into(), format!("http://{addr}"));
        values.insert(
            "SUPPORT_REPORTS_SERVICE_KEY".into(),
            "reports-fixture-key".into(),
        );
    }

    // 1. created
    let (st, created) = call(
        s.clone(),
        "POST",
        "/apps/support/v1/tickets",
        json!({"source_app": "reports", "category": "bug", "priority": "high", "body": "Chart broke"}),
        &[
            ("content-type", "application/json"),
            ("cookie", "sid=owner-sid; csrf=csrf-owner"),
            ("x-csrf-token", "csrf-owner"),
        ],
    )
    .await;
    assert_eq!(st, StatusCode::CREATED);
    let id = created["data"]["id"].as_str().unwrap().to_owned();

    // 2. replied (by admin; user_uuid_id must still scope to ticket owner-a)
    let (st, _) = call(
        s.clone(),
        "POST",
        &format!("/apps/support/v1/tickets/{id}/messages"),
        json!({"body": "Investigating now"}),
        &[
            ("content-type", "application/json"),
            ("cookie", "sid=admin-sid; csrf=csrf-admin"),
            ("x-csrf-token", "csrf-admin"),
        ],
    )
    .await;
    assert_eq!(st, StatusCode::CREATED);

    // 3. resolved (by admin)
    let (st, _) = call(
        s.clone(),
        "PATCH",
        &format!("/apps/support/v1/tickets/{id}/status"),
        json!({"status": "resolved"}),
        &[
            ("content-type", "application/json"),
            ("cookie", "sid=admin-sid; csrf=csrf-admin"),
            ("x-csrf-token", "csrf-admin"),
        ],
    )
    .await;
    assert_eq!(st, StatusCode::OK);

    // 4. closed (by owner)
    let (st, _) = call(
        s.clone(),
        "PATCH",
        &format!("/apps/support/v1/tickets/{id}/status"),
        json!({"status": "closed"}),
        &[
            ("content-type", "application/json"),
            ("cookie", "sid=owner-sid; csrf=csrf-owner"),
            ("x-csrf-token", "csrf-owner"),
        ],
    )
    .await;
    assert_eq!(st, StatusCode::OK);

    // Wait briefly for the 4 background fire-and-forget emissions to arrive.
    let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(3);
    while captured.lock().await.len() < 4 && tokio::time::Instant::now() < deadline {
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    let received = captured.lock().await.clone();
    assert_eq!(
        received.len(),
        4,
        "expected 4 lifecycle events: {received:?}"
    );

    let mut events: Vec<String> = Vec::new();
    for (key, body) in &received {
        assert_eq!(key.as_deref(), Some("reports-fixture-key"));
        assert_eq!(body["project"], "support");
        assert_eq!(body["schema_name"], "support_ticket_event");
        assert_eq!(body["schema_version"], 1);
        let rec = &body["records"][0];
        let payload = &rec["payload"];
        assert_eq!(payload["ticket_id"], id.as_str());
        assert_eq!(payload["source_app"], "reports");
        assert_eq!(payload["user_uuid_id"], "owner-a");
        assert_eq!(payload["category"], "bug");
        assert_eq!(payload["priority"], "high");
        events.push(payload["event"].as_str().unwrap().to_owned());
    }
    for expected in ["created", "replied", "resolved", "closed"] {
        assert!(
            events.iter().any(|e| e == expected),
            "missing event {expected} in {events:?}"
        );
    }

    server.abort();

    // Even after reports server stops, mutations remain non-blocking and succeed cleanly.
    let (st, v) = call(
        s,
        "PATCH",
        &format!("/apps/support/v1/tickets/{id}/status"),
        json!({"status": "resolved"}),
        &[
            ("content-type", "application/json"),
            ("cookie", "sid=admin-sid; csrf=csrf-admin"),
            ("x-csrf-token", "csrf-admin"),
        ],
    )
    .await;
    assert_eq!(st, StatusCode::OK, "{v}");
    assert_option2_envelope(&v, "support_ticket_status_updated");
}

#[test]
fn support_openapi_documents_all_four_extended_endpoints_and_option2_schemas() {
    let spec: Value =
        serde_json::from_str(include_str!("presentation/assets/openapi.json")).unwrap();
    for (path, method, access_level) in [
        (
            "/apps/support/v1/attachments/{attachment_ref}",
            "get",
            "session",
        ),
        (
            "/apps/support/v1/tickets/{ticket_id}/status",
            "patch",
            "session",
        ),
        (
            "/apps/support/v1/tickets/{ticket_id}",
            "patch",
            "administrator",
        ),
        (
            "/apps/support/v1/tickets/{ticket_id}/internal-notes",
            "post",
            "administrator",
        ),
    ] {
        let op = &spec["paths"][path][method];
        assert!(op.is_object(), "missing openapi {method} {path}");
        assert_eq!(op["x-access-level"], access_level, "{method} {path}");
        assert_eq!(op["security"], json!([{"SessionCookie": []}]));
    }
    for schema in [
        "SupportOption2Message",
        "SupportErrorEnvelope",
        "SupportTicketEnvelope",
        "SupportInternalNoteEnvelope",
        "SupportInternalNoteModel",
        "UpdateSupportTicketStatusRequestModel",
        "UpdateSupportTicketMetadataRequestModel",
        "CreateSupportInternalNoteRequestModel",
    ] {
        assert!(
            spec["components"]["schemas"][schema].is_object(),
            "missing openapi schema {schema}"
        );
    }
    let idx = &spec["components"]["schemas"]["SupportTicketIndexModel"]["properties"];
    for field in [
        "category",
        "priority",
        "assigned_admin_id",
        "resolved_at",
        "user_uuid_id",
    ] {
        assert!(idx[field].is_object(), "missing ticket field {field}");
    }
}

mod user_profile_and_avatar {
    use super::*;
    use axum::{
        Router,
        body::Bytes,
        extract::{Multipart, Path as AxumPath},
        http::HeaderMap,
        response::IntoResponse,
        routing::{delete, get, post},
    };
    use std::sync::Mutex as StdMutex;

    async fn setup_profile_state() -> domain::State {
        let s = state().await;
        let dal::database::Database::Sqlite(pool) = &s.db else {
            unreachable!()
        };
        sqlx::query("CREATE UNIQUE INDEX user_uuid_profile_fixture ON defaultdb_user(uuid_id)")
            .execute(pool)
            .await
            .unwrap();
        for schema in [
            include_str!("../migrations/001_app_catalog.sql"),
            include_str!("../migrations/003_client_telemetry.sql"),
            include_str!("../migrations/007_user_profile_details.sql"),
        ] {
            sqlx::raw_sql(&schema.replace("public.", ""))
                .execute(pool)
                .await
                .unwrap();
        }
        sqlx::raw_sql(
            "INSERT INTO defaultdb_app(id,name,is_active) VALUES('certifications','Certifications',true),('tasks','Tasks',true),('archived','Archived',false);
             INSERT INTO defaultdb_user(id,uuid_id,email,access_level,is_active,username,first_name,last_name,password,last_login,date_joined,phone_number,supabase_user_id)
             VALUES(1,'profile-user-1','ada@example.test',3,1,'ada','Ada','Lovelace','hashed-secret','2026-12-26T10:00:00Z','2026-01-01T00:00:00Z','+66810000000','supa-1');
             INSERT INTO defaultdb_user(id,uuid_id,email,access_level,is_active,username,first_name,last_name,password)
             VALUES(2,'profile-admin-1','admin@example.test',1,1,'root','Admin','User','hashed-admin');",
        )
        .execute(pool)
        .await
        .unwrap();
        sqlx::query(
            "INSERT INTO defaultdb_usage_session(id,app_id,user_id,started_at,user_agent,ip,locale,theme,viewport_width,viewport_height)
             VALUES('sess-1','certifications','profile-user-1',$1,'Synthetic','192.0.2.1','en','light',1280,720),
                   ('sess-2','certifications','profile-user-1',$2,'Synthetic','192.0.2.1','en','dark',1280,720)",
        )
        .bind(chrono::DateTime::from_timestamp(1_766_700_000, 0).unwrap())
        .bind(chrono::DateTime::from_timestamp(1_766_750_000, 0).unwrap())
        .execute(pool)
        .await
        .unwrap();

        s.cache
            .set(
                "exchange_auth_app:profile-sid",
                json!({
                    "session_id": "profile-sid",
                    "user_id": 1,
                    "user_uuid_id": "profile-user-1",
                    "email": "ada@example.test",
                    "access_level": 3,
                    "csrf_token": "profile-csrf"
                }),
                3600,
                false,
            )
            .await
            .unwrap();
        s.cache
            .set(
                "exchange_auth_app:profile-admin-sid",
                json!({
                    "session_id": "profile-admin-sid",
                    "user_id": 2,
                    "user_uuid_id": "profile-admin-1",
                    "email": "admin@example.test",
                    "access_level": 1,
                    "csrf_token": "admin-csrf"
                }),
                3600,
                false,
            )
            .await
            .unwrap();
        s
    }

    fn multipart_body(
        boundary: &str,
        filename: &str,
        content_type: &str,
        payload: &[u8],
    ) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(
            format!(
                "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{filename}\"\r\nContent-Type: {content_type}\r\n\r\n"
            )
            .as_bytes(),
        );
        out.extend_from_slice(payload);
        out.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
        out
    }

    async fn raw_call(
        s: domain::State,
        method: &str,
        path: &str,
        body: Vec<u8>,
        headers: &[(&str, &str)],
    ) -> (StatusCode, HeaderMap, Bytes) {
        let mut req = Request::builder().method(method).uri(path);
        for (k, v) in headers {
            req = req.header(*k, *v);
        }
        let mut req = req.body(Body::from(body)).unwrap();
        req.extensions_mut().insert(ConnectInfo(
            "127.0.0.1:5000".parse::<std::net::SocketAddr>().unwrap(),
        ));
        let resp = presentation::router(s).oneshot(req).await.unwrap();
        let status = resp.status();
        let headers = resp.headers().clone();
        let bytes = to_bytes(resp.into_body(), 8 * 1024 * 1024).await.unwrap();
        (status, headers, bytes)
    }

    #[tokio::test]
    async fn migration_007_is_normalized_idempotent_and_enforces_theme_mode_check() {
        let sql = include_str!("../migrations/007_user_profile_details.sql");
        let upper = sql.to_ascii_uppercase();
        assert!(!upper.contains("JSONB"), "migration 007 must not use JSONB");
        assert!(
            !upper.contains("ARRAY") && !sql.contains("[]"),
            "migration 007 must not use ARRAY columns"
        );
        assert!(
            !upper.contains("ALTER TABLE"),
            "migration 007 must not alter defaultdb_user"
        );

        let s = setup_profile_state().await;
        let dal::database::Database::Sqlite(pool) = &s.db else {
            unreachable!()
        };
        // Re-applying migration 007 is idempotent.
        sqlx::raw_sql(&sql.replace("public.", ""))
            .execute(pool)
            .await
            .unwrap();

        sqlx::query("INSERT INTO user_profile_details(user_uuid_id) VALUES('profile-user-1')")
            .execute(pool)
            .await
            .unwrap();
        let row: (String, bool) = sqlx::query_as(
            "SELECT theme_mode, minimal_3d_mode FROM user_profile_details WHERE user_uuid_id='profile-user-1'",
        )
        .fetch_one(pool)
        .await
        .unwrap();
        assert_eq!(row, ("system".to_owned(), false));

        // CHECK constraint rejects invalid theme_mode values.
        let invalid = sqlx::query(
            "UPDATE user_profile_details SET theme_mode='neon' WHERE user_uuid_id='profile-user-1'",
        )
        .execute(pool)
        .await;
        assert!(invalid.is_err());
    }

    #[tokio::test]
    async fn profile_get_patch_csrf_validation_and_legacy_user_info_compat() {
        let s = setup_profile_state().await;

        // Routes never exist under /apps/profile/...
        assert!(!presentation::profile::route("/apps/profile/v1/"));
        assert!(s.settings.target("profile").is_none());
        assert_eq!(
            call(
                s.clone(),
                "GET",
                "/apps/profile/v1/",
                json!({}),
                &[("cookie", "sid=profile-sid")]
            )
            .await
            .0,
            StatusCode::BAD_REQUEST
        );

        // Unauthenticated and admin-key-only callers cannot read profile.
        for headers in [&[][..], &[("authorization", "test-admin")][..]] {
            let (status, body) =
                call(s.clone(), "GET", "/user/profile/v1/", json!({}), headers).await;
            assert_eq!(status, StatusCode::UNAUTHORIZED);
            assert_eq!(body["message"]["code"], "authentication_required");
            assert!(body["message"]["text"].is_string());
            assert!(body["data"].is_null());
        }

        // Trailing-slash normalization redirect.
        let (status, headers, _) = raw_call(
            s.clone(),
            "GET",
            "/user/profile/v1",
            vec![],
            &[("cookie", "sid=profile-sid")],
        )
        .await;
        assert_eq!(status, StatusCode::TEMPORARY_REDIRECT);
        assert_eq!(headers["location"], "/user/profile/v1/");

        // Authenticated GET returns merged Option 2 envelope + connected apps + CSRF cookie sync.
        let (status, headers, body) = call_with_headers(
            s.clone(),
            "GET",
            "/user/profile/v1/",
            json!({}),
            &[("cookie", "sid=profile-sid")],
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(headers["cache-control"], "no-store");
        assert!(
            headers
                .get_all("set-cookie")
                .iter()
                .any(|v| v.to_str().unwrap().starts_with("csrf=profile-csrf;"))
        );
        assert_eq!(body["message"]["code"], "profile_retrieved");
        assert_eq!(body["data"]["user_uuid_id"], "profile-user-1");
        assert_eq!(body["data"]["email"], "ada@example.test");
        assert_eq!(body["data"]["first_name"], "Ada");
        assert_eq!(body["data"]["last_name"], "Lovelace");
        assert_eq!(body["data"]["theme_mode"], "system");
        assert_eq!(body["data"]["minimal_3d_mode"], false);
        assert!(body["data"]["avatar_reference"].is_null());
        assert!(body["data"]["avatar_url"].is_null());
        assert!(body["data"].get("password").is_none());
        let apps = body["data"]["connected_apps"].as_array().unwrap();
        assert_eq!(apps.len(), 2);
        let certs = apps
            .iter()
            .find(|a| a["app_id"] == "certifications")
            .unwrap();
        assert_eq!(certs["has_activity"], true);
        assert_eq!(certs["session_count"], 2);
        assert_eq!(certs["origin"], "https://certifications.asodya.com");
        assert!(certs["last_seen_at"].is_string());

        // PATCH without CSRF is rejected with 403 Option 2 envelope.
        let (status, body) = call(
            s.clone(),
            "PATCH",
            "/user/profile/v1/",
            json!({"bio": "No CSRF"}),
            &[("cookie", "sid=profile-sid; csrf=profile-csrf")],
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        assert_eq!(body["message"]["code"], "csrf_invalid");

        // Unsupported method returns 405 Option 2 envelope.
        let (status, body) = call(
            s.clone(),
            "POST",
            "/user/profile/v1/",
            json!({}),
            &[
                ("cookie", "sid=profile-sid; csrf=profile-csrf"),
                ("x-csrf-token", "profile-csrf"),
            ],
        )
        .await;
        assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
        assert_eq!(body["message"]["code"], "method_not_allowed");

        // Valid PATCH updates defaultdb_user and upserts user_profile_details.
        let (status, body) = call(
            s.clone(),
            "PATCH",
            "/user/profile/v1/",
            json!({
                "first_name": "Augusta",
                "last_name": "King",
                "phone_number": "+66 81-234-5678",
                "bio": "Analytical engine author.",
                "address_line": "10 Downing St",
                "city": "Bangkok",
                "state_region": "Bangkok",
                "postal_code": "10110",
                "country_code": "th",
                "timezone": "Asia/Bangkok",
                "locale": "en-US",
                "theme_mode": "dark",
                "minimal_3d_mode": true
            }),
            &[
                ("cookie", "sid=profile-sid; csrf=profile-csrf"),
                ("x-csrf-token", "profile-csrf"),
            ],
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["message"]["code"], "profile_updated");
        assert_eq!(body["data"]["first_name"], "Augusta");
        assert_eq!(body["data"]["last_name"], "King");
        assert_eq!(body["data"]["phone_number"], "+66 81-234-5678");
        assert_eq!(body["data"]["bio"], "Analytical engine author.");
        assert_eq!(body["data"]["country_code"], "TH");
        assert_eq!(body["data"]["theme_mode"], "dark");
        assert_eq!(body["data"]["minimal_3d_mode"], true);
        assert!(body["data"]["updated_at"].is_string());

        // Partial PATCH preserves omitted fields and clears explicit null fields.
        let (status, body) = call(
            s.clone(),
            "PATCH",
            "/user/profile/v1/",
            json!({
                "city": "Chiang Mai",
                "bio": null,
                "phone_number": null
            }),
            &[
                ("cookie", "sid=profile-sid; csrf=profile-csrf"),
                ("x-csrf-token", "profile-csrf"),
            ],
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["data"]["first_name"], "Augusta");
        assert_eq!(body["data"]["city"], "Chiang Mai");
        assert_eq!(body["data"]["country_code"], "TH");
        assert_eq!(body["data"]["theme_mode"], "dark");
        assert_eq!(body["data"]["minimal_3d_mode"], true);
        assert!(body["data"]["bio"].is_null());
        assert!(body["data"]["phone_number"].is_null());

        // Validation rejects invalid values and unknown fields with 422 Option 2 envelope.
        for bad_payload in [
            json!({"theme_mode": "neon"}),
            json!({"theme_mode": null}),
            json!({"minimal_3d_mode": null}),
            json!({"country_code": "123"}),
            json!({"access_level": 1}),
            json!({"avatar_reference": "forged-key"}),
            json!({"bio": "a".repeat(2001)}),
        ] {
            let (status, body) = call(
                s.clone(),
                "PATCH",
                "/user/profile/v1/",
                bad_payload.clone(),
                &[
                    ("cookie", "sid=profile-sid; csrf=profile-csrf"),
                    ("x-csrf-token", "profile-csrf"),
                ],
            )
            .await;
            assert_eq!(
                status,
                StatusCode::UNPROCESSABLE_ENTITY,
                "expected 422 for {bad_payload}: {body}"
            );
            assert_eq!(body["message"]["code"], "invalid_profile_data");
            assert!(body["data"].is_null());
        }

        // Existing /user/info/v1/, /user/info/v1/fields, /user/info/v1/all stay 100% compatible.
        let (status, legacy_info) = call(
            s.clone(),
            "GET",
            "/user/info/v1/",
            json!({}),
            &[("cookie", "sid=profile-sid; csrf=profile-csrf")],
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(legacy_info["data"]["first_name"], "Augusta");
        assert_eq!(legacy_info["data"]["last_name"], "King");
        assert!(legacy_info["data"].get("password").is_none());

        let (status, fields) = call(
            s.clone(),
            "GET",
            "/user/info/v1/fields",
            json!({}),
            &[("cookie", "sid=profile-sid")],
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert!(fields["data"].is_object());

        let (status, all_users) = call(
            s,
            "GET",
            "/user/info/v1/all",
            json!({}),
            &[("cookie", "sid=profile-admin-sid")],
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(all_users["data"].as_array().unwrap().len(), 2);
    }

    #[tokio::test]
    async fn avatar_upload_magic_bytes_size_fsm_isolation_stream_cache_and_delete() {
        #[derive(Default)]
        struct MockFsmStore {
            counter: u64,
            download_count: u64,
            objects: HashMap<String, (Vec<u8>, String, String)>,
            deleted_keys: Vec<String>,
        }

        let store = Arc::new(StdMutex::new(MockFsmStore::default()));
        let store_upload = store.clone();
        let store_get = store.clone();
        let store_delete = store.clone();

        let fsm_app = Router::new()
            .route(
                "/profile/media",
                post(move |headers: HeaderMap, mut form: Multipart| {
                    let store = store_upload.clone();
                    async move {
                        if headers.get("authorization").and_then(|v| v.to_str().ok())
                            != Some("Bearer profile-only")
                        {
                            return (
                                StatusCode::UNAUTHORIZED,
                                axum::Json(json!({"error": "bad key"})),
                            )
                                .into_response();
                        }
                        let mut album = None;
                        let mut file_bytes = None;
                        let mut mime = None;
                        while let Some(field) = form.next_field().await.unwrap() {
                            match field.name() {
                                Some("album") => album = Some(field.text().await.unwrap()),
                                Some("file") => {
                                    mime = field.content_type().map(ToString::to_string);
                                    file_bytes = Some(field.bytes().await.unwrap().to_vec());
                                }
                                _ => {}
                            }
                        }
                        assert_eq!(album.as_deref(), Some("user-profile-user-1"));
                        let data = file_bytes.unwrap();
                        let content_type =
                            mime.unwrap_or_else(|| "application/octet-stream".into());
                        let mut guard = store.lock().unwrap();
                        guard.counter += 1;
                        let key = format!("avatar-key-{}", guard.counter);
                        let etag = format!("etag-{}", guard.counter);
                        guard
                            .objects
                            .insert(key.clone(), (data, content_type, etag));
                        (
                            StatusCode::CREATED,
                            axum::Json(json!({"item": {"key": key}})),
                        )
                            .into_response()
                    }
                }),
            )
            .route(
                "/profile/media/{key}",
                get(move |headers: HeaderMap, AxumPath(key): AxumPath<String>| {
                    let store = store_get.clone();
                    async move {
                        if headers.get("authorization").and_then(|v| v.to_str().ok())
                            != Some("Bearer profile-only")
                        {
                            return StatusCode::UNAUTHORIZED.into_response();
                        }
                        let mut guard = store.lock().unwrap();
                        match guard.objects.get(&key).cloned() {
                            Some((bytes, content_type, etag)) => {
                                guard.download_count += 1;
                                (
                                    StatusCode::OK,
                                    [
                                        ("content-type", content_type.as_str()),
                                        ("etag", etag.as_str()),
                                    ],
                                    bytes,
                                )
                                    .into_response()
                            }
                            None => StatusCode::NOT_FOUND.into_response(),
                        }
                    }
                }),
            )
            .route(
                "/profile/media/{key}",
                delete(move |headers: HeaderMap, AxumPath(key): AxumPath<String>| {
                    let store = store_delete.clone();
                    async move {
                        if headers.get("authorization").and_then(|v| v.to_str().ok())
                            != Some("Bearer profile-only")
                        {
                            return StatusCode::UNAUTHORIZED.into_response();
                        }
                        let mut guard = store.lock().unwrap();
                        guard.deleted_keys.push(key.clone());
                        if guard.objects.remove(&key).is_some() {
                            (StatusCode::OK, axum::Json(json!({"deleted": true}))).into_response()
                        } else {
                            StatusCode::NOT_FOUND.into_response()
                        }
                    }
                }),
            );

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let endpoint = format!("http://{}", listener.local_addr().unwrap());
        let server = tokio::spawn(async move { axum::serve(listener, fsm_app).await.unwrap() });

        let mut s = setup_profile_state().await;
        {
            let values = Arc::make_mut(&mut s.settings.values);
            values.insert("FSM_MEDIA_ENDPOINT".into(), endpoint);
            values.insert("FSM_APP_KEY".into(), "gateway-only".into());
            values.insert("SUPPORT_FSM_APP_KEY".into(), "support-only".into());
        }

        // GET avatar returns 404 Option 2 envelope cleanly with CORS/CORP headers when no avatar is set.
        let (status, headers, bytes) = raw_call(
            s.clone(),
            "GET",
            "/user/avatar/v1/profile-user-1",
            vec![],
            &[("origin", "https://profile.asodya.com")],
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body["message"]["code"], "avatar_not_found");
        assert_eq!(
            headers["access-control-allow-origin"],
            "https://profile.asodya.com"
        );
        assert_eq!(headers["cross-origin-resource-policy"], "cross-origin");
        assert_eq!(headers["vary"], "Origin");

        let png_bytes: Vec<u8> = vec![
            0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48,
            0x44, 0x52,
        ];
        let jpeg_bytes: Vec<u8> = vec![0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x10, b'J', b'F', b'I', b'F'];
        let webp_bytes: Vec<u8> = vec![
            b'R', b'I', b'F', b'F', 0x24, 0x00, 0x00, 0x00, b'W', b'E', b'B', b'P', b'V', b'P',
            b'8', b' ',
        ];

        // CSRF is enforced on POST /user/avatar/v1/.
        let (status, _, bytes) = raw_call(
            s.clone(),
            "POST",
            "/user/avatar/v1/",
            multipart_body("b1", "pic.png", "image/png", &png_bytes),
            &[
                ("content-type", "multipart/form-data; boundary=b1"),
                ("cookie", "sid=profile-sid; csrf=profile-csrf"),
            ],
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body["message"]["code"], "csrf_invalid");

        // Strict FSM isolation: without PROFILE_FSM_APP_KEY, upload returns 503 even though
        // FSM_APP_KEY and SUPPORT_FSM_APP_KEY are configured.
        let (status, _, bytes) = raw_call(
            s.clone(),
            "POST",
            "/user/avatar/v1/",
            multipart_body("b2", "pic.png", "image/png", &png_bytes),
            &[
                ("content-type", "multipart/form-data; boundary=b2"),
                ("cookie", "sid=profile-sid; csrf=profile-csrf"),
                ("x-csrf-token", "profile-csrf"),
            ],
        )
        .await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body["message"]["code"], "avatar_storage_not_configured");

        // Configure dedicated PROFILE_FSM_APP_KEY.
        Arc::make_mut(&mut s.settings.values)
            .insert("PROFILE_FSM_APP_KEY".into(), "profile-only".into());

        // Empty file rejected with 422.
        let (status, _, bytes) = raw_call(
            s.clone(),
            "POST",
            "/user/avatar/v1/",
            multipart_body("b3", "empty.png", "image/png", &[]),
            &[
                ("content-type", "multipart/form-data; boundary=b3"),
                ("cookie", "sid=profile-sid; csrf=profile-csrf"),
                ("x-csrf-token", "profile-csrf"),
            ],
        )
        .await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert_eq!(
            serde_json::from_slice::<Value>(&bytes).unwrap()["message"]["code"],
            "empty_avatar_file"
        );

        // Oversized (> 5 MiB) file rejected with 413 before hitting FSM.
        let mut oversized = png_bytes.clone();
        oversized.resize(5 * 1024 * 1024 + 1, 0x00);
        let (status, _, bytes) = raw_call(
            s.clone(),
            "POST",
            "/user/avatar/v1/",
            multipart_body("b4", "huge.png", "image/png", &oversized),
            &[
                ("content-type", "multipart/form-data; boundary=b4"),
                ("cookie", "sid=profile-sid; csrf=profile-csrf"),
                ("x-csrf-token", "profile-csrf"),
            ],
        )
        .await;
        assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body["message"]["code"], "avatar_too_large");
        assert_eq!(body["message"]["details"]["max_bytes"], 5 * 1024 * 1024);

        // Spoofed MIME type (HTML bytes pretending to be image/png) rejected with 415.
        let (status, _, bytes) = raw_call(
            s.clone(),
            "POST",
            "/user/avatar/v1/",
            multipart_body("b5", "fake.png", "image/png", b"<html>not an image</html>"),
            &[
                ("content-type", "multipart/form-data; boundary=b5"),
                ("cookie", "sid=profile-sid; csrf=profile-csrf"),
                ("x-csrf-token", "profile-csrf"),
            ],
        )
        .await;
        assert_eq!(status, StatusCode::UNSUPPORTED_MEDIA_TYPE);
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body["message"]["code"], "unsupported_avatar_type");

        // Valid PNG upload persists avatar_reference and returns 201 Option 2 envelope with versioned avatar_url.
        let (status, _, bytes) = raw_call(
            s.clone(),
            "POST",
            "/user/avatar/v1/",
            multipart_body("b6", "avatar.png", "application/octet-stream", &png_bytes),
            &[
                ("content-type", "multipart/form-data; boundary=b6"),
                ("cookie", "sid=profile-sid; csrf=profile-csrf"),
                ("x-csrf-token", "profile-csrf"),
            ],
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body["message"]["code"], "avatar_uploaded");
        assert_eq!(body["data"]["avatar_reference"], "avatar-key-1");
        assert_eq!(
            body["data"]["avatar_url"],
            "/user/avatar/v1/profile-user-1?v=avatar-key-1"
        );
        assert_eq!(body["data"]["content_type"], "image/png");
        assert_eq!(body["data"]["size_bytes"], png_bytes.len());

        // Public GET without ?v= and without Origin sets wildcard CORS, CORP, Vary, and short revalidate cache.
        let (status, headers, bytes) = raw_call(
            s.clone(),
            "GET",
            "/user/avatar/v1/profile-user-1",
            vec![],
            &[],
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(bytes.as_ref(), png_bytes.as_slice());
        assert_eq!(headers["content-type"], "image/png");
        assert_eq!(
            headers["cache-control"],
            "public, max-age=60, must-revalidate"
        );
        assert_eq!(headers["etag"], "\"etag-1\"");
        assert_eq!(headers["x-content-type-options"], "nosniff");
        assert_eq!(headers["access-control-allow-origin"], "*");
        assert_eq!(headers["cross-origin-resource-policy"], "cross-origin");
        assert_eq!(headers["vary"], "Origin");
        assert_eq!(store.lock().unwrap().download_count, 1);

        // Second GET with matching ?v= and Origin hits cache (download_count stays 1) and returns immutable cache + CORS origin.
        let (status, headers, bytes) = raw_call(
            s.clone(),
            "GET",
            "/user/avatar/v1/profile-user-1?v=avatar-key-1",
            vec![],
            &[("origin", "https://profile.asodya.com")],
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(bytes.as_ref(), png_bytes.as_slice());
        assert_eq!(
            headers["cache-control"],
            "public, max-age=31536000, immutable"
        );
        assert_eq!(
            headers["access-control-allow-origin"],
            "https://profile.asodya.com"
        );
        assert_eq!(headers["access-control-allow-credentials"], "true");
        assert_eq!(headers["cross-origin-resource-policy"], "cross-origin");
        assert_eq!(headers["vary"], "Origin");
        assert_eq!(store.lock().unwrap().download_count, 1);

        // Conditional If-None-Match returns 304 Not Modified with CORS/CORP and matching Cache-Control.
        let (status, headers, bytes) = raw_call(
            s.clone(),
            "GET",
            "/user/avatar/v1/profile-user-1?v=avatar-key-1",
            vec![],
            &[
                ("if-none-match", "\"etag-1\""),
                ("origin", "https://admin.asodya.com"),
            ],
        )
        .await;
        assert_eq!(status, StatusCode::NOT_MODIFIED);
        assert_eq!(
            headers["cache-control"],
            "public, max-age=31536000, immutable"
        );
        assert_eq!(headers["etag"], "\"etag-1\"");
        assert_eq!(
            headers["access-control-allow-origin"],
            "https://admin.asodya.com"
        );
        assert_eq!(headers["cross-origin-resource-policy"], "cross-origin");
        assert_eq!(headers["vary"], "Origin");
        assert!(bytes.is_empty());

        // Stale ?v= falls back to short must-revalidate cache policy.
        let (status, headers, _) = raw_call(
            s.clone(),
            "GET",
            "/user/avatar/v1/profile-user-1?v=stale-ref",
            vec![],
            &[("if-none-match", "\"etag-1\"")],
        )
        .await;
        assert_eq!(status, StatusCode::NOT_MODIFIED);
        assert_eq!(
            headers["cache-control"],
            "public, max-age=60, must-revalidate"
        );
        assert_eq!(headers["access-control-allow-origin"], "*");

        // Profile GET now includes avatar_reference and versioned avatar_url.
        let (status, profile_body) = call(
            s.clone(),
            "GET",
            "/user/profile/v1/",
            json!({}),
            &[("cookie", "sid=profile-sid")],
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(profile_body["data"]["avatar_reference"], "avatar-key-1");
        assert_eq!(
            profile_body["data"]["avatar_url"],
            "/user/avatar/v1/profile-user-1?v=avatar-key-1"
        );

        // Replacing with JPEG uploads new key, invalidates cache, and deletes old key from FSM.
        let (status, _, bytes) = raw_call(
            s.clone(),
            "POST",
            "/user/avatar/v1/",
            multipart_body("b7", "photo.jpg", "image/jpeg", &jpeg_bytes),
            &[
                ("content-type", "multipart/form-data; boundary=b7"),
                ("cookie", "sid=profile-sid; csrf=profile-csrf"),
                ("x-csrf-token", "profile-csrf"),
            ],
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body["data"]["avatar_reference"], "avatar-key-2");
        assert_eq!(
            body["data"]["avatar_url"],
            "/user/avatar/v1/profile-user-1?v=avatar-key-2"
        );
        assert_eq!(body["data"]["content_type"], "image/jpeg");
        assert!(
            store
                .lock()
                .unwrap()
                .deleted_keys
                .contains(&"avatar-key-1".to_owned())
        );

        // GET after replacement fetches new JPEG from FSM (cache was invalidated) and repopulates cache.
        let (status, headers, bytes) = raw_call(
            s.clone(),
            "GET",
            "/user/avatar/v1/profile-user-1?v=avatar-key-2",
            vec![],
            &[],
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(bytes.as_ref(), jpeg_bytes.as_slice());
        assert_eq!(headers["content-type"], "image/jpeg");
        assert_eq!(store.lock().unwrap().download_count, 2);

        // Replacing with WebP uploads new key and deletes previous JPEG key.
        let (status, _, bytes) = raw_call(
            s.clone(),
            "POST",
            "/user/avatar/v1/",
            multipart_body("b8", "pic.webp", "image/webp", &webp_bytes),
            &[
                ("content-type", "multipart/form-data; boundary=b8"),
                ("cookie", "sid=profile-sid; csrf=profile-csrf"),
                ("x-csrf-token", "profile-csrf"),
            ],
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body["data"]["avatar_reference"], "avatar-key-3");
        assert_eq!(body["data"]["content_type"], "image/webp");
        assert!(
            store
                .lock()
                .unwrap()
                .deleted_keys
                .contains(&"avatar-key-2".to_owned())
        );

        // PATCH profile details preserves avatar_reference.
        let (status, patched) = call(
            s.clone(),
            "PATCH",
            "/user/profile/v1/",
            json!({"bio": "Keeps avatar intact"}),
            &[
                ("cookie", "sid=profile-sid; csrf=profile-csrf"),
                ("x-csrf-token", "profile-csrf"),
            ],
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(patched["data"]["avatar_reference"], "avatar-key-3");
        assert_eq!(
            patched["data"]["avatar_url"],
            "/user/avatar/v1/profile-user-1?v=avatar-key-3"
        );
        assert_eq!(patched["data"]["bio"], "Keeps avatar intact");

        // DELETE without CSRF is rejected.
        let (status, body) = call(
            s.clone(),
            "DELETE",
            "/user/avatar/v1/",
            json!({}),
            &[("cookie", "sid=profile-sid; csrf=profile-csrf")],
        )
        .await;
        assert_eq!(status, StatusCode::FORBIDDEN);
        assert_eq!(body["message"]["code"], "csrf_invalid");

        // DELETE with CSRF clears DB reference and removes FSM object.
        let (status, body) = call(
            s.clone(),
            "DELETE",
            "/user/avatar/v1/",
            json!({}),
            &[
                ("cookie", "sid=profile-sid; csrf=profile-csrf"),
                ("x-csrf-token", "profile-csrf"),
            ],
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert_eq!(body["message"]["code"], "avatar_removed");
        assert_eq!(body["data"]["removed"], true);
        assert!(body["data"]["avatar_reference"].is_null());
        assert!(body["data"]["avatar_url"].is_null());
        assert!(
            store
                .lock()
                .unwrap()
                .deleted_keys
                .contains(&"avatar-key-3".to_owned())
        );

        // After delete, GET avatar returns 404 cleanly and repeat DELETE is idempotent.
        let (status, body) = call(
            s.clone(),
            "GET",
            "/user/avatar/v1/profile-user-1",
            json!({}),
            &[],
        )
        .await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(body["message"]["code"], "avatar_not_found");

        let (status, body) = call(
            s,
            "DELETE",
            "/user/avatar/v1/",
            json!({}),
            &[
                ("cookie", "sid=profile-sid; csrf=profile-csrf"),
                ("x-csrf-token", "profile-csrf"),
            ],
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["data"]["removed"], false);

        server.abort();
    }

    #[tokio::test]
    async fn avatar_redis_wire_cache_hit_invalidation_and_fail_open() {
        use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};

        #[derive(Default)]
        struct MockRedisState {
            kv: HashMap<String, (Vec<u8>, Option<u64>)>,
            commands: Vec<String>,
            fail_avatar_ops: bool,
        }

        async fn read_resp_command<R: AsyncBufReadExt + Unpin>(
            reader: &mut R,
        ) -> Option<Vec<Vec<u8>>> {
            let mut line = String::new();
            let n = reader.read_line(&mut line).await.ok()?;
            if n == 0 {
                return None;
            }
            let trimmed = line.trim_end_matches(&['\r', '\n'][..]);
            let count: usize = trimmed.strip_prefix('*')?.parse().ok()?;
            let mut parts = Vec::with_capacity(count);
            for _ in 0..count {
                line.clear();
                if reader.read_line(&mut line).await.ok()? == 0 {
                    return None;
                }
                let len_str = line.trim_end_matches(&['\r', '\n'][..]).strip_prefix('$')?;
                let len: usize = len_str.parse().ok()?;
                let mut buf = vec![0u8; len];
                reader.read_exact(&mut buf).await.ok()?;
                let mut crlf = [0u8; 2];
                reader.read_exact(&mut crlf).await.ok()?;
                parts.push(buf);
            }
            Some(parts)
        }

        let redis_state = Arc::new(StdMutex::new(MockRedisState::default()));
        let redis_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let redis_addr = redis_listener.local_addr().unwrap();
        let redis_state_srv = redis_state.clone();
        let redis_server = tokio::spawn(async move {
            loop {
                let Ok((socket, _)) = redis_listener.accept().await else {
                    break;
                };
                let state = redis_state_srv.clone();
                tokio::spawn(async move {
                    let (read_half, mut write_half) = socket.into_split();
                    let mut reader = BufReader::new(read_half);
                    while let Some(args) = read_resp_command(&mut reader).await {
                        if args.is_empty() {
                            break;
                        }
                        let cmd = String::from_utf8_lossy(&args[0]).to_ascii_uppercase();
                        let (reply, should_close): (Vec<u8>, bool) = {
                            let mut guard = state.lock().unwrap();
                            let key = args
                                .get(1)
                                .map(|b| String::from_utf8_lossy(b).to_string())
                                .unwrap_or_default();
                            if guard.fail_avatar_ops && key.contains(":avatar:") {
                                guard.commands.push(format!("ERR:{cmd}:{key}"));
                                (b"-ERR simulated redis outage\r\n".to_vec(), false)
                            } else {
                                match cmd.as_str() {
                                    "PING" => (b"+PONG\r\n".to_vec(), false),
                                    "QUIT" => (b"+OK\r\n".to_vec(), true),
                                    "SELECT" | "CLIENT" => (b"+OK\r\n".to_vec(), false),
                                    "GET" => {
                                        guard.commands.push(format!("GET:{key}"));
                                        if let Some((val, _)) = guard.kv.get(&key) {
                                            let mut out =
                                                format!("${}\r\n", val.len()).into_bytes();
                                            out.extend_from_slice(val);
                                            out.extend_from_slice(b"\r\n");
                                            (out, false)
                                        } else {
                                            (b"$-1\r\n".to_vec(), false)
                                        }
                                    }
                                    "SET" => {
                                        let val = args.get(2).cloned().unwrap_or_default();
                                        let ttl = if args.len() >= 5
                                            && String::from_utf8_lossy(&args[3])
                                                .eq_ignore_ascii_case("EX")
                                        {
                                            String::from_utf8_lossy(&args[4]).parse::<u64>().ok()
                                        } else {
                                            None
                                        };
                                        guard
                                            .commands
                                            .push(format!("SET:{key}:ex={}", ttl.unwrap_or(0)));
                                        guard.kv.insert(key, (val, ttl));
                                        (b"+OK\r\n".to_vec(), false)
                                    }
                                    "DEL" => {
                                        guard.commands.push(format!("DEL:{key}"));
                                        let removed = usize::from(guard.kv.remove(&key).is_some());
                                        (format!(":{removed}\r\n").into_bytes(), false)
                                    }
                                    _ => (b"+OK\r\n".to_vec(), false),
                                }
                            }
                        };
                        if write_half.write_all(&reply).await.is_err() || should_close {
                            break;
                        }
                    }
                });
            }
        });

        type MockAvatarObjects = Arc<StdMutex<HashMap<String, (Vec<u8>, String, String)>>>;
        let fsm_downloads = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let fsm_counter = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let fsm_objects: MockAvatarObjects = Arc::new(StdMutex::new(HashMap::new()));
        let fsm_up_objs = fsm_objects.clone();
        let fsm_up_ctr = fsm_counter.clone();
        let fsm_get_objs = fsm_objects.clone();
        let fsm_get_dl = fsm_downloads.clone();
        let fsm_del_objs = fsm_objects.clone();

        let fsm_app = Router::new()
            .route(
                "/profile/media",
                post(move |mut form: Multipart| {
                    let objs = fsm_up_objs.clone();
                    let ctr = fsm_up_ctr.clone();
                    async move {
                        let mut data = Vec::new();
                        let mut mime = "image/png".to_owned();
                        while let Some(field) = form.next_field().await.unwrap() {
                            if field.name() == Some("file") {
                                if let Some(ct) = field.content_type() {
                                    mime = ct.to_owned();
                                }
                                data = field.bytes().await.unwrap().to_vec();
                            }
                        }
                        let n = ctr.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
                        let key = format!("redis-avatar-{n}");
                        objs.lock()
                            .unwrap()
                            .insert(key.clone(), (data, mime, format!("etag-{n}")));
                        (
                            StatusCode::CREATED,
                            axum::Json(json!({"item": {"key": key}})),
                        )
                            .into_response()
                    }
                }),
            )
            .route(
                "/profile/media/{key}",
                get(move |AxumPath(key): AxumPath<String>| {
                    let objs = fsm_get_objs.clone();
                    let dl = fsm_get_dl.clone();
                    async move {
                        let found = objs.lock().unwrap().get(&key).cloned();
                        match found {
                            Some((bytes, ct, etag)) => {
                                dl.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                                (
                                    StatusCode::OK,
                                    [("content-type", ct.as_str()), ("etag", etag.as_str())],
                                    bytes,
                                )
                                    .into_response()
                            }
                            None => StatusCode::NOT_FOUND.into_response(),
                        }
                    }
                }),
            )
            .route(
                "/profile/media/{key}",
                delete(move |AxumPath(key): AxumPath<String>| {
                    let objs = fsm_del_objs.clone();
                    async move {
                        objs.lock().unwrap().remove(&key);
                        (StatusCode::OK, axum::Json(json!({"deleted": true}))).into_response()
                    }
                }),
            );

        let fsm_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let fsm_endpoint = format!("http://{}", fsm_listener.local_addr().unwrap());
        let fsm_server =
            tokio::spawn(async move { axum::serve(fsm_listener, fsm_app).await.unwrap() });

        let mut s = setup_profile_state().await;
        let redis_url = format!("redis://{redis_addr}/0");
        s.cache = dal::cache::Cache::new(&redis_url, "api_for_apps:")
            .await
            .unwrap();
        s.cache
            .set(
                "exchange_auth_app:profile-sid",
                json!({
                    "session_id": "profile-sid",
                    "user_id": 1,
                    "user_uuid_id": "profile-user-1",
                    "email": "ada@example.test",
                    "access_level": 3,
                    "csrf_token": "profile-csrf"
                }),
                3600,
                false,
            )
            .await
            .unwrap();
        {
            let values = Arc::make_mut(&mut s.settings.values);
            values.insert("FSM_MEDIA_ENDPOINT".into(), fsm_endpoint);
            values.insert("PROFILE_FSM_APP_KEY".into(), "profile-only".into());
        }

        let png_bytes: Vec<u8> = vec![
            0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00, 0x00, 0x0D, 0x49, 0x48,
            0x44, 0x52,
        ];
        let jpeg_bytes: Vec<u8> = vec![0xFF, 0xD8, 0xFF, 0xE0, 0x00, 0x10, b'J', b'F', b'I', b'F'];

        // Upload avatar #1.
        let (status, _, bytes) = raw_call(
            s.clone(),
            "POST",
            "/user/avatar/v1/",
            multipart_body("r1", "a.png", "image/png", &png_bytes),
            &[
                ("content-type", "multipart/form-data; boundary=r1"),
                ("cookie", "sid=profile-sid; csrf=profile-csrf"),
                ("x-csrf-token", "profile-csrf"),
            ],
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(
            body["data"]["avatar_url"],
            "/user/avatar/v1/profile-user-1?v=redis-avatar-1"
        );

        // First GET misses Redis, hits FSM once, and stores payload under api_for_apps:avatar:profile-user-1 with TTL 3600.
        let (status, headers, bytes) = raw_call(
            s.clone(),
            "GET",
            "/user/avatar/v1/profile-user-1?v=redis-avatar-1",
            vec![],
            &[("origin", "https://profile.asodya.com")],
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(bytes.as_ref(), png_bytes.as_slice());
        assert_eq!(
            headers["cache-control"],
            "public, max-age=31536000, immutable"
        );
        assert_eq!(fsm_downloads.load(std::sync::atomic::Ordering::SeqCst), 1);
        {
            let guard = redis_state.lock().unwrap();
            assert!(guard.kv.contains_key("api_for_apps:avatar:profile-user-1"));
            assert!(
                guard
                    .commands
                    .iter()
                    .any(|c| c == "SET:api_for_apps:avatar:profile-user-1:ex=3600")
            );
        }

        // Second GET hits Redis directly without hitting FSM.
        let (status, _, bytes) = raw_call(
            s.clone(),
            "GET",
            "/user/avatar/v1/profile-user-1?v=redis-avatar-1",
            vec![],
            &[],
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(bytes.as_ref(), png_bytes.as_slice());
        assert_eq!(fsm_downloads.load(std::sync::atomic::Ordering::SeqCst), 1);

        // Re-upload invalidates Redis key immediately.
        let (status, _, _) = raw_call(
            s.clone(),
            "POST",
            "/user/avatar/v1/",
            multipart_body("r2", "b.jpg", "image/jpeg", &jpeg_bytes),
            &[
                ("content-type", "multipart/form-data; boundary=r2"),
                ("cookie", "sid=profile-sid; csrf=profile-csrf"),
                ("x-csrf-token", "profile-csrf"),
            ],
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);
        {
            let guard = redis_state.lock().unwrap();
            assert!(!guard.kv.contains_key("api_for_apps:avatar:profile-user-1"));
            assert!(
                guard
                    .commands
                    .iter()
                    .any(|c| c == "DEL:api_for_apps:avatar:profile-user-1")
            );
        }

        // Next GET repopulates Redis with the JPEG bytes.
        let (status, headers, bytes) = raw_call(
            s.clone(),
            "GET",
            "/user/avatar/v1/profile-user-1?v=redis-avatar-2",
            vec![],
            &[],
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(headers["content-type"], "image/jpeg");
        assert_eq!(bytes.as_ref(), jpeg_bytes.as_slice());
        assert_eq!(fsm_downloads.load(std::sync::atomic::Ordering::SeqCst), 2);

        // Simulate Redis failure: GET fails open to FSM and still serves 200 OK.
        redis_state.lock().unwrap().fail_avatar_ops = true;
        let (status, headers, bytes) = raw_call(
            s.clone(),
            "GET",
            "/user/avatar/v1/profile-user-1?v=redis-avatar-2",
            vec![],
            &[],
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(headers["content-type"], "image/jpeg");
        assert_eq!(bytes.as_ref(), jpeg_bytes.as_slice());
        assert_eq!(fsm_downloads.load(std::sync::atomic::Ordering::SeqCst), 3);

        // Delete succeeds even while Redis fails, and when Redis recovers, cache key is gone.
        redis_state.lock().unwrap().fail_avatar_ops = false;
        let (status, body) = call(
            s,
            "DELETE",
            "/user/avatar/v1/",
            json!({}),
            &[
                ("cookie", "sid=profile-sid; csrf=profile-csrf"),
                ("x-csrf-token", "profile-csrf"),
            ],
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{body}");
        assert!(
            !redis_state
                .lock()
                .unwrap()
                .kv
                .contains_key("api_for_apps:avatar:profile-user-1")
        );

        fsm_server.abort();
        redis_server.abort();
    }

    #[test]
    fn profile_and_avatar_openapi_contract_matches_rules() {
        let spec: Value =
            serde_json::from_str(include_str!("presentation/assets/openapi.json")).unwrap();
        let paths = spec["paths"].as_object().unwrap();

        // Zero /apps/profile/ routes may exist in OpenAPI.
        assert!(
            !paths.keys().any(|p| p.starts_with("/apps/profile")),
            "profile routes must live strictly under /user/"
        );

        for (path, method, expected_access) in [
            ("/user/profile/v1/", "get", "session"),
            ("/user/profile/v1/", "patch", "session"),
            ("/user/avatar/v1/", "post", "session"),
            ("/user/avatar/v1/", "delete", "session"),
            ("/user/avatar/v1/{user_uuid_id}", "get", "public"),
        ] {
            let op = &spec["paths"][path][method];
            assert!(op.is_object(), "missing openapi operation {method} {path}");
            assert_eq!(op["x-access-level"], expected_access);
            assert_eq!(op["x-source"], "api_for_apps/src/presentation/profile.rs");
        }

        // Public avatar route exposes Cache-Control, ETag, CORP, Vary, CORS, and optional ?v= query param.
        let avatar_get = &spec["paths"]["/user/avatar/v1/{user_uuid_id}"]["get"];
        let avatar_200 = &avatar_get["responses"]["200"];
        assert!(avatar_200["headers"]["Cache-Control"].is_object());
        assert!(avatar_200["headers"]["ETag"].is_object());
        assert!(avatar_200["headers"]["Cross-Origin-Resource-Policy"].is_object());
        assert!(avatar_200["headers"]["Vary"].is_object());
        assert!(avatar_200["headers"]["Access-Control-Allow-Origin"].is_object());
        assert!(
            avatar_get["parameters"]
                .as_array()
                .unwrap()
                .iter()
                .any(|p| p["name"] == "v" && p["in"] == "query" && p["required"] == false)
        );
        assert_eq!(avatar_get["security"], json!([]));

        // Option 2 envelope schemas are registered.
        for schema in [
            "ProfileEnvelopeMessage",
            "ProfileErrorEnvelope",
            "UserProfileData",
            "UserProfileResponse",
            "UserProfilePatchRequest",
            "AvatarUploadData",
            "AvatarUploadResponse",
            "AvatarDeleteData",
            "AvatarDeleteResponse",
            "ConnectedAppSummary",
        ] {
            assert!(
                spec["components"]["schemas"][schema].is_object(),
                "missing OpenAPI schema {schema}"
            );
        }
    }
}

#[tokio::test]
async fn v3_portal_and_oryzelo_exchange_origin_and_cors_validation() {
    let mut s = state().await;
    Arc::make_mut(&mut s.settings.values).insert(
        "SUPABASE_URL".into(),
        "https://supabase.example.test".into(),
    );
    let fernet = fernet::Fernet::new(&s.settings.get("FERNET_KEY_SECRET")).unwrap();
    let registered = [
        ("supports", "https://supports.asodya.com"),
        ("profile", "https://profile.asodya.com"),
        ("admin", "https://admin.asodya.com"),
        ("oryzelo", "https://oryzelo.asodya.com"),
        ("parallax", "https://parallax.asodya.com"),
    ];
    let exchange_origins = s.settings.value("APP_EXCHANGE_ORIGINS");

    for (app, origin) in registered {
        assert!(s.settings.allowed_app(app), "expected allowed_app({app})");
        assert_eq!(
            s.settings.origin_app(origin).as_deref(),
            Some(app),
            "expected origin_app({origin}) == Some({app})"
        );
        let configured = exchange_origins[app]
            .as_array()
            .expect("app exchange origins array")
            .iter()
            .filter_map(Value::as_str)
            .collect::<Vec<_>>();
        assert!(
            configured.contains(&origin),
            "missing canonical origin {origin} for {app}"
        );
        for entry in &configured {
            let parsed = url::Url::parse(entry).expect("valid origin url");
            if let Some(host) = parsed.host_str()
                && let Ok(ipv4) = host.parse::<std::net::Ipv4Addr>()
            {
                let octets = ipv4.octets();
                let is_cgnat = octets[0] == 100 && (64..=127).contains(&octets[1]);
                assert!(
                    ipv4.is_loopback() && !ipv4.is_private() && !ipv4.is_link_local() && !is_cgnat,
                    "default origin must not expose private/CGNAT IPv4: {entry}"
                );
            }
        }

        // OAuth start accepts each new app as initiating application.
        let (oauth_status, oauth_body) = call(
            s.clone(),
            "POST",
            "/user/sync/v1/oauth/start",
            json!({"provider": "github", "app": app, "intent": "login"}),
            &[],
        )
        .await;
        assert_eq!(
            oauth_status,
            StatusCode::OK,
            "oauth/start failed for {app}: {oauth_body}"
        );
        assert!(oauth_body["data"]["authorization_url"].is_string());

        let jti = format!("jti-v3-{app}-{}", uuid::Uuid::new_v4());
        let payload = json!({
            "jti": jti,
            "app": app,
            "uuid_id": format!("user-{app}-1"),
            "email": format!("{app}@example.test"),
            "access_level": if app == "admin" { 1 } else { 3 },
            "is_active": true,
            "id": 99,
            "provider_user_id": format!("sub-{app}-1"),
            "provider": "supabase",
            "exp": domain::auth::now() + 60,
        });
        let artifact = fernet.encrypt(&serde_json::to_vec(&payload).unwrap());
        s.cache
            .set(
                &format!("exchange_artifact:{jti}"),
                json!({"app": app}),
                60,
                true,
            )
            .await
            .unwrap();

        // Unregistered origin is rejected without consuming the artifact.
        let (unreg_status, unreg_body) = call(
            s.clone(),
            "POST",
            "/apps/api/v1/exchange",
            json!({"auth_exchange_token": artifact, "app": app}),
            &[("origin", "https://unregistered.example.com")],
        )
        .await;
        assert_eq!(unreg_status, StatusCode::BAD_REQUEST);
        assert_eq!(
            unreg_body["message"],
            "Exchange origin is not registered for an application"
        );

        // Mismatched registered origin is rejected without consuming the artifact.
        let other_origin = if app == "supports" {
            "https://profile.asodya.com"
        } else {
            "https://supports.asodya.com"
        };
        let (mismatch_status, mismatch_body) = call(
            s.clone(),
            "POST",
            "/apps/api/v1/exchange",
            json!({"auth_exchange_token": artifact, "app": app}),
            &[("origin", other_origin)],
        )
        .await;
        assert_eq!(mismatch_status, StatusCode::BAD_REQUEST);
        assert_eq!(
            mismatch_body["message"],
            "Exchange application does not match its registered origin"
        );

        // Matching canonical origin succeeds and emits session cookies and CORS header.
        let mut ok_req = Request::builder()
            .method("POST")
            .uri("/apps/api/v1/exchange")
            .header("content-type", "application/json")
            .header("origin", origin)
            .header("host", "api.asodya.com")
            .header("x-forwarded-proto", "https")
            .body(Body::from(
                serde_json::to_vec(&json!({"auth_exchange_token": artifact, "app_id": app}))
                    .unwrap(),
            ))
            .unwrap();
        ok_req.extensions_mut().insert(ConnectInfo(
            "127.0.0.1:5000".parse::<std::net::SocketAddr>().unwrap(),
        ));
        let ok_res = presentation::router(s.clone())
            .oneshot(ok_req)
            .await
            .unwrap();
        assert_eq!(ok_res.status(), StatusCode::OK, "exchange failed for {app}");
        assert_eq!(
            ok_res
                .headers()
                .get("access-control-allow-origin")
                .and_then(|v| v.to_str().ok()),
            Some(origin)
        );
        let cookies: Vec<String> = ok_res
            .headers()
            .get_all("set-cookie")
            .iter()
            .filter_map(|v| v.to_str().ok().map(str::to_owned))
            .collect();
        assert!(
            cookies
                .iter()
                .any(|c| c.starts_with("sid=") && c.contains("Domain=.asodya.com")),
            "expected wildcard sid cookie for {app}: {cookies:?}"
        );
        assert!(
            cookies
                .iter()
                .any(|c| c.starts_with("csrf=") && c.contains("Domain=.asodya.com")),
            "expected wildcard csrf cookie for {app}: {cookies:?}"
        );
    }

    // CORS preflight permits all 5 canonical origins and preserves legacy oryza-elo.asodya.com.
    for cors_origin in [
        "https://supports.asodya.com",
        "https://profile.asodya.com",
        "https://admin.asodya.com",
        "https://oryzelo.asodya.com",
        "https://parallax.asodya.com",
        "https://oryza-elo.asodya.com",
    ] {
        for (method, path) in [
            ("POST", "/apps/api/v1/exchange"),
            ("GET", "/user/profile/v1/"),
        ] {
            let mut req = Request::builder()
                .method("OPTIONS")
                .uri(path)
                .header("origin", cors_origin)
                .header("access-control-request-method", method)
                .body(Body::empty())
                .unwrap();
            req.extensions_mut().insert(ConnectInfo(
                "127.0.0.1:5000".parse::<std::net::SocketAddr>().unwrap(),
            ));
            let res = presentation::router(s.clone()).oneshot(req).await.unwrap();
            assert_eq!(
                res.status(),
                StatusCode::OK,
                "CORS preflight failed for {cors_origin} on {method} {path}"
            );
            assert_eq!(
                res.headers()
                    .get("access-control-allow-origin")
                    .and_then(|v| v.to_str().ok()),
                Some(cors_origin)
            );
        }
    }
}

#[tokio::test]
async fn v3_portal_and_oryzelo_catalog_sync_and_openapi_registration() {
    let s = log_state().await;
    s.db.sync_log_apps(&core::settings::catalog_apps())
        .await
        .unwrap();

    let user = json!({"user_uuid_id": "catalog-user-1", "access_level": 3});
    for app in [
        "supports", "profile", "admin", "oryzelo", "oryzaelo", "parallax",
    ] {
        assert!(
            s.db.log_app_active(app).await.unwrap(),
            "catalog app {app} must be active after sync"
        );
        assert!(
            dal::local::plans::app_exists(&s.db, app).await.unwrap(),
            "catalog app {app} must exist in defaultdb_app"
        );
        let ticket = domain::support::create(
            &s,
            &user,
            &json!({"source_app": app, "subject": "Catalog check", "body": "Hello"}),
        )
        .await
        .unwrap();
        assert!(
            ticket.is_some(),
            "support ticket creation must accept registered catalog app {app}"
        );
        assert_eq!(ticket.unwrap()["source_app"], app);
    }
    assert!(
        domain::support::create(
            &s,
            &user,
            &json!({"source_app": "unknown-portal", "body": "Hello"}),
        )
        .await
        .unwrap()
        .is_none()
    );

    // Re-syncing catalog apps preserves inactive status.
    if let dal::database::Database::Sqlite(pool) = &s.db {
        sqlx::query("UPDATE defaultdb_app SET is_active=FALSE WHERE id='oryzaelo'")
            .execute(pool)
            .await
            .unwrap();
    }
    s.db.sync_log_apps(&core::settings::catalog_apps())
        .await
        .unwrap();
    assert!(!s.db.log_app_active("oryzaelo").await.unwrap());
    assert!(s.db.log_app_active("oryzelo").await.unwrap());

    // Portal apps without separate backends must not expose upstream log streams.
    for portal in ["supports", "profile", "admin", "oryzelo", "oryzaelo"] {
        let (status, _) = call(
            s.clone(),
            "GET",
            &format!("/apps/{portal}/v1/logs/stream"),
            json!({}),
            &[("authorization", "test-admin")],
        )
        .await;
        assert_eq!(
            status,
            StatusCode::NOT_FOUND,
            "portal {portal} must not be registered as a backend log stream"
        );
    }

    // Central OpenAPI contract documents all 4 new apps and their canonical origins.
    let spec: Value =
        serde_json::from_str(include_str!("presentation/assets/openapi.json")).unwrap();
    let exchange_desc = spec["paths"]["/apps/api/v1/exchange"]["post"]["description"]
        .as_str()
        .unwrap();
    for origin in [
        "https://supports.asodya.com",
        "https://profile.asodya.com",
        "https://admin.asodya.com",
        "https://oryzelo.asodya.com",
        "https://parallax.asodya.com",
    ] {
        assert!(
            exchange_desc.contains(origin),
            "openapi POST /apps/api/v1/exchange missing {origin}"
        );
    }
    let exchange_app_desc =
        spec["components"]["schemas"]["ExchangeRequest"]["properties"]["app"]["description"]
            .as_str()
            .unwrap();
    let oauth_app_desc = spec["components"]["schemas"]["OAuthStartRequestModel"]["properties"]
        ["app_id"]["description"]
        .as_str()
        .unwrap();
    for slug in ["supports", "profile", "admin", "oryzelo", "parallax"] {
        assert!(
            exchange_app_desc.contains(slug),
            "ExchangeRequest.app missing {slug}"
        );
        assert!(
            oauth_app_desc.contains(slug),
            "OAuthStartRequestModel.app_id missing {slug}"
        );
    }
}

mod admin_waitlist_users_rules {
    use super::*;

    const WAITLIST_ADMIN: &str = "/apps/api/v1/admin/waitlist";
    const WAITLIST_IMPORT: &str = "/apps/api/v1/admin/waitlist/import";
    const USERS_ADMIN: &str = "/apps/api/v1/admin/users";
    const RULES_ADMIN: &str = "/apps/api/v1/admin/rules";
    const RULES_IMPORT: &str = "/apps/api/v1/admin/rules/import";
    const PLAN_ID: &str = "11111111-1111-4111-8111-111111111111";

    async fn setup() -> domain::State {
        let s = state().await;
        let dal::database::Database::Sqlite(pool) = &s.db else {
            unreachable!()
        };
        sqlx::query("PRAGMA foreign_keys = ON")
            .execute(pool)
            .await
            .unwrap();
        sqlx::query("CREATE UNIQUE INDEX user_uuid_idx ON defaultdb_user(uuid_id)")
            .execute(pool)
            .await
            .unwrap();
        for schema in [
            include_str!("../migrations/001_app_catalog.sql"),
            include_str!("../migrations/004_app_plans.sql"),
            include_str!("../migrations/005_central_waitlist.sql"),
            include_str!("../migrations/009_platform_rules.sql"),
            include_str!("../migrations/009_platform_rules.sql"),
        ] {
            sqlx::raw_sql(&schema.replace("public.", ""))
                .execute(pool)
                .await
                .unwrap();
        }
        sqlx::raw_sql(&format!(
            "INSERT INTO defaultdb_app(id,name,is_active) VALUES
                ('certifications','Certifications',true),
                ('annotations','Annotations',true),
                ('supports','Supports',false);
             INSERT INTO app_plans(id,app_id,code,name,is_active) VALUES
                ('{PLAN_ID}','certifications','free','Free',true),
                ('plan-pro','certifications','pro','Pro',false);
             INSERT INTO app_features(id,app_id,code,name) VALUES
                ('feat-search','certifications','search','Search');
             INSERT INTO defaultdb_user(id,uuid_id,email,access_level,is_active,username,first_name,last_name,password,phone_number) VALUES
                (1,'admin-uuid-1','admin@example.test',1,1,'admin','Ada','Admin','secret-hash-1','+1111111111'),
                (2,'user-uuid-2','member@example.test',3,1,'member','Grace','User','secret-hash-2','+2222222222'),
                (3,'mod-uuid-3','mod@example.test',2,1,'mod','Alan','Mod','secret-hash-3',NULL);"
        ))
        .execute(pool)
        .await
        .unwrap();

        for (sid, uid, level, csrf) in [
            ("sid-admin", "admin-uuid-1", 1, "csrf-admin"),
            ("sid-mod", "mod-uuid-3", 2, "csrf-mod"),
            ("sid-user", "user-uuid-2", 3, "csrf-user"),
        ] {
            s.cache
                .set(
                    &format!("exchange_auth_app:{sid}"),
                    json!({
                        "user_id": level,
                        "user_uuid_id": uid,
                        "access_level": level,
                        "csrf_token": csrf
                    }),
                    120,
                    false,
                )
                .await
                .unwrap();
        }
        s
    }

    async fn call_raw(
        s: domain::State,
        method: &str,
        path: &str,
        body: Vec<u8>,
        headers: &[(&str, &str)],
    ) -> (StatusCode, Value, axum::http::HeaderMap) {
        let mut req = Request::builder().method(method).uri(path);
        for (k, v) in headers {
            req = req.header(*k, *v);
        }
        let mut req = req.body(Body::from(body)).unwrap();
        req.extensions_mut().insert(ConnectInfo(
            "127.0.0.1:5000".parse::<std::net::SocketAddr>().unwrap(),
        ));
        let resp = presentation::router(s).oneshot(req).await.unwrap();
        let status = resp.status();
        let resp_headers = resp.headers().clone();
        let bytes = to_bytes(resp.into_body(), 4 * 1024 * 1024).await.unwrap();
        let parsed = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        (status, parsed, resp_headers)
    }

    fn admin_session() -> [(&'static str, &'static str); 2] {
        [
            ("cookie", "sid=sid-admin; csrf=csrf-admin"),
            ("x-csrf-token", "csrf-admin"),
        ]
    }

    fn user_session() -> [(&'static str, &'static str); 2] {
        [
            ("cookie", "sid=sid-user; csrf=csrf-user"),
            ("x-csrf-token", "csrf-user"),
        ]
    }

    fn mod_session() -> [(&'static str, &'static str); 2] {
        [
            ("cookie", "sid=sid-mod; csrf=csrf-mod"),
            ("x-csrf-token", "csrf-mod"),
        ]
    }

    fn multipart_body(
        boundary: &str,
        filename: &str,
        content_type: &str,
        content: &str,
    ) -> Vec<u8> {
        format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"{filename}\"\r\nContent-Type: {content_type}\r\n\r\n{content}\r\n--{boundary}--\r\n"
        )
        .into_bytes()
    }

    #[tokio::test]
    async fn non_admin_and_missing_csrf_are_rejected_with_403_option2_envelope() {
        let s = setup().await;
        let sample_id = uuid::Uuid::new_v4();
        let endpoints = [
            ("POST", WAITLIST_ADMIN.to_owned(), true),
            ("DELETE", format!("{WAITLIST_ADMIN}/{sample_id}"), true),
            ("POST", WAITLIST_IMPORT.to_owned(), true),
            ("PATCH", format!("{USERS_ADMIN}/user-uuid-2"), true),
            ("GET", RULES_ADMIN.to_owned(), false),
            ("POST", RULES_ADMIN.to_owned(), true),
            ("PATCH", format!("{RULES_ADMIN}/{sample_id}"), true),
            ("DELETE", format!("{RULES_ADMIN}/{sample_id}"), true),
            ("POST", RULES_IMPORT.to_owned(), true),
        ];

        for (method, path, is_mutation) in &endpoints {
            // Unauthenticated caller -> 403 auth_required
            let (st, body, hdrs) = call_raw(s.clone(), method, path, b"{}".to_vec(), &[]).await;
            assert_eq!(
                st,
                StatusCode::FORBIDDEN,
                "guest on {method} {path}: {body}"
            );
            assert_eq!(body["message"]["code"], "auth_required", "{method} {path}");
            assert!(body["message"]["text"].is_string());
            assert!(body["data"].is_null());
            assert_eq!(hdrs["cache-control"], "no-store");

            // Non-admin standard user (access_level == 3) -> 403 admin_required
            let (st, body, _) =
                call_raw(s.clone(), method, path, b"{}".to_vec(), &user_session()).await;
            assert_eq!(st, StatusCode::FORBIDDEN, "user on {method} {path}: {body}");
            assert_eq!(body["message"]["code"], "admin_required", "{method} {path}");
            assert!(body["data"].is_null());

            // Non-admin level 2 user (access_level == 2) -> 403 admin_required
            let (st, body, _) =
                call_raw(s.clone(), method, path, b"{}".to_vec(), &mod_session()).await;
            assert_eq!(st, StatusCode::FORBIDDEN, "mod on {method} {path}: {body}");
            assert_eq!(body["message"]["code"], "admin_required", "{method} {path}");

            // Admin session missing CSRF token on mutations -> 403 auth_required
            if *is_mutation {
                let (st, body, _) = call_raw(
                    s.clone(),
                    method,
                    path,
                    b"{}".to_vec(),
                    &[("cookie", "sid=sid-admin; csrf=csrf-admin")],
                )
                .await;
                assert_eq!(
                    st,
                    StatusCode::FORBIDDEN,
                    "missing csrf on {method} {path}: {body}"
                );
                assert_eq!(body["message"]["code"], "auth_required", "{method} {path}");

                let (st, body, _) = call_raw(
                    s.clone(),
                    method,
                    path,
                    b"{}".to_vec(),
                    &[
                        ("cookie", "sid=sid-admin; csrf=csrf-admin"),
                        ("x-csrf-token", "wrong-csrf"),
                    ],
                )
                .await;
                assert_eq!(
                    st,
                    StatusCode::FORBIDDEN,
                    "wrong csrf on {method} {path}: {body}"
                );
                assert_eq!(body["message"]["code"], "auth_required", "{method} {path}");
            }
        }
    }

    #[tokio::test]
    async fn admin_waitlist_manual_create_and_delete() {
        let s = setup().await;
        let auth = admin_session();

        // Create plan waitlist entry with explicit status and linked user_uuid_id
        let (st, created, hdrs) = call_raw(
            s.clone(),
            "POST",
            WAITLIST_ADMIN,
            serde_json::to_vec(&json!({
                "app_id": "certifications",
                "target_type": "plan",
                "target": "free",
                "email": " Manual@Example.Test ",
                "status": "contacted",
                "user_uuid_id": "user-uuid-2"
            }))
            .unwrap(),
            &auth,
        )
        .await;
        assert_eq!(st, StatusCode::CREATED, "{created}");
        assert_eq!(hdrs["cache-control"], "no-store");
        assert_eq!(created["message"]["code"], "waitlist_entry_created");
        assert_eq!(created["data"]["email"], "manual@example.test");
        assert_eq!(created["data"]["status"], "contacted");
        assert_eq!(created["data"]["user_id"], "user-uuid-2");
        assert_eq!(created["data"]["user_uuid_id"], "user-uuid-2");
        assert_eq!(created["data"]["plan_id"], PLAN_ID);
        let entry_id = created["data"]["id"].as_str().unwrap().to_owned();

        // Duplicate create returns 409 waitlist_entry_conflict
        let (st, dup, _) = call_raw(
            s.clone(),
            "POST",
            WAITLIST_ADMIN,
            serde_json::to_vec(&json!({
                "app_id": "certifications",
                "target_type": "plan",
                "target": "free",
                "email": "manual@example.test"
            }))
            .unwrap(),
            &auth,
        )
        .await;
        assert_eq!(st, StatusCode::CONFLICT, "{dup}");
        assert_eq!(dup["message"]["code"], "waitlist_entry_conflict");

        // Validation errors (400 / 404)
        let (st, bad_email, _) = call_raw(
            s.clone(),
            "POST",
            WAITLIST_ADMIN,
            serde_json::to_vec(&json!({
                "app_id": "certifications",
                "target_type": "interest",
                "target": "launch",
                "email": "not-an-email"
            }))
            .unwrap(),
            &auth,
        )
        .await;
        assert_eq!(st, StatusCode::BAD_REQUEST, "{bad_email}");
        assert_eq!(bad_email["message"]["code"], "invalid_waitlist_data");

        let (st, bad_status, _) = call_raw(
            s.clone(),
            "POST",
            WAITLIST_ADMIN,
            serde_json::to_vec(&json!({
                "app_id": "certifications",
                "target_type": "interest",
                "target": "launch",
                "email": "a@example.test",
                "status": "archived"
            }))
            .unwrap(),
            &auth,
        )
        .await;
        assert_eq!(st, StatusCode::BAD_REQUEST, "{bad_status}");

        let (st, missing_app, _) = call_raw(
            s.clone(),
            "POST",
            WAITLIST_ADMIN,
            serde_json::to_vec(&json!({
                "app_id": "unknown-app",
                "target_type": "interest",
                "target": "launch",
                "email": "a@example.test"
            }))
            .unwrap(),
            &auth,
        )
        .await;
        assert_eq!(st, StatusCode::NOT_FOUND, "{missing_app}");
        assert_eq!(missing_app["message"]["code"], "waitlist_app_not_found");

        let (st, missing_target, _) = call_raw(
            s.clone(),
            "POST",
            WAITLIST_ADMIN,
            serde_json::to_vec(&json!({
                "app_id": "certifications",
                "target_type": "feature",
                "target": "nonexistent",
                "email": "a@example.test"
            }))
            .unwrap(),
            &auth,
        )
        .await;
        assert_eq!(st, StatusCode::NOT_FOUND, "{missing_target}");
        assert_eq!(
            missing_target["message"]["code"],
            "waitlist_target_not_found"
        );

        // Delete existing entry -> 200
        let (st, deleted, _) = call_raw(
            s.clone(),
            "DELETE",
            &format!("{WAITLIST_ADMIN}/{entry_id}"),
            vec![],
            &auth,
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{deleted}");
        assert_eq!(deleted["message"]["code"], "waitlist_entry_deleted");
        assert_eq!(deleted["data"], json!({"id": entry_id, "deleted": true}));

        // Deleting the same entry again -> 404
        let (st, missing, _) = call_raw(
            s.clone(),
            "DELETE",
            &format!("{WAITLIST_ADMIN}/{entry_id}"),
            vec![],
            &auth,
        )
        .await;
        assert_eq!(st, StatusCode::NOT_FOUND, "{missing}");
        assert_eq!(missing["message"]["code"], "waitlist_entry_not_found");
    }

    #[tokio::test]
    async fn admin_waitlist_import_json_csv_and_multipart_dry_run_and_commit() {
        let s = setup().await;
        let auth = admin_session();

        let json_payload = serde_json::to_vec(&json!([
            {"app_id": "certifications", "target_type": "plan", "target": "free", "email": "One@Example.test", "status": "pending"},
            {"app_id": "certifications", "target_type": "feature", "target": "search", "email": "two@example.test", "status": "converted"},
            {"app_id": "certifications", "target_type": "interest", "target": "news", "email": "bad-email"},
            {"app_id": "missing-app", "target_type": "interest", "target": "news", "email": "three@example.test"}
        ]))
        .unwrap();

        // JSON dry_run=true validates without mutating DB
        let (st, preview, _) = call_raw(
            s.clone(),
            "POST",
            &format!("{WAITLIST_IMPORT}?dry_run=true"),
            json_payload.clone(),
            &[auth[0], auth[1], ("content-type", "application/json")],
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{preview}");
        assert_eq!(preview["message"]["code"], "waitlist_import_preview");
        assert_eq!(preview["data"]["dry_run"], true);
        assert_eq!(preview["data"]["total_rows"], 4);
        assert_eq!(preview["data"]["valid_count"], 2);
        assert_eq!(preview["data"]["invalid_count"], 2);
        assert_eq!(preview["data"]["imported_count"], 0);
        assert_eq!(preview["data"]["errors"].as_array().unwrap().len(), 2);
        assert_eq!(preview["data"]["errors"][0]["row"], 3);
        assert_eq!(preview["data"]["errors"][1]["row"], 4);

        let dal::database::Database::Sqlite(pool) = &s.db else {
            unreachable!()
        };
        let count: i64 = sqlx::query_scalar("SELECT count(*) FROM app_waitlist_entries")
            .fetch_one(pool)
            .await
            .unwrap();
        assert_eq!(count, 0, "dry run must never write rows");

        // JSON dry_run=false persists valid rows cleanly
        let (st, committed, _) = call_raw(
            s.clone(),
            "POST",
            &format!("{WAITLIST_IMPORT}?dry_run=false"),
            json_payload.clone(),
            &[auth[0], auth[1], ("content-type", "application/json")],
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{committed}");
        assert_eq!(committed["message"]["code"], "waitlist_import_completed");
        assert_eq!(committed["data"]["dry_run"], false);
        assert_eq!(committed["data"]["valid_count"], 2);
        assert_eq!(committed["data"]["invalid_count"], 2);
        assert_eq!(committed["data"]["imported_count"], 2);

        // Re-importing same JSON skips duplicates safely
        let (st, replay, _) = call_raw(
            s.clone(),
            "POST",
            WAITLIST_IMPORT,
            json_payload,
            &[auth[0], auth[1], ("content-type", "application/json")],
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{replay}");
        assert_eq!(replay["data"]["valid_count"], 2);
        assert_eq!(replay["data"]["imported_count"], 0);

        // CSV dry_run=true and commit via text/csv
        let csv_data = "app_id,target_type,target,email,status\r\nannotations,interest,launch-updates,csv1@example.test,contacted\r\ncertifications,plan,pro,csv2@example.test,\r\ncertifications,plan,missing-plan,csv3@example.test,pending\r\n";
        let (st, csv_dry, _) = call_raw(
            s.clone(),
            "POST",
            &format!("{WAITLIST_IMPORT}?dry_run=true"),
            csv_data.as_bytes().to_vec(),
            &[auth[0], auth[1], ("content-type", "text/csv")],
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{csv_dry}");
        assert_eq!(csv_dry["data"]["total_rows"], 3);
        assert_eq!(csv_dry["data"]["valid_count"], 2);
        assert_eq!(csv_dry["data"]["invalid_count"], 1);
        assert_eq!(csv_dry["data"]["imported_count"], 0);

        let (st, csv_commit, _) = call_raw(
            s.clone(),
            "POST",
            WAITLIST_IMPORT,
            csv_data.as_bytes().to_vec(),
            &[auth[0], auth[1], ("content-type", "text/csv")],
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{csv_commit}");
        assert_eq!(csv_commit["data"]["imported_count"], 2);

        // Multipart CSV file upload
        let boundary = "asodya-waitlist-boundary";
        let mp_csv =
            "app_id,target_type,target,email\nannotations,interest,beta,mp1@example.test\n";
        let (st, mp_res, _) = call_raw(
            s.clone(),
            "POST",
            WAITLIST_IMPORT,
            multipart_body(boundary, "waitlist.csv", "text/csv", mp_csv),
            &[
                auth[0],
                auth[1],
                (
                    "content-type",
                    &format!("multipart/form-data; boundary={boundary}"),
                ),
            ],
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{mp_res}");
        assert_eq!(mp_res["data"]["imported_count"], 1);

        let total_stored: i64 = sqlx::query_scalar("SELECT count(*) FROM app_waitlist_entries")
            .fetch_one(pool)
            .await
            .unwrap();
        assert_eq!(total_stored, 5);
    }

    #[tokio::test]
    async fn admin_user_patch_updates_target_and_blocks_self_deactivation_and_demotion() {
        let s = setup().await;
        let auth = admin_session();

        // Block self-deactivation with HTTP 400
        let (st, self_deact, _) = call_raw(
            s.clone(),
            "PATCH",
            &format!("{USERS_ADMIN}/admin-uuid-1"),
            serde_json::to_vec(&json!({"is_active": false})).unwrap(),
            &auth,
        )
        .await;
        assert_eq!(st, StatusCode::BAD_REQUEST, "{self_deact}");
        assert_eq!(self_deact["message"]["code"], "self_deactivation_forbidden");
        assert_eq!(
            self_deact["message"]["details"]["user_uuid_id"],
            "admin-uuid-1"
        );

        // Block self-demotion (access_level 2 and 3) with HTTP 400
        for level in [2, 3] {
            let (st, self_demote, _) = call_raw(
                s.clone(),
                "PATCH",
                &format!("{USERS_ADMIN}/admin-uuid-1"),
                serde_json::to_vec(&json!({"access_level": level})).unwrap(),
                &auth,
            )
            .await;
            assert_eq!(st, StatusCode::BAD_REQUEST, "{self_demote}");
            assert_eq!(self_demote["message"]["code"], "self_demotion_forbidden");
        }

        // Verify admin is still active and access_level == 1
        let admin_row =
            s.db.find("defaultdb_user", "uuid_id", &json!("admin-uuid-1"))
                .await
                .unwrap()
                .unwrap();
        assert_eq!(admin_row["is_active"], true);
        assert_eq!(admin_row["access_level"], 1);

        // Admin CAN update own safe metadata while keeping is_active=true & access_level=1
        let (st, self_meta, _) = call_raw(
            s.clone(),
            "PATCH",
            &format!("{USERS_ADMIN}/admin-uuid-1"),
            serde_json::to_vec(&json!({
                "is_active": true,
                "access_level": 1,
                "first_name": "Ada Updated"
            }))
            .unwrap(),
            &auth,
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{self_meta}");
        assert_eq!(self_meta["message"]["code"], "admin_user_updated");
        assert_eq!(self_meta["data"]["first_name"], "Ada Updated");
        assert!(self_meta["data"].get("password").is_none());

        // Admin updates another user: deactivate, change role, update metadata, clear phone_number
        let (st, updated, hdrs) = call_raw(
            s.clone(),
            "PATCH",
            &format!("{USERS_ADMIN}/user-uuid-2"),
            serde_json::to_vec(&json!({
                "is_active": false,
                "access_level": 2,
                "first_name": "Grace",
                "last_name": "Hopper",
                "phone_number": null
            }))
            .unwrap(),
            &auth,
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{updated}");
        assert_eq!(hdrs["cache-control"], "no-store");
        assert_eq!(updated["message"]["code"], "admin_user_updated");
        assert_eq!(updated["data"]["uuid_id"], "user-uuid-2");
        assert_eq!(updated["data"]["user_uuid_id"], "user-uuid-2");
        assert_eq!(updated["data"]["is_active"], false);
        assert_eq!(updated["data"]["access_level"], 2);
        assert_eq!(updated["data"]["last_name"], "Hopper");
        assert!(updated["data"]["phone_number"].is_null());
        assert!(updated["data"].get("password").is_none());

        // Invalid payloads & missing user
        for payload in [
            json!({}),
            json!({"access_level": 9}),
            json!({"email": "hijack@example.test"}),
        ] {
            let (st, err, _) = call_raw(
                s.clone(),
                "PATCH",
                &format!("{USERS_ADMIN}/user-uuid-2"),
                serde_json::to_vec(&payload).unwrap(),
                &auth,
            )
            .await;
            assert_eq!(st, StatusCode::BAD_REQUEST, "{payload}: {err}");
            assert_eq!(err["message"]["code"], "invalid_user_update");
        }

        let (st, not_found, _) = call_raw(
            s.clone(),
            "PATCH",
            &format!("{USERS_ADMIN}/missing-uuid"),
            serde_json::to_vec(&json!({"is_active": false})).unwrap(),
            &auth,
        )
        .await;
        assert_eq!(st, StatusCode::NOT_FOUND, "{not_found}");
        assert_eq!(not_found["message"]["code"], "user_not_found");

        let (st, method_err, _) = call_raw(
            s.clone(),
            "DELETE",
            &format!("{USERS_ADMIN}/user-uuid-2"),
            vec![],
            &auth,
        )
        .await;
        assert_eq!(st, StatusCode::METHOD_NOT_ALLOWED, "{method_err}");
    }

    #[tokio::test]
    async fn platform_rules_migration_constraints_crud_and_bulk_import() {
        let s = setup().await;
        let auth = admin_session();
        let dal::database::Database::Sqlite(pool) = &s.db else {
            unreachable!()
        };

        // Verify normalized schema: zero JSON/JSONB/ARRAY columns
        let cols: Vec<(i64, String, String)> =
            sqlx::query_as("SELECT cid, name, type FROM pragma_table_info('platform_rules')")
                .fetch_all(pool)
                .await
                .unwrap();
        assert_eq!(cols.len(), 10);
        for (_, name, typ) in &cols {
            let upper = typ.to_uppercase();
            assert!(
                !upper.contains("JSON") && !upper.contains("ARRAY"),
                "forbidden column type {typ} on {name}"
            );
        }

        // SQL CHECK rejects unsupported value_type directly
        assert!(
            sqlx::query(
                "INSERT INTO platform_rules(id,rule_key,rule_value,value_type) VALUES('bad-1','k','{}','jsonb')"
            )
            .execute(pool)
            .await
            .is_err()
        );

        // Create global boolean rule + app-scoped integer & decimal rules
        let (st, g_rule, hdrs) = call_raw(
            s.clone(),
            "POST",
            RULES_ADMIN,
            serde_json::to_vec(&json!({
                "scope_app_id": null,
                "rule_key": "maintenance_mode",
                "rule_value": "true",
                "value_type": "boolean",
                "description": "Global maintenance banner switch",
                "is_enabled": true
            }))
            .unwrap(),
            &auth,
        )
        .await;
        assert_eq!(st, StatusCode::CREATED, "{g_rule}");
        assert_eq!(hdrs["cache-control"], "no-store");
        assert_eq!(g_rule["message"]["code"], "platform_rule_created");
        assert!(g_rule["data"]["scope_app_id"].is_null());
        assert_eq!(g_rule["data"]["rule_value"], "true");
        assert_eq!(g_rule["data"]["value_type"], "boolean");
        assert_eq!(g_rule["data"]["updated_by_uuid_id"], "admin-uuid-1");
        let global_id = g_rule["data"]["id"].as_str().unwrap().to_owned();

        // Duplicate global (NULL, maintenance_mode) fails with 409 platform_rule_conflict
        let (st, dup, _) = call_raw(
            s.clone(),
            "POST",
            RULES_ADMIN,
            serde_json::to_vec(&json!({
                "rule_key": "maintenance_mode",
                "rule_value": "false",
                "value_type": "boolean"
            }))
            .unwrap(),
            &auth,
        )
        .await;
        assert_eq!(st, StatusCode::CONFLICT, "{dup}");
        assert_eq!(dup["message"]["code"], "platform_rule_conflict");

        // Same rule_key on a scoped app IS allowed!
        let (st, app_rule, _) = call_raw(
            s.clone(),
            "POST",
            RULES_ADMIN,
            serde_json::to_vec(&json!({
                "scope_app_id": "certifications",
                "rule_key": "maintenance_mode",
                "rule_value": "false",
                "value_type": "boolean"
            }))
            .unwrap(),
            &auth,
        )
        .await;
        assert_eq!(st, StatusCode::CREATED, "{app_rule}");
        assert_eq!(app_rule["data"]["scope_app_id"], "certifications");
        let app_rule_id = app_rule["data"]["id"].as_str().unwrap().to_owned();

        // Typed value validation rejects invalid integer/decimal/boolean/unregistered app
        for payload in [
            json!({"rule_key": "max_items", "rule_value": "not-an-int", "value_type": "integer"}),
            json!({"rule_key": "rate_ratio", "rule_value": "NaN", "value_type": "decimal"}),
            json!({"rule_key": "flag_x", "rule_value": "yes", "value_type": "boolean"}),
            json!({"rule_key": "bad_type", "rule_value": "x", "value_type": "json"}),
        ] {
            let (st, err, _) = call_raw(
                s.clone(),
                "POST",
                RULES_ADMIN,
                serde_json::to_vec(&payload).unwrap(),
                &auth,
            )
            .await;
            assert_eq!(st, StatusCode::BAD_REQUEST, "{payload}: {err}");
            assert_eq!(err["message"]["code"], "invalid_platform_rule");
        }

        let (st, missing_app, _) = call_raw(
            s.clone(),
            "POST",
            RULES_ADMIN,
            serde_json::to_vec(&json!({
                "scope_app_id": "no-such-app",
                "rule_key": "k",
                "rule_value": "v"
            }))
            .unwrap(),
            &auth,
        )
        .await;
        assert_eq!(st, StatusCode::NOT_FOUND, "{missing_app}");
        assert_eq!(
            missing_app["message"]["code"],
            "platform_rule_app_not_found"
        );

        // GET list all, global-only, and app-filtered
        let (st, all_rules, _) = call_raw(s.clone(), "GET", RULES_ADMIN, vec![], &auth).await;
        assert_eq!(st, StatusCode::OK, "{all_rules}");
        assert_eq!(all_rules["message"]["code"], "platform_rules_listed");
        assert_eq!(all_rules["data"].as_array().unwrap().len(), 2);

        let (st, global_only, _) = call_raw(
            s.clone(),
            "GET",
            &format!("{RULES_ADMIN}?scope_app_id=__global__"),
            vec![],
            &auth,
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{global_only}");
        assert_eq!(global_only["data"].as_array().unwrap().len(), 1);
        assert_eq!(global_only["data"][0]["id"], global_id);

        let (st, cert_only, _) = call_raw(
            s.clone(),
            "GET",
            &format!("{RULES_ADMIN}?scope_app_id=certifications"),
            vec![],
            &auth,
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{cert_only}");
        assert_eq!(cert_only["data"].as_array().unwrap().len(), 1);
        assert_eq!(cert_only["data"][0]["id"], app_rule_id);

        // PATCH rule value, is_enabled, description
        let (st, patched, _) = call_raw(
            s.clone(),
            "PATCH",
            &format!("{RULES_ADMIN}/{global_id}"),
            serde_json::to_vec(&json!({
                "rule_value": "false",
                "is_enabled": false,
                "description": null
            }))
            .unwrap(),
            &auth,
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{patched}");
        assert_eq!(patched["message"]["code"], "platform_rule_updated");
        assert_eq!(patched["data"]["rule_value"], "false");
        assert_eq!(patched["data"]["is_enabled"], false);
        assert!(patched["data"]["description"].is_null());

        // PATCH invalid value for existing boolean type -> 400
        let (st, bad_patch, _) = call_raw(
            s.clone(),
            "PATCH",
            &format!("{RULES_ADMIN}/{global_id}"),
            serde_json::to_vec(&json!({"rule_value": "123"})).unwrap(),
            &auth,
        )
        .await;
        assert_eq!(st, StatusCode::BAD_REQUEST, "{bad_patch}");

        // Bulk import JSON dry_run=true (valid update + valid new + invalid row)
        let import_json = serde_json::to_vec(&json!([
            {
                "scope_app_id": null,
                "rule_key": "maintenance_mode",
                "rule_value": "true",
                "value_type": "boolean",
                "is_enabled": true
            },
            {
                "scope_app_id": "annotations",
                "rule_key": "max_upload_mb",
                "rule_value": "25",
                "value_type": "integer",
                "description": "Upload ceiling"
            },
            {
                "scope_app_id": "annotations",
                "rule_key": "bad_decimal",
                "rule_value": "abc",
                "value_type": "decimal"
            }
        ]))
        .unwrap();

        let (st, dry, _) = call_raw(
            s.clone(),
            "POST",
            &format!("{RULES_IMPORT}?dry_run=true"),
            import_json.clone(),
            &[auth[0], auth[1], ("content-type", "application/json")],
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{dry}");
        assert_eq!(dry["message"]["code"], "platform_rules_import_preview");
        assert_eq!(dry["data"]["dry_run"], true);
        assert_eq!(dry["data"]["total_rows"], 3);
        assert_eq!(dry["data"]["valid_count"], 2);
        assert_eq!(dry["data"]["invalid_count"], 1);
        assert_eq!(dry["data"]["imported_count"], 0);
        assert_eq!(dry["data"]["errors"][0]["row"], 3);
        assert_eq!(dry["data"]["errors"][0]["field"], "rule_value");

        // Verify dry_run did NOT modify global rule or insert new rule
        let (st, check_rules, _) = call_raw(s.clone(), "GET", RULES_ADMIN, vec![], &auth).await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(check_rules["data"].as_array().unwrap().len(), 2);

        // Bulk import JSON commit (dry_run=false) upserts existing global rule and inserts new app rule
        let (st, commit, _) = call_raw(
            s.clone(),
            "POST",
            &format!("{RULES_IMPORT}?dry_run=false"),
            import_json,
            &[auth[0], auth[1], ("content-type", "application/json")],
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{commit}");
        assert_eq!(commit["message"]["code"], "platform_rules_import_completed");
        assert_eq!(commit["data"]["imported_count"], 2);

        // Bulk import CSV via multipart upload
        let boundary = "asodya-rules-boundary";
        let csv_rules = "scope_app_id,rule_key,rule_value,value_type,description,is_enabled\n,pricing_multiplier,1.25,decimal,\"Global factor, decimal\",true\ncertifications,banner_text,Welcome,string,Banner,false\nunknown_app,x,1,integer,Bad app,true\n";
        let (st, mp_dry, _) = call_raw(
            s.clone(),
            "POST",
            &format!("{RULES_IMPORT}?dry_run=true"),
            multipart_body(boundary, "rules.csv", "text/csv", csv_rules),
            &[
                auth[0],
                auth[1],
                (
                    "content-type",
                    &format!("multipart/form-data; boundary={boundary}"),
                ),
            ],
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{mp_dry}");
        assert_eq!(mp_dry["data"]["valid_count"], 2);
        assert_eq!(mp_dry["data"]["invalid_count"], 1);
        assert_eq!(mp_dry["data"]["imported_count"], 0);

        let (st, mp_commit, _) = call_raw(
            s.clone(),
            "POST",
            RULES_IMPORT,
            multipart_body(boundary, "rules.csv", "text/csv", csv_rules),
            &[
                auth[0],
                auth[1],
                (
                    "content-type",
                    &format!("multipart/form-data; boundary={boundary}"),
                ),
            ],
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{mp_commit}");
        assert_eq!(mp_commit["data"]["imported_count"], 2);

        // DELETE rule -> 200, second delete -> 404
        let (st, del, _) = call_raw(
            s.clone(),
            "DELETE",
            &format!("{RULES_ADMIN}/{app_rule_id}"),
            vec![],
            &auth,
        )
        .await;
        assert_eq!(st, StatusCode::OK, "{del}");
        assert_eq!(del["message"]["code"], "platform_rule_deleted");
        assert_eq!(del["data"], json!({"id": app_rule_id, "deleted": true}));

        let (st, del_again, _) = call_raw(
            s.clone(),
            "DELETE",
            &format!("{RULES_ADMIN}/{app_rule_id}"),
            vec![],
            &auth,
        )
        .await;
        assert_eq!(st, StatusCode::NOT_FOUND, "{del_again}");
        assert_eq!(del_again["message"]["code"], "platform_rule_not_found");

        // Verify ON DELETE CASCADE for scope_app_id and ON DELETE SET NULL for updated_by_uuid_id
        sqlx::query("DELETE FROM defaultdb_app WHERE id='annotations'")
            .execute(pool)
            .await
            .unwrap();
        let ann_remaining: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM platform_rules WHERE scope_app_id='annotations'",
        )
        .fetch_one(pool)
        .await
        .unwrap();
        assert_eq!(ann_remaining, 0);

        sqlx::query("DELETE FROM defaultdb_user WHERE uuid_id='admin-uuid-1'")
            .execute(pool)
            .await
            .unwrap();
        let updated_by: Option<String> =
            sqlx::query_scalar("SELECT updated_by_uuid_id FROM platform_rules WHERE id=$1")
                .bind(&global_id)
                .fetch_one(pool)
                .await
                .unwrap();
        assert!(updated_by.is_none());
    }

    #[tokio::test]
    async fn platform_rules_missing_schema_returns_503_without_creating_table() {
        let s = state().await;
        s.cache
            .set(
                "exchange_auth_app:sid-admin",
                json!({"user_uuid_id":"admin-uuid-1","access_level":1,"csrf_token":"csrf-admin"}),
                120,
                false,
            )
            .await
            .unwrap();
        let (st, body, _) = call_raw(s.clone(), "GET", RULES_ADMIN, vec![], &admin_session()).await;
        assert_eq!(st, StatusCode::SERVICE_UNAVAILABLE, "{body}");
        assert_eq!(
            body["message"]["code"],
            "platform_rules_service_unavailable"
        );
        let dal::database::Database::Sqlite(pool) = &s.db else {
            unreachable!()
        };
        let count: i64 =
            sqlx::query_scalar("SELECT count(*) FROM sqlite_master WHERE name='platform_rules'")
                .fetch_one(pool)
                .await
                .unwrap();
        assert_eq!(count, 0);
    }

    #[test]
    fn openapi_documents_all_admin_waitlist_users_and_rules_endpoints() {
        let spec: Value =
            serde_json::from_str(include_str!("presentation/assets/openapi.json")).unwrap();
        for (path, method) in [
            ("/apps/api/v1/admin/waitlist", "post"),
            ("/apps/api/v1/admin/waitlist/{entry_id}", "delete"),
            ("/apps/api/v1/admin/waitlist/import", "post"),
            ("/apps/api/v1/admin/users/{uuid_id}", "patch"),
            ("/apps/api/v1/admin/rules", "get"),
            ("/apps/api/v1/admin/rules", "post"),
            ("/apps/api/v1/admin/rules/{rule_id}", "patch"),
            ("/apps/api/v1/admin/rules/{rule_id}", "delete"),
            ("/apps/api/v1/admin/rules/import", "post"),
        ] {
            let op = &spec["paths"][path][method];
            assert!(op.is_object(), "missing openapi {method} {path}");
            assert_eq!(
                op["x-access-level"], "administrator",
                "{method} {path} must require administrator access"
            );
            assert_eq!(
                op["security"],
                json!([{"SessionCookie": []}, {"AdminKey": []}]),
                "{method} {path} security"
            );
        }
    }
}

#[tokio::test]
async fn domain_landing_cache_routes_are_public_and_forward_cache_headers() {
    use axum::{Router, extract::Request as Incoming, response::IntoResponse, routing::any};

    let upstream = Router::new().fallback(any(|req: Incoming| async move {
        let path = req.uri().path().to_owned();
        let etag = format!(
            "\"etag-{}\"",
            path.trim_start_matches('/').replace('/', "-")
        );
        let cache_control = "public, max-age=300, stale-while-revalidate=900";
        if req
            .headers()
            .get("if-none-match")
            .and_then(|v| v.to_str().ok())
            == Some(etag.as_str())
        {
            return axum::response::Response::builder()
                .status(StatusCode::NOT_MODIFIED)
                .header("cache-control", cache_control)
                .header("etag", &etag)
                .body(Body::empty())
                .unwrap();
        }
        let x_uuid = req
            .headers()
            .get("x-uuid")
            .and_then(|v| v.to_str().ok())
            .map(str::to_owned);
        (
            StatusCode::OK,
            [("cache-control", cache_control.to_owned()), ("etag", etag)],
            axum::Json(json!({
                "message": { "code": "ok", "text": "Upstream served." },
                "data": { "path": path, "x_uuid": x_uuid }
            })),
        )
            .into_response()
    }));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let server = tokio::spawn(async move { axum::serve(listener, upstream).await.unwrap() });

    let mut s = state().await;
    Arc::make_mut(&mut s.settings.values)
        .insert("DOMAIN_UPSTREAM".into(), format!("http://{addr}"));

    for suffix in [
        "/landing",
        "/landing/catalog-snapshot",
        "/landing/commits-over-time",
        "/version",
    ] {
        assert!(
            s.settings
                .matches("PUBLIC_PROXY_ROUTES", "domain", "GET", suffix),
            "domain GET {suffix} must match PUBLIC_PROXY_ROUTES"
        );
        for method in ["POST", "PUT", "PATCH", "DELETE"] {
            assert!(
                !s.settings
                    .matches("PUBLIC_PROXY_ROUTES", "domain", method, suffix),
                "domain {method} {suffix} must not be public"
            );
        }
    }

    for (gateway_path, expected_upstream, expected_etag) in [
        ("/apps/domain/v1/landing", "/landing", "\"etag-landing\""),
        (
            "/apps/domain/v1/landing/catalog-snapshot",
            "/landing/catalog-snapshot",
            "\"etag-landing-catalog-snapshot\"",
        ),
        (
            "/apps/domain/v1/landing/commits-over-time",
            "/landing/commits-over-time",
            "\"etag-landing-commits-over-time\"",
        ),
    ] {
        let mut req = Request::builder()
            .method("GET")
            .uri(gateway_path)
            .header("x-uuid", "forged-user-uuid")
            .body(Body::empty())
            .unwrap();
        req.extensions_mut().insert(ConnectInfo(
            "127.0.0.1:5000".parse::<std::net::SocketAddr>().unwrap(),
        ));
        let res = presentation::router(s.clone()).oneshot(req).await.unwrap();
        assert_eq!(
            res.status(),
            StatusCode::OK,
            "anonymous GET {gateway_path} must be allowed (not 403)"
        );
        assert_eq!(
            res.headers()
                .get("cache-control")
                .and_then(|v| v.to_str().ok()),
            Some("public, max-age=300, stale-while-revalidate=900")
        );
        assert_eq!(
            res.headers().get("etag").and_then(|v| v.to_str().ok()),
            Some(expected_etag)
        );
        let bytes = axum::body::to_bytes(res.into_body(), 1024 * 1024)
            .await
            .unwrap();
        let body: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(body["data"]["path"], expected_upstream);
        assert!(body["data"]["x_uuid"].is_null());

        let mut cond_req = Request::builder()
            .method("GET")
            .uri(gateway_path)
            .header("if-none-match", expected_etag)
            .body(Body::empty())
            .unwrap();
        cond_req.extensions_mut().insert(ConnectInfo(
            "127.0.0.1:5000".parse::<std::net::SocketAddr>().unwrap(),
        ));
        let cond_res = presentation::router(s.clone())
            .oneshot(cond_req)
            .await
            .unwrap();
        assert_eq!(cond_res.status(), StatusCode::NOT_MODIFIED);
        assert_eq!(
            cond_res.headers().get("etag").and_then(|v| v.to_str().ok()),
            Some(expected_etag)
        );

        let (post_status, _) = call(s.clone(), "POST", gateway_path, json!({}), &[]).await;
        assert_eq!(
            post_status,
            StatusCode::FORBIDDEN,
            "anonymous POST {gateway_path} must remain rejected"
        );
    }

    server.abort();
}

#[test]
fn domain_and_annotations_openapi_contracts_match_rule_28_and_rule_29() {
    let spec: Value =
        serde_json::from_str(include_str!("presentation/assets/openapi.json")).unwrap();
    let paths = spec["paths"].as_object().unwrap();
    let schemas = spec["components"]["schemas"].as_object().unwrap();

    for (path, expected_code, expected_data_schema) in [
        (
            "/apps/domain/v1/landing",
            "landing_retrieved",
            "#/components/schemas/DomainLandingData",
        ),
        (
            "/apps/domain/v1/landing/catalog-snapshot",
            "catalog_snapshot_retrieved",
            "#/components/schemas/DomainCatalogSnapshotData",
        ),
        (
            "/apps/domain/v1/landing/commits-over-time",
            "commits_over_time_retrieved",
            "#/components/schemas/DomainCommitsOverTimeData",
        ),
    ] {
        let op = &paths[path]["get"];
        assert!(op.is_object(), "missing GET {path}");
        assert_eq!(op["x-access-level"], "public");
        assert_eq!(op["security"], json!([]));
        assert!(
            op["parameters"]
                .as_array()
                .unwrap()
                .iter()
                .any(|p| p["name"] == "If-None-Match" && p["in"] == "header"),
            "{path} must document If-None-Match header"
        );
        let ok = &op["responses"]["200"];
        assert!(ok["headers"]["Cache-Control"].is_object());
        assert!(ok["headers"]["ETag"].is_object());
        let schema = &ok["content"]["application/json"]["schema"];
        assert!(
            schema.get("$ref").is_none(),
            "{path} must not use legacy MyResponse ref"
        );
        assert_eq!(schema["required"], json!(["message", "data"]));
        assert_eq!(
            schema["properties"]["message"]["properties"]["code"]["const"],
            expected_code
        );
        assert_eq!(schema["properties"]["data"]["$ref"], expected_data_schema);
        assert!(op["responses"]["304"]["headers"]["Cache-Control"].is_object());
        assert!(op["responses"]["304"]["headers"]["ETag"].is_object());
    }

    for (path, expected_app_id, expected_schema_name) in [
        ("/apps/domain/v1/version", "domain", "DomainVersionData"),
        (
            "/apps/annotations/v1/version",
            "annotations",
            "AnnotationsVersionData",
        ),
    ] {
        let op = &paths[path]["get"];
        assert!(op.is_object(), "missing GET {path}");
        assert_eq!(op["x-access-level"], "public");
        assert_eq!(op["security"], json!([]));
        let schema = &op["responses"]["200"]["content"]["application/json"]["schema"];
        assert_eq!(schema["required"], json!(["message", "data"]));
        assert_eq!(
            schema["properties"]["message"]["properties"]["code"]["const"],
            "version_retrieved"
        );
        assert_eq!(
            schema["properties"]["data"]["$ref"],
            format!("#/components/schemas/{expected_schema_name}")
        );
        assert_eq!(
            schemas[expected_schema_name]["properties"]["app_id"]["const"],
            expected_app_id
        );
    }

    let extract = &paths["/apps/annotations/v1/tasks/ai-extract"]["post"];
    assert!(extract["responses"]["201"].is_object());
    assert!(
        extract["responses"].get("200").is_none(),
        "POST /apps/annotations/v1/tasks/ai-extract must document 201, not 200"
    );

    for (path, method, status, expected_code, expected_data_ref) in [
        (
            "/apps/annotations/v1/tasks/ai-extract",
            "post",
            "201",
            "draft_created",
            "#/components/schemas/AnnotationsTaskDraftSingleData",
        ),
        (
            "/apps/annotations/v1/tasks/drafts",
            "get",
            "200",
            "drafts_listed",
            "#/components/schemas/AnnotationsTaskDraftListData",
        ),
        (
            "/apps/annotations/v1/tasks/drafts/{draft_id}",
            "get",
            "200",
            "draft_retrieved",
            "#/components/schemas/AnnotationsTaskDraftSingleData",
        ),
        (
            "/apps/annotations/v1/tasks/drafts/{draft_id}",
            "patch",
            "200",
            "draft_updated",
            "#/components/schemas/AnnotationsTaskDraftSingleData",
        ),
        (
            "/apps/annotations/v1/tasks/drafts/{draft_id}/apply",
            "post",
            "200",
            "draft_applied",
            "#/components/schemas/AnnotationsTaskDraftApplyData",
        ),
        (
            "/apps/annotations/v1/tasks/drafts/{draft_id}/discard",
            "post",
            "200",
            "draft_discarded",
            "#/components/schemas/AnnotationsTaskDraftSingleData",
        ),
    ] {
        let op = &paths[path][method];
        let schema = &op["responses"][status]["content"]["application/json"]["schema"];
        assert_eq!(
            schema["required"],
            json!(["message", "data"]),
            "{method} {path} must use Rule 28 Option 2 envelope"
        );
        assert_eq!(
            schema["properties"]["message"]["properties"]["code"]["const"],
            expected_code
        );
        assert_eq!(schema["properties"]["data"]["$ref"], expected_data_ref);
    }

    for schema_name in [
        "AnnotationsErrorEnvelope",
        "AnnotationsOption2Message",
        "AnnotationsTaskAiExtractRequest",
        "AnnotationsTaskDraftApplyData",
        "AnnotationsTaskDraftApplyRequest",
        "AnnotationsTaskDraftDetail",
        "AnnotationsTaskDraftItem",
        "AnnotationsTaskDraftListData",
        "AnnotationsTaskDraftSingleData",
        "AnnotationsTaskDraftSummary",
        "AnnotationsTaskDraftUpdateRequest",
        "AnnotationsVersionData",
        "DomainAvailabilityMetric",
        "DomainCatalogSnapshotData",
        "DomainCommitsOverTimeData",
        "DomainLandingData",
        "DomainMonthlyActivity",
        "DomainOption2Message",
        "DomainProjectsByStatus",
        "DomainSnapshotRow",
        "DomainVersionData",
    ] {
        assert!(
            schemas.contains_key(schema_name),
            "missing OpenAPI component schema {schema_name}"
        );
    }
}

#[tokio::test]
async fn public_openapi_and_assets_sanitize_internal_details() {
    fn collect_prose_strings(value: &Value, parent_key: &str, out: &mut Vec<String>) {
        match value {
            Value::Object(map) => {
                for (k, v) in map {
                    collect_prose_strings(v, k, out);
                }
            }
            Value::Array(items) => {
                for item in items {
                    collect_prose_strings(item, parent_key, out);
                }
            }
            Value::String(s) => {
                if !parent_key.is_empty() && parent_key != "required" {
                    out.push(s.clone());
                }
            }
            _ => {}
        }
    }

    let banned_env_and_proxy = [
        "exchange_allowed_apps",
        "app_exchange_origins",
        "native_app_platforms",
        "native_handoff_enabled",
        "profile_fsm_app_key",
        "support_fsm_app_key",
        "reports_service_api_key",
        "reports_api_keys",
        "redis_namespace",
        "handoff_valid_seconds",
        "handoff_record_ttl_seconds",
        "fernet_key_secret",
        "cf-connecting-ip",
        "cf-ipcity",
        "cf-ipcountry",
        "loopback tunnel",
        "ipv4 /24",
        "ipv6 /64",
        "hippocampus",
        "rule 28",
        "option 2 json envelope",
        "access_level == 1",
        "access_level!=1",
        "(access_level 1)",
    ];
    let banned_vendors = [
        "supabase",
        "postgresql",
        "postgres",
        "redis",
        "couchdb",
        "hippocampus",
    ];
    let banned_lan = [
        "192.168.",
        "100.93.",
        "172.20.",
        "172.17.",
        concat!("/home/", "main-server"),
    ];
    let fsm_re = regex::Regex::new(r"(?i)\bfsm\b").unwrap();

    let openapi_raw = include_str!("presentation/assets/openapi.json");
    let descriptions_raw = include_str!("presentation/assets/descriptions.json");
    let contracts_raw = include_str!("presentation/assets/gateway_contracts.json");
    let defaults_raw = include_str!("core/defaults.json");

    let s = state().await;
    let (status, live_spec) = call(s, "GET", "/openapi.json", json!({}), &[]).await;
    assert_eq!(status, 200);
    let live_raw = serde_json::to_string(&live_spec).unwrap();

    for (label, raw) in [
        ("openapi.json", openapi_raw),
        ("descriptions.json", descriptions_raw),
        ("gateway_contracts.json", contracts_raw),
        ("defaults.json", defaults_raw),
        ("GET /openapi.json", live_raw.as_str()),
    ] {
        let lower = raw.to_lowercase();
        for pat in banned_lan {
            assert!(
                !lower.contains(pat),
                "{label} must not contain private LAN/path literal '{pat}'"
            );
        }
    }

    for (label, raw) in [
        ("openapi.json", openapi_raw),
        ("descriptions.json", descriptions_raw),
        ("gateway_contracts.json", contracts_raw),
        ("GET /openapi.json", live_raw.as_str()),
    ] {
        let lower = raw.to_lowercase();
        for pat in banned_env_and_proxy {
            assert!(
                !lower.contains(pat),
                "{label} must not expose internal token '{pat}'"
            );
        }

        let parsed: Value = serde_json::from_str(raw).unwrap();
        let mut strings = Vec::new();
        collect_prose_strings(&parsed, "", &mut strings);
        for text in strings {
            let text_lower = text.to_lowercase();
            for vendor in banned_vendors {
                assert!(
                    !text_lower.contains(vendor),
                    "{label} prose must not expose vendor '{vendor}': {text}"
                );
            }
            assert!(
                !fsm_re.is_match(&text),
                "{label} prose must not expose 'FSM': {text}"
            );
        }
    }
}

#[tokio::test]
async fn support_ticket_pg_column_type_and_end_to_end_lifecycle() {
    // Verify PG SQL cast resolver uses uuid for defaultdb_support_ticket.id
    // and integer for defaultdb_user.id even before schema metadata loads.
    let empty = json!({});
    assert_eq!(
        dal::local::database::resolve_pg_column_type(&empty, "defaultdb_support_ticket", "id")
            .unwrap(),
        "uuid"
    );
    assert_eq!(
        dal::local::database::resolve_pg_column_type(&empty, "defaultdb_user", "id").unwrap(),
        "integer"
    );
    assert_eq!(
        dal::local::database::resolve_pg_column_type(&empty, "defaultdb_support_ticket", "status")
            .unwrap(),
        "text"
    );
    let pg_cols = json!({"id": "uuid", "status": "character varying"});
    assert_eq!(
        dal::local::database::resolve_pg_column_type(&pg_cols, "defaultdb_support_ticket", "id")
            .unwrap(),
        "uuid"
    );
    assert_eq!(
        dal::local::database::resolve_pg_column_type(
            &pg_cols,
            "defaultdb_support_ticket",
            "status"
        )
        .unwrap(),
        "character varying"
    );
    assert!(
        dal::local::database::resolve_pg_column_type(
            &json!({"id": "uuid; DROP TABLE users"}),
            "defaultdb_support_ticket",
            "id"
        )
        .is_err()
    );

    // End-to-end support ticket lifecycle across owner + admin operations.
    let s = state().await;
    seed_support_apps_and_sessions(&s).await;

    let owner_headers = [
        ("content-type", "application/json"),
        ("cookie", "sid=owner-sid; csrf=csrf-owner"),
        ("x-csrf-token", "csrf-owner"),
    ];
    let admin_headers = [
        ("content-type", "application/json"),
        ("cookie", "sid=admin-sid; csrf=csrf-admin"),
        ("x-csrf-token", "csrf-admin"),
    ];

    // Malformed ticket ID cleanly returns 404 instead of a 400 SQL cast error.
    let (st, _) = call(
        s.clone(),
        "GET",
        "/apps/support/v1/tickets/not-a-uuid",
        json!({}),
        &owner_headers,
    )
    .await;
    assert_eq!(st, StatusCode::NOT_FOUND);

    // 1. Create ticket
    let (st, created) = call(
        s.clone(),
        "POST",
        "/apps/support/v1/tickets",
        json!({"source_app": "reports", "subject": "UUID lifecycle", "body": "Initial report"}),
        &owner_headers,
    )
    .await;
    assert_eq!(st, StatusCode::CREATED);
    let ticket_id = created["data"]["id"].as_str().unwrap().to_owned();
    assert!(uuid::Uuid::parse_str(&ticket_id).is_ok());

    // 2. Get ticket
    let (st, fetched) = call(
        s.clone(),
        "GET",
        &format!("/apps/support/v1/tickets/{ticket_id}"),
        json!({}),
        &owner_headers,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(fetched["data"]["id"], ticket_id);

    // 3. Post message
    let (st, _) = call(
        s.clone(),
        "POST",
        &format!("/apps/support/v1/tickets/{ticket_id}/messages"),
        json!({"body": "Follow up details"}),
        &owner_headers,
    )
    .await;
    assert_eq!(st, StatusCode::CREATED);

    // 4. Patch status
    let (st, status_res) = call(
        s.clone(),
        "PATCH",
        &format!("/apps/support/v1/tickets/{ticket_id}/status"),
        json!({"status": "pending"}),
        &admin_headers,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(status_res["data"]["status"], "pending");

    // 5. Patch metadata
    let (st, meta_res) = call(
        s.clone(),
        "PATCH",
        &format!("/apps/support/v1/tickets/{ticket_id}"),
        json!({"priority": "high"}),
        &admin_headers,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(meta_res["data"]["priority"], "high");

    // 6. Post internal note
    let (st, note_res) = call(
        s.clone(),
        "POST",
        &format!("/apps/support/v1/tickets/{ticket_id}/internal-notes"),
        json!({"body": "Investigating UUID cast"}),
        &admin_headers,
    )
    .await;
    assert_eq!(st, StatusCode::CREATED);
    assert_eq!(note_res["data"]["body"], "Investigating UUID cast");

    // 7. Mark read
    let (st, _) = call(
        s.clone(),
        "PATCH",
        &format!("/apps/support/v1/tickets/{ticket_id}/read"),
        json!({}),
        &owner_headers,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
}

#[tokio::test]
async fn support_catalog_aliases_list_subjects_empty_upload_and_cors_expose_headers() {
    let s = state().await;
    seed_support_apps_and_sessions(&s).await;
    // Sync full central catalog (same call performed on startup).
    s.db.sync_log_apps(&crate::core::settings::catalog_apps())
        .await
        .unwrap();

    let owner_headers = [
        ("origin", "https://supports.asodya.com"),
        ("content-type", "application/json"),
        ("cookie", "sid=owner-sid; csrf=csrf-owner"),
        ("x-csrf-token", "csrf-owner"),
    ];

    // 1. Every ecosystem source_app (including supports, tasks, parallax, profile, admin, auth_apps,
    //    oryzelo, oryzaelo, autodroid, plus "support" alias) must succeed with 201.
    for (input_app, expected_app) in [
        ("supports", "supports"),
        ("support", "supports"),
        ("tasks", "tasks"),
        ("annotations", "annotations"),
        ("certifications", "certifications"),
        ("cortex", "cortex"),
        ("reports", "reports"),
        ("parallax", "parallax"),
        ("oryzelo", "oryzelo"),
        ("oryzaelo", "oryzaelo"),
        ("domain", "domain"),
        ("asodya", "domain"),
        ("profile", "profile"),
        ("admin", "admin"),
        ("auth_apps", "auth_apps"),
        ("autodroid", "autodroid"),
    ] {
        let (st, created) = call(
            s.clone(),
            "POST",
            "/apps/support/v1/tickets",
            json!({
                "source_app": input_app,
                "subject": format!("Subject for {input_app}"),
                "body": format!("Testing source app {input_app}"),
                "category": "bug",
                "priority": "normal"
            }),
            &owner_headers,
        )
        .await;
        assert_eq!(
            st,
            StatusCode::CREATED,
            "source_app={input_app} failed: {created}"
        );
        assert_eq!(created["data"]["source_app"], expected_app);
    }

    // 2. GET /apps/support/v1/tickets enriches list entries with subject and exposes
    //    Retry-After in CORS headers.
    let (st, hdrs, listed) = call_with_headers(
        s.clone(),
        "GET",
        "/apps/support/v1/tickets?source_app=support&limit=50&offset=0",
        json!({}),
        &[
            ("origin", "https://supports.asodya.com"),
            ("cookie", "sid=owner-sid; csrf=csrf-owner"),
        ],
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let exposed_values: Vec<&str> = hdrs
        .get_all("access-control-expose-headers")
        .iter()
        .filter_map(|v| v.to_str().ok())
        .collect();
    assert_eq!(
        exposed_values.len(),
        1,
        "Expected single merged Access-Control-Expose-Headers header, got: {exposed_values:?}"
    );
    assert!(
        exposed_values[0].contains("Retry-After"),
        "Missing Retry-After in Access-Control-Expose-Headers: {}",
        exposed_values[0]
    );
    let rows = listed["data"].as_array().unwrap();
    assert_eq!(rows.len(), 2);
    assert!(rows.iter().all(|row| row["subject"].as_str().is_some()));

    // 2b. Verify add_cors merges upstream expose-headers into a single header (no duplicates).
    let mut mock_res = axum::http::Response::builder()
        .status(StatusCode::OK)
        .header(
            "access-control-expose-headers",
            "Content-Disposition, Content-Length, ETag",
        )
        .body(Body::empty())
        .unwrap();
    let mut mock_req_headers = axum::http::HeaderMap::new();
    mock_req_headers.insert("origin", "https://supports.asodya.com".parse().unwrap());
    presentation::add_cors_for_test(&mut mock_res, &mock_req_headers, true);
    let merged_exposed: Vec<&str> = mock_res
        .headers()
        .get_all("access-control-expose-headers")
        .iter()
        .filter_map(|v| v.to_str().ok())
        .collect();
    assert_eq!(merged_exposed.len(), 1);
    assert_eq!(
        merged_exposed[0],
        "Content-Disposition, Content-Length, ETag, Retry-After"
    );

    // 3. Empty 0-byte attachment upload is rejected cleanly with 422 empty_attachment.
    let boundary = "----TestEmptyBoundary";
    let multipart_body = format!(
        "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"empty.txt\"\r\nContent-Type: text/plain\r\n\r\n\r\n--{boundary}--\r\n"
    );
    let mut req = Request::builder()
        .method("POST")
        .uri("/apps/support/v1/attachments")
        .header("origin", "https://supports.asodya.com")
        .header(
            "content-type",
            format!("multipart/form-data; boundary={boundary}"),
        )
        .header("cookie", "sid=owner-sid; csrf=csrf-owner")
        .header("x-csrf-token", "csrf-owner")
        .body(Body::from(multipart_body))
        .unwrap();
    req.extensions_mut().insert(ConnectInfo(
        "127.0.0.1:5000".parse::<std::net::SocketAddr>().unwrap(),
    ));
    let res = presentation::router(s.clone()).oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let body_bytes = to_bytes(res.into_body(), 1024 * 1024).await.unwrap();
    let payload: Value = serde_json::from_slice(&body_bytes).unwrap();
    assert_eq!(payload["message"]["code"], "empty_attachment");
}
