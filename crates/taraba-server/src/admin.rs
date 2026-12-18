//! Administration: users with roles and per-user plans, audit log, external links.

use crate::apps::{used_slots, user_slots};
use crate::{auth, authed, err, now, tokens, valid_id, R, S};
use axum::{
    extract::{Path, Query, Request, State},
    http::{HeaderMap, StatusCode},
    middleware::Next,
    response::Response,
    Json,
};
use rusqlite::params;
use serde::Deserialize;
use serde_json::json;

pub fn create_tables(db: &rusqlite::Connection) {
    db.execute_batch(
        "CREATE TABLE IF NOT EXISTS audit(id INTEGER PRIMARY KEY, ts INTEGER NOT NULL, user TEXT NOT NULL,
            method TEXT NOT NULL, path TEXT NOT NULL, status INTEGER NOT NULL);
         CREATE TABLE IF NOT EXISTS external(id INTEGER PRIMARY KEY, user_id INTEGER NOT NULL, name TEXT NOT NULL, url TEXT NOT NULL);",
    ).unwrap();
}

fn admin(s: &S, h: &HeaderMap) -> Result<crate::User, crate::ApiError> {
    let u = authed(s, h)?;
    if !u.admin {
        return Err(crate::ApiError(StatusCode::FORBIDDEN, "admin only".into()));
    }
    Ok(u)
}

// ---------- users ----------

#[derive(Deserialize)]
pub struct NewUser {
    name: String,
    password: String,
    /// member (default), viewer (read-only) or admin
    #[serde(default)]
    role: String,
    slots: Option<u32>,
}

pub async fn user_create(State(s): State<S>, h: HeaderMap, Json(b): Json<NewUser>) -> R {
    admin(&s, &h)?;
    valid_id(&b.name)?;
    if b.password.len() < 10 {
        return err(StatusCode::BAD_REQUEST, "password must have >= 10 chars");
    }
    let (is_admin, viewer) = match b.role.as_str() {
        "" | "member" => (0, 0),
        "viewer" => (0, 1),
        "admin" => (1, 0),
        _ => {
            return err(
                StatusCode::BAD_REQUEST,
                "role must be member, viewer or admin",
            )
        }
    };
    if b.slots.is_some_and(|n| !(1..=1000).contains(&n)) {
        return err(StatusCode::BAD_REQUEST, "slots must be 1..=1000");
    }
    let r = s.db.lock().unwrap().execute(
        "INSERT INTO users(name,pass,is_admin,viewer,slots) VALUES(?1,?2,?3,?4,?5)",
        params![
            b.name,
            auth::hash_password(&b.password),
            is_admin,
            viewer,
            b.slots
        ],
    );
    if r.is_err() {
        return err(StatusCode::CONFLICT, "name taken");
    }
    Ok(Json(json!({ "ok": true })))
}

pub async fn user_list(State(s): State<S>, h: HeaderMap) -> R {
    admin(&s, &h)?;
    let rows: Vec<(i64, String, i64, i64, Option<u32>, i64)> = {
        let db = s.db.lock().unwrap();
        let mut st = db.prepare("SELECT id,name,is_admin,viewer,slots,(SELECT COUNT(*) FROM instances WHERE user_id=users.id) FROM users ORDER BY id")?;
        let v: Vec<_> = st
            .query_map([], |r| {
                Ok((
                    r.get(0)?,
                    r.get(1)?,
                    r.get(2)?,
                    r.get(3)?,
                    r.get(4)?,
                    r.get(5)?,
                ))
            })?
            .flatten()
            .collect();
        v
    };
    Ok(Json(json!(rows.into_iter().map(|(id, name, a, v, sl, n)| json!({
        "id": id, "name": name, "role": if a == 1 { "admin" } else if v == 1 { "viewer" } else { "member" },
        "slots": sl.unwrap_or(s.cfg.slots_per_user), "custom_slots": sl.is_some(), "instances": n,
        "slots_used": used_slots(&s, id).unwrap_or(0) })).collect::<Vec<_>>())))
}

pub async fn user_delete(State(s): State<S>, h: HeaderMap, Path(id): Path<i64>) -> R {
    let me = admin(&s, &h)?;
    if id == me.id {
        return err(StatusCode::CONFLICT, "you cannot delete yourself");
    }
    let db = s.db.lock().unwrap();
    let n: i64 = db.query_row(
        "SELECT COUNT(*) FROM instances WHERE user_id=?1",
        [id],
        |r| r.get(0),
    )?;
    if n > 0 {
        return err(
            StatusCode::CONFLICT,
            "the user still has instances: delete them first",
        );
    }
    for q in [
        "DELETE FROM sessions WHERE user_id=?1",
        "DELETE FROM api_tokens WHERE user_id=?1",
        "DELETE FROM custom_apps WHERE user_id=?1",
        "DELETE FROM external WHERE user_id=?1",
    ] {
        db.execute(q, [id])?;
    }
    if db.execute("DELETE FROM users WHERE id=?1", [id])? == 0 {
        return err(StatusCode::NOT_FOUND, "no such user");
    }
    Ok(Json(json!({ "deleted": id })))
}

#[derive(Deserialize)]
pub struct SlotsBody {
    slots: Option<u32>,
}

