use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use std::sync::{Arc, Mutex, RwLock};
use taraba_server::{backend::MockBackend, load_catalogs, open_db, router, AppState, Config};
use tower::ServiceExt;

type Ctx = (
    axum::Router,
    Arc<MockBackend>,
    std::path::PathBuf,
    Arc<AppState>,
);

fn app(slots: u32) -> Ctx {
    taraba_server::updater::SETTLE_SECS.store(0, std::sync::atomic::Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("taraba-test-{}", rand_id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mock = Arc::new(MockBackend::default());
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let cat = std::path::PathBuf::from(format!("{root}/catalog"));
    let fixtures = std::path::PathBuf::from(format!("{root}/fixtures"));
    let st = Arc::new(AppState {
        db: Mutex::new(open_db(":memory:")),
        backend: mock.clone(),
        catalog: RwLock::new(load_catalogs(&[cat.clone(), fixtures.clone()])),
        catalog_dirs: vec![cat, fixtures],
        cfg: Config {
            data_dir: dir.clone(),
            web_dir: dir.clone(),
            base_domain: "example.org".into(),
            slots_per_user: slots,
            open_registration: false,
            public_ip: None,
            acme_email: None,
            tls_cert: None,
            tls_key: None,
        },
    });
    (router(st.clone()), mock, dir, st)
}
fn rand_id() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos() as u64
}

async fn call(
    a: &axum::Router,
    m: &str,
    uri: &str,
    tok: Option<&str>,
    body: Value,
) -> (StatusCode, Value) {
    let mut r = Request::builder()
        .method(m)
        .uri(uri)
        .header("content-type", "application/json");
    if let Some(t) = tok {
        r = r.header("authorization", format!("Bearer {t}"));
    }
    let resp = a
        .clone()
        .oneshot(r.body(Body::from(body.to_string())).unwrap())
        .await
        .unwrap();
    let st = resp.status();
    let b = resp.into_body().collect().await.unwrap().to_bytes();
    (st, serde_json::from_slice(&b).unwrap_or(Value::Null))
}

async fn call_h(
    a: &axum::Router,
    m: &str,
    uri: &str,
    tok: &str,
    key: &str,
    body: Value,
) -> (StatusCode, Value) {
    let r = Request::builder()
        .method(m)
        .uri(uri)
        .header("content-type", "application/json")
        .header("authorization", format!("Bearer {tok}"))
        .header("idempotency-key", key);
    let resp = a
        .clone()
        .oneshot(r.body(Body::from(body.to_string())).unwrap())
        .await
        .unwrap();
    let st = resp.status();
    let b = resp.into_body().collect().await.unwrap().to_bytes();
    (st, serde_json::from_slice(&b).unwrap_or(Value::Null))
}

async fn login(a: &axum::Router) -> String {
    let (s, _) = call(
        a,
        "POST",
        "/api/auth/register",
        None,
        json!({"name":"alexio","password":"correct-horse-1"}),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let (s, v) = call(
        a,
        "POST",
        "/api/auth/login",
        None,
        json!({"name":"alexio","password":"correct-horse-1"}),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    v["token"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn auth_required_and_registration_closed() {
    let (a, _, _, _) = app(5);
    assert_eq!(
        call(&a, "GET", "/api/catalog", None, json!(null)).await.0,
        StatusCode::UNAUTHORIZED
    );
    let _ = login(&a).await;
    let (s, _) = call(
        &a,
        "POST",
        "/api/auth/register",
        None,
        json!({"name":"eve","password":"correct-horse-2"}),
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let (s, _) = call(
        &a,
        "POST",
        "/api/auth/login",
        None,
        json!({"name":"alexio","password":"wrong-wrong-1"}),
    )
    .await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn lifecycle_slots_boost() {
    let (a, mock, _, _) = app(4);
    let t = login(&a).await;
    let (s, cat) = call(&a, "GET", "/api/catalog", Some(&t), json!(null)).await;
    assert_eq!(s, StatusCode::OK);
    assert!(cat.as_array().unwrap().len() >= 20);

    let (s, v) = call(
        &a,
        "POST",
        "/api/instances",
        Some(&t),
        json!({"app":"nextcloud"}),
    )
    .await; // 2 slots
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["url"], "https://nextcloud.alexio.example.org");
    let local = v["local_url"].as_str().unwrap();
    assert!(local.starts_with("http://127.0.0.1:2000"), "{local}");
    let id = v["id"].as_i64().unwrap();

    // demo-ml needs 3 slots, only 2 free
    let (s, _) = call(
        &a,
        "POST",
        "/api/instances",
        Some(&t),
        json!({"app":"demo-ml"}),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    // duplicate
    let (s, _) = call(
        &a,
        "POST",
        "/api/instances",
        Some(&t),
        json!({"app":"nextcloud"}),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);

    let (_, sys) = call(&a, "GET", "/api/system", Some(&t), json!(null)).await;
    assert_eq!(sys["slots_used"], 2);

    let (s, _) = call(
        &a,
        "POST",
        &format!("/api/instances/{id}/boost"),
        Some(&t),
        json!({"boost":2}),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let (_, sys) = call(&a, "GET", "/api/system", Some(&t), json!(null)).await;
    assert_eq!(sys["slots_used"], 4);
    let (s, _) = call(
        &a,
        "POST",
        &format!("/api/instances/{id}/boost"),
        Some(&t),
        json!({"boost":3}),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);

    let (s, v) = call(
        &a,
        "POST",
        &format!("/api/instances/{id}/stop"),
        Some(&t),
        json!(null),
    )
    .await;
    assert_eq!((s, v["status"].as_str()), (StatusCode::OK, Some("stopped")));
    let (s, _) = call(
        &a,
        "DELETE",
        &format!("/api/instances/{id}"),
        Some(&t),
        json!(null),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let calls = mock.calls.lock().unwrap().clone();
    assert!(calls.iter().any(|c| c == "stop nextcloud-alexio"));
    assert!(calls.iter().any(|c| c == "remove nextcloud-alexio"));
}

#[tokio::test]
async fn files_block_traversal_and_nginx() {
    let (a, _, dir, _) = app(5);
    let t = login(&a).await;
    let (_, v) = call(
        &a,
        "POST",
        "/api/instances",
        Some(&t),
        json!({"app":"vaultwarden"}),
    )
    .await;
    let id = v["id"].as_i64().unwrap();
    std::fs::write(
        dir.join("instances/vaultwarden-alexio/vol0/hello.txt"),
        "hi",
    )
    .unwrap();
    let (s, l) = call(
        &a,
        "GET",
        &format!("/api/instances/{id}/files?path=vol0"),
        Some(&t),
        json!(null),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(l[0]["name"], "hello.txt");
    let (s, _) = call(
        &a,
        "GET",
        &format!("/api/instances/{id}/files?path=../../../etc"),
        Some(&t),
        json!(null),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    let resp = a
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/proxy/nginx")
                .header("authorization", format!("Bearer {t}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let b = String::from_utf8(
        resp.into_body()
            .collect()
            .await
            .unwrap()
            .to_bytes()
            .to_vec(),
    )
    .unwrap();
    assert!(
        b.contains("server_name vaultwarden.alexio.example.org;") && b.contains("127.0.0.1:20")
    );
}

/// A container owns its volume, so it can plant links there; the file manager must not follow them to the host.
#[cfg(unix)]
#[tokio::test]
async fn files_do_not_follow_symlinks_out_of_the_instance() {
    let (a, _, dir, _) = app(5);
    let t = login(&a).await;
    let (_, v) = call(
        &a,
        "POST",
        "/api/instances",
        Some(&t),
        json!({"app":"vaultwarden"}),
    )
    .await;
    let id = v["id"].as_i64().unwrap();
    let vol = dir.join("instances/vaultwarden-alexio/vol0");
    let outside = dir.join("host-secret"); // stands for /etc/shadow, another tenant's data, taraba.db …
    std::fs::create_dir_all(&outside).unwrap();
    std::fs::write(outside.join("shadow"), "root:HOST-SECRET").unwrap();
    std::os::unix::fs::symlink(outside.join("shadow"), vol.join("leak")).unwrap(); // file link
    std::os::unix::fs::symlink(&outside, vol.join("dirlink")).unwrap(); // directory link
    std::fs::write(vol.join("ok.txt"), "fine").unwrap();
    std::os::unix::fs::symlink(vol.join("ok.txt"), vol.join("inner")).unwrap(); // link that stays inside: allowed
    let get = |uri: String| {
        let a = a.clone();
        let t = t.clone();
        async move {
            let resp = a
                .oneshot(
                    Request::builder()
                        .uri(uri)
                        .header("authorization", format!("Bearer {t}"))
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            let st = resp.status();
            (
                st,
                String::from_utf8_lossy(&resp.into_body().collect().await.unwrap().to_bytes())
                    .into_owned(),
            )
        }
    };
    for path in ["vol0/leak", "vol0/dirlink/shadow"] {
        let (s, body) = get(format!("/api/instances/{id}/files/download?path={path}")).await;
        assert_eq!(s, StatusCode::BAD_REQUEST, "{path}");
        assert!(!body.contains("HOST-SECRET"), "{path}");
    }
    let (s, _) = get(format!("/api/instances/{id}/files?path=vol0/dirlink")).await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    let (s, body) = get(format!(
        "/api/instances/{id}/files/download?path=vol0/inner"
    ))
    .await;
    assert_eq!((s, body.as_str()), (StatusCode::OK, "fine"));
    // upload through the directory link, and over the file link, must not write outside
    let boundary = "XBOUND";
    let mp = |name: &str| {
        format!("--{boundary}\r\nContent-Disposition: form-data; name=\"f\"; filename=\"{name}\"\r\nContent-Type: application/octet-stream\r\n\r\nPWNED\r\n--{boundary}--\r\n")
    };
    for (path, name) in [
        ("vol0/dirlink", "planted"),
        ("vol0/dirlink/new/sub", "planted"),
        ("vol0", "leak"),
    ] {
        let r = Request::builder()
            .method("POST")
            .uri(format!("/api/instances/{id}/files?path={path}"))
            .header("authorization", format!("Bearer {t}"))
            .header(
                "content-type",
                format!("multipart/form-data; boundary={boundary}"),
            )
            .body(Body::from(mp(name)))
            .unwrap();
        assert_eq!(
            a.clone().oneshot(r).await.unwrap().status(),
            StatusCode::BAD_REQUEST,
            "{path}/{name}"
        );
    }
    assert!(!outside.join("planted").exists() && !outside.join("new").exists());
    assert_eq!(
        std::fs::read_to_string(outside.join("shadow")).unwrap(),
        "root:HOST-SECRET"
    );
}

#[tokio::test]
async fn totp_flow() {
    let (a, _, _, _) = app(5);
    let t = login(&a).await;
    let (_, v) = call(&a, "POST", "/api/auth/totp/setup", Some(&t), json!(null)).await;
    let secret = v["secret"].as_str().unwrap().to_string();
    let key = base32::decode(base32::Alphabet::Rfc4648 { padding: false }, &secret).unwrap();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let code = format!("{:06}", taraba_server::auth::hotp(&key, now / 30, 6));
    let (s, _) = call(
        &a,
        "POST",
        "/api/auth/totp/enable",
        Some(&t),
        json!({"code": code}),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let (s, _) = call(
        &a,
        "POST",
        "/api/auth/login",
        None,
        json!({"name":"alexio","password":"correct-horse-1"}),
    )
    .await;
    assert_eq!(s, StatusCode::UNAUTHORIZED); // 2FA now mandatory
    let (s, _) = call(
        &a,
        "POST",
        "/api/auth/login",
        None,
        json!({"name":"alexio","password":"correct-horse-1","totp":code}),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
}

#[tokio::test]
async fn idempotency_key_replays_instead_of_repeating() {
    let (a, mock, _, _) = app(6);
    let t = login(&a).await;
    let (s1, v1) = call_h(
        &a,
        "POST",
        "/api/instances",
        &t,
        "k-1",
        json!({"app":"vaultwarden"}),
    )
    .await;
    let (s2, v2) = call_h(
        &a,
        "POST",
        "/api/instances",
        &t,
        "k-1",
        json!({"app":"vaultwarden"}),
    )
    .await;
    assert_eq!((s1, s2), (StatusCode::OK, StatusCode::OK));
    assert_eq!(v1, v2);
    assert_eq!(
        mock.calls
            .lock()
            .unwrap()
            .iter()
            .filter(|c| c.starts_with("deploy"))
            .count(),
        1
    );
    // same body, no key: a real duplicate
    let (s3, _) = call(
        &a,
        "POST",
        "/api/instances",
        Some(&t),
        json!({"app":"vaultwarden"}),
    )
    .await;
    assert_eq!(s3, StatusCode::CONFLICT);
    // another key on the same endpoint is a new request
    let (s4, _) = call_h(
        &a,
        "POST",
        "/api/instances",
        &t,
        "k-2",
        json!({"app":"vaultwarden"}),
    )
    .await;
    assert_eq!(s4, StatusCode::CONFLICT);
}

#[tokio::test]
async fn private_network_and_shared_storage() {
    let (a, mock, dir, _) = app(6);
    let t = login(&a).await;
    let (_, v) = call(
        &a,
        "POST",
        "/api/instances",
        Some(&t),
        json!({"app":"vaultwarden"}),
    )
    .await;
    assert_eq!(v["internal"], "http://vaultwarden:80");
    assert!(mock
        .calls
        .lock()
        .unwrap()
        .iter()
        .any(|c| c == "network taraba-net-alexio"));
    assert!(dir.join("shared/alexio").is_dir());
}

#[tokio::test]
async fn variants_versions_and_rollback_math() {
    let (a, mock, _, _) = app(10);
    let t = login(&a).await;
    let (s, v) = call(
        &a,
        "POST",
        "/api/instances",
        Some(&t),
        json!({"app":"demo-ml","variant":"ml"}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let id = v["id"].as_i64().unwrap();
    let (_, sys) = call(&a, "GET", "/api/system", Some(&t), json!(null)).await;
    assert_eq!(sys["slots_used"], 4);
    assert!(mock
        .calls
        .lock()
        .unwrap()
        .iter()
        .any(|c| c.starts_with("deploy demo-ml-alexio ") && c.contains("3072")));

    let (s, v) = call(
        &a,
        "POST",
        &format!("/api/instances/{id}/version"),
        Some(&t),
        json!({"version":"1.27"}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["version"], "1.27");
    assert!(mock
        .calls
        .lock()
        .unwrap()
        .iter()
        .any(|c| c.contains("nginx:1.27")));
    let (s, _) = call(
        &a,
        "POST",
        &format!("/api/instances/{id}/version"),
        Some(&t),
        json!({"version":"--rm"}),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    let (s, _) = call(
        &a,
        "POST",
        "/api/instances",
        Some(&t),
        json!({"app":"jellyfin","variant":"bogus"}),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn variant_must_fit_in_slots() {
    let (a, _, _, _) = app(3);
    let t = login(&a).await;
    let (s, _) = call(
        &a,
        "POST",
        "/api/instances",
        Some(&t),
        json!({"app":"demo-ml","variant":"ml"}),
    )
    .await; // 4 > 3
    assert_eq!(s, StatusCode::BAD_REQUEST);
    let (s, _) = call(
        &a,
        "POST",
        "/api/instances",
        Some(&t),
        json!({"app":"demo-ml"}),
    )
    .await; // 3
    assert_eq!(s, StatusCode::OK);
}

#[tokio::test]
async fn custom_apps_are_validated() {
    let (a, mock, _, _) = app(6);
    let t = login(&a).await;
    for bad in [
        json!({"id":"x1","name":"X","image":"--privileged","port":80}),
        json!({"id":"x1","name":"X","image":"ok/img","port":80,"volumes":["/a:/etc"]}),
        json!({"id":"x1","name":"X","image":"ok/img","port":80,"env":{"A B":"1"}}),
        json!({"id":"nextcloud","name":"X","image":"ok/img","port":80}),
    ] {
        let (s, _) = call(&a, "POST", "/api/custom-apps", Some(&t), bad.clone()).await;
        assert!(
            s == StatusCode::BAD_REQUEST || s == StatusCode::CONFLICT,
            "{bad}"
        );
    }
    let (s, _) = call(&a, "POST", "/api/custom-apps", Some(&t),
        json!({"id":"mywiki","name":"Wiki","image":"ghcr.io/me/wiki:1","port":3000,"volumes":["/data"],"env":{"MODE":"prod"}})).await;
    assert_eq!(s, StatusCode::OK);
    let (_, cat) = call(&a, "GET", "/api/catalog", Some(&t), json!(null)).await;
    assert!(cat.as_array().unwrap().iter().any(|m| m["id"] == "mywiki"));
    let (s, v) = call(
        &a,
        "POST",
        "/api/instances",
        Some(&t),
        json!({"app":"mywiki"}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert!(mock
        .calls
        .lock()
        .unwrap()
        .iter()
        .any(|c| c.contains("ghcr.io/me/wiki:1")));
    let (s, _) = call(
        &a,
        "DELETE",
        "/api/custom-apps/mywiki",
        Some(&t),
        json!(null),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT); // still installed
}

#[tokio::test]
async fn backup_then_restore_brings_data_back() {
    let (a, _, dir, _) = app(6);
    let t = login(&a).await;
    let (_, v) = call(
        &a,
        "POST",
        "/api/instances",
        Some(&t),
        json!({"app":"vaultwarden"}),
    )
    .await;
    let id = v["id"].as_i64().unwrap();
    let f = dir.join("instances/vaultwarden-alexio/vol0/note.txt");
    std::fs::write(&f, "v1").unwrap();
    let (s, b) = call(
        &a,
        "POST",
        &format!("/api/instances/{id}/backup"),
        Some(&t),
        json!(null),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{b}");
    let file = b["file"].as_str().unwrap().to_string();
    std::fs::write(&f, "v2-corrupted").unwrap();

    let (_, l) = call(
        &a,
        "GET",
        &format!("/api/instances/{id}/backups"),
        Some(&t),
        json!(null),
    )
    .await;
    assert_eq!(l[0]["file"], file.as_str());
    for bad in [
        "../../etc/passwd",
        "vaultwarden-alexio-x.tgz",
        "other-alexio-1.tgz",
    ] {
        let (s, _) = call(
            &a,
            "POST",
            &format!("/api/instances/{id}/restore"),
            Some(&t),
            json!({"file": bad}),
        )
        .await;
        assert_eq!(s, StatusCode::BAD_REQUEST, "{bad}");
    }
    let (s, r) = call(
        &a,
        "POST",
        &format!("/api/instances/{id}/restore"),
        Some(&t),
        json!({"file": file}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{r}");
    assert_eq!(std::fs::read_to_string(&f).unwrap(), "v1");
    let old = r["previous_data"].as_str().unwrap();
    assert_eq!(
        std::fs::read_to_string(dir.join("instances").join(old).join("vol0/note.txt")).unwrap(),
        "v2-corrupted"
    );
}

#[tokio::test]
async fn platform_backup_is_a_valid_db() {
    let (a, _, dir, _) = app(6);
    let t = login(&a).await;
    let (s, b) = call(&a, "POST", "/api/backup/platform", Some(&t), json!(null)).await;
    assert_eq!(s, StatusCode::OK, "{b}");
    let p = dir.join("backups").join(b["file"].as_str().unwrap());
    let c = rusqlite::Connection::open(&p).unwrap();
    let n: i64 = c
        .query_row("SELECT COUNT(*) FROM users", [], |r| r.get(0))
        .unwrap();
    assert_eq!(n, 1);
}

#[tokio::test]
async fn custom_domains_flow() {
    let (a, _, _, st) = app(6);
    let t = login(&a).await;
    let (_, v) = call(
        &a,
        "POST",
        "/api/instances",
        Some(&t),
        json!({"app":"vaultwarden"}),
    )
    .await;
    let id = v["id"].as_i64().unwrap();
    for bad in [
        "localhost",
        "x.example.org",
        "example.org",
        "bad domain.com",
        "-a.com",
    ] {
        let (s, _) = call(
            &a,
            "POST",
            &format!("/api/instances/{id}/domains"),
            Some(&t),
            json!({"domain":bad}),
        )
        .await;
        assert_eq!(s, StatusCode::BAD_REQUEST, "{bad}");
    }
    let (s, d) = call(
        &a,
        "POST",
        &format!("/api/instances/{id}/domains"),
        Some(&t),
        json!({"domain":"Vault.Example.com."}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{d}");
    assert_eq!(d["domain"], "vault.example.com");
    let did = d["id"].as_i64().unwrap();
    let (s, _) = call(
        &a,
        "POST",
        &format!("/api/instances/{id}/domains"),
        Some(&t),
        json!({"domain":"vault.example.com"}),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);
    // no TARABA_PUBLIC_IP -> cannot verify; no certificate before verification
    let (s, _) = call(
        &a,
        "POST",
        &format!("/api/domains/{did}/verify"),
        Some(&t),
        json!(null),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    let (s, _) = call(
        &a,
        "POST",
        &format!("/api/domains/{did}/cert"),
        Some(&t),
        json!(null),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);

    let nginx = |t: String| {
        let a = a.clone();
        async move {
            let r = a
                .oneshot(
                    Request::builder()
                        .uri("/api/proxy/nginx")
                        .header("authorization", format!("Bearer {t}"))
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            String::from_utf8(r.into_body().collect().await.unwrap().to_bytes().to_vec()).unwrap()
        }
    };
    assert!(!nginx(t.clone()).await.contains("vault.example.com"));
    st.db
        .lock()
        .unwrap()
        .execute("UPDATE domains SET verified=1", [])
        .unwrap();
    let conf = nginx(t.clone()).await;
    assert!(conf.contains("server_name vault.example.com;") && conf.contains("acme-challenge"));
    st.db
        .lock()
        .unwrap()
        .execute("UPDATE domains SET cert=1", [])
        .unwrap();
    let conf = nginx(t.clone()).await;
    assert!(conf.contains("/etc/letsencrypt/live/vault.example.com/fullchain.pem"));
    assert!(conf.contains("return 301 https://"));
}

#[tokio::test]
async fn sources_rejects_bad_urls_and_non_admin() {
    let (a, _, _, _) = app(6);
    let t = login(&a).await;
    for bad in [
        "http://x.org/r",
        "file:///etc",
        "https://x.org/a b",
        "--upload-pack=x",
    ] {
        let (s, _) = call(&a, "POST", "/api/sources", Some(&t), json!({"url":bad})).await;
        assert_eq!(s, StatusCode::BAD_REQUEST, "{bad}");
    }
    let (s, v) = call(&a, "POST", "/api/sources/reload", Some(&t), json!(null)).await;
    assert_eq!(s, StatusCode::OK);
    assert!(v["apps"].as_i64().unwrap() >= 20);
}

#[tokio::test]
async fn platform_backup_refuses_non_admins() {
    let (a, _, _, st) = app(6);
    let _admin = login(&a).await;
    let tok = "plain-user-token";
    {
        let db = st.db.lock().unwrap();
        db.execute(
            "INSERT INTO users(name,pass,is_admin) VALUES('bob','x',0)",
            [],
        )
        .unwrap();
        db.execute(
            "INSERT INTO sessions VALUES(?1,2,9999999999)",
            [taraba_server::auth::token_hash(tok)],
        )
        .unwrap();
    }
    for (m, u) in [
        ("POST", "/api/backup/platform"),
        ("GET", "/api/backup/platform"),
        ("GET", "/api/proxy/nginx"),
        ("POST", "/api/sources"),
        ("GET", "/api/sources"),
    ] {
        let (s, _) = call(&a, m, u, Some(tok), json!({"url":"https://x.org/r"})).await;
        assert_eq!(s, StatusCode::FORBIDDEN, "{m} {u}");
    }
}

#[test]
fn every_catalog_manifest_is_valid() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../catalog");
    let mut ids = std::collections::BTreeSet::new();
    let mut n = 0;
    for e in std::fs::read_dir(dir).unwrap().flatten() {
        let p = e.path();
        if p.extension().and_then(|x| x.to_str()) != Some("toml") {
            continue;
        }
        let m = taraba_core::Manifest::parse(&std::fs::read_to_string(&p).unwrap())
            .unwrap_or_else(|er| panic!("{p:?}: {er}"));
        assert_eq!(
            m.id,
            p.file_stem().unwrap().to_str().unwrap(),
            "id must match file name"
        );
        assert!(ids.insert(m.id.clone()), "duplicate id {}", m.id);
        assert!(
            !m.license.is_empty() && !m.upstream.is_empty(),
            "{} needs license and upstream",
            m.id
        );
        assert!(m.slots <= 6 && m.container.memory_mb >= 32, "{}", m.id);
        assert!(
            !m.license.to_lowercase().contains("proprietary"),
            "{} must be free software",
            m.id
        );
        n += 1;
    }
    assert!(n >= 20, "only {n} manifests");
}

#[tokio::test]
async fn services_secrets_and_lifecycle() {
    let (a, mock, dir, st) = app(10);
    let t = login(&a).await;
    let (s, v) = call(
        &a,
        "POST",
        "/api/instances",
        Some(&t),
        json!({"app":"demo-ml","variant":"ml"}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let id = v["id"].as_i64().unwrap();
    {
        // helper services are deployed first, the app last
        let calls = mock.calls.lock().unwrap().clone();
        let deploys: Vec<&String> = calls.iter().filter(|c| c.starts_with("deploy")).collect();
        assert_eq!(deploys.len(), 3, "{deploys:?}");
        assert!(
            deploys[0].starts_with("deploy demo-ml-alexio-db ")
                || deploys[0].starts_with("deploy demo-ml-alexio-worker ")
        );
        assert!(deploys[2].starts_with("deploy demo-ml-alexio "));
    }
    assert!(dir.join("instances/demo-ml-alexio/svc-db/vol0").is_dir());

    // the generated secret is stable, owner-visible, and 32 chars
    let (s, sec) = call(
        &a,
        "GET",
        &format!("/api/instances/{id}/secrets"),
        Some(&t),
        json!(null),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let pw = sec["DB_PASSWORD"].as_str().unwrap().to_string();
    assert_eq!(pw.len(), 32);
    // redeploy (boost) keeps the same secret
    call(
        &a,
        "POST",
        &format!("/api/instances/{id}/boost"),
        Some(&t),
        json!({"boost":1}),
    )
    .await;
    let (_, sec2) = call(
        &a,
        "GET",
        &format!("/api/instances/{id}/secrets"),
        Some(&t),
        json!(null),
    )
    .await;
    assert_eq!(sec2["DB_PASSWORD"], pw.as_str());

    // lifecycle acts on every container
    mock.calls.lock().unwrap().clear();
    call(
        &a,
        "POST",
        &format!("/api/instances/{id}/stop"),
        Some(&t),
        json!(null),
    )
    .await;
    call(
        &a,
        "POST",
        &format!("/api/instances/{id}/start"),
        Some(&t),
        json!(null),
    )
    .await;
    let calls = mock.calls.lock().unwrap().clone();
    assert_eq!(calls.iter().filter(|c| c.starts_with("stop")).count(), 3);
    assert_eq!(calls.iter().filter(|c| c.starts_with("start")).count(), 3);
    assert_eq!(calls.last().unwrap(), "start demo-ml-alexio"); // not the app before its services
    assert_eq!(calls[3], "start demo-ml-alexio-worker");

    let (s, l) = call(
        &a,
        "GET",
        &format!("/api/instances/{id}/logs?service=db"),
        Some(&t),
        json!(null),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(l["logs"], "log of demo-ml-alexio-db");
    let (s, _) = call(
        &a,
        "GET",
        &format!("/api/instances/{id}/logs?service=nope"),
        Some(&t),
        json!(null),
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);

    mock.calls.lock().unwrap().clear();
    call(
        &a,
        "DELETE",
        &format!("/api/instances/{id}"),
        Some(&t),
        json!(null),
    )
    .await;
    assert_eq!(
        mock.calls
            .lock()
            .unwrap()
            .iter()
            .filter(|c| c.starts_with("remove"))
            .count(),
        3
    );
    let n: i64 = st
        .db
        .lock()
        .unwrap()
        .query_row("SELECT COUNT(*) FROM instance_secrets", [], |r| r.get(0))
        .unwrap();
    assert_eq!(n, 0);
}

#[tokio::test]
async fn compose_import_creates_an_installable_app_with_a_helper() {
    let (a, mock, _, _) = app(10);
    let t = login(&a).await;
    let yaml = "services:\n  web:\n    image: ghcr.io/me/web:1\n    ports: ['8080:3000']\n    environment:\n      DB: postgres://u:p@db:5432/x\n    volumes: ['data:/data']\n  db:\n    image: postgres:16-alpine\n    environment: {POSTGRES_PASSWORD: pw-long-enough}\n    volumes: ['pg:/var/lib/postgresql/data']\nvolumes: {data: {}, pg: {}}\n";
    let (s, v) = call(
        &a,
        "POST",
        "/api/custom-apps/compose",
        Some(&t),
        json!({"id":"mine","name":"Mine","compose":yaml}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["app"]["container"]["port"], 3000);
    assert_eq!(v["app"]["services"][0]["name"], "db");
    assert!(!v["warnings"].as_array().unwrap().is_empty());
    let (s, v) = call(
        &a,
        "POST",
        "/api/instances",
        Some(&t),
        json!({"app":"mine"}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let c = mock.calls.lock().unwrap().clone();
    assert!(
        c.iter().any(|x| x.starts_with("deploy mine-alexio-db "))
            && c.iter().any(|x| x.starts_with("deploy mine-alexio "))
    );

    let evil = "services:\n  a:\n    image: x/y\n    ports: ['80:80']\n    privileged: true\n";
    let (s, _) = call(
        &a,
        "POST",
        "/api/custom-apps/compose",
        Some(&t),
        json!({"id":"evil","name":"E","compose":evil}),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn scheduled_backups_keep_only_the_newest() {
    let (a, _, dir, st) = app(6);
    let t = login(&a).await;
    let (_, v) = call(
        &a,
        "POST",
        "/api/instances",
        Some(&t),
        json!({"app":"vaultwarden"}),
    )
    .await;
    let id = v["id"].as_i64().unwrap();
    std::fs::write(dir.join("instances/vaultwarden-alexio/vol0/d.txt"), "x").unwrap();
    let bad = [(0, 3), (721, 3), (24, 0), (24, 51)];
    for (h, k) in bad {
        let (s, _) = call(
            &a,
            "POST",
            &format!("/api/instances/{id}/schedule"),
            Some(&t),
            json!({"every_hours": h, "keep": k}),
        )
        .await;
        assert_eq!(s == StatusCode::OK, h == 0 && k == 3, "{h} {k}");
    }
    let (s, _) = call(
        &a,
        "POST",
        &format!("/api/instances/{id}/schedule"),
        Some(&t),
        json!({"every_hours": 1, "keep": 2}),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let b = dir.join("backups");
    std::fs::create_dir_all(&b).unwrap();
    for ts in [100, 200, 300] {
        std::fs::write(b.join(format!("vaultwarden-alexio-{ts}.tgz")), "old").unwrap();
    }
    // not yet due (last_backup=0, but scheduler only runs when now >= last+3600): run at t=10_000
    taraba_server::scheduler::scheduler_tick(&st, 10_000).await;
    let mut names: Vec<String> = std::fs::read_dir(&b)
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert_eq!(names.len(), 2, "{names:?}"); // keep=2: the fresh one + the newest old one
    assert!(
        names.contains(&"vaultwarden-alexio-300.tgz".to_string())
            && !names.contains(&"vaultwarden-alexio-100.tgz".to_string())
    );
    // a second tick 30 minutes later does nothing; one hour later does
    taraba_server::scheduler::scheduler_tick(&st, 11_800).await;
    assert_eq!(std::fs::read_dir(&b).unwrap().count(), 2);
    let (_, l) = call(&a, "GET", "/api/instances", Some(&t), json!(null)).await;
    assert_eq!(l[0]["schedule"]["every_hours"], 1);
    assert_eq!(l[0]["schedule"]["last_backup"], 10_000);
}

#[tokio::test]
async fn failed_scheduled_backup_is_recorded_not_retried_every_minute() {
    let (a, _, dir, st) = app(6);
    let t = login(&a).await;
    let (_, v) = call(
        &a,
        "POST",
        "/api/instances",
        Some(&t),
        json!({"app":"vaultwarden"}),
    )
    .await;
    let id = v["id"].as_i64().unwrap();
    call(
        &a,
        "POST",
        &format!("/api/instances/{id}/schedule"),
        Some(&t),
        json!({"every_hours": 1}),
    )
    .await;
    std::fs::remove_dir_all(dir.join("instances/vaultwarden-alexio")).unwrap();
    taraba_server::scheduler::scheduler_tick(&st, 50_000).await;
    let (le, lb): (String, i64) = st
        .db
        .lock()
        .unwrap()
        .query_row(
            "SELECT last_error,last_backup FROM instances WHERE id=?1",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert!(!le.is_empty());
    assert_eq!(lb, 50_000);
    taraba_server::scheduler::scheduler_tick(&st, 50_060).await; // one minute later: must not retry
    let lb2: i64 = st
        .db
        .lock()
        .unwrap()
        .query_row("SELECT last_backup FROM instances WHERE id=?1", [id], |r| {
            r.get(0)
        })
        .unwrap();
    assert_eq!(lb2, 50_000);
}

#[tokio::test]
async fn webhook_setting_refuses_internal_targets() {
    let (a, _, _, _) = app(6);
    let t = login(&a).await;
    for bad in [
        "http://hooks.example.org/x",
        "https://127.0.0.1/x",
        "https://169.254.169.254/x",
        "https://localhost/x",
    ] {
        let (s, _) = call(
            &a,
            "POST",
            "/api/account/webhook",
            Some(&t),
            json!({"url": bad}),
        )
        .await;
        assert_eq!(s, StatusCode::BAD_REQUEST, "{bad}");
    }
    let (s, _) = call(
        &a,
        "POST",
        "/api/account/webhook",
        Some(&t),
        json!({"url": null}),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
}

const VW: &str = "docker.io/vaultwarden/server:latest";

#[tokio::test]
async fn update_backs_up_then_recreates_and_is_idempotent() {
    let (a, mock, dir, _) = app(6);
    let t = login(&a).await;
    let (_, v) = call(
        &a,
        "POST",
        "/api/instances",
        Some(&t),
        json!({"app":"vaultwarden"}),
    )
    .await;
    let id = v["id"].as_i64().unwrap();
    let (_, r) = call(
        &a,
        "POST",
        &format!("/api/instances/{id}/update"),
        Some(&t),
        json!(null),
    )
    .await;
    assert_eq!(r["result"], "no_change");
    assert!(
        !dir.join("backups").exists()
            || std::fs::read_dir(dir.join("backups")).unwrap().count() == 0
    );

    mock.pending
        .lock()
        .unwrap()
        .insert(VW.into(), "id-new".into());
    let (s, r) = call(
        &a,
        "POST",
        &format!("/api/instances/{id}/update"),
        Some(&t),
        json!(null),
    )
    .await;
    assert_eq!(
        (s, r["result"].as_str()),
        (StatusCode::OK, Some("updated")),
        "{r}"
    );
    assert_eq!(
        std::fs::read_dir(dir.join("backups")).unwrap().count(),
        1,
        "a backup is taken first"
    );
    assert_eq!(mock.running.lock().unwrap()["vaultwarden-alexio"], "id-new");
    let (_, r) = call(
        &a,
        "POST",
        &format!("/api/instances/{id}/update"),
        Some(&t),
        json!(null),
    )
    .await;
    assert_eq!(r["result"], "no_change");
}

#[tokio::test]
async fn update_that_crashes_is_rolled_back_to_the_old_image() {
    let (a, mock, dir, _) = app(6);
    let t = login(&a).await;
    let (_, v) = call(
        &a,
        "POST",
        "/api/instances",
        Some(&t),
        json!({"app":"vaultwarden"}),
    )
    .await;
    let id = v["id"].as_i64().unwrap();
    std::fs::write(
        dir.join("instances/vaultwarden-alexio/vol0/keep.txt"),
        "precious",
    )
    .unwrap();
    let old = mock.running.lock().unwrap()["vaultwarden-alexio"].clone();
    mock.pending
        .lock()
        .unwrap()
        .insert(VW.into(), "id-bad".into());
    mock.crash_ids.lock().unwrap().insert("id-bad".into());
    let (s, r) = call(
        &a,
        "POST",
        &format!("/api/instances/{id}/update"),
        Some(&t),
        json!(null),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{r}");
    assert_eq!(r["result"], "rolled_back");
    assert!(r["reason"].as_str().unwrap().contains("exited"));
    assert_eq!(
        mock.running.lock().unwrap()["vaultwarden-alexio"],
        old,
        "old image is running again"
    );
    assert_eq!(
        std::fs::read_to_string(dir.join("instances/vaultwarden-alexio/vol0/keep.txt")).unwrap(),
        "precious"
    );
    let (_, l) = call(&a, "GET", "/api/instances", Some(&t), json!(null)).await;
    assert_eq!(l[0]["update"]["last_result"]["result"], "rolled_back");
}

#[tokio::test]
async fn auto_update_runs_once_a_day_and_only_when_enabled() {
    let (a, mock, _, st) = app(6);
    let t = login(&a).await;
    let (_, v) = call(
        &a,
        "POST",
        "/api/instances",
        Some(&t),
        json!({"app":"vaultwarden"}),
    )
    .await;
    let id = v["id"].as_i64().unwrap();
    mock.pending
        .lock()
        .unwrap()
        .insert(VW.into(), "id-new".into());
    taraba_server::updater::updates_tick(&st, 1_000_000).await; // not enabled
    assert_eq!(
        mock.running.lock().unwrap()["vaultwarden-alexio"],
        "id-docker.io/vaultwarden/server:latest-v1"
    );
    let (s, _) = call(
        &a,
        "POST",
        &format!("/api/instances/{id}/auto-update"),
        Some(&t),
        json!({"enabled": true}),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    taraba_server::updater::updates_tick(&st, 1_000_000).await;
    assert_eq!(mock.running.lock().unwrap()["vaultwarden-alexio"], "id-new");
    let pulls_before = mock
        .calls
        .lock()
        .unwrap()
        .iter()
        .filter(|c| c.starts_with("pull"))
        .count();
    taraba_server::updater::updates_tick(&st, 1_000_000 + 3600).await; // same day: no pull
    assert_eq!(
        mock.calls
            .lock()
            .unwrap()
            .iter()
            .filter(|c| c.starts_with("pull"))
            .count(),
        pulls_before
    );
    taraba_server::updater::updates_tick(&st, 1_000_000 + 86_400).await;
    assert!(
        mock.calls
            .lock()
            .unwrap()
            .iter()
            .filter(|c| c.starts_with("pull"))
            .count()
            > pulls_before
    );
}

#[tokio::test]
async fn console_runs_argv_without_a_shell() {
    let (a, mock, _, _) = app(10);
    let t = login(&a).await;
    let (_, v) = call(
        &a,
        "POST",
        "/api/instances",
        Some(&t),
        json!({"app":"demo-ml"}),
    )
    .await;
    let id = v["id"].as_i64().unwrap();
    let (s, r) = call(
        &a,
        "POST",
        &format!("/api/instances/{id}/exec"),
        Some(&t),
        json!({"cmd":["ls","-l","/data; rm -rf /"]}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{r}");
    assert_eq!(r["exit"], 0);
    assert!(mock
        .calls
        .lock()
        .unwrap()
        .iter()
        .any(|c| c == "exec demo-ml-alexio ls -l /data; rm -rf /")); // one literal argument
    let (s, _) = call(
        &a,
        "POST",
        &format!("/api/instances/{id}/exec"),
        Some(&t),
        json!({"service":"db","cmd":["redis-cli","ping"]}),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let (s, _) = call(
        &a,
        "POST",
        &format!("/api/instances/{id}/exec"),
        Some(&t),
        json!({"service":"nope","cmd":["x"]}),
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let (s, _) = call(
        &a,
        "POST",
        &format!("/api/instances/{id}/exec"),
        Some(&t),
        json!({"cmd":[]}),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn api_tokens_scopes_revocation_and_logout() {
    let (a, _, _, st) = app(6);
    let t = login(&a).await;
    let (s, r) = call(
        &a,
        "POST",
        "/api/tokens",
        Some(&t),
        json!({"name":"ci","scope":"read"}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{r}");
    let ro = r["token"].as_str().unwrap().to_string();
    let ro_id = r["id"].as_i64().unwrap();
    assert!(ro.starts_with("tbt_"));
    // the plain token is never stored
    let n: i64 = st
        .db
        .lock()
        .unwrap()
        .query_row("SELECT COUNT(*) FROM api_tokens WHERE th=?1", [&ro], |r| {
            r.get(0)
        })
        .unwrap();
    assert_eq!(n, 0);
    let (s, _) = call(&a, "GET", "/api/instances", Some(&ro), json!(null)).await;
    assert_eq!(s, StatusCode::OK);
    let (s, _) = call(
        &a,
        "POST",
        "/api/instances",
        Some(&ro),
        json!({"app":"vaultwarden"}),
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN, "read-only token must not write");
    // an API token cannot mint or list tokens
    let (s, _) = call(&a, "POST", "/api/tokens", Some(&ro), json!({"name":"x"})).await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let (s, _) = call(&a, "GET", "/api/tokens", Some(&ro), json!(null)).await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    // full token can write
    let (_, r) = call(
        &a,
        "POST",
        "/api/tokens",
        Some(&t),
        json!({"name":"deploy","days":1}),
    )
    .await;
    let full = r["token"].as_str().unwrap().to_string();
    let (s, _) = call(
        &a,
        "POST",
        "/api/instances",
        Some(&full),
        json!({"app":"vaultwarden"}),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    // validation
    for bad in [
        json!({"name":""}),
        json!({"name":"a;b"}),
        json!({"name":"ok","scope":"root"}),
        json!({"name":"ok","days":99999}),
    ] {
        let (s, _) = call(&a, "POST", "/api/tokens", Some(&t), bad).await;
        assert_eq!(s, StatusCode::BAD_REQUEST);
    }
    let (_, l) = call(&a, "GET", "/api/tokens", Some(&t), json!(null)).await;
    assert_eq!(l.as_array().unwrap().len(), 2);
    assert!(l[0]["last_used"].as_i64().unwrap() > 0);
    // revoke
    let (s, _) = call(
        &a,
        "DELETE",
        &format!("/api/tokens/{ro_id}"),
        Some(&t),
        json!(null),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let (s, _) = call(&a, "GET", "/api/instances", Some(&ro), json!(null)).await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    // expiry
    st.db
        .lock()
        .unwrap()
        .execute("UPDATE api_tokens SET expires=1 WHERE name='deploy'", [])
        .unwrap();
    let (s, _) = call(&a, "GET", "/api/instances", Some(&full), json!(null)).await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    // session expiry + logout
    st.db
        .lock()
        .unwrap()
        .execute("UPDATE sessions SET created=1", [])
        .unwrap();
    let (s, _) = call(&a, "GET", "/api/instances", Some(&t), json!(null)).await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
    let (_, v) = call(
        &a,
        "POST",
        "/api/auth/login",
        None,
        json!({"name":"alexio","password":"correct-horse-1"}),
    )
    .await;
    let t2 = v["token"].as_str().unwrap().to_string();
    let (s, _) = call(&a, "POST", "/api/auth/logout", Some(&t2), json!(null)).await;
    assert_eq!(s, StatusCode::OK);
    let (s, _) = call(&a, "GET", "/api/instances", Some(&t2), json!(null)).await;
    assert_eq!(s, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn offsite_upload_is_signed_and_secret_never_leaks() {
    use std::io::{Read, Write};
    let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = l.local_addr().unwrap().port();
    let got = std::sync::Arc::new(std::sync::Mutex::new(String::new()));
    let g2 = got.clone();
    std::thread::spawn(move || {
        for st in l.incoming().take(2) {
            let mut st = st.unwrap();
            let mut buf = vec![0u8; 65536];
            let n = st.read(&mut buf).unwrap();
            *g2.lock().unwrap() = String::from_utf8_lossy(&buf[..n]).into_owned();
            st.write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 0\r\n\r\n")
                .unwrap();
        }
    });
    let (a, _, _, _) = app(6);
    let t = login(&a).await;
    let (_, v) = call(
        &a,
        "POST",
        "/api/instances",
        Some(&t),
        json!({"app":"vaultwarden"}),
    )
    .await;
    let id = v["id"].as_i64().unwrap();
    let cfg = json!({"endpoint": format!("http://127.0.0.1:{port}"), "bucket":"bk","region":"eu-1",
        "access_key":"AKIATEST","secret_key":"TOPSECRETVALUE","prefix":"t"});
    let (s, _) = call(&a, "POST", "/api/admin/offsite", Some(&t), cfg).await;
    assert_eq!(s, StatusCode::OK);
    let (_, g) = call(&a, "GET", "/api/admin/offsite", Some(&t), json!(null)).await;
    assert_eq!(g["configured"], true);
    assert!(!g.to_string().contains("TOPSECRETVALUE"));
    let (s, r) = call(
        &a,
        "POST",
        &format!("/api/instances/{id}/backup"),
        Some(&t),
        json!(null),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{r}");
    assert_eq!(r["offsite"], "ok", "{r}");
    let req = got.lock().unwrap().clone().to_lowercase();
    assert!(req.starts_with("put /bk/t/vaultwarden-alexio-"), "{req}");
    assert!(
        req.contains("authorization: aws4-hmac-sha256 credential=akiatest/"),
        "{req}"
    );
    assert!(!req.contains("topsecretvalue"));
    // an unreachable store is reported, with no secret in the message
    let (s, _) = call(&a, "POST", "/api/admin/offsite", Some(&t),
        json!({"endpoint":"http://127.0.0.1:1","bucket":"bk","region":"eu-1","access_key":"AK","secret_key":"TOPSECRETVALUE"})).await;
    assert_eq!(s, StatusCode::OK);
    let (_, r) = call(
        &a,
        "POST",
        &format!("/api/instances/{id}/backup"),
        Some(&t),
        json!(null),
    )
    .await;
    assert_eq!(r["offsite"], "failed");
    assert!(!r.to_string().contains("TOPSECRETVALUE"));
    let (s, _) = call(&a, "DELETE", "/api/admin/offsite", Some(&t), json!(null)).await;
    assert_eq!(s, StatusCode::OK);
}

#[tokio::test]
async fn websocket_terminal_authenticates_in_band_and_pipes_a_pty() {
    use futures_util::{SinkExt, StreamExt};
    use tokio_tungstenite::{connect_async, tungstenite::Message as M};
    let (router, _, _, _) = app(6);
    let t = login(&router).await;
    let (_, v) = call(
        &router,
        "POST",
        "/api/instances",
        Some(&t),
        json!({"app":"vaultwarden"}),
    )
    .await;
    let id = v["id"].as_i64().unwrap();
    let (_, r) = call(
        &router,
        "POST",
        "/api/tokens",
        Some(&t),
        json!({"name":"ro","scope":"read"}),
    )
    .await;
    let ro = r["token"].as_str().unwrap().to_string();
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = l.local_addr().unwrap().port();
    tokio::spawn(async move { axum::serve(l, router).await.unwrap() });
    let url = format!("ws://127.0.0.1:{port}/api/instances/{id}/terminal");

    async fn text_until(
        ws: &mut (impl StreamExt<Item = Result<M, tokio_tungstenite::tungstenite::Error>> + Unpin),
        needle: &str,
    ) -> String {
        let mut acc = String::new();
        let _ = tokio::time::timeout(std::time::Duration::from_secs(5), async {
            while let Some(Ok(m)) = ws.next().await {
                match m {
                    M::Binary(b) => acc.push_str(&String::from_utf8_lossy(&b)),
                    M::Text(t) => acc.push_str(&t),
                    M::Close(_) => break,
                    _ => {}
                }
                if acc.contains(needle) {
                    break;
                }
            }
        })
        .await;
        acc
    }
    // wrong token: refused, nothing runs
    let (mut ws, _) = connect_async(&url).await.unwrap();
    ws.send(M::Text(json!({"token":"nope"}).to_string().into()))
        .await
        .unwrap();
    assert!(text_until(&mut ws, "neautorizat")
        .await
        .contains("neautorizat"));
    // read-only API token: refused
    let (mut ws, _) = connect_async(&url).await.unwrap();
    ws.send(M::Text(json!({"token":ro}).to_string().into()))
        .await
        .unwrap();
    assert!(text_until(&mut ws, "doar pentru citire")
        .await
        .contains("doar pentru citire"));
    // unknown service
    let (mut ws, _) = connect_async(format!("{url}?service=zzz")).await.unwrap();
    ws.send(M::Text(json!({"token":t}).to_string().into()))
        .await
        .unwrap();
    assert!(text_until(&mut ws, "inexistent")
        .await
        .contains("serviciu inexistent"));
    // good session: banner from the mock shell, then echo of what we type
    let (mut ws, _) = connect_async(&url).await.unwrap();
    ws.send(M::Text(json!({"token":t}).to_string().into()))
        .await
        .unwrap();
    assert!(text_until(&mut ws, "mock-terminal-vaultwarden-alexio")
        .await
        .contains("mock-terminal-vaultwarden-alexio"));
    ws.send(M::Binary(b"salut-pty\n".to_vec().into()))
        .await
        .unwrap();
    assert!(text_until(&mut ws, "salut-pty").await.contains("salut-pty"));
}

async fn login_as(a: &axum::Router, name: &str, pw: &str) -> String {
    let (s, v) = call(
        a,
        "POST",
        "/api/auth/login",
        None,
        json!({"name": name, "password": pw}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{name}: {v}");
    v["token"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn freeze_releases_slots_and_blocks_everything_that_would_start_it() {
    let (a, mock, _, _) = app(2);
    let t = login(&a).await;
    let (_, v) = call(
        &a,
        "POST",
        "/api/instances",
        Some(&t),
        json!({"app":"vaultwarden"}),
    )
    .await;
    let id = v["id"].as_i64().unwrap();
    let (_, s0) = call(&a, "GET", "/api/system", Some(&t), json!(null)).await;
    assert_eq!(s0["slots_used"], 1);
    let (s, r) = call(
        &a,
        "POST",
        &format!("/api/instances/{id}/freeze"),
        Some(&t),
        json!(null),
    )
    .await;
    assert_eq!((s, r["status"].as_str()), (StatusCode::OK, Some("frozen")));
    assert!(mock
        .calls
        .lock()
        .unwrap()
        .iter()
        .any(|c| c == "stop vaultwarden-alexio"));
    let (_, s1) = call(&a, "GET", "/api/system", Some(&t), json!(null)).await;
    assert_eq!(s1["slots_used"], 0, "a frozen app holds no slots");
    for act in ["start", "restart", "update", "boost"] {
        let body = if act == "boost" {
            json!({"boost": 1})
        } else {
            json!(null)
        };
        let (s, _) = call(
            &a,
            "POST",
            &format!("/api/instances/{id}/{act}"),
            Some(&t),
            body,
        )
        .await;
        assert_eq!(s, StatusCode::CONFLICT, "{act} must refuse while frozen");
    }
    // the freed slots can be used by something else, and then unfreeze must fail until there is room
    call(
        &a,
        "POST",
        "/api/instances",
        Some(&t),
        json!({"app":"gitea"}),
    )
    .await;
    call(
        &a,
        "POST",
        "/api/instances",
        Some(&t),
        json!({"app":"filebrowser"}),
    )
    .await;
    let (_, s2) = call(&a, "GET", "/api/system", Some(&t), json!(null)).await;
    assert_eq!(s2["slots_used"], 2);
    let (s, _) = call(
        &a,
        "POST",
        &format!("/api/instances/{id}/unfreeze"),
        Some(&t),
        json!(null),
    )
    .await;
    assert_ne!(s, StatusCode::OK, "no slot left to unfreeze");
}

#[tokio::test]
async fn package_actions_run_fixed_argv_in_the_right_container() {
    let (a, mock, _, _) = app(10);
    let t = login(&a).await;
    let (_, v) = call(
        &a,
        "POST",
        "/api/instances",
        Some(&t),
        json!({"app":"demo-ml"}),
    )
    .await;
    let id = v["id"].as_i64().unwrap();
    let (_, l) = call(
        &a,
        "GET",
        &format!("/api/instances/{id}/actions"),
        Some(&t),
        json!(null),
    )
    .await;
    assert_eq!(l[0]["id"], "ping");
    assert!(
        l[0].get("cmd").is_none(),
        "the command line is not exposed or editable"
    );
    let (s, r) = call(
        &a,
        "POST",
        &format!("/api/instances/{id}/actions/ping"),
        Some(&t),
        json!({"cmd":["rm","-rf","/"]}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{r}");
    assert!(mock
        .calls
        .lock()
        .unwrap()
        .iter()
        .any(|c| c == "exec demo-ml-alexio-db redis-cli ping"));
    assert!(
        !mock
            .calls
            .lock()
            .unwrap()
            .iter()
            .any(|c| c.contains("rm -rf")),
        "request body must not influence the command"
    );
    let (s, _) = call(
        &a,
        "POST",
        &format!("/api/instances/{id}/actions/nope"),
        Some(&t),
        json!(null),
    )
    .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn stats_live_and_history_with_pruning() {
    let (a, _, dir, st) = app(6);
    let t = login(&a).await;
    let (_, v) = call(
        &a,
        "POST",
        "/api/instances",
        Some(&t),
        json!({"app":"vaultwarden"}),
    )
    .await;
    let id = v["id"].as_i64().unwrap();
    std::fs::write(
        dir.join("instances/vaultwarden-alexio/vol0/big.bin"),
        vec![0u8; 4096],
    )
    .unwrap();
    let (s, r) = call(
        &a,
        "GET",
        &format!("/api/instances/{id}/stats"),
        Some(&t),
        json!(null),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{r}");
    assert_eq!(r["containers"][0]["cpu_percent"], 12.5);
    assert!(r["disk_bytes"].as_u64().unwrap() >= 4096);
    for k in 0..300u64 {
        taraba_server::monitor::sample_tick(&st, 1_000_000 + k * 300).await;
    }
    taraba_server::monitor::sample_tick(&st, 1_000_000 + 299 * 300 + 10).await; // too soon: ignored
    let (_, r) = call(
        &a,
        "GET",
        &format!("/api/instances/{id}/stats"),
        Some(&t),
        json!(null),
    )
    .await;
    let n = r["history"].as_array().unwrap().len();
    assert!(
        (288..=289).contains(&n),
        "history is capped at ~24 h, got {n}"
    );
}

#[tokio::test]
async fn users_roles_and_plans() {
    let (a, _, _, _) = app(3);
    let adm = login(&a).await;
    // only admins manage users
    let (s, _) = call(
        &a,
        "POST",
        "/api/admin/users",
        Some(&adm),
        json!({"name":"ana","password":"parola-lunga-1","role":"member"}),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let (s, _) = call(
        &a,
        "POST",
        "/api/admin/users",
        Some(&adm),
        json!({"name":"vlad","password":"parola-lunga-1","role":"viewer"}),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    for bad in [
        json!({"name":"x","password":"short","role":"member"}),
        json!({"name":"y1","password":"parola-lunga-1","role":"god"}),
        json!({"name":"y2","password":"parola-lunga-1","slots":0}),
        json!({"name":"ana","password":"parola-lunga-1"}),
    ] {
        let (s, _) = call(&a, "POST", "/api/admin/users", Some(&adm), bad).await;
        assert!(s == StatusCode::BAD_REQUEST || s == StatusCode::CONFLICT);
    }
    let ana = login_as(&a, "ana", "parola-lunga-1").await;
    let vlad = login_as(&a, "vlad", "parola-lunga-1").await;
    let (s, _) = call(&a, "GET", "/api/admin/users", Some(&ana), json!(null)).await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    // member can install; viewer can look but not touch, and cannot read secrets or open terminals
    let (s, v) = call(
        &a,
        "POST",
        "/api/instances",
        Some(&ana),
        json!({"app":"vaultwarden"}),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let (s, _) = call(&a, "GET", "/api/instances", Some(&vlad), json!(null)).await;
    assert_eq!(s, StatusCode::OK);
    let (s, _) = call(
        &a,
        "POST",
        "/api/instances",
        Some(&vlad),
        json!({"app":"gitea"}),
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let (s, _) = call(
        &a,
        "GET",
        &format!("/api/instances/{}/secrets", v["id"]),
        Some(&vlad),
        json!(null),
    )
    .await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    // viewer-owned API tokens stay read-only too
    let (s, _) = call(&a, "POST", "/api/tokens", Some(&vlad), json!({"name":"x"})).await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    // plans: ana has 3 slots; raise and lower
    let (_, l) = call(&a, "GET", "/api/admin/users", Some(&adm), json!(null)).await;
    let ana_id = l
        .as_array()
        .unwrap()
        .iter()
        .find(|u| u["name"] == "ana")
        .unwrap()["id"]
        .as_i64()
        .unwrap();
    assert_eq!(
        l.as_array()
            .unwrap()
            .iter()
            .find(|u| u["name"] == "ana")
            .unwrap()["slots"],
        3
    );
    let (s, r) = call(
        &a,
        "POST",
        &format!("/api/admin/users/{ana_id}/slots"),
        Some(&adm),
        json!({"slots": 20}),
    )
    .await;
    assert_eq!((s, &r["slots"]), (StatusCode::OK, &json!(20)));
    let (_, sys) = call(&a, "GET", "/api/system", Some(&ana), json!(null)).await;
    assert_eq!(sys["slots_total"], 20);
    let (s, _) = call(
        &a,
        "POST",
        &format!("/api/admin/users/{ana_id}/slots"),
        Some(&adm),
        json!({"slots": 1000000}),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    call(
        &a,
        "POST",
        "/api/instances",
        Some(&ana),
        json!({"app":"gitea"}),
    )
    .await;
    let (s, _) = call(
        &a,
        "POST",
        &format!("/api/admin/users/{ana_id}/slots"),
        Some(&adm),
        json!({"slots": 1}),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT, "cannot go below what is in use");
    // deleting: not yourself, not with instances
    let (s, _) = call(
        &a,
        "DELETE",
        &format!("/api/admin/users/{ana_id}"),
        Some(&adm),
        json!(null),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);
    let (_, l) = call(&a, "GET", "/api/admin/users", Some(&adm), json!(null)).await;
    let admin_id = l[0]["id"].as_i64().unwrap();
    let (s, _) = call(
        &a,
        "DELETE",
        &format!("/api/admin/users/{admin_id}"),
        Some(&adm),
        json!(null),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);
    let vlad_id = l
        .as_array()
        .unwrap()
        .iter()
        .find(|u| u["name"] == "vlad")
        .unwrap()["id"]
        .as_i64()
        .unwrap();
    let (s, _) = call(
        &a,
        "DELETE",
        &format!("/api/admin/users/{vlad_id}"),
        Some(&adm),
        json!(null),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let (s, _) = call(&a, "GET", "/api/instances", Some(&vlad), json!(null)).await;
    assert_eq!(
        s,
        StatusCode::UNAUTHORIZED,
        "deleted users lose their sessions"
    );
}

#[tokio::test]
async fn audit_log_records_changes_not_reads_and_not_secrets() {
    let (a, _, _, _) = app(6);
    let t = login(&a).await;
    call(
        &a,
        "POST",
        "/api/auth/login",
        None,
        json!({"name":"alexio","password":"wrong-password-1"}),
    )
    .await;
    call(
        &a,
        "POST",
        "/api/instances",
        Some(&t),
        json!({"app":"vaultwarden"}),
    )
    .await;
    call(&a, "GET", "/api/instances", Some(&t), json!(null)).await;
    let (s, l) = call(&a, "GET", "/api/admin/audit", Some(&t), json!(null)).await;
    assert_eq!(s, StatusCode::OK);
    let rows = l.as_array().unwrap();
    assert!(rows.iter().any(|r| r["method"] == "POST"
        && r["path"] == "/api/instances"
        && r["user"] == "alexio"
        && r["status"] == 200));
    assert!(
        rows.iter()
            .any(|r| r["path"] == "/api/auth/login" && r["user"] == "-" && r["status"] == 401),
        "failed logins are visible"
    );
    assert!(rows.iter().all(|r| r["method"] != "GET"));
    assert!(!l.to_string().contains("wrong-password"));
    let (_, ana) = call(
        &a,
        "POST",
        "/api/admin/users",
        Some(&t),
        json!({"name":"ana","password":"parola-lunga-1"}),
    )
    .await;
    let _ = ana;
    let ana = login_as(&a, "ana", "parola-lunga-1").await;
    let (s, _) = call(&a, "GET", "/api/admin/audit", Some(&ana), json!(null)).await;
    assert_eq!(s, StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn external_links_are_validated_and_private() {
    let (a, _, _, _) = app(6);
    let t = login(&a).await;
    for bad in [
        json!({"name":"x","url":"javascript:alert(1)"}),
        json!({"name":"x","url":"https://u:p@x.org"}),
        json!({"name":"","url":"https://x.org"}),
        json!({"name":"x","url":"https://x.org/\"onmouseover=1"}),
        json!({"name":"x","url":"ftp://x.org"}),
    ] {
        let (s, _) = call(&a, "POST", "/api/external", Some(&t), bad).await;
        assert_eq!(s, StatusCode::BAD_REQUEST);
    }
    let (s, r) = call(
        &a,
        "POST",
        "/api/external",
        Some(&t),
        json!({"name":"NAS","url":"http://192.168.1.10:5000/"}),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let (_, l) = call(&a, "GET", "/api/external", Some(&t), json!(null)).await;
    assert_eq!(l.as_array().unwrap().len(), 1);
    let (s, _) = call(
        &a,
        "DELETE",
        &format!("/api/external/{}", r["id"]),
        Some(&t),
        json!(null),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let (s, _) = call(
        &a,
        "POST",
        "/api/account/webhook/test",
        Some(&t),
        json!(null),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT, "no webhook configured yet");
}

#[tokio::test]
async fn smtp_config_is_admin_only_and_password_never_leaks() {
    let (a, _, _, _) = app(7);
    let t = login(&a).await;
    let cfg = json!({"host":"mail.example.org","port":465,"user":"u","password":"TOPSECRETMAIL","from":"t@example.org"});
    let (s, _) = call(&a, "POST", "/api/admin/smtp", Some(&t), cfg.clone()).await;
    assert_eq!(s, StatusCode::OK);
    let (_, g) = call(&a, "GET", "/api/admin/smtp", Some(&t), json!(null)).await;
    assert_eq!(g["configured"], true);
    assert!(!g.to_string().contains("TOPSECRETMAIL"));
    let (s, _) = call(
        &a,
        "POST",
        "/api/admin/smtp",
        Some(&t),
        json!({"host":"127.0.0.1","port":25,"user":"u","password":"p","from":"t@example.org"}),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    let (s, _) = call(
        &a,
        "POST",
        "/api/account/email",
        Some(&t),
        json!({"email":"a@x.org\r\nBcc: z@y.com"}),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    let (s, _) = call(
        &a,
        "POST",
        "/api/account/email",
        Some(&t),
        json!({"email":"me@example.org"}),
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let (s, _) = call(&a, "DELETE", "/api/admin/smtp", Some(&t), json!(null)).await;
    assert_eq!(s, StatusCode::OK);
}
