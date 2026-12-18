//! `taraba` — command-line client for the TARABA API.
//! Config: TARABA_URL (default http://127.0.0.1:8480) and TARABA_TOKEN (an API token or a login token).

use serde_json::{json, Value};
use std::process::exit;

const HELP: &str = "taraba — client pentru API-ul TARABA

Mediu: TARABA_URL (implicit http://127.0.0.1:8480), TARABA_TOKEN

  login <utilizator> <parolă> [cod-totp]   afișează un token de sesiune
  catalog                                  aplicațiile disponibile
  list                                     instanțele tale
  install <aplicație> [--variant V]        instalează
  start|stop|restart|delete <nume|id>
  logs <nume|id> [serviciu]
  backup <nume|id>                         creează un backup
  backups <nume|id>                        listează backup-urile
  restore <nume|id> <fișier>
  update <nume|id>                         actualizează imaginile (cu revenire automată)
  exec <nume|id> [--service S] -- <comandă...>   (fără shell)
  schedule <nume|id> <ore> [păstrează]     backup automat (0 = oprit)
  tokens | token-new <nume> [read|full] [zile] | token-del <id>
  system                                   sloturi și stare
  mcp                                      server MCP pe stdio, pentru agenți AI (vezi README)
";

struct Cli {
    base: String,
    token: String,
}

impl Cli {
    fn req(&self, method: &str, path: &str, body: Option<Value>) -> Result<Value, String> {
        let url = format!("{}/api{}", self.base.trim_end_matches('/'), path);
        let mut r = ureq::request(method, &url);
        if !self.token.is_empty() {
            r = r.set("Authorization", &format!("Bearer {}", self.token));
        }
        let res = match body {
            Some(b) => r.send_json(b),
            None => r.call(),
        };
        match res {
            Ok(x) => x.into_json::<Value>().map_err(|e| e.to_string()),
            Err(ureq::Error::Status(code, x)) => {
                let m = x
                    .into_json::<Value>()
                    .ok()
                    .and_then(|v| v["error"].as_str().map(String::from))
                    .unwrap_or_default();
                Err(format!("HTTP {code}: {m}"))
            }
            Err(e) => Err(e.to_string()),
        }
    }

    /// Accept an instance id or its app name (e.g. `vaultwarden`).
    fn id(&self, who: &str) -> Result<i64, String> {
        if let Ok(n) = who.parse::<i64>() {
            return Ok(n);
        }
        let list = self.req("GET", "/instances", None)?;
        list.as_array()
            .into_iter()
            .flatten()
            .find(|i| i["app"] == who)
            .and_then(|i| i["id"].as_i64())
            .ok_or_else(|| format!("nu există instanța „{who}”"))
    }
}

/// Minimal MCP server (JSON-RPC 2.0 over stdio, one message per line).
/// Deliberately has no delete/restore tools; `exec` needs TARABA_MCP_ALLOW_EXEC=1.
fn mcp(c: &Cli) -> Result<(), String> {
    use std::io::{BufRead, Write};
    let allow_exec = std::env::var("TARABA_MCP_ALLOW_EXEC").as_deref() == Ok("1");
    let obj =
        |props: Value, req: &[&str]| json!({"type":"object","properties":props,"required":req});
    let inst = json!({"instance":{"type":"string","description":"instance id or app name"}});
    let mut tools = vec![
        ("list_catalog", "List installable apps", obj(json!({}), &[])),
        (
            "list_instances",
            "List installed instances and their status",
            obj(json!({}), &[]),
        ),
        (
            "install",
            "Install an app from the catalog",
            obj(
                json!({"app":{"type":"string"},"variant":{"type":"string"}}),
                &["app"],
            ),
        ),
        (
            "start",
            "Start an instance",
            obj(inst.clone(), &["instance"]),
        ),
        ("stop", "Stop an instance", obj(inst.clone(), &["instance"])),
        (
            "restart",
            "Restart an instance",
            obj(inst.clone(), &["instance"]),
        ),
        (
            "logs",
            "Last log lines of an instance",
            obj(
                json!({"instance":{"type":"string"},"service":{"type":"string"}}),
                &["instance"],
            ),
        ),
        (
            "backup",
            "Create a backup of an instance",
            obj(inst.clone(), &["instance"]),
        ),
        (
            "update",
            "Update to the newest images (backs up first, rolls back on failure)",
            obj(inst.clone(), &["instance"]),
        ),
    ];
    if allow_exec {
        tools.push(("exec", "Run a command (argv, no shell) in an instance container",
            obj(json!({"instance":{"type":"string"},"service":{"type":"string"},"cmd":{"type":"array","items":{"type":"string"}}}), &["instance","cmd"])));
    }
    let call = |name: &str, a: &Value| -> Result<Value, String> {
        let who = || c.id(a["instance"].as_str().ok_or("lipsește „instance”")?);
        match name {
            "list_catalog" => c.req("GET", "/catalog", None),
            "list_instances" => c.req("GET", "/instances", None),
            "install" => {
                let mut b = json!({"app": a["app"]});
                if let Some(v) = a["variant"].as_str() {
                    b["variant"] = json!(v);
                }
                c.req("POST", "/instances", Some(b))
            }
            "start" | "stop" | "restart" => {
                c.req("POST", &format!("/instances/{}/{name}", who()?), None)
            }
            "logs" => {
                let q = a["service"]
                    .as_str()
                    .map(|s| format!("?service={s}"))
                    .unwrap_or_default();
                c.req("GET", &format!("/instances/{}/logs{q}", who()?), None)
            }
            "backup" => c.req("POST", &format!("/instances/{}/backup", who()?), None),
            "update" => c.req("POST", &format!("/instances/{}/update", who()?), None),
            "exec" if allow_exec => {
                let mut b = json!({"cmd": a["cmd"]});
                if let Some(s) = a["service"].as_str() {
                    b["service"] = json!(s);
                }
                c.req("POST", &format!("/instances/{}/exec", who()?), Some(b))
            }
            _ => Err(format!("unknown tool {name}")),
        }
    };
    let out = std::io::stdout();
    for line in std::io::stdin().lock().lines() {
        let line = line.map_err(|e| e.to_string())?;
        if line.trim().is_empty() {
            continue;
        }
        let Ok(m) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        let Some(id) = m.get("id").cloned() else {
            continue;
        }; // notifications get no reply
        let reply = match m["method"].as_str().unwrap_or("") {
            "initialize" => {
                json!({"protocolVersion": m["params"]["protocolVersion"].as_str().unwrap_or("2025-03-26"),
                "capabilities":{"tools":{}}, "serverInfo":{"name":"taraba","version":"0.1.0"}})
            }
            "ping" => json!({}),
            "tools/list" => {
                json!({"tools": tools.iter().map(|(n,d,s)| json!({"name":n,"description":d,"inputSchema":s})).collect::<Vec<_>>()})
            }
            "tools/call" => {
                let name = m["params"]["name"].as_str().unwrap_or("");
                match call(name, &m["params"]["arguments"]) {
                    Ok(v) => {
                        json!({"content":[{"type":"text","text": serde_json::to_string_pretty(&v).unwrap_or_default()}]})
                    }
                    Err(e) => json!({"isError":true,"content":[{"type":"text","text":e}]}),
                }
            }
            other => {
                let e = json!({"jsonrpc":"2.0","id":id,"error":{"code":-32601,"message":format!("method not found: {other}")}});
                writeln!(out.lock(), "{e}").ok();
                continue;
            }
        };
        writeln!(
            out.lock(),
            "{}",
            json!({"jsonrpc":"2.0","id":id,"result":reply})
        )
        .ok();
        out.lock().flush().ok();
    }
    Ok(())
}

fn print(v: &Value) {
    println!("{}", serde_json::to_string_pretty(v).unwrap_or_default());
}

fn run(args: &[String]) -> Result<(), String> {
    let c = Cli {
        base: std::env::var("TARABA_URL").unwrap_or_else(|_| "http://127.0.0.1:8480".into()),
        token: std::env::var("TARABA_TOKEN").unwrap_or_default(),
    };
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    let need = |n: usize| {
        if a.len() > n {
            Ok(())
        } else {
            Err(format!("lipsesc argumente\n\n{HELP}"))
        }
    };
    match a.first().copied() {
        None | Some("help" | "-h" | "--help") => print!("{HELP}"),
        Some("login") => {
            need(2)?;
            let mut b = json!({"name": a[1], "password": a[2]});
            if let Some(t) = a.get(3) {
                b["totp"] = json!(t);
            }
            println!(
                "{}",
                c.req("POST", "/auth/login", Some(b))?["token"]
                    .as_str()
                    .unwrap_or("")
            );
        }
        Some("catalog") => {
            for m in c
                .req("GET", "/catalog", None)?
                .as_array()
                .into_iter()
                .flatten()
            {
                println!(
                    "{:<16} {:<14} {} sloturi  {}",
                    m["id"].as_str().unwrap_or(""),
                    m["category"].as_str().unwrap_or(""),
                    m["slots"],
                    m["name"].as_str().unwrap_or("")
                );
            }
        }
        Some("list") => {
            for i in c
                .req("GET", "/instances", None)?
                .as_array()
                .into_iter()
                .flatten()
            {
                println!(
                    "{:<4} {:<16} {:<10} boost {}  {}",
                    i["id"],
                    i["app"].as_str().unwrap_or(""),
                    i["status"].as_str().unwrap_or(""),
                    i["boost"],
                    i["url"].as_str().unwrap_or("")
                );
            }
        }
        Some("mcp") => return mcp(&c),
        Some("system") => print(&c.req("GET", "/system", None)?),
        Some("install") => {
            need(1)?;
            let mut b = json!({"app": a[1]});
            if let Some(p) = a.iter().position(|x| *x == "--variant") {
                b["variant"] = json!(a.get(p + 1).ok_or("--variant cere o valoare")?);
            }
            print(&c.req("POST", "/instances", Some(b))?);
        }
        Some(act @ ("start" | "stop" | "restart")) => {
            need(1)?;
            print(&c.req("POST", &format!("/instances/{}/{act}", c.id(a[1])?), None)?);
        }
        Some("delete") => {
            need(1)?;
            print(&c.req("DELETE", &format!("/instances/{}", c.id(a[1])?), None)?);
        }
        Some("logs") => {
            need(1)?;
            let q = a
                .get(2)
                .map(|s| format!("?service={s}"))
                .unwrap_or_default();
            println!(
                "{}",
                c.req("GET", &format!("/instances/{}/logs{q}", c.id(a[1])?), None)?["logs"]
                    .as_str()
                    .unwrap_or("")
            );
        }
        Some("backup") => {
            need(1)?;
            print(&c.req("POST", &format!("/instances/{}/backup", c.id(a[1])?), None)?);
        }
        Some("backups") => {
            need(1)?;
            print(&c.req("GET", &format!("/instances/{}/backups", c.id(a[1])?), None)?);
        }
        Some("restore") => {
            need(2)?;
            print(&c.req(
                "POST",
                &format!("/instances/{}/restore", c.id(a[1])?),
                Some(json!({"file": a[2]})),
            )?);
        }
        Some("update") => {
            need(1)?;
            print(&c.req("POST", &format!("/instances/{}/update", c.id(a[1])?), None)?);
        }
        Some("schedule") => {
            need(2)?;
            let h: u32 = a[2].parse().map_err(|_| "ore: număr întreg")?;
            let k: u32 = a
                .get(3)
                .map(|x| x.parse().map_err(|_| "păstrează: număr întreg"))
                .transpose()?
                .unwrap_or(7);
            print(&c.req(
                "POST",
                &format!("/instances/{}/schedule", c.id(a[1])?),
                Some(json!({"every_hours": h, "keep": k})),
            )?);
        }
        Some("exec") => {
            need(1)?;
            let sep = a
                .iter()
                .position(|x| *x == "--")
                .ok_or("sintaxa: exec <instanță> [--service S] -- <comandă...>")?;
            let mut b = json!({"cmd": &a[sep + 1..]});
            if let Some(p) = a[..sep].iter().position(|x| *x == "--service") {
                b["service"] = json!(a.get(p + 1).ok_or("--service cere o valoare")?);
            }
            let r = c.req("POST", &format!("/instances/{}/exec", c.id(a[1])?), Some(b))?;
            print!("{}", r["output"].as_str().unwrap_or(""));
            if r["exit"] != 0 {
                exit(r["exit"].as_i64().unwrap_or(1).clamp(1, 255) as i32);
            }
        }
        Some("tokens") => print(&c.req("GET", "/tokens", None)?),
        Some("token-new") => {
            need(1)?;
            let days: u32 = a
                .get(3)
                .map(|x| x.parse().map_err(|_| "zile: număr întreg"))
                .transpose()?
                .unwrap_or(0);
            let r = c.req(
                "POST",
                "/tokens",
                Some(json!({"name": a[1], "scope": a.get(2).unwrap_or(&"full"), "days": days})),
            )?;
            println!("{}", r["token"].as_str().unwrap_or(""));
            eprintln!("Păstrează tokenul: nu se mai poate afișa.");
        }
        Some("token-del") => {
            need(1)?;
            print(&c.req("DELETE", &format!("/tokens/{}", a[1]), None)?);
        }
        Some(x) => return Err(format!("comandă necunoscută: {x}\n\n{HELP}")),
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Err(e) = run(&args) {
        eprintln!("eroare: {e}");
        exit(1);
    }
}
