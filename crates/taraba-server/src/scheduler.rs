//! Scheduled backups with retention, and webhook notifications.

use crate::apps::get_inst;
use crate::extras::{list_backup_files, make_backup};
use crate::{authed, err, now, R, S};
use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    Json,
};
use rusqlite::params;
use serde::Deserialize;
use serde_json::json;
use std::net::IpAddr;
use tokio::process::Command;

#[derive(Deserialize)]
pub struct ScheduleBody {
    /// 0 turns the schedule off.
    every_hours: u32,
    #[serde(default = "seven")]
    keep: u32,
}
fn seven() -> u32 {
    7
}

pub async fn schedule_set(
    State(s): State<S>,
    h: HeaderMap,
    Path(id): Path<i64>,
    Json(b): Json<ScheduleBody>,
) -> R {
    let u = authed(&s, &h)?;
    get_inst(&s, u.id, id)?;
    if b.every_hours > 24 * 30 {
        return err(StatusCode::BAD_REQUEST, "every_hours must be 0..=720");
    }
    if !(1..=50).contains(&b.keep) {
        return err(StatusCode::BAD_REQUEST, "keep must be 1..=50");
    }
    s.db.lock().unwrap().execute(
        "UPDATE instances SET backup_every=?1, backup_keep=?2, last_error='' WHERE id=?3",
        params![b.every_hours, b.keep, id],
    )?;
    Ok(Json(
        json!({ "every_hours": b.every_hours, "keep": b.keep }),
    ))
}

#[derive(Deserialize)]
pub struct WebhookBody {
    url: Option<String>,
}

pub async fn webhook_set(State(s): State<S>, h: HeaderMap, Json(b): Json<WebhookBody>) -> R {
    let u = authed(&s, &h)?;
    if let Some(url) = &b.url {
        if !webhook_syntax_ok(url) {
            return err(
                StatusCode::BAD_REQUEST,
                "webhook must be a public https:// URL",
            );
        }
        if !resolves_to_public(url).await {
            return err(
                StatusCode::BAD_REQUEST,
                "webhook host must resolve to public addresses only",
            );
        }
    }
    s.db.lock().unwrap().execute(
        "UPDATE users SET webhook=?1 WHERE id=?2",
        params![b.url, u.id],
    )?;
    Ok(Json(json!({ "webhook": b.url })))
}

pub fn private_ip(ip: &IpAddr) -> bool {
    match ip {
        IpAddr::V4(v) => {
            v.is_loopback()
                || v.is_private()
                || v.is_link_local()
                || v.is_unspecified()
                || v.is_broadcast()
                || v.octets()[0] == 0
                || (v.octets()[0] == 100 && (64..128).contains(&v.octets()[1]))
        }
        IpAddr::V6(v) => {
            v.is_loopback()
                || v.is_unspecified()
                || v.is_unique_local()
                || v.is_unicast_link_local()
                || v.to_ipv4_mapped()
                    .is_some_and(|m| private_ip(&IpAddr::V4(m)))
        }
    }
}

/// https only, plain host[:port]/path, no credentials, no literal private/loopback address.
pub fn webhook_syntax_ok(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://") else {
        return false;
    };
    if url.len() > 300
        || !url
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "-._~:/?=&%+@[]".contains(c))
    {
        return false;
    }
    let authority = rest.split(['/', '?']).next().unwrap_or("");
    if authority.is_empty() || authority.contains('@') {
        return false;
    }
    let host = if let Some(b) = authority.strip_prefix('[') {
        b.split(']').next().unwrap_or("")
    } else {
        authority.split(':').next().unwrap_or("")
    };
    if host.eq_ignore_ascii_case("localhost")
        || host.ends_with(".localhost")
        || host.ends_with(".local")
        || host.ends_with(".internal")
    {
        return false;
    }
    match host.parse::<IpAddr>() {
        Ok(ip) => !private_ip(&ip),
        Err(_) => host.contains('.'),
    }
}

