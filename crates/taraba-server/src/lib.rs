//! TARABA server: REST API for app hosting on a single box (YunoHost or plain Linux).

pub mod admin;
pub mod apps;
pub mod auth;
pub mod backend;
pub mod extras;
pub mod mail;
pub mod monitor;
pub mod offsite;
pub mod scheduler;
pub mod sftp;
pub mod terminal;
pub mod tokens;
pub mod updater;

use axum::{
    body::Body,
    extract::{Request, State},
    http::{header, HeaderMap, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
    routing::{delete, get, post},
    Json, Router,
};
use backend::Backend;
use rusqlite::{params, Connection, OptionalExtension};
use serde::Deserialize;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, RwLock};
use taraba_core::{valid_id, Manifest};

pub struct Config {
    pub data_dir: PathBuf,
    pub web_dir: PathBuf,
    pub base_domain: String,
    pub slots_per_user: u32,
    /// If false, only the very first account (admin) can be created.
    pub open_registration: bool,
    /// Public IPv4/IPv6 of this box; custom domains must resolve to it.
    pub public_ip: Option<String>,
    /// Contact e-mail for Let's Encrypt; enables certificate issuance.
    pub acme_email: Option<String>,
    /// Certificate used for managed `<app>.<user>.<domain>` hosts (e.g. a wildcard).
    pub tls_cert: Option<String>,
    pub tls_key: Option<String>,
}

pub struct AppState {
    pub db: Mutex<Connection>,
    pub backend: Arc<dyn Backend>,
    pub catalog: RwLock<Vec<Manifest>>,
    /// Built-in catalog directories (git sources are added under data_dir/sources).
    pub catalog_dirs: Vec<PathBuf>,
    pub cfg: Config,
}
pub type S = Arc<AppState>;

pub struct ApiError(pub StatusCode, pub String);
impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.0, Json(json!({ "error": self.1 }))).into_response()
    }
}
impl From<rusqlite::Error> for ApiError {
    fn from(e: rusqlite::Error) -> Self {
        ApiError(StatusCode::INTERNAL_SERVER_ERROR, e.to_string())
    }
}
impl From<taraba_core::CoreError> for ApiError {
    fn from(e: taraba_core::CoreError) -> Self {
        ApiError(StatusCode::BAD_REQUEST, e.to_string())
    }
}
pub(crate) fn err<T>(c: StatusCode, m: &str) -> Result<T, ApiError> {
    Err(ApiError(c, m.to_string()))
}
pub(crate) fn be(e: String) -> ApiError {
    ApiError(StatusCode::BAD_GATEWAY, e)
}
pub(crate) type R = Result<Json<Value>, ApiError>;

/// Add columns introduced after 0.1 to databases created by older versions.
fn migrate(c: &Connection) {
    for q in [
        "ALTER TABLE users ADD COLUMN webhook TEXT",
        "ALTER TABLE users ADD COLUMN viewer INTEGER NOT NULL DEFAULT 0",
        "ALTER TABLE users ADD COLUMN slots INTEGER",
        "ALTER TABLE users ADD COLUMN email TEXT",
        "ALTER TABLE instances ADD COLUMN backup_every INTEGER NOT NULL DEFAULT 0",
        "ALTER TABLE instances ADD COLUMN backup_keep INTEGER NOT NULL DEFAULT 7",
        "ALTER TABLE instances ADD COLUMN last_backup INTEGER NOT NULL DEFAULT 0",
        "ALTER TABLE instances ADD COLUMN last_error TEXT NOT NULL DEFAULT ''",
        "ALTER TABLE instances ADD COLUMN auto_update INTEGER NOT NULL DEFAULT 0",
        "ALTER TABLE instances ADD COLUMN last_update_check INTEGER NOT NULL DEFAULT 0",
        "ALTER TABLE instances ADD COLUMN update_result TEXT NOT NULL DEFAULT ''",
    ] {
        let _ = c.execute(q, []); // "duplicate column" on current databases is expected
    }
}

