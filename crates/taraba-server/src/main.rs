use std::sync::RwLock;
use std::sync::{Arc, Mutex};
use taraba_server::{backend, extras, load_catalogs, open_db, router, AppState, Config};

fn env(k: &str, d: &str) -> String {
    std::env::var(k).unwrap_or_else(|_| d.to_string())
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();
    let data_dir = std::path::PathBuf::from(env("TARABA_DATA", "./data"));
    std::fs::create_dir_all(&data_dir).expect("data dir");
    let backend: Arc<dyn backend::Backend> = match env("TARABA_BACKEND", "docker").as_str() {
        "yunohost" => Arc::new(backend::YunoHostBackend),
        "podman" => Arc::new(backend::DockerBackend {
            bin: "podman".into(),
        }),
        _ => Arc::new(backend::DockerBackend {
            bin: "docker".into(),
        }),
    };
    let dirs: Vec<std::path::PathBuf> = env("TARABA_CATALOG", "./catalog")
        .split(':')
        .map(Into::into)
        .collect();
    let opt = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
    let state = Arc::new(AppState {
        db: Mutex::new(open_db(&data_dir.join("taraba.db").to_string_lossy())),
        backend,
        catalog: RwLock::new(load_catalogs(&dirs)),
        catalog_dirs: dirs,
        cfg: Config {
            data_dir,
            web_dir: env("TARABA_WEB", "./web").into(),
            base_domain: env("TARABA_DOMAIN", "localhost"),
            slots_per_user: env("TARABA_SLOTS", "10").parse().unwrap_or(10),
            open_registration: env("TARABA_OPEN_REG", "0") == "1",
            public_ip: opt("TARABA_PUBLIC_IP"),
            acme_email: opt("TARABA_ACME_EMAIL"),
            tls_cert: opt("TARABA_TLS_CERT"),
            tls_key: opt("TARABA_TLS_KEY"),
        },
    });
    extras::reload_catalog(&state);
    tokio::spawn(taraba_server::scheduler::run(state.clone()));
    let addr = env("TARABA_LISTEN", "127.0.0.1:8480");
    tracing::info!("TARABA listening on {addr}");
    let l = tokio::net::TcpListener::bind(&addr).await.expect("bind");
    axum::serve(l, router(state)).await.expect("serve");
}
