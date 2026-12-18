//! Off-site backup copies over SFTP (curl). The server's host key fingerprint is mandatory,
//! so there is no trust-on-first-use. Credentials go to curl on stdin only.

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
pub struct Sftp {
    pub host: String,
    pub port: u16,
    pub user: String,
    pub password: String,
    /// Directory relative to the account's home, e.g. "backups/taraba" (may be empty).
    #[serde(default)]
    pub dir: String,
    /// base64 of the SHA-256 of the server's host key (as shown by `ssh-keyscan | ssh-keygen -lf -`, without "SHA256:").
    pub hostkey_sha256: String,
}

fn word(s: &str, extra: &str, max: usize) -> bool {
    !s.is_empty()
        && s.len() <= max
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || extra.contains(c))
}

pub fn validate(c: &Sftp) -> Result<(), &'static str> {
    let h = c.host.to_ascii_lowercase();
    if !word(&h, ".-", 200) || !h.contains('.') {
        return Err("bad host");
    }
    if h.ends_with(".local") || h.ends_with(".internal") {
        return Err("host must be public");
    }
    if let Ok(ip) = h.parse::<std::net::IpAddr>() {
        if crate::scheduler::private_ip(&ip) {
            return Err("host must be public");
        }
    }
    if c.port == 0 {
        return Err("bad port");
    }
    if !word(&c.user, "._-", 64) {
        return Err("bad user");
    }
    if c.password.is_empty()
        || c.password.len() > 200
        || c.password
            .chars()
            .any(|ch| ch.is_control() || ch == '"' || ch == '\\')
    {
        return Err("bad password format");
    }
    if !(43..=44).contains(&c.hostkey_sha256.len())
        || !c
            .hostkey_sha256
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || "+/=".contains(ch))
    {
        return Err("host key fingerprint (base64 SHA-256) is required");
    }
    if !c.dir.is_empty()
        && (c.dir.len() > 100
            || c.dir.starts_with('/')
            || c.dir.contains("..")
            || c.dir.contains("//")
            || !c
                .dir
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || "-._/".contains(ch)))
    {
        return Err("bad directory");
    }
    Ok(())
}

pub fn load(s: &S) -> Option<Sftp> {
    let j: String =
        s.db.lock()
            .unwrap()
            .query_row("SELECT v FROM settings WHERE k='sftp'", [], |r| r.get(0))
            .optional()
            .ok()
            .flatten()?;
    serde_json::from_str(&j).ok()
}

pub async fn set(State(s): State<S>, h: HeaderMap, Json(c): Json<Sftp>) -> R {
    let u = authed(&s, &h)?;
    if !u.admin {
        return err(StatusCode::FORBIDDEN, "admin only");
    }
    if let Err(e) = validate(&c) {
        return err(StatusCode::BAD_REQUEST, e);
    }
    s.db.lock().unwrap().execute(
        "INSERT INTO settings(k,v) VALUES('sftp',?1) ON CONFLICT(k) DO UPDATE SET v=?1",
        params![serde_json::to_string(&c).unwrap()],
    )?;
    Ok(Json(json!({ "configured": true })))
}

pub async fn get(State(s): State<S>, h: HeaderMap) -> R {
    let u = authed(&s, &h)?;
    if !u.admin {
        return err(StatusCode::FORBIDDEN, "admin only");
    }
    Ok(Json(match load(&s) {
        Some(c) => {
            json!({ "configured": true, "host": c.host, "port": c.port, "user": c.user, "dir": c.dir, "hostkey_sha256": c.hostkey_sha256 })
        }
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
        .execute("DELETE FROM settings WHERE k='sftp'", [])?;
    Ok(Json(json!({ "configured": false })))
}

pub fn target_url(c: &Sftp, name: &str) -> String {
    let d = if c.dir.is_empty() {
        String::new()
    } else {
        format!("{}/", c.dir.trim_end_matches('/'))
    };
    format!("sftp://{}:{}/~/{}{}", c.host, c.port, d, name)
}

fn curl_config(c: &Sftp, url: &str, file: &str) -> String {
    format!("silent\nshow-error\nfail\nmax-time = 3600\nproto = \"=sftp\"\nhostpubsha256 = \"{}\"\nuser = \"{}:{}\"\nupload-file = \"{}\"\nurl = \"{}\"\n",
        c.hostkey_sha256, c.user, c.password, file, url)
}

pub async fn upload(s: &S, file_name: &str) -> Result<(), String> {
    let Some(c) = load(s) else { return Ok(()) };
    if !file_name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || "-._".contains(c))
    {
        return Err("bad file name".into());
    }
    let path = s.cfg.data_dir.join("backups").join(file_name);
    let cfg = curl_config(&c, &target_url(&c, file_name), &path.to_string_lossy());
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
        Ok(())
    } else {
        let m = String::from_utf8_lossy(&out.stderr).replace(&c.password, "***");
        Err(format!(
            "sftp upload failed: {}",
            m.trim().chars().take(200).collect::<String>()
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ok() -> Sftp {
        Sftp {
            host: "box.example.org".into(),
            port: 22,
            user: "bk".into(),
            password: "pw".into(),
            dir: "taraba".into(),
            hostkey_sha256: "A".repeat(43),
        }
    }
    #[test]
    fn rules() {
        assert!(validate(&ok()).is_ok());
        let mut c = ok();
        c.hostkey_sha256 = String::new();
        assert!(validate(&c).is_err());
        for h in ["127.0.0.1", "192.168.1.5", "x.internal", "a b.org"] {
            let mut c = ok();
            c.host = h.into();
            assert!(validate(&c).is_err(), "{h}");
        }
        for d in ["/abs", "../x", "a//b", "a\"b"] {
            let mut c = ok();
            c.dir = d.into();
            assert!(validate(&c).is_err(), "{d}");
        }
        let mut c = ok();
        c.password = "a\"b".into();
        assert!(validate(&c).is_err());
    }
    #[test]
    fn url() {
        assert_eq!(
            target_url(&ok(), "a.tgz"),
            "sftp://box.example.org:22/~/taraba/a.tgz"
        );
    }
}
