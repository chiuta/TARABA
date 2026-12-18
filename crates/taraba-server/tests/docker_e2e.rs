//! Real-container end-to-end test. Needs a running Docker daemon and network access to Docker Hub:
//!   cargo test -p taraba-server --test docker_e2e -- --ignored --nocapture
use axum::{body::Body, http::Request};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use std::process::Command;
use std::sync::{Arc, Mutex, RwLock};
use taraba_server::{backend::DockerBackend, load_catalogs, open_db, router, AppState, Config};
use tower::ServiceExt;

fn sh(args: &[&str]) -> String {
    let o = Command::new(args[0]).args(&args[1..]).output().unwrap();
    String::from_utf8_lossy(&o.stdout).trim().to_string()
}

async fn call(
    a: &axum::Router,
    m: &str,
    uri: &str,
    tok: Option<&str>,
    body: Value,
) -> (u16, Value) {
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
    let st = resp.status().as_u16();
    let b = resp.into_body().collect().await.unwrap().to_bytes();
    (st, serde_json::from_slice(&b).unwrap_or(Value::Null))
}

struct Cleanup;
impl Drop for Cleanup {
    fn drop(&mut self) {
        for n in ["taraba-wordpress-e2e", "taraba-wordpress-e2e-db"] {
            let _ = Command::new("docker").args(["rm", "-f", n]).output();
        }
        let _ = Command::new("docker")
            .args(["network", "rm", "taraba-net-e2e"])
            .output();
    }
}

