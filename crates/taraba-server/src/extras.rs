//! Backups and restore, platform backup, custom domains + ACME, external catalog sources, nginx config.

use crate::apps::get_inst;
use crate::{authed, be, err, inst_dir, load_catalogs, now, ApiError, R, S};
use axum::{
    extract::{Path, State},
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use rusqlite::{params, OptionalExtension};
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use taraba_core::{instance_host, valid_domain};
use tokio::process::Command;

// ---------- instance backups ----------

/// `<name>-<unix ts>.tgz` -> ts. Strict, so `app-user-2-1.tgz` never matches instance `app-user`.
pub fn backup_ts(instance: &str, file: &str) -> Option<u64> {
    let rest = file
        .strip_prefix(instance)?
        .strip_prefix('-')?
        .strip_suffix(".tgz")?;
    if rest.is_empty() || !rest.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    rest.parse().ok()
}

async fn run(bin: &str, args: &[String]) -> Result<String, String> {
    let out = Command::new(bin)
        .args(args)
        .output()
        .await
        .map_err(|e| format!("{bin}: {e}"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).into_owned())
    }
}

/// Create `<name>-<ts>.tgz` in the backups dir; returns the file name.
pub async fn make_backup(s: &S, name: &str) -> Result<String, String> {
    let bdir = s.cfg.data_dir.join("backups");
    tokio::fs::create_dir_all(&bdir)
        .await
        .map_err(|e| e.to_string())?;
    let fname = format!("{}-{}.tgz", name, now());
    let file = bdir.join(&fname);
    run(
        "tar",
        &[
            "czf".into(),
            file.to_string_lossy().into_owned(),
            "-C".into(),
            inst_dir(s, name).to_string_lossy().into_owned(),
            ".".into(),
        ],
    )
    .await?;
    Ok(fname)
}

/// Backups of one instance, newest first.
pub async fn list_backup_files(s: &S, name: &str) -> Vec<(u64, String)> {
    let mut out = vec![];
    if let Ok(mut rd) = tokio::fs::read_dir(s.cfg.data_dir.join("backups")).await {
        while let Ok(Some(e)) = rd.next_entry().await {
            let f = e.file_name().to_string_lossy().into_owned();
            if let Some(ts) = backup_ts(name, &f) {
                out.push((ts, f));
            }
        }
    }
    out.sort_by_key(|b| std::cmp::Reverse(b.0));
    out
}

pub async fn backup(State(s): State<S>, h: HeaderMap, Path(id): Path<i64>) -> R {
    let u = authed(&s, &h)?;
    let i = get_inst(&s, u.id, id)?;
    let fname = make_backup(&s, &i.name).await.map_err(be)?;
    let off = crate::offsite::load(&s).is_some() || crate::sftp::load(&s).is_some();
    let up = if off {
        crate::offsite::upload(&s, &fname).await.err()
    } else {
        None
    };
    Ok(Json(
        json!({ "file": fname, "offsite": if !off { "off" } else if up.is_none() { "ok" } else { "failed" }, "offsite_error": up }),
    ))
}

pub async fn backups_list(State(s): State<S>, h: HeaderMap, Path(id): Path<i64>) -> R {
    let u = authed(&s, &h)?;
    let i = get_inst(&s, u.id, id)?;
    let mut out = vec![];
    for (ts, f) in list_backup_files(&s, &i.name).await {
        let size = tokio::fs::metadata(s.cfg.data_dir.join("backups").join(&f))
            .await
            .map(|m| m.len())
            .unwrap_or(0);
        out.push(json!({ "file": f, "created": ts, "size": size }));
    }
    Ok(Json(Value::Array(out)))
}

#[derive(Deserialize)]
pub struct RestoreBody {
    file: String,
}

/// Extract a backup into a temp dir and swap it in; the previous data is kept as `<name>.old-<ts>`.
/// Returns the name of the directory holding the previous data. Containers must already be stopped.
pub async fn restore_files(s: &S, name: &str, file: &str) -> Result<String, String> {
    let archive = s.cfg.data_dir.join("backups").join(file);
    if !archive.is_file() {
        return Err("no such backup".into());
    }
    let live = inst_dir(s, name);
    let tmp = live.with_file_name(format!("{name}.restore"));
    let old_name = format!("{name}.old-{}", now());
    let old = live.with_file_name(&old_name);
    let _ = tokio::fs::remove_dir_all(&tmp).await;
    tokio::fs::create_dir_all(&tmp)
        .await
        .map_err(|e| e.to_string())?;
    if let Err(e) = run(
        "tar",
        &[
            "xzf".into(),
            archive.to_string_lossy().into_owned(),
            "-C".into(),
            tmp.to_string_lossy().into_owned(),
            "--no-same-owner".into(),
        ],
    )
    .await
    {
        let _ = tokio::fs::remove_dir_all(&tmp).await;
        return Err(e);
    }
    if live.exists() {
        tokio::fs::rename(&live, &old)
            .await
            .map_err(|e| e.to_string())?;
    }
    tokio::fs::rename(&tmp, &live)
        .await
        .map_err(|e| e.to_string())?;
    Ok(old_name)
}

