//! E-mail notifications over SMTPS (port 465) or STARTTLS, sent with curl.
//! SMTP credentials live in `settings` (admin only, password never returned) and reach curl on stdin only.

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
pub struct Smtp {
    pub host: String,
    pub port: u16,
    pub user: String,
    pub password: String,
    pub from: String,
    #[serde(default)]
    pub starttls: bool,
}

fn word(s: &str, extra: &str, max: usize) -> bool {
    !s.is_empty()
        && s.len() <= max
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || extra.contains(c))
}

pub fn email_ok(e: &str) -> bool {
    let Some((l, d)) = e.split_once('@') else {
        return false;
    };
    word(l, "._+-", 64)
        && word(d, ".-", 190)
        && d.contains('.')
        && !d.starts_with('.')
        && !d.ends_with('.')
        && !d.contains("..")
}

pub fn validate(c: &Smtp) -> Result<(), &'static str> {
    let h = c.host.to_ascii_lowercase();
    if !word(&h, ".-", 200) || !h.contains('.') {
        return Err("bad SMTP host");
    }
    if h == "localhost" || h.ends_with(".local") || h.ends_with(".internal") {
        return Err("SMTP host must be public");
    }
    if let Ok(ip) = h.parse::<std::net::IpAddr>() {
        if crate::scheduler::private_ip(&ip) {
            return Err("SMTP host must be public");
        }
    }
    if c.port == 0 {
        return Err("bad port");
    }
    if !email_ok(&c.from) {
        return Err("bad sender address");
    }
    if c.user.is_empty()
        || c.user.len() > 200
        || c.user
            .chars()
            .any(|ch| ch.is_control() || ch == '"' || ch == '\\' || ch == ':')
        || c.password.is_empty()
        || c.password.len() > 200
        || c.password
            .chars()
            .any(|ch| ch.is_control() || ch == '"' || ch == '\\')
    {
        return Err("bad credentials format");
    }
    Ok(())
}

pub fn load(s: &S) -> Option<Smtp> {
    let j: String =
        s.db.lock()
            .unwrap()
            .query_row("SELECT v FROM settings WHERE k='smtp'", [], |r| r.get(0))
            .optional()
            .ok()
            .flatten()?;
    serde_json::from_str(&j).ok()
}

