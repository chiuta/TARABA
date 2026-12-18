//! Resource monitoring: live per-container stats, disk use, and a 24 h history sampled every 5 minutes.

use crate::apps::{container_names, get_inst};
use crate::{authed, inst_dir, R, S};
use axum::{
    extract::{Path, State},
    http::HeaderMap,
    Json,
};
use rusqlite::params;
use serde_json::json;

const SAMPLE_EVERY: u64 = 300;
const KEEP: i64 = 288;

pub fn create_tables(db: &rusqlite::Connection) {
    db.execute_batch("CREATE TABLE IF NOT EXISTS samples(instance_id INTEGER NOT NULL, ts INTEGER NOT NULL, cpu REAL NOT NULL, mem INTEGER NOT NULL);
        CREATE INDEX IF NOT EXISTS samples_i ON samples(instance_id, ts);").unwrap();
}

/// Parse `docker stats` text such as "1.23%" and "12.5MiB / 512MiB".
pub fn parse_cpu(s: &str) -> Option<f64> {
    s.trim().trim_end_matches('%').parse().ok()
}

pub fn parse_bytes(s: &str) -> Option<u64> {
    let s = s.trim();
    let split = s.find(|c: char| c.is_ascii_alphabetic())?;
    let (n, unit) = s.split_at(split);
    let n: f64 = n.trim().parse().ok()?;
    let mul = match unit.trim() {
        "B" => 1.0,
        "kB" | "KB" => 1e3,
        "MB" => 1e6,
        "GB" => 1e9,
        "TB" => 1e12,
        "KiB" => 1024.0,
        "MiB" => 1024.0 * 1024.0,
        "GiB" => 1024.0_f64.powi(3),
        "TiB" => 1024.0_f64.powi(4),
        _ => return None,
    };
    Some((n * mul) as u64)
}

pub fn parse_mem_usage(s: &str) -> Option<(u64, u64)> {
    let (a, b) = s.split_once('/')?;
    Some((parse_bytes(a)?, parse_bytes(b)?))
}

fn dir_size(p: &std::path::Path) -> u64 {
    let mut total = 0;
    let Ok(rd) = std::fs::read_dir(p) else {
        return 0;
    };
    for e in rd.flatten() {
        let Ok(t) = e.file_type() else { continue };
        if t.is_symlink() {
            continue;
        }
        if t.is_dir() {
            total += dir_size(&e.path());
        } else if let Ok(m) = e.metadata() {
            total += m.len();
        }
    }
    total
}

pub async fn stats(State(s): State<S>, h: HeaderMap, Path(id): Path<i64>) -> R {
    let u = authed(&s, &h)?;
    let i = get_inst(&s, u.id, id)?;
    let mut cs = vec![];
    for n in container_names(&s, u.id, &i) {
        if let Ok(Some(st)) = s.backend.stats(&n).await {
            cs.push(json!({"name": n, "cpu_percent": st.cpu_percent, "mem_bytes": st.mem_bytes, "mem_limit": st.mem_limit}));
        }
    }
    let dir = inst_dir(&s, &i.name);
    let disk = tokio::task::spawn_blocking(move || dir_size(&dir))
        .await
        .unwrap_or(0);
    let hist: Vec<_> = {
        let db = s.db.lock().unwrap();
        let mut st =
            db.prepare("SELECT ts,cpu,mem FROM samples WHERE instance_id=?1 ORDER BY ts")?;
        let v: Vec<_> = st.query_map([id], |r| Ok(json!({"ts": r.get::<_, i64>(0)?, "cpu": r.get::<_, f64>(1)?, "mem": r.get::<_, i64>(2)?})))?.flatten().collect();
        v
    };
    Ok(Json(
        json!({ "containers": cs, "disk_bytes": disk, "history": hist }),
    ))
}

/// Called every minute; takes a sample at most every 5 minutes.
pub async fn sample_tick(s: &S, now: u64) {
    {
        let db = s.db.lock().unwrap();
        let last: i64 = db
            .query_row(
                "SELECT COALESCE((SELECT v FROM settings WHERE k='last_sample'),'0')",
                [],
                |r| r.get::<_, String>(0),
            )
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0);
        if (now as i64) < last + SAMPLE_EVERY as i64 {
            return;
        }
        let _ = db.execute(
            "INSERT INTO settings(k,v) VALUES('last_sample',?1) ON CONFLICT(k) DO UPDATE SET v=?1",
            [now.to_string()],
        );
    }
    let targets: Vec<(i64, i64)> = {
        let db = s.db.lock().unwrap();
        let mut st = db
            .prepare("SELECT id,user_id FROM instances WHERE status='running'")
            .unwrap();
        st.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap()
            .flatten()
            .collect()
    };
    for (id, uid) in targets {
        let Some(i) = crate::apps::get_inst_by_id(s, id) else {
            continue;
        };
        let (mut cpu, mut mem, mut any) = (0.0, 0u64, false);
        for n in container_names(s, uid, &i) {
            if let Ok(Some(st)) = s.backend.stats(&n).await {
                cpu += st.cpu_percent;
                mem += st.mem_bytes;
                any = true;
            }
        }
        if !any {
            continue;
        }
        let db = s.db.lock().unwrap();
        let _ = db.execute(
            "INSERT INTO samples VALUES(?1,?2,?3,?4)",
            params![id, now as i64, cpu, mem as i64],
        );
        let _ = db.execute("DELETE FROM samples WHERE instance_id=?1 AND ts <= (SELECT ts FROM samples WHERE instance_id=?1 ORDER BY ts DESC LIMIT 1 OFFSET ?2)", params![id, KEEP]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses_docker_numbers() {
        assert_eq!(parse_cpu("1.23%"), Some(1.23));
        assert_eq!(parse_bytes("512MiB"), Some(512 * 1024 * 1024));
        assert_eq!(parse_bytes("1.5GB"), Some(1_500_000_000));
        assert_eq!(parse_bytes("0B"), Some(0));
        assert_eq!(
            parse_mem_usage("12.5MiB / 1GiB"),
            Some((13_107_200, 1_073_741_824))
        );
        assert_eq!(parse_bytes("lots"), None);
        assert_eq!(parse_mem_usage("nonsense"), None);
    }
}