/// (host, port) of a webhook URL that already passed `webhook_syntax_ok`.
fn webhook_host_port(url: &str) -> (String, u16) {
    let rest = url.trim_start_matches("https://");
    let authority = rest.split(['/', '?']).next().unwrap_or("");
    match authority.rsplit_once(':') {
        Some((h, p)) if !h.ends_with(']') || h.starts_with('[') => (
            h.trim_matches(['[', ']']).to_string(),
            p.parse().unwrap_or(443),
        ),
        _ => (authority.trim_matches(['[', ']']).to_string(), 443),
    }
}

/// The address the webhook host resolves to, if ALL its addresses are public.
async fn resolve_public(url: &str) -> Option<std::net::SocketAddr> {
    let (host, port) = webhook_host_port(url);
    let res = tokio::net::lookup_host((host.as_str(), port)).await;
    match res {
        Ok(it) => {
            let v: Vec<_> = it.collect();
            if !v.is_empty() && v.iter().all(|a| !private_ip(&a.ip())) {
                v.into_iter().next()
            } else {
                None
            }
        }
        Err(_) => None,
    }
}

async fn resolves_to_public(url: &str) -> bool {
    resolve_public(url).await.is_some()
}

/// `--resolve host:port:addr` for curl: the request goes to the address that was just validated, so a second
/// DNS answer (rebinding to 127.0.0.1 / the LAN) cannot redirect it.
pub fn curl_pin(url: &str, addr: &std::net::SocketAddr) -> String {
    let (host, port) = webhook_host_port(url);
    match addr.ip() {
        IpAddr::V6(v6) => format!("{host}:{port}:[{v6}]"),
        IpAddr::V4(v4) => format!("{host}:{port}:{v4}"),
    }
}

/// Format for Discord / Slack / Telegram webhooks, generic JSON otherwise.
pub fn notify_body(url: &str, event: &str, instance: &str, message: &str) -> String {
    let host = url
        .trim_start_matches("https://")
        .split(['/', '?'])
        .next()
        .unwrap_or("");
    let text = format!("TARABA · {event} · {instance}: {message}");
    let text: String = text.chars().take(1900).collect();
    if host == "discord.com" || host == "discordapp.com" {
        json!({ "content": text })
    } else if host == "hooks.slack.com" || host == "api.telegram.org" {
        json!({ "text": text })
    }
    // Telegram: chat_id travels in the URL query
    else {
        json!({ "event": event, "instance": instance, "message": message, "time": now() })
    }
    .to_string()
}

pub async fn webhook_test(State(s): State<S>, h: HeaderMap) -> R {
    let u = authed(&s, &h)?;
    let has: Option<String> =
        s.db.lock()
            .unwrap()
            .query_row("SELECT webhook FROM users WHERE id=?1", [u.id], |r| {
                r.get(0)
            })
            .ok()
            .flatten();
    if has.is_none() {
        return err(StatusCode::CONFLICT, "no webhook configured");
    }
    notify(&s, u.id, "test", "-", "notificarea funcționează").await;
    Ok(Json(json!({ "sent": true })))
}

/// Fire-and-forget JSON POST (curl: https only, no redirects, 10 s).
pub async fn notify(s: &S, uid: i64, event: &str, instance: &str, message: &str) {
    let url: Option<String> =
        s.db.lock()
            .unwrap()
            .query_row("SELECT webhook FROM users WHERE id=?1", [uid], |r| r.get(0))
            .ok()
            .flatten();
    let _ = crate::mail::send_to_user(s, uid, event, instance, message).await;
    let Some(url) = url else { return };
    if !webhook_syntax_ok(&url) {
        return;
    }
    let Some(addr) = resolve_public(&url).await else {
        return;
    };
    let body = notify_body(&url, event, instance, message);
    let pin = curl_pin(&url, &addr);
    let _ = Command::new("curl")
        .args([
            "-sS",
            "--proto",
            "=https",
            "--max-redirs",
            "0",
            "--max-time",
            "10",
            "--resolve",
            &pin,
            "-H",
            "content-type: application/json",
            "-d",
            &body,
            "--",
            &url,
        ])
        .output()
        .await;
}

