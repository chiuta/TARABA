//! Off-site copies of backups to any S3-compatible store (AWS, MinIO, Backblaze, Hetzner...).
//! Uses `curl --aws-sigv4`; credentials go through a config on stdin, never on the command line.

use crate::{authed, err, R, S};
use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
    Json,
};
use rusqlite::{params, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::process::Stdio;
use tokio::{io::AsyncWriteExt, process::Command};

#[derive(Serialize, Deserialize, Clone)]
pub struct Offsite {
    pub endpoint: String, // https://s3.example.org  (path-style: endpoint/bucket/key)
    pub bucket: String,
    pub region: String,
    pub access_key: String,
    pub secret_key: String,
    #[serde(default)]
    pub prefix: String,
}

fn simple(s: &str, extra: &str) -> bool {
    !s.is_empty()
        && s.len() <= 100
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || extra.contains(c))
}

/// https only; plain http only for a loopback endpoint (local MinIO / tests).
pub fn validate(o: &Offsite) -> Result<(), &'static str> {
    let rest = if let Some(r) = o.endpoint.strip_prefix("https://") {
        r
    } else if let Some(r) = o.endpoint.strip_prefix("http://") {
        let host = r.split(['/', ':']).next().unwrap_or("");
        if host != "127.0.0.1" && host != "localhost" {
            return Err("http is allowed only for localhost; use https");
        }
        r
    } else {
        return Err("endpoint must start with https://");
    };
    if o.endpoint.len() > 200
        || rest.is_empty()
        || rest.contains('@')
        || rest.contains('?')
        || rest.contains('#')
        || !rest
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "-._:/".contains(c))
    {
        return Err("bad endpoint");
    }
    if !simple(&o.bucket, "-._") {
        return Err("bad bucket name");
    }
    if !simple(&o.region, "-_") {
        return Err("bad region");
    }
    if !simple(&o.access_key, "-_.+=/") || !simple(&o.secret_key, "-_.+=/") {
        return Err("bad credentials format");
    }
    if !o.prefix.is_empty()
        && (o.prefix.len() > 100
            || o.prefix.starts_with('/')
            || o.prefix.contains("..")
            || !o
                .prefix
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "-._/".contains(c)))
    {
        return Err("bad prefix");
    }
    Ok(())
}

pub fn load(s: &S) -> Option<Offsite> {
    let j: String =
        s.db.lock()
            .unwrap()
            .query_row("SELECT v FROM settings WHERE k='offsite'", [], |r| r.get(0))
            .optional()
            .ok()
            .flatten()?;
    serde_json::from_str(&j).ok()
}

pub async fn set(State(s): State<S>, h: HeaderMap, Json(o): Json<Offsite>) -> R {
    let u = authed(&s, &h)?;
    if !u.admin {
        return err(StatusCode::FORBIDDEN, "admin only");
    }
    if let Err(e) = validate(&o) {
        return err(StatusCode::BAD_REQUEST, e);
    }
    s.db.lock().unwrap().execute(
        "INSERT INTO settings(k,v) VALUES('offsite',?1) ON CONFLICT(k) DO UPDATE SET v=?1",
        params![serde_json::to_string(&o).unwrap()],
    )?;
    Ok(Json(json!({ "configured": true })))
}

pub async fn get(State(s): State<S>, h: HeaderMap) -> R {
    let u = authed(&s, &h)?;
    if !u.admin {
        return err(StatusCode::FORBIDDEN, "admin only");
    }
    Ok(Json(match load(&s) {
        Some(o) => {
            json!({ "configured": true, "endpoint": o.endpoint, "bucket": o.bucket, "region": o.region,
            "access_key": o.access_key, "prefix": o.prefix })
        } // the secret is never returned
        None => json!({ "configured": false }),
    }))
}