pub async fn restore(
    State(s): State<S>,
    h: HeaderMap,
    Path(id): Path<i64>,
    Json(b): Json<RestoreBody>,
) -> R {
    let u = authed(&s, &h)?;
    let i = get_inst(&s, u.id, id)?;
    crate::apps::not_frozen(&i)?;
    if backup_ts(&i.name, &b.file).is_none() {
        return err(StatusCode::BAD_REQUEST, "not a backup of this instance");
    }
    if !s.cfg.data_dir.join("backups").join(&b.file).is_file() {
        return err(StatusCode::NOT_FOUND, "no such backup");
    }
    let names = crate::apps::container_names(&s, u.id, &i);
    for n in &names {
        let _ = s.backend.stop(n).await;
    }
    let old = restore_files(&s, &i.name, &b.file).await.map_err(be)?;
    for n in names.iter().rev() {
        s.backend.start(n).await.map_err(be)?;
    }
    s.db.lock()
        .unwrap()
        .execute("UPDATE instances SET status='running' WHERE id=?1", [id])?;
    Ok(Json(json!({ "restored": b.file, "previous_data": old })))
}

// ---------- platform backup (users, sessions, instances, domains) ----------

pub async fn platform_backup(State(s): State<S>, h: HeaderMap) -> R {
    let u = authed(&s, &h)?;
    if !u.admin {
        return err(StatusCode::FORBIDDEN, "admin only");
    }
    let bdir = s.cfg.data_dir.join("backups");
    tokio::fs::create_dir_all(&bdir)
        .await
        .map_err(|e| be(e.to_string()))?;
    let fname = format!("platform-{}.db", now());
    let path = bdir.join(&fname).to_string_lossy().into_owned();
    if path.contains('\'') {
        return err(StatusCode::INTERNAL_SERVER_ERROR, "unsafe data dir path");
    }
    s.db.lock()
        .unwrap()
        .execute(&format!("VACUUM INTO '{path}'"), [])?;
    Ok(Json(json!({ "file": fname })))
}

pub async fn platform_list(State(s): State<S>, h: HeaderMap) -> R {
    let u = authed(&s, &h)?;
    if !u.admin {
        return err(StatusCode::FORBIDDEN, "admin only");
    }
    let mut v: Vec<String> = vec![];
    if let Ok(mut rd) = tokio::fs::read_dir(s.cfg.data_dir.join("backups")).await {
        while let Ok(Some(e)) = rd.next_entry().await {
            let f = e.file_name().to_string_lossy().into_owned();
            if f.starts_with("platform-") && f.ends_with(".db") {
                v.push(f);
            }
        }
    }
    v.sort();
    Ok(Json(json!(v)))
}

// ---------- custom domains + ACME ----------

#[derive(Deserialize)]
pub struct DomainBody {
    domain: String,
}

pub async fn domain_add(
    State(s): State<S>,
    h: HeaderMap,
    Path(id): Path<i64>,
    Json(b): Json<DomainBody>,
) -> R {
    let u = authed(&s, &h)?;
    let _ = get_inst(&s, u.id, id)?;
    let d = b.domain.trim().trim_end_matches('.').to_lowercase();
    valid_domain(&d)?;
    let base = &s.cfg.base_domain;
    if d == *base || d.ends_with(&format!(".{base}")) {
        return err(
            StatusCode::BAD_REQUEST,
            "that domain belongs to the platform",
        );
    }
    let n: i64 = s.db.lock().unwrap().query_row(
        "SELECT COUNT(*) FROM domains WHERE instance_id=?1",
        [id],
        |r| r.get(0),
    )?;
    if n >= 5 {
        return err(StatusCode::BAD_REQUEST, "at most 5 domains per app");
    }
    let ins = s.db.lock().unwrap().execute(
        "INSERT INTO domains(instance_id,domain) VALUES(?1,?2)",
        params![id, d],
    );
    if ins.is_err() {
        return err(StatusCode::CONFLICT, "domain already in use");
    }
    let did = s.db.lock().unwrap().last_insert_rowid();
    Ok(Json(json!({ "id": did, "domain": d, "verified": false,
        "dns": { "type": "A", "value": s.cfg.public_ip } })))
}

