//! API tokens (named, optionally read-only, revocable), session expiry and logout.

use crate::{auth, authed, err, now, R, S};
use axum::{
    extract::{Path, Request, State},
    http::{header, HeaderMap, Method, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};
use rusqlite::{params, OptionalExtension};
use serde::Deserialize;
use serde_json::json;

/// Interactive sessions expire after 30 days.
pub const SESSION_TTL: u64 = 30 * 86_400;
const MAX_TOKENS: i64 = 20;

fn bearer(h: &HeaderMap) -> Option<&str> {
    h.get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
}

pub fn create_tables(db: &rusqlite::Connection) {
    db.execute_batch(
        "CREATE TABLE IF NOT EXISTS api_tokens(id INTEGER PRIMARY KEY, user_id INTEGER NOT NULL, name TEXT NOT NULL,
            th TEXT NOT NULL UNIQUE, scope TEXT NOT NULL, created INTEGER NOT NULL, last_used INTEGER NOT NULL DEFAULT 0,
            expires INTEGER NOT NULL DEFAULT 0);",
    ).unwrap();
}

/// Who is this bearer? (user row, token id if it is an API token). None = unknown or expired.
pub fn lookup(s: &S, tok: &str) -> Option<(i64, String, bool, Option<i64>)> {
    let th = auth::token_hash(tok);
    let t = now() as i64;
    let db = s.db.lock().unwrap();
    let u = |r: &rusqlite::Row| -> rusqlite::Result<(i64, String, bool)> {
        Ok((r.get(0)?, r.get(1)?, r.get::<_, i64>(2)? == 1))
    };
    if let Some((a, b, c)) = db.query_row(
        "SELECT u.id,u.name,u.is_admin FROM sessions s JOIN users u ON u.id=s.user_id WHERE s.th=?1 AND s.created>?2",
        params![th, t - SESSION_TTL as i64], u).optional().ok().flatten() { return Some((a, b, c, None)); }
    let (tid, a, b, c): (i64, i64, String, bool) = db
        .query_row(
            "SELECT t.id,u.id,u.name,u.is_admin FROM api_tokens t JOIN users u ON u.id=t.user_id
         WHERE t.th=?1 AND (t.expires=0 OR t.expires>?2)",
            params![th, t],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get::<_, i64>(3)? == 1)),
        )
        .optional()
        .ok()
        .flatten()?;
    let _ = db.execute(
        "UPDATE api_tokens SET last_used=?1 WHERE id=?2",
        params![t, tid],
    );
    Some((a, b, c, Some(tid)))
}

pub fn is_read_only(s: &S, tok: &str) -> bool {
    s.db.lock()
        .unwrap()
        .query_row(
            "SELECT scope='read' FROM api_tokens WHERE th=?1",
            [auth::token_hash(tok)],
            |r| r.get(0),
        )
        .optional()
        .ok()
        .flatten()
        .unwrap_or(false)
}

/// True for viewer accounts (read-only users), whether the bearer is a session or an API token.
pub fn is_viewer(s: &S, tok: &str) -> bool {
    let th = auth::token_hash(tok);
    s.db.lock().unwrap().query_row(
        "SELECT u.viewer FROM users u WHERE u.id IN (SELECT user_id FROM sessions WHERE th=?1 UNION SELECT user_id FROM api_tokens WHERE th=?1)",
        [th], |r| r.get::<_, i64>(0)).optional().ok().flatten().unwrap_or(0) == 1
}

/// Read-only tokens and viewer accounts may only use GET/HEAD (and log out), and may not read
/// secrets or open a terminal, which would be write access in disguise.
pub async fn scope_guard(State(s): State<S>, req: Request, next: Next) -> Response {
    if let Some(tok) = bearer(req.headers()) {
        let limited = is_read_only(&s, tok) || is_viewer(&s, tok);
        if limited {
            let write = !matches!(*req.method(), Method::GET | Method::HEAD | Method::OPTIONS)
                && req.uri().path() != "/api/auth/logout";
            let p = req.uri().path();
            if write || p.ends_with("/secrets") || p.ends_with("/terminal") {
                return (
                    StatusCode::FORBIDDEN,
                    Json(json!({"error": "this account or token is read-only"})),
                )
                    .into_response();
            }
        }
    }
    next.run(req).await
}