/// Plan change: raise (or lower) a user's slots. Their instances and data are untouched.
pub async fn user_slots_set(
    State(s): State<S>,
    h: HeaderMap,
    Path(id): Path<i64>,
    Json(b): Json<SlotsBody>,
) -> R {
    admin(&s, &h)?;
    if let Some(n) = b.slots {
        if !(1..=1000).contains(&n) {
            return err(StatusCode::BAD_REQUEST, "slots must be 1..=1000");
        }
        let used = used_slots(&s, id)?;
        if n < used {
            return err(
                StatusCode::CONFLICT,
                &format!("the user already uses {used} slots"),
            );
        }
    }
    let n = s.db.lock().unwrap().execute(
        "UPDATE users SET slots=?1 WHERE id=?2",
        params![b.slots, id],
    )?;
    if n == 0 {
        return err(StatusCode::NOT_FOUND, "no such user");
    }
    Ok(Json(json!({ "slots": user_slots(&s, id) })))
}

// ---------- audit ----------

/// Records every state-changing request (method, path, status) with the acting user. No bodies, no secrets.
pub async fn audit_mw(State(s): State<S>, req: Request, next: Next) -> Response {
    let m = req.method().clone();
    if matches!(
        m,
        axum::http::Method::GET | axum::http::Method::HEAD | axum::http::Method::OPTIONS
    ) {
        return next.run(req).await;
    }
    let path: String = req.uri().path().chars().take(200).collect();
    let who = req
        .headers()
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .and_then(|t| tokens::lookup(&s, t))
        .map(|u| u.1)
        .unwrap_or_else(|| "-".into());
    let resp = next.run(req).await;
    let db = s.db.lock().unwrap();
    let _ = db.execute(
        "INSERT INTO audit(ts,user,method,path,status) VALUES(?1,?2,?3,?4,?5)",
        params![now() as i64, who, m.as_str(), path, resp.status().as_u16()],
    );
    let _ = db.execute(
        "DELETE FROM audit WHERE id <= (SELECT MAX(id) FROM audit) - 5000",
        [],
    );
    resp
}

#[derive(Deserialize)]
pub struct AuditQ {
    limit: Option<u32>,
}

pub async fn audit_list(State(s): State<S>, h: HeaderMap, Query(q): Query<AuditQ>) -> R {
    admin(&s, &h)?;
    let db = s.db.lock().unwrap();
    let mut st =
        db.prepare("SELECT ts,user,method,path,status FROM audit ORDER BY id DESC LIMIT ?1")?;
    let rows: Vec<_> = st
        .query_map([q.limit.unwrap_or(100).clamp(1, 1000)], |r| {
            Ok(json!({
        "ts": r.get::<_, i64>(0)?, "user": r.get::<_, String>(1)?, "method": r.get::<_, String>(2)?,
        "path": r.get::<_, String>(3)?, "status": r.get::<_, i64>(4)? }))
        })?
        .flatten()
        .collect();
    Ok(Json(json!(rows)))
}

// ---------- external links ----------

#[derive(Deserialize)]
pub struct NewLink {
    name: String,
    url: String,
}

fn link_ok(n: &NewLink) -> Result<(), &'static str> {
    if n.name.is_empty() || n.name.chars().count() > 40 || n.name.chars().any(char::is_control) {
        return Err("name: 1..40 characters");
    }
    let rest = n
        .url
        .strip_prefix("https://")
        .or_else(|| n.url.strip_prefix("http://"))
        .ok_or("url must be http(s)://")?;
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    if n.url.len() > 300
        || host.is_empty()
        || host.contains('@')
        || n.url
            .chars()
            .any(|c| c.is_whitespace() || c.is_control() || c == '"' || c == '<' || c == '>')
    {
        return Err("bad url");
    }
    Ok(())
}

pub async fn link_create(State(s): State<S>, h: HeaderMap, Json(b): Json<NewLink>) -> R {
    let u = authed(&s, &h)?;
    if let Err(e) = link_ok(&b) {
        return err(StatusCode::BAD_REQUEST, e);
    }
    let db = s.db.lock().unwrap();
    let n: i64 = db.query_row(
        "SELECT COUNT(*) FROM external WHERE user_id=?1",
        [u.id],
        |r| r.get(0),
    )?;
    if n >= 50 {
        return err(StatusCode::CONFLICT, "link limit reached");
    }
    db.execute(
        "INSERT INTO external(user_id,name,url) VALUES(?1,?2,?3)",
        params![u.id, b.name, b.url],
    )?;
    Ok(Json(json!({ "id": db.last_insert_rowid() })))
}

pub async fn link_list(State(s): State<S>, h: HeaderMap) -> R {
    let u = authed(&s, &h)?;
    let db = s.db.lock().unwrap();
    let mut st = db.prepare("SELECT id,name,url FROM external WHERE user_id=?1 ORDER BY id")?;
    let rows: Vec<_> = st.query_map([u.id], |r| Ok(json!({"id": r.get::<_, i64>(0)?, "name": r.get::<_, String>(1)?, "url": r.get::<_, String>(2)?})))?.flatten().collect();
    Ok(Json(json!(rows)))
}

pub async fn link_delete(State(s): State<S>, h: HeaderMap, Path(id): Path<i64>) -> R {
    let u = authed(&s, &h)?;
    if s.db.lock().unwrap().execute(
        "DELETE FROM external WHERE id=?1 AND user_id=?2",
        params![id, u.id],
    )? == 0
    {
        return err(StatusCode::NOT_FOUND, "no such link");
    }
    Ok(Json(json!({ "deleted": id })))
}