pub fn open_db(path: &str) -> Connection {
    let c = Connection::open(path).expect("db");
    c.execute_batch(
        "CREATE TABLE IF NOT EXISTS users(id INTEGER PRIMARY KEY, name TEXT UNIQUE NOT NULL, pass TEXT NOT NULL,
            totp TEXT, totp_on INTEGER NOT NULL DEFAULT 0, is_admin INTEGER NOT NULL DEFAULT 0,
            webhook TEXT, viewer INTEGER NOT NULL DEFAULT 0, slots INTEGER, email TEXT);
         CREATE TABLE IF NOT EXISTS settings(k TEXT PRIMARY KEY, v TEXT NOT NULL);
         CREATE TABLE IF NOT EXISTS sessions(th TEXT PRIMARY KEY, user_id INTEGER NOT NULL, created INTEGER NOT NULL);
         CREATE TABLE IF NOT EXISTS instances(id INTEGER PRIMARY KEY, user_id INTEGER NOT NULL, name TEXT UNIQUE NOT NULL,
            app_id TEXT NOT NULL, boost INTEGER NOT NULL DEFAULT 0, status TEXT NOT NULL DEFAULT 'running',
            variant TEXT NOT NULL DEFAULT '', version TEXT NOT NULL DEFAULT '',
            backup_every INTEGER NOT NULL DEFAULT 0, backup_keep INTEGER NOT NULL DEFAULT 7,
            last_backup INTEGER NOT NULL DEFAULT 0, last_error TEXT NOT NULL DEFAULT '',
            auto_update INTEGER NOT NULL DEFAULT 0, last_update_check INTEGER NOT NULL DEFAULT 0,
            update_result TEXT NOT NULL DEFAULT '');
         CREATE TABLE IF NOT EXISTS custom_apps(user_id INTEGER NOT NULL, app_id TEXT NOT NULL, json TEXT NOT NULL,
            PRIMARY KEY(user_id, app_id));
         CREATE TABLE IF NOT EXISTS idempotency(k TEXT NOT NULL, user_id INTEGER NOT NULL, status INTEGER NOT NULL,
            body TEXT NOT NULL, created INTEGER NOT NULL, PRIMARY KEY(k, user_id));
         CREATE TABLE IF NOT EXISTS domains(id INTEGER PRIMARY KEY, instance_id INTEGER NOT NULL,
            domain TEXT UNIQUE NOT NULL, verified INTEGER NOT NULL DEFAULT 0, cert INTEGER NOT NULL DEFAULT 0);
         CREATE TABLE IF NOT EXISTS sources(url TEXT PRIMARY KEY);
         CREATE TABLE IF NOT EXISTS instance_secrets(instance_id INTEGER NOT NULL, name TEXT NOT NULL, value TEXT NOT NULL,
            PRIMARY KEY(instance_id, name));",
    )
    .expect("schema");
    tokens::create_tables(&c);
    admin::create_tables(&c);
    monitor::create_tables(&c);
    migrate(&c);
    c
}

pub struct User {
    pub id: i64,
    pub name: String,
    pub admin: bool,
}

pub(crate) fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

pub(crate) fn authed(s: &S, h: &HeaderMap) -> Result<User, ApiError> {
    let tok = h
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .ok_or(ApiError(StatusCode::UNAUTHORIZED, "missing token".into()))?;
    tokens::lookup(s, tok)
        .map(|(id, name, admin, _)| User { id, name, admin })
        .ok_or(ApiError(
            StatusCode::UNAUTHORIZED,
            "invalid or expired token".into(),
        ))
}

#[derive(Deserialize)]
struct Cred {
    name: String,
    password: String,
    totp: Option<String>,
}