/// One pass over all scheduled instances. `now` is injected so tests don't depend on the clock.
pub async fn scheduler_tick(s: &S, now: u64) {
    let due: Vec<(i64, i64, String, u32)> = {
        let db = s.db.lock().unwrap();
        let mut st = db.prepare("SELECT id,user_id,name,backup_keep FROM instances WHERE backup_every>0 AND ?1 >= last_backup + backup_every*3600").unwrap();
        st.query_map([now as i64], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
        })
        .unwrap()
        .flatten()
        .collect()
    };
    for (id, uid, name, keep) in due {
        // Mark first: a failing backup must not be retried every minute.
        let _ = s.db.lock().unwrap().execute(
            "UPDATE instances SET last_backup=?1 WHERE id=?2",
            params![now as i64, id],
        );
        match make_backup(s, &name).await {
            Ok(fname) => {
                let up = crate::offsite::upload(s, &fname).await;
                let note = up.as_ref().err().cloned().unwrap_or_default();
                let _ = s.db.lock().unwrap().execute(
                    "UPDATE instances SET last_error=?1 WHERE id=?2",
                    params![note, id],
                );
                if let Err(m) = up {
                    notify(s, uid, "offsite_failed", &name, &m).await;
                }
                for (_, f) in list_backup_files(s, &name)
                    .await
                    .into_iter()
                    .skip(keep as usize)
                {
                    let _ = tokio::fs::remove_file(s.cfg.data_dir.join("backups").join(f)).await;
                }
            }
            Err(e) => {
                let msg: String = e.chars().take(300).collect();
                let _ = s.db.lock().unwrap().execute(
                    "UPDATE instances SET last_error=?1 WHERE id=?2",
                    params![msg, id],
                );
                notify(s, uid, "backup_failed", &name, &msg).await;
            }
        }
    }
}

pub async fn run(s: S) {
    let mut t = tokio::time::interval(std::time::Duration::from_secs(60));
    loop {
        t.tick().await;
        scheduler_tick(&s, now()).await;
        crate::updater::updates_tick(&s, now()).await;
        crate::monitor::sample_tick(&s, now()).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn curl_is_pinned_to_the_validated_address() {
        assert_eq!(
            curl_pin(
                "https://hooks.example.org/x?y=1",
                &"93.184.216.34:443".parse().unwrap()
            ),
            "hooks.example.org:443:93.184.216.34"
        );
        assert_eq!(
            curl_pin(
                "https://h.example.org:8443/a",
                &"[2606:4700::1111]:8443".parse().unwrap()
            ),
            "h.example.org:8443:[2606:4700::1111]"
        );
    }
    #[test]
    fn notification_formats() {
        let d = notify_body(
            "https://discord.com/api/webhooks/1/abc",
            "backup_failed",
            "wp",
            "boom",
        );
        assert!(d.contains("\"content\"") && d.contains("backup_failed"));
        assert!(
            notify_body("https://hooks.slack.com/services/T/B/x", "e", "i", "m")
                .contains("\"text\"")
        );
        assert!(notify_body(
            "https://api.telegram.org/bot1:ab/sendMessage?chat_id=5",
            "e",
            "i",
            "m"
        )
        .contains("\"text\""));
        assert!(notify_body("https://example.org/h", "e", "i", "m").contains("\"event\""));
        assert!(notify_body("https://discord.com/x", "e", "i", &"x".repeat(5000)).len() < 2100);
    }
    #[test]
    fn webhook_urls() {
        assert!(webhook_syntax_ok("https://hooks.example.org/a/b?x=1"));
        for bad in [
            "http://hooks.example.org/a",
            "https://localhost/a",
            "https://127.0.0.1/a",
            "https://10.0.0.5/x",
            "https://192.168.1.1/",
            "https://169.254.169.254/latest/meta-data",
            "https://[::1]/x",
            "https://[fd00::1]/x",
            "https://user:pw@example.org/",
            "https://a b.org/",
            "https://intranet/x",
            "https://x.internal/",
            "https://100.64.0.1/",
            "https://[::ffff:127.0.0.1]/x",
            "ftp://x.org/",
        ] {
            assert!(!webhook_syntax_ok(bad), "{bad}");
        }
    }
}