pub async fn domains_list(State(s): State<S>, h: HeaderMap, Path(id): Path<i64>) -> R {
    let u = authed(&s, &h)?;
    let _ = get_inst(&s, u.id, id)?;
    let db = s.db.lock().unwrap();
    let mut st =
        db.prepare("SELECT id,domain,verified,cert FROM domains WHERE instance_id=?1 ORDER BY id")?;
    let rows = st.query_map([id], |r| {
        Ok(
            json!({ "id": r.get::<_, i64>(0)?, "domain": r.get::<_, String>(1)?,
        "verified": r.get::<_, i64>(2)? == 1, "cert": r.get::<_, i64>(3)? == 1 }),
        )
    })?;
    Ok(Json(Value::Array(rows.collect::<Result<_, _>>()?)))
}

/// (domain, verified, cert) of a domain owned by `uid`.
fn owned_domain(s: &S, uid: i64, did: i64) -> Result<(String, bool, bool), ApiError> {
    s.db.lock().unwrap().query_row(
        "SELECT d.domain,d.verified,d.cert FROM domains d JOIN instances i ON i.id=d.instance_id WHERE d.id=?1 AND i.user_id=?2",
        [did, uid], |r| Ok((r.get(0)?, r.get::<_, i64>(1)? == 1, r.get::<_, i64>(2)? == 1)))
        .optional()?.ok_or(ApiError(StatusCode::NOT_FOUND, "no such domain".into()))
}

pub async fn domain_delete(State(s): State<S>, h: HeaderMap, Path(did): Path<i64>) -> R {
    let u = authed(&s, &h)?;
    owned_domain(&s, u.id, did)?;
    s.db.lock()
        .unwrap()
        .execute("DELETE FROM domains WHERE id=?1", [did])?;
    Ok(Json(json!({ "ok": true })))
}

/// The domain must resolve to this box before it is served or gets a certificate.
pub async fn domain_verify(State(s): State<S>, h: HeaderMap, Path(did): Path<i64>) -> R {
    let u = authed(&s, &h)?;
    let (domain, _, _) = owned_domain(&s, u.id, did)?;
    let Some(ip) = s.cfg.public_ip.clone() else {
        return err(
            StatusCode::BAD_REQUEST,
            "TARABA_PUBLIC_IP is not configured",
        );
    };
    let addrs: Vec<String> = tokio::net::lookup_host((domain.as_str(), 80))
        .await
        .map(|it| it.map(|a| a.ip().to_string()).collect())
        .unwrap_or_default();
    if !addrs.contains(&ip) {
        return err(
            StatusCode::BAD_REQUEST,
            &format!(
                "{domain} does not resolve to {ip} (found: {})",
                addrs.join(", ")
            ),
        );
    }
    s.db.lock()
        .unwrap()
        .execute("UPDATE domains SET verified=1 WHERE id=?1", [did])?;
    Ok(Json(json!({ "verified": true })))
}

pub async fn domain_cert(State(s): State<S>, h: HeaderMap, Path(did): Path<i64>) -> R {
    let u = authed(&s, &h)?;
    let (domain, verified, _) = owned_domain(&s, u.id, did)?;
    if !verified {
        return err(StatusCode::BAD_REQUEST, "verify the domain first");
    }
    let Some(mail) = s.cfg.acme_email.clone() else {
        return err(
            StatusCode::BAD_REQUEST,
            "TARABA_ACME_EMAIL is not configured",
        );
    };
    if !mail.contains('@') || mail.starts_with('-') || mail.contains(char::is_whitespace) {
        return err(
            StatusCode::INTERNAL_SERVER_ERROR,
            "invalid TARABA_ACME_EMAIL",
        );
    }
    let webroot = s.cfg.data_dir.join("acme");
    tokio::fs::create_dir_all(&webroot)
        .await
        .map_err(|e| be(e.to_string()))?;
    run(
        "certbot",
        &[
            "certonly".into(),
            "--webroot".into(),
            "-w".into(),
            webroot.to_string_lossy().into_owned(),
            "-d".into(),
            domain,
            "--non-interactive".into(),
            "--agree-tos".into(),
            "-m".into(),
            mail,
        ],
    )
    .await
    .map_err(be)?;
    s.db.lock()
        .unwrap()
        .execute("UPDATE domains SET cert=1 WHERE id=?1", [did])?;
    Ok(Json(json!({ "cert": true })))
}