async fn register(State(s): State<S>, Json(c): Json<Cred>) -> R {
    valid_id(&c.name)?;
    if c.password.len() < 10 {
        return err(StatusCode::BAD_REQUEST, "password must have >= 10 chars");
    }
    let db = s.db.lock().unwrap();
    let n: i64 = db.query_row("SELECT COUNT(*) FROM users", [], |r| r.get(0))?;
    if n > 0 && !s.cfg.open_registration {
        return err(StatusCode::FORBIDDEN, "registration closed");
    }
    let r = db.execute(
        "INSERT INTO users(name,pass,is_admin) VALUES(?1,?2,?3)",
        params![c.name, auth::hash_password(&c.password), (n == 0) as i64],
    );
    if r.is_err() {
        return err(StatusCode::CONFLICT, "name taken");
    }
    Ok(Json(json!({ "ok": true, "admin": n == 0 })))
}

async fn login(State(s): State<S>, Json(c): Json<Cred>) -> R {
    let db = s.db.lock().unwrap();
    let row: Option<(i64, String, Option<String>, i64)> = db
        .query_row(
            "SELECT id,pass,totp,totp_on FROM users WHERE name=?1",
            [&c.name],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .optional()?;
    let bad = || err(StatusCode::UNAUTHORIZED, "bad credentials");
    let Some((id, hash, secret, on)) = row else {
        return bad();
    };
    if !auth::verify_password(&c.password, &hash) {
        return bad();
    }
    if on == 1 {
        let ok = match (&secret, &c.totp) {
            (Some(sec), Some(code)) => auth::totp_check(sec, code, now()),
            _ => false,
        };
        if !ok {
            return err(StatusCode::UNAUTHORIZED, "totp required or invalid");
        }
    }
    let tok = auth::new_token();
    db.execute(
        "INSERT INTO sessions VALUES(?1,?2,?3)",
        params![auth::token_hash(&tok), id, now() as i64],
    )?;
    Ok(Json(json!({ "token": tok })))
}

async fn totp_setup(State(s): State<S>, h: HeaderMap) -> R {
    let u = authed(&s, &h)?;
    let sec = auth::new_totp_secret();
    s.db.lock().unwrap().execute(
        "UPDATE users SET totp=?1,totp_on=0 WHERE id=?2",
        params![sec, u.id],
    )?;
    let uri = format!(
        "otpauth://totp/TARABA:{}?secret={}&issuer=TARABA",
        u.name, sec
    );
    Ok(Json(json!({ "secret": sec, "uri": uri })))
}

#[derive(Deserialize)]
struct Code {
    code: String,
}

async fn totp_enable(State(s): State<S>, h: HeaderMap, Json(c): Json<Code>) -> R {
    let u = authed(&s, &h)?;
    let db = s.db.lock().unwrap();
    let sec: Option<String> =
        db.query_row("SELECT totp FROM users WHERE id=?1", [u.id], |r| r.get(0))?;
    match sec {
        Some(sec) if auth::totp_check(&sec, &c.code, now()) => {
            db.execute("UPDATE users SET totp_on=1 WHERE id=?1", [u.id])?;
            Ok(Json(json!({ "ok": true })))
        }
        _ => err(StatusCode::BAD_REQUEST, "invalid code"),
    }
}

/// Look up an app: global catalog first, then the user's own apps.
pub(crate) fn find_app(s: &S, uid: i64, id: &str) -> Option<Manifest> {
    if let Some(m) = s.catalog.read().unwrap().iter().find(|m| m.id == id) {
        return Some(m.clone());
    }
    let j: Option<String> =
        s.db.lock()
            .unwrap()
            .query_row(
                "SELECT json FROM custom_apps WHERE user_id=?1 AND app_id=?2",
                params![uid, id],
                |r| r.get(0),
            )
            .optional()
            .ok()
            .flatten();
    j.and_then(|j| serde_json::from_str(&j).ok())
}

pub(crate) fn inst_dir(s: &S, name: &str) -> PathBuf {
    s.cfg.data_dir.join("instances").join(name)
}

/// Replays the stored response when a POST repeats the same `Idempotency-Key` on the same path.
async fn idem(State(s): State<S>, req: Request, next: Next) -> Response {
    let path = req.uri().path().to_string();
    let key = req
        .headers()
        .get("idempotency-key")
        .and_then(|v| v.to_str().ok())
        .map(str::to_string);
    let ct = req
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();
    let Some(key) = key.filter(|k| {
        req.method() == axum::http::Method::POST
            && !k.is_empty()
            && k.len() <= 128
            && k.chars().all(|c| c.is_ascii_graphic())
            && !ct.starts_with("multipart/")
            && !path.starts_with("/api/auth/")
    }) else {
        return next.run(req).await;
    };
    let Ok(u) = authed(&s, req.headers()) else {
        return next.run(req).await;
    };
    let k = format!("{path} {key}");
    let cached: Option<(i64, String)> =
        s.db.lock()
            .unwrap()
            .query_row(
                "SELECT status,body FROM idempotency WHERE k=?1 AND user_id=?2",
                params![k, u.id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
            .ok()
            .flatten();
    if let Some((st, body)) = cached {
        let mut r = Response::new(Body::from(body));
        *r.status_mut() = StatusCode::from_u16(st as u16).unwrap_or(StatusCode::OK);
        r.headers_mut()
            .insert(header::CONTENT_TYPE, "application/json".parse().unwrap());
        r.headers_mut()
            .insert("idempotent-replay", "true".parse().unwrap());
        return r;
    }
    let resp = next.run(req).await;
    let (parts, body) = resp.into_parts();
    let bytes = axum::body::to_bytes(body, 1 << 20)
        .await
        .unwrap_or_default();
    if parts.status.as_u16() < 500 {
        let _ = s.db.lock().unwrap().execute(
            "INSERT OR IGNORE INTO idempotency VALUES(?1,?2,?3,?4,?5)",
            params![
                k,
                u.id,
                parts.status.as_u16() as i64,
                String::from_utf8_lossy(&bytes).into_owned(),
                now() as i64
            ],
        );
    }
    Response::from_parts(parts, Body::from(bytes))
}

pub fn router(state: S) -> Router {
    let web = tower_http::services::ServeDir::new(&state.cfg.web_dir);
    Router::new()
        .route("/api/auth/register", post(register))
        .route("/api/auth/login", post(login))
        .route("/api/auth/totp/setup", post(totp_setup))
        .route("/api/auth/totp/enable", post(totp_enable))
        .route("/api/catalog", get(apps::catalog))
        .route("/api/system", get(apps::system))
        .route(
            "/api/custom-apps",
            get(apps::custom_list).post(apps::custom_create),
        )
        .route("/api/custom-apps/compose", post(apps::custom_compose))
        .route("/api/custom-apps/{id}", delete(apps::custom_delete))
        .route(
            "/api/instances",
            get(apps::list_instances).post(apps::create_instance),
        )
        .route("/api/instances/{id}", delete(apps::delete_instance))
        .route("/api/instances/{id}/boost", post(apps::set_boost))
        .route("/api/instances/{id}/version", post(apps::set_version))
        .route("/api/instances/{id}/logs", get(apps::logs))
        .route("/api/instances/{id}/secrets", get(apps::secrets))
        .route(
            "/api/instances/{id}/files",
            get(apps::files_list).post(apps::files_upload),
        )
        .route(
            "/api/instances/{id}/files/download",
            get(apps::files_download),
        )
        .route("/api/instances/{id}/backup", post(extras::backup))
        .route("/api/instances/{id}/backups", get(extras::backups_list))
        .route(
            "/api/admin/sftp",
            post(sftp::set).get(sftp::get).delete(sftp::clear),
        )
        .route(
            "/api/admin/offsite",
            post(offsite::set).get(offsite::get).delete(offsite::clear),
        )
        .route("/api/instances/{id}/terminal", get(terminal::terminal))
        .route(
            "/api/admin/users",
            post(admin::user_create).get(admin::user_list),
        )
        .route(
            "/api/admin/users/{id}",
            axum::routing::delete(admin::user_delete),
        )
        .route("/api/admin/users/{id}/slots", post(admin::user_slots_set))
        .route("/api/admin/audit", get(admin::audit_list))
        .route(
            "/api/external",
            post(admin::link_create).get(admin::link_list),
        )
        .route(
            "/api/external/{id}",
            axum::routing::delete(admin::link_delete),
        )
        .route("/api/account/webhook/test", post(scheduler::webhook_test))
        .route("/api/instances/{id}/stats", get(monitor::stats))
        .route("/api/instances/{id}/actions", get(apps::list_actions))
        .route("/api/instances/{id}/actions/{aid}", post(apps::run_action))
        .route("/api/auth/logout", post(tokens::logout))
        .route("/api/tokens", post(tokens::create).get(tokens::list))
        .route("/api/tokens/{id}", axum::routing::delete(tokens::revoke))
        .route(
            "/api/instances/{id}/schedule",
            post(scheduler::schedule_set),
        )
        .route("/api/instances/{id}/update", post(updater::update_now))
        .route(
            "/api/instances/{id}/auto-update",
            post(updater::auto_update_set),
        )
        .route("/api/instances/{id}/exec", post(apps::exec))
        .route("/api/account/webhook", post(scheduler::webhook_set))
        .route("/api/account/email", post(mail::email_set))
        .route("/api/account/email/test", post(mail::email_test))
        .route(
            "/api/admin/smtp",
            post(mail::set).get(mail::get).delete(mail::clear),
        )
        .route("/api/instances/{id}/restore", post(extras::restore))
        .route(
            "/api/instances/{id}/domains",
            get(extras::domains_list).post(extras::domain_add),
        )
        .route("/api/instances/{id}/{act}", post(apps::action))
        .route("/api/domains/{id}", delete(extras::domain_delete))
        .route("/api/domains/{id}/verify", post(extras::domain_verify))
        .route("/api/domains/{id}/cert", post(extras::domain_cert))
        .route(
            "/api/backup/platform",
            get(extras::platform_list).post(extras::platform_backup),
        )
        .route(
            "/api/sources",
            get(extras::sources_list).post(extras::source_add),
        )
        .route("/api/sources/reload", post(extras::sources_reload))
        .route("/api/proxy/nginx", get(extras::proxy_conf))
        .fallback_service(web)
        .layer(axum::middleware::from_fn_with_state(state.clone(), idem))
        .layer(axum::middleware::from_fn_with_state(
            state.clone(),
            tokens::scope_guard,
        ))
        .layer(axum::middleware::from_fn_with_state(
            state.clone(),
            admin::audit_mw,
        ))
        .with_state(state)
}

pub fn load_catalog(dir: &std::path::Path) -> Vec<Manifest> {
    let mut v = vec![];
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            if e.path().extension().and_then(|x| x.to_str()) == Some("toml") {
                match std::fs::read_to_string(e.path())
                    .map_err(|e| e.to_string())
                    .and_then(|s| Manifest::parse(&s).map_err(|e| e.to_string()))
                {
                    Ok(m) => v.push(m),
                    Err(er) => tracing::warn!("skipping {:?}: {er}", e.path()),
                }
            }
        }
    }
    v.sort_by(|a, b| a.id.cmp(&b.id));
    v
}

pub fn load_catalogs(dirs: &[PathBuf]) -> Vec<Manifest> {
    let mut all: Vec<Manifest> = vec![];
    for d in dirs {
        for m in load_catalog(d) {
            if !all.iter().any(|x| x.id == m.id) {
                all.push(m);
            } // first source wins
        }
    }
    all.sort_by(|a, b| a.id.cmp(&b.id));
    all
}
