//! Interactive terminal over WebSocket.
//!
//! Protocol: connect to `/api/instances/{id}/terminal?service=<name>`; the FIRST message must be text
//! `{"token":"…"}` (tokens never appear in URLs or logs). Afterwards, binary/text frames are keystrokes
//! and the server sends binary frames with terminal output. The shell runs under a pty provided by
//! util-linux `script`; the command line is built only from validated names and single-quoted.

use crate::apps::{container_names, get_inst};
use crate::{tokens, S};
use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        Path, Query, State,
    },
    response::Response,
};
use serde::Deserialize;
use std::process::Stdio;
use std::sync::OnceLock;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    process::Command,
    sync::Semaphore,
};

const MAX_SESSIONS: usize = 10;
const IDLE_SECS: u64 = 900;

fn slots() -> &'static Semaphore {
    static S: OnceLock<Semaphore> = OnceLock::new();
    S.get_or_init(|| Semaphore::new(MAX_SESSIONS))
}

#[derive(Deserialize)]
pub struct Q {
    service: Option<String>,
}

pub async fn terminal(
    State(s): State<S>,
    Path(id): Path<i64>,
    Query(q): Query<Q>,
    ws: WebSocketUpgrade,
) -> Response {
    ws.max_message_size(64 * 1024)
        .on_upgrade(move |sock| session(s, id, q.service.unwrap_or_default(), sock))
}

fn shquote(a: &str) -> String {
    format!("'{}'", a.replace('\'', "'\\''"))
}

async fn session(s: S, id: i64, service: String, mut sock: WebSocket) {
    macro_rules! bye {
        ($m:expr) => {{
            let _ = sock
                .send(Message::Text(format!("\r\n[{}]\r\n", $m).into()))
                .await;
            return;
        }};
    }
    // 1. authenticate with the first frame
    let first = match tokio::time::timeout(std::time::Duration::from_secs(10), sock.recv()).await {
        Ok(Some(Ok(Message::Text(t)))) => t.to_string(),
        _ => return,
    };
    let Some(tok) = serde_json::from_str::<serde_json::Value>(&first)
        .ok()
        .and_then(|v| v["token"].as_str().map(String::from))
    else {
        bye!("token lipsă")
    };
    let Some((uid, name, admin, _)) = tokens::lookup(&s, &tok) else {
        bye!("neautorizat")
    };
    if tokens::is_read_only(&s, &tok) || tokens::is_viewer(&s, &tok) {
        bye!("tokenul este doar pentru citire")
    }
    let u = crate::User {
        id: uid,
        name,
        admin,
    };
    let Ok(inst) = get_inst(&s, u.id, id) else {
        bye!("instanță inexistentă")
    };
    let target = if service.is_empty() {
        inst.name.clone()
    } else {
        format!("{}-{}", inst.name, service)
    };
    if !container_names(&s, u.id, &inst).contains(&target) {
        bye!("serviciu inexistent")
    }
    let Some(argv) = s.backend.terminal_argv(&target) else {
        bye!("backend-ul nu suportă terminal")
    };
    let Ok(_permit) = slots().try_acquire() else {
        bye!("prea multe terminale deschise")
    };

    // 2. start the shell under a pty
    let line = argv
        .iter()
        .map(|a| shquote(a))
        .collect::<Vec<_>>()
        .join(" ");
    let mut child = match Command::new("script")
        .args(["-qefc", &line, "/dev/null"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
    {
        Ok(c) => c,
        Err(e) => bye!(format!("nu pot porni terminalul: {e}")),
    };
    let mut stdin = child.stdin.take().unwrap();
    let mut stdout = child.stdout.take().unwrap();
    let mut buf = vec![0u8; 8192];
    let mut idle = tokio::time::interval(std::time::Duration::from_secs(IDLE_SECS));
    idle.tick().await;
    let mut active = true;
    loop {
        tokio::select! {
            n = stdout.read(&mut buf) => match n {
                Ok(0) | Err(_) => break,
                Ok(n) => if sock.send(Message::Binary(buf[..n].to_vec().into())).await.is_err() { break },
            },
            m = sock.recv() => match m {
                Some(Ok(Message::Binary(b))) => { active = true; if stdin.write_all(&b).await.is_err() { break } }
                Some(Ok(Message::Text(t))) => { active = true; if stdin.write_all(t.as_bytes()).await.is_err() { break } }
                Some(Ok(Message::Ping(_) | Message::Pong(_))) => {}
                _ => break,
            },
            _ = idle.tick() => { if !active { let _ = sock.send(Message::Text("\r\n[inactiv, închid]\r\n".into())).await; break } active = false; }
        }
    }
    let _ = child.kill().await;
    let _ = sock.send(Message::Close(None)).await;
}