// ---------- nginx ----------

pub struct NginxEntry {
    pub host: String,
    pub port: u16,
    /// (certificate, key) paths; None = plain HTTP only (custom domain before issuance)
    /// or certificates supplied elsewhere (managed host without TARABA_TLS_CERT).
    pub cert: Option<(String, String)>,
    pub custom: bool,
}

fn proxy_block(port: u16) -> String {
    format!("  location / {{\n    proxy_pass http://127.0.0.1:{port};\n    proxy_set_header Host $host;\n    proxy_set_header X-Forwarded-Proto $scheme;\n    proxy_http_version 1.1;\n    proxy_set_header Upgrade $http_upgrade;\n    proxy_set_header Connection \"upgrade\";\n  }}\n")
}

pub fn render_nginx(entries: &[NginxEntry], webroot: &str) -> String {
    let mut o = String::new();
    for e in entries {
        let acme = format!("  location /.well-known/acme-challenge/ {{ root {webroot}; }}\n");
        match (&e.cert, e.custom) {
            (Some((c, k)), _) => {
                o += &format!("server {{\n  listen 80;\n  server_name {};\n{acme}  location / {{ return 301 https://$host$request_uri; }}\n}}\n", e.host);
                o += &format!("server {{\n  listen 443 ssl;\n  server_name {};\n  ssl_certificate {c};\n  ssl_certificate_key {k};\n{}}}\n", e.host, proxy_block(e.port));
            }
            (None, true) => {
                // No certificate yet: serve over HTTP so the ACME challenge and the site both work.
                o += &format!(
                    "server {{\n  listen 80;\n  server_name {};\n{acme}{}}}\n",
                    e.host,
                    proxy_block(e.port)
                );
            }
            (None, false) => {
                // Managed host whose certificate comes from the platform (YunoHost) configuration.
                o += &format!(
                    "server {{\n  listen 443 ssl;\n  server_name {};\n{}}}\n",
                    e.host,
                    proxy_block(e.port)
                );
            }
        }
    }
    o
}

pub async fn proxy_conf(State(s): State<S>, h: HeaderMap) -> Result<Response, ApiError> {
    let u = authed(&s, &h)?;
    if !u.admin {
        return err(StatusCode::FORBIDDEN, "admin only");
    }
    let mut entries = vec![];
    {
        let db = s.db.lock().unwrap();
        let mut st = db.prepare(
            "SELECT i.id,i.app_id,u.name FROM instances i JOIN users u ON u.id=i.user_id",
        )?;
        let rows: Vec<(i64, String, String)> = st
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
            .collect::<Result<_, _>>()?;
        for (id, app, user) in rows {
            entries.push(NginxEntry {
                host: instance_host(&app, &user, &s.cfg.base_domain),
                port: 20000 + id as u16,
                cert: s.cfg.tls_cert.clone().zip(s.cfg.tls_key.clone()),
                custom: false,
            });
        }
        let mut st =
            db.prepare("SELECT d.instance_id,d.domain,d.cert FROM domains d WHERE d.verified=1")?;
        let rows: Vec<(i64, String, i64)> = st
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
            .collect::<Result<_, _>>()?;
        for (iid, dom, cert) in rows {
            let c = (cert == 1).then(|| {
                (
                    format!("/etc/letsencrypt/live/{dom}/fullchain.pem"),
                    format!("/etc/letsencrypt/live/{dom}/privkey.pem"),
                )
            });
            entries.push(NginxEntry {
                host: dom,
                port: 20000 + iid as u16,
                cert: c,
                custom: true,
            });
        }
    }
    let webroot = s.cfg.data_dir.join("acme").to_string_lossy().into_owned();
    Ok((
        [(header::CONTENT_TYPE, "text/plain")],
        render_nginx(&entries, &webroot),
    )
        .into_response())
}

// ---------- external catalog sources (git) ----------

pub fn valid_source_url(u: &str) -> bool {
    u.starts_with("https://")
        && u.len() <= 200
        && !u.contains("..")
        && u.chars()
            .all(|c| c.is_ascii_alphanumeric() || "-._~/:".contains(c))
}

pub fn source_dir(s: &S, url: &str) -> std::path::PathBuf {
    s.cfg
        .data_dir
        .join("sources")
        .join(&hex::encode(Sha256::digest(url.as_bytes()))[..12])
}