/// Token management needs an interactive session, so a leaked API token cannot mint more tokens.
fn session_user(s: &S, h: &HeaderMap) -> Result<crate::User, crate::ApiError> {
    let u = authed(s, h)?;
    match lookup(s, bearer(h).unwrap_or("")) {
        Some((_, _, _, None)) => Ok(u),
        _ => Err(crate::ApiError(
            StatusCode::FORBIDDEN,
            "log in with a password to manage tokens".into(),
        )),
    }
}

#[derive(Deserialize)]
pub struct NewToken {
    name: String,
    #[serde(default = "full")]
    scope: String,
    /// Lifetime in days; 0 = never expires.
    #[serde(default)]
    days: u32,
}
fn full() -> String {
    "full".into()
}

pub async fn create(State(s): State<S>, h: HeaderMap, Json(b): Json<NewToken>) -> R {
    let u = session_user(&s, &h)?;
    if b.name.is_empty()
        || b.name.len() > 40
        || !b
            .name
            .chars()
            .all(|c| c.is_alphanumeric() || " -_.".contains(c))
    {
        return err(
            StatusCode::BAD_REQUEST,
            "name: 1..40 letters, digits, space, - _ .",
        );
    }
    if b.scope != "full" && b.scope != "read" {
        return err(StatusCode::BAD_REQUEST, "scope must be full or read");
    }
    if b.days > 3650 {
        return err(StatusCode::BAD_REQUEST, "days must be 0..=3650");
    }
    let tok = format!("tbt_{}", auth::new_token());
    let exp = if b.days == 0 {
        0
    } else {
        now() + b.days as u64 * 86_400
    };
    let db = s.db.lock().unwrap();
    let n: i64 = db.query_row(
        "SELECT COUNT(*) FROM api_tokens WHERE user_id=?1",
        [u.id],
        |r| r.get(0),
    )?;
    if n >= MAX_TOKENS {
        return err(StatusCode::CONFLICT, "token limit reached");
    }
    db.execute(
        "INSERT INTO api_tokens(user_id,name,th,scope,created,expires) VALUES(?1,?2,?3,?4,?5,?6)",
        params![
            u.id,
            b.name,
            auth::token_hash(&tok),
            b.scope,
            now() as i64,
            exp as i64
        ],
    )?;
    // The plain token is shown exactly once; only its hash is stored.
    Ok(Json(
        json!({ "id": db.last_insert_rowid(), "token": tok, "scope": b.scope, "expires": exp }),
    ))
}

pub async fn list(State(s): State<S>, h: HeaderMap) -> R {
    let u = session_user(&s, &h)?;
    let db = s.db.lock().unwrap();
    let mut st = db.prepare("SELECT id,name,scope,created,last_used,expires FROM api_tokens WHERE user_id=?1 ORDER BY id")?;
    let rows: Vec<_> = st.query_map([u.id], |r| Ok(json!({ "id": r.get::<_, i64>(0)?, "name": r.get::<_, String>(1)?,
        "scope": r.get::<_, String>(2)?, "created": r.get::<_, i64>(3)?, "last_used": r.get::<_, i64>(4)?,
        "expires": r.get::<_, i64>(5)? })))?.flatten().collect();
    Ok(Json(json!(rows)))
}

pub async fn revoke(State(s): State<S>, h: HeaderMap, Path(id): Path<i64>) -> R {
    let u = session_user(&s, &h)?;
    let n = s.db.lock().unwrap().execute(
        "DELETE FROM api_tokens WHERE id=?1 AND user_id=?2",
        params![id, u.id],
    )?;
    if n == 0 {
        return err(StatusCode::NOT_FOUND, "no such token");
    }
    Ok(Json(json!({ "revoked": id })))
}

pub async fn logout(State(s): State<S>, h: HeaderMap) -> R {
    session_user(&s, &h)?;
    let th = auth::token_hash(bearer(&h).unwrap_or(""));
    s.db.lock()
        .unwrap()
        .execute("DELETE FROM sessions WHERE th=?1", [th])?;
    Ok(Json(json!({ "logged_out": true })))
}