pub async fn set(State(s): State<S>, h: HeaderMap, Json(c): Json<Smtp>) -> R {
    let u = authed(&s, &h)?;
    if !u.admin {
        return err(StatusCode::FORBIDDEN, "admin only");
    }
    if let Err(e) = validate(&c) {
        return err(StatusCode::BAD_REQUEST, e);
    }
    s.db.lock().unwrap().execute(
        "INSERT INTO settings(k,v) VALUES('smtp',?1) ON CONFLICT(k) DO UPDATE SET v=?1",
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
            json!({ "configured": true, "host": c.host, "port": c.port, "user": c.user, "from": c.from, "starttls": c.starttls })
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
        .execute("DELETE FROM settings WHERE k='smtp'", [])?;
    Ok(Json(json!({ "configured": false })))
}

#[derive(Deserialize)]
pub struct EmailBody {
    email: Option<String>,
}

pub async fn email_set(State(s): State<S>, h: HeaderMap, Json(b): Json<EmailBody>) -> R {
    let u = authed(&s, &h)?;
    if let Some(e) = &b.email {
        if !email_ok(e) {
            return err(StatusCode::BAD_REQUEST, "bad e-mail address");
        }
    }
    s.db.lock().unwrap().execute(
        "UPDATE users SET email=?1 WHERE id=?2",
        params![b.email, u.id],
    )?;
    Ok(Json(json!({ "email": b.email })))
}

pub async fn email_test(State(s): State<S>, h: HeaderMap) -> R {
    let u = authed(&s, &h)?;
    if load(&s).is_none() {
        return err(StatusCode::CONFLICT, "SMTP not configured by the admin");
    }
    let has: Option<String> =
        s.db.lock()
            .unwrap()
            .query_row("SELECT email FROM users WHERE id=?1", [u.id], |r| r.get(0))
            .ok()
            .flatten();
    if has.is_none() {
        return err(StatusCode::CONFLICT, "no e-mail address set");
    }
    match send_to_user(&s, u.id, "test", "-", "notificarea funcționează").await {
        Ok(()) => Ok(Json(json!({ "sent": true }))),
        Err(e) => err(StatusCode::BAD_GATEWAY, &e),
    }
}

/// Header-safe single line (no CR/LF, ASCII only).
fn clean(s: &str, max: usize) -> String {
    s.chars()
        .map(|c| {
            if c.is_ascii() && !c.is_control() {
                c
            } else {
                '?'
            }
        })
        .take(max)
        .collect()
}

pub fn build_message(from: &str, to: &str, event: &str, instance: &str, message: &str) -> String {
    let subject = clean(&format!("TARABA {event} {instance}"), 120);
    let body: String = message
        .chars()
        .filter(|c| !c.is_control() || *c == '\n')
        .take(2000)
        .collect();
    format!("From: {from}\r\nTo: {to}\r\nSubject: {subject}\r\nMIME-Version: 1.0\r\nContent-Type: text/plain; charset=utf-8\r\n\r\n{}\r\n",
        body.replace('\n', "\r\n"))
}

pub async fn send_to_user(
    s: &S,
    uid: i64,
    event: &str,
    instance: &str,
    message: &str,
) -> Result<(), String> {
    let Some(c) = load(s) else { return Ok(()) };
    let to: Option<String> =
        s.db.lock()
            .unwrap()
            .query_row("SELECT email FROM users WHERE id=?1", [uid], |r| r.get(0))
            .ok()
            .flatten();
    let Some(to) = to else { return Ok(()) };
    if !email_ok(&to) || validate(&c).is_err() {
        return Err("invalid mail settings".into());
    }
    let msg = build_message(&c.from, &to, event, instance, message);
    let tmp = s
        .cfg
        .data_dir
        .join(format!("mail-{}-{}.eml", std::process::id(), crate::now()));
    std::fs::write(&tmp, msg).map_err(|_| "cannot write message")?;
    let scheme = if c.starttls { "smtp" } else { "smtps" };
    let cfg = format!("silent\nshow-error\nmax-time = 20\n{}url = \"{}://{}:{}\"\nmail-from = \"{}\"\nmail-rcpt = \"{}\"\nupload-file = \"{}\"\nuser = \"{}:{}\"\n",
        if c.starttls { "ssl-reqd\n" } else { "" }, scheme, c.host, c.port, c.from, to, tmp.display(), c.user, c.password);
    let child = Command::new("curl")
        .args(["-K", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
    let res = match child {
        Ok(mut ch) => {
            if let Some(mut si) = ch.stdin.take() {
                let _ = si.write_all(cfg.as_bytes()).await;
            }
            ch.wait().await.map(|st| st.success()).unwrap_or(false)
        }
        Err(_) => false,
    };
    let _ = std::fs::remove_file(&tmp);
    if res {
        Ok(())
    } else {
        Err("SMTP delivery failed".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn addresses() {
        assert!(email_ok("a.b+c@example.org"));
        for bad in [
            "a@b",
            "a b@x.org",
            "a@x..org",
            "@x.org",
            "a@x.org\r\nBcc: z@y.com",
            "a@.org",
        ] {
            assert!(!email_ok(bad), "{bad}");
        }
    }
    #[test]
    fn smtp_rules() {
        let ok = Smtp {
            host: "mail.example.org".into(),
            port: 465,
            user: "u".into(),
            password: "p".into(),
            from: "t@example.org".into(),
            starttls: false,
        };
        assert!(validate(&ok).is_ok());
        for h in ["localhost", "127.0.0.1", "10.0.0.5", "x.internal"] {
            let mut c = ok.clone();
            c.host = h.into();
            assert!(validate(&c).is_err(), "{h}");
        }
        let mut c = ok.clone();
        c.password = "a\"b".into();
        assert!(validate(&c).is_err());
    }
    #[test]
    fn no_header_injection() {
        let m = build_message("f@x.org", "t@x.org", "ev\r\nBcc: a@b.c", "i", "hi");
        assert_eq!(m.matches("\r\nBcc:").count(), 0);
        assert!(m.starts_with("From: f@x.org\r\n"));
    }
}