/// Re-read built-in catalog dirs plus every cloned source (built-in ids win).
pub fn reload_catalog(s: &S) {
    let mut dirs = s.catalog_dirs.clone();
    if let Ok(rd) = std::fs::read_dir(s.cfg.data_dir.join("sources")) {
        for e in rd.flatten() {
            dirs.push(e.path());
            dirs.push(e.path().join("catalog"));
        }
    }
    *s.catalog.write().unwrap() = load_catalogs(&dirs);
}

#[derive(Deserialize)]
pub struct SourceBody {
    url: String,
}

pub async fn source_add(State(s): State<S>, h: HeaderMap, Json(b): Json<SourceBody>) -> R {
    let u = authed(&s, &h)?;
    if !u.admin {
        return err(StatusCode::FORBIDDEN, "admin only");
    }
    if !valid_source_url(&b.url) {
        return err(
            StatusCode::BAD_REQUEST,
            "only https:// git URLs are accepted",
        );
    }
    let dir = source_dir(&s, &b.url);
    tokio::fs::create_dir_all(dir.parent().unwrap())
        .await
        .map_err(|e| be(e.to_string()))?;
    let args: Vec<String> = if dir.exists() {
        vec![
            "-C".into(),
            dir.to_string_lossy().into_owned(),
            "pull".into(),
            "--ff-only".into(),
        ]
    } else {
        vec![
            "clone".into(),
            "--depth".into(),
            "1".into(),
            "--".into(),
            b.url.clone(),
            dir.to_string_lossy().into_owned(),
        ]
    };
    tokio::time::timeout(std::time::Duration::from_secs(120), run("git", &args))
        .await
        .map_err(|_| be("git timed out".into()))?
        .map_err(be)?;
    s.db.lock()
        .unwrap()
        .execute("INSERT OR IGNORE INTO sources VALUES(?1)", [&b.url])?;
    reload_catalog(&s);
    Ok(Json(json!({ "apps": s.catalog.read().unwrap().len() })))
}

pub async fn sources_list(State(s): State<S>, h: HeaderMap) -> R {
    let u = authed(&s, &h)?;
    if !u.admin {
        return err(StatusCode::FORBIDDEN, "admin only");
    }
    let db = s.db.lock().unwrap();
    let mut st = db.prepare("SELECT url FROM sources ORDER BY url")?;
    let v: Vec<String> = st.query_map([], |r| r.get(0))?.collect::<Result<_, _>>()?;
    Ok(Json(json!(v)))
}

pub async fn sources_reload(State(s): State<S>, h: HeaderMap) -> R {
    let u = authed(&s, &h)?;
    if !u.admin {
        return err(StatusCode::FORBIDDEN, "admin only");
    }
    reload_catalog(&s);
    Ok(Json(json!({ "apps": s.catalog.read().unwrap().len() })))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn backup_names_are_strict() {
        assert_eq!(
            backup_ts("nextcloud-alexio", "nextcloud-alexio-1700000000.tgz"),
            Some(1700000000)
        );
        assert_eq!(
            backup_ts("nextcloud-alexio", "nextcloud-alexio-2-1700000000.tgz"),
            None
        );
        assert_eq!(
            backup_ts("nextcloud-alexio", "../nextcloud-alexio-1.tgz"),
            None
        );
        assert_eq!(backup_ts("a-b", "a-b-.tgz"), None);
    }
    #[test]
    fn source_urls() {
        assert!(valid_source_url("https://github.com/chiuta/taraba-apps"));
        for bad in [
            "http://x.org/a",
            "https://x.org/a b",
            "https://x.org/../a",
            "file:///etc",
            "https://x.org/a;ls",
            "--upload-pack=x",
        ] {
            assert!(!valid_source_url(bad), "{bad}");
        }
    }
    #[test]
    fn nginx_variants() {
        let e = |host: &str, cert: Option<(String, String)>, custom| NginxEntry {
            host: host.into(),
            port: 20001,
            cert,
            custom,
        };
        let conf = render_nginx(
            &[
                e("a.u.example.org", None, false),
                e("blog.example.com", None, true),
                e(
                    "shop.example.com",
                    Some(("/c.pem".into(), "/k.pem".into())),
                    true,
                ),
            ],
            "/w",
        );
        assert!(conf.contains("listen 443 ssl;\n  server_name a.u.example.org;"));
        assert!(conf.contains("server_name blog.example.com;") && conf.contains("acme-challenge"));
        assert!(conf.contains("return 301 https://$host$request_uri;"));
        assert!(conf.contains("ssl_certificate /c.pem;"));
        // blog.example.com (no cert yet) must not redirect to https
        let blog = conf
            .split("server {")
            .find(|b| b.contains("blog.example.com"))
            .unwrap();
        assert!(!blog.contains("return 301"));
    }
}