#[tokio::test]
#[ignore]
async fn wordpress_with_database_runs_for_real() {
    let _c = Cleanup;
    for img in [
        "docker.io/library/wordpress:apache",
        "docker.io/library/mariadb:11",
    ] {
        sh(&["docker", "pull", "-q", img]);
    }
    let dir = std::env::temp_dir().join(format!("taraba-e2e-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let cat = std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../catalog"));
    let st = Arc::new(AppState {
        db: Mutex::new(open_db(":memory:")),
        backend: Arc::new(DockerBackend {
            bin: "docker".into(),
        }),
        catalog: RwLock::new(load_catalogs(std::slice::from_ref(&cat))),
        catalog_dirs: vec![cat],
        cfg: Config {
            data_dir: dir.clone(),
            web_dir: dir.clone(),
            base_domain: "example.org".into(),
            slots_per_user: 10,
            open_registration: false,
            public_ip: None,
            acme_email: None,
            tls_cert: None,
            tls_key: None,
        },
    });
    let a = router(st);
    call(
        &a,
        "POST",
        "/api/auth/register",
        None,
        json!({"name":"e2e","password":"correct-horse-1"}),
    )
    .await;
    let (_, v) = call(
        &a,
        "POST",
        "/api/auth/login",
        None,
        json!({"name":"e2e","password":"correct-horse-1"}),
    )
    .await;
    let t = v["token"].as_str().unwrap().to_string();

    let (s, inst) = call(
        &a,
        "POST",
        "/api/instances",
        Some(&t),
        json!({"app":"wordpress"}),
    )
    .await;
    assert_eq!(s, 200, "{inst}");
    let id = inst["id"].as_i64().unwrap();
    let port = 20000 + id;

    let names = sh(&["docker", "ps", "--format", "{{.Names}}"]);
    assert!(
        names.contains("taraba-wordpress-e2e-db")
            && names.lines().any(|l| l == "taraba-wordpress-e2e"),
        "{names}"
    );
    assert_eq!(
        sh(&[
            "docker",
            "inspect",
            "-f",
            "{{.HostConfig.Memory}}",
            "taraba-wordpress-e2e"
        ]),
        (512u64 * 1024 * 1024).to_string()
    );
    // bound to localhost only
    assert!(sh(&["docker", "port", "taraba-wordpress-e2e"]).contains("127.0.0.1"));

    // private network: the app resolves its database by alias
    let mut resolved = String::new();
    for _ in 0..20 {
        resolved = sh(&[
            "docker",
            "exec",
            "taraba-wordpress-e2e",
            "getent",
            "hosts",
            "wordpress-db",
        ]);
        if !resolved.is_empty() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_secs(1));
    }
    assert!(!resolved.is_empty(), "alias wordpress-db did not resolve");

    // WordPress only shows the installer when it could connect to MariaDB with the generated secret
    let mut ok = false;
    let mut last = String::new();
    for _ in 0..90 {
        last = sh(&[
            "curl",
            "-s",
            "-m",
            "5",
            "-i",
            &format!("http://127.0.0.1:{port}/"),
        ]);
        if last.contains("install.php") && !last.contains("database connection") {
            ok = true;
            break;
        }
        std::thread::sleep(std::time::Duration::from_secs(2));
    }
    assert!(
        ok,
        "WordPress never reached its installer. Last response:\n{last}\nDB logs:\n{}",
        sh(&["docker", "logs", "--tail", "15", "taraba-wordpress-e2e-db"])
    );

    let (_, sec) = call(
        &a,
        "GET",
        &format!("/api/instances/{id}/secrets"),
        Some(&t),
        json!(null),
    )
    .await;
    let pw = sec["DB_PASSWORD"].as_str().unwrap();
    assert_eq!(
        sh(&[
            "docker",
            "exec",
            "taraba-wordpress-e2e",
            "printenv",
            "WORDPRESS_DB_PASSWORD"
        ]),
        pw
    );

    // stop / start act on both containers
    call(
        &a,
        "POST",
        &format!("/api/instances/{id}/stop"),
        Some(&t),
        json!(null),
    )
    .await;
    assert!(!sh(&["docker", "ps", "--format", "{{.Names}}"]).contains("taraba-wordpress-e2e"));
    call(
        &a,
        "POST",
        &format!("/api/instances/{id}/start"),
        Some(&t),
        json!(null),
    )
    .await;
    assert!(sh(&["docker", "ps", "--format", "{{.Names}}"]).contains("taraba-wordpress-e2e-db"));

    // live stats come from the real `docker stats`
    let (st, r) = call(
        &a,
        "GET",
        &format!("/api/instances/{id}/stats"),
        Some(&t),
        json!(null),
    )
    .await;
    assert_eq!(st, 200, "{r}");
    assert_eq!(r["containers"].as_array().unwrap().len(), 2, "{r}");
    assert!(r["containers"][0]["mem_limit"].as_u64().unwrap() > 0);
    // exec without a shell, in the app and in the helper service
    let (st, r) = call(
        &a,
        "POST",
        &format!("/api/instances/{id}/exec"),
        Some(&t),
        json!({"cmd":["printenv","WORDPRESS_DB_HOST"]}),
    )
    .await;
    assert_eq!((st, r["exit"].as_i64()), (200, Some(0)), "{r}");
    assert!(
        r["output"].as_str().unwrap().contains("wordpress-db"),
        "{r}"
    );
    // real backup, then a real update pass (must not break a healthy instance), then restore
    let (st, r) = call(
        &a,
        "POST",
        &format!("/api/instances/{id}/backup"),
        Some(&t),
        json!(null),
    )
    .await;
    assert_eq!(st, 200, "{r}");
    let file = r["file"].as_str().unwrap().to_string();
    let (st, r) = call(
        &a,
        "POST",
        &format!("/api/instances/{id}/update"),
        Some(&t),
        json!(null),
    )
    .await;
    if st == 502 && r["error"].as_str().unwrap_or("").starts_with("pull ") {
        // registry refused (e.g. Docker Hub rate limit): the update must have aborted without touching anything
        eprintln!("registry unavailable, update path not exercised: {r}");
    } else {
        assert_eq!(st, 200, "{r}");
        assert_ne!(
            r["result"], "rolled_back",
            "healthy images must not roll back: {r}"
        );
    }
    assert!(sh(&["docker", "ps", "--format", "{{.Names}}"]).contains("taraba-wordpress-e2e-db"));
    let (st, r) = call(
        &a,
        "POST",
        &format!("/api/instances/{id}/restore"),
        Some(&t),
        json!({"file": file}),
    )
    .await;
    assert_eq!(st, 200, "{r}");
    // freeze stops everything and releases the slots; unfreeze brings it back
    let (st, _) = call(
        &a,
        "POST",
        &format!("/api/instances/{id}/freeze"),
        Some(&t),
        json!(null),
    )
    .await;
    assert_eq!(st, 200);
    assert!(!sh(&["docker", "ps", "--format", "{{.Names}}"]).contains("taraba-wordpress-e2e"));
    let (_, sy) = call(&a, "GET", "/api/system", Some(&t), json!(null)).await;
    assert_eq!(sy["slots_used"], 0);
    let (st, _) = call(
        &a,
        "POST",
        &format!("/api/instances/{id}/unfreeze"),
        Some(&t),
        json!(null),
    )
    .await;
    assert_eq!(st, 200);
    assert!(sh(&["docker", "ps", "--format", "{{.Names}}"]).contains("taraba-wordpress-e2e-db"));

    // delete removes both containers, keeps the data on disk
    let (s, _) = call(
        &a,
        "DELETE",
        &format!("/api/instances/{id}"),
        Some(&t),
        json!(null),
    )
    .await;
    assert_eq!(s, 200);
    assert!(!sh(&["docker", "ps", "-a", "--format", "{{.Names}}"]).contains("taraba-wordpress-e2e"));
    assert!(dir.join("instances/wordpress-e2e/svc-db/vol0").is_dir());
}