pub async fn clear(State(s): State<S>, h: HeaderMap) -> R {
    let u = authed(&s, &h)?;
    if !u.admin {
        return err(StatusCode::FORBIDDEN, "admin only");
    }
    s.db.lock()
        .unwrap()
        .execute("DELETE FROM settings WHERE k='offsite'", [])?;
    Ok(Json(json!({ "configured": false })))
}

fn curl_config(o: &Offsite, url: &str, file: &str) -> String {
    format!("silent\nshow-error\nfail\nmax-time = 3600\nproto = \"=http,https\"\naws-sigv4 = \"aws:amz:{}:s3\"\nuser = \"{}:{}\"\nupload-file = \"{}\"\nurl = \"{}\"\n",
        o.region, o.access_key, o.secret_key, file, url)
}

pub fn object_url(o: &Offsite, name: &str) -> String {
    let p = if o.prefix.is_empty() {
        String::new()
    } else {
        format!("{}/", o.prefix.trim_end_matches('/'))
    };
    format!(
        "{}/{}/{}{}",
        o.endpoint.trim_end_matches('/'),
        o.bucket,
        p,
        name
    )
}

/// Copy a finished backup off the machine. Err = readable message (no secrets).
pub async fn upload(s: &S, file_name: &str) -> Result<(), String> {
    let Some(o) = load(s) else {
        return crate::sftp::upload(s, file_name).await;
    };
    if !file_name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || "-._".contains(c))
    {
        return Err("bad file name".into());
    }
    let path = s.cfg.data_dir.join("backups").join(file_name);
    let cfg = curl_config(&o, &object_url(&o, file_name), &path.to_string_lossy());
    let mut ch = Command::new("curl")
        .args(["-K", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    ch.stdin
        .take()
        .unwrap()
        .write_all(cfg.as_bytes())
        .await
        .map_err(|e| e.to_string())?;
    let out = ch.wait_with_output().await.map_err(|e| e.to_string())?;
    if out.status.success() {
        crate::sftp::upload(s, file_name).await
    } else {
        let m = String::from_utf8_lossy(&out.stderr).replace(&o.secret_key, "***");
        Err(format!(
            "offsite upload failed: {}",
            m.trim().chars().take(200).collect::<String>()
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ok() -> Offsite {
        Offsite {
            endpoint: "https://s3.example.org".into(),
            bucket: "bk".into(),
            region: "eu-1".into(),
            access_key: "AKIA123".into(),
            secret_key: "s3cr3t/key+x".into(),
            prefix: "taraba/main".into(),
        }
    }
    #[test]
    fn validation() {
        assert!(validate(&ok()).is_ok());
        let mut o = ok();
        o.endpoint = "http://s3.example.org".into();
        assert!(validate(&o).is_err());
        o.endpoint = "http://127.0.0.1:9000".into();
        assert!(validate(&o).is_ok());
        for e in [
            "https://u:p@x.org",
            "https://x.org/?a=1",
            "ftp://x.org",
            "https://x.org\nurl=file:///etc/passwd",
            "https://x\".org",
        ] {
            let mut o = ok();
            o.endpoint = e.into();
            assert!(validate(&o).is_err(), "{e}");
        }
        for (f, v) in [
            ("bucket", "a b"),
            ("bucket", "x\"y"),
            ("region", "e/u"),
            ("access_key", "a\nb"),
            ("secret_key", "x\"y"),
            ("prefix", "../x"),
            ("prefix", "/abs"),
        ] {
            let mut o = ok();
            match f {
                "bucket" => o.bucket = v.into(),
                "region" => o.region = v.into(),
                "access_key" => o.access_key = v.into(),
                "secret_key" => o.secret_key = v.into(),
                _ => o.prefix = v.into(),
            }
            assert!(validate(&o).is_err(), "{f}={v}");
        }
    }
    #[test]
    fn url_shape() {
        assert_eq!(
            object_url(&ok(), "a-1.tgz"),
            "https://s3.example.org/bk/taraba/main/a-1.tgz"
        );
    }
}
