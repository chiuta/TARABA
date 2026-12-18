//! Image updates: back up, recreate with the newest images, check health, roll back on failure.

use crate::apps::{deploy_specs, get_inst, get_inst_by_id, remove_all, specs_for, Inst};
use crate::extras::{make_backup, restore_files};
use crate::scheduler::notify;
use crate::{authed, err, User, R, S};
use axum::{
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    Json,
};
use rusqlite::{params, OptionalExtension};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};

/// How long new containers must stay up before an update counts as successful.
pub static SETTLE_SECS: AtomicU64 = AtomicU64::new(10);

#[derive(Debug, PartialEq)]
pub enum Outcome {
    NoChange,
    Updated(Vec<String>),
    RolledBack(String),
}

impl Outcome {
    pub fn to_json(&self) -> Value {
        match self {
            Outcome::NoChange => json!({ "result": "no_change" }),
            Outcome::Updated(c) => json!({ "result": "updated", "containers": c }),
            Outcome::RolledBack(r) => json!({ "result": "rolled_back", "reason": r }),
        }
    }
}

pub async fn update_instance(s: &S, u: &User, i: &Inst) -> Result<Outcome, String> {
    let specs = specs_for(s, u, i).map_err(|e| e.1)?;
    let mut old: HashMap<String, String> = HashMap::new();
    for sp in &specs {
        let id = s.backend.container_image(&sp.name).await?;
        if !id.is_empty() {
            old.insert(sp.name.clone(), id);
        }
    }
    let mut changed = vec![];
    for sp in &specs {
        s.backend
            .pull(&sp.image)
            .await
            .map_err(|e| format!("pull {}: {e}", sp.image))?;
        let new_id = s.backend.image_id(&sp.image).await?;
        if let Some(cur) = old.get(&sp.name) {
            if !new_id.is_empty() && *cur != new_id {
                changed.push(sp.name.clone());
            }
        }
    }
    if changed.is_empty() {
        return Ok(Outcome::NoChange);
    }

    // Nothing is touched unless there is a backup to go back to.
    let backup = make_backup(s, &i.name)
        .await
        .map_err(|e| format!("backup failed, update aborted: {e}"))?;
    remove_all(s, u.id, i).await.map_err(|e| e.1)?;
    let deployed = deploy_specs(s, &specs).await;
    let mut problem = deployed.as_ref().err().map(|e| e.1.clone());
    if problem.is_none() {
        tokio::time::sleep(std::time::Duration::from_secs(
            SETTLE_SECS.load(Ordering::Relaxed),
        ))
        .await;
        for sp in &specs {
            let st = s.backend.status(&sp.name).await.unwrap_or_default();
            if st != "running" {
                problem = Some(format!("{} is {st} after the update", sp.name));
                break;
            }
        }
    }
    let Some(problem) = problem else {
        return Ok(Outcome::Updated(changed));
    };

    // Roll back: old data (from the backup) and the old image ids.
    let _ = remove_all(s, u.id, i).await;
    restore_files(s, &i.name, &backup).await.map_err(|e| {
        format!("rollback failed while restoring data: {e}; original problem: {problem}")
    })?;
    let mut back = specs.clone();
    for sp in &mut back {
        if let Some(id) = old.get(&sp.name) {
            sp.image = id.clone();
        }
    }
    deploy_specs(s, &back).await.map_err(|e| {
        format!(
            "rollback failed while restarting: {}; original problem: {problem}",
            e.1
        )
    })?;
    Ok(Outcome::RolledBack(problem))
}

fn user_by_id(s: &S, uid: i64) -> Option<User> {
    s.db.lock()
        .unwrap()
        .query_row(
            "SELECT id,name,is_admin FROM users WHERE id=?1",
            [uid],
            |r| {
                Ok(User {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    admin: r.get::<_, i64>(2)? == 1,
                })
            },
        )
        .optional()
        .ok()
        .flatten()
}

pub async fn update_now(State(s): State<S>, h: HeaderMap, Path(id): Path<i64>) -> R {
    let u = authed(&s, &h)?;
    let i = get_inst(&s, u.id, id)?;
    crate::apps::not_frozen(&i)?;
    let out = update_instance(&s, &u, &i).await.map_err(crate::be)?;
    record(&s, id, &out);
    Ok(Json(out.to_json()))
}

fn record(s: &S, id: i64, o: &Outcome) {
    let text = serde_json::to_string(&o.to_json()).unwrap_or_default();
    let _ = s.db.lock().unwrap().execute(
        "UPDATE instances SET update_result=?1 WHERE id=?2",
        params![text, id],
    );
}

#[derive(Deserialize)]
pub struct AutoBody {
    enabled: bool,
}

pub async fn auto_update_set(
    State(s): State<S>,
    h: HeaderMap,
    Path(id): Path<i64>,
    Json(b): Json<AutoBody>,
) -> R {
    let u = authed(&s, &h)?;
    get_inst(&s, u.id, id)?;
    if b.enabled && !s.catalog.read().unwrap().iter().any(|_| true) {
        return err(StatusCode::BAD_REQUEST, "empty catalog");
    }
    s.db.lock().unwrap().execute(
        "UPDATE instances SET auto_update=?1 WHERE id=?2",
        params![b.enabled as i64, id],
    )?;
    Ok(Json(json!({ "auto_update": b.enabled })))
}

/// Daily pass over instances that opted in.
pub async fn updates_tick(s: &S, now: u64) {
    let due: Vec<(i64, i64)> = {
        let db = s.db.lock().unwrap();
        let mut st = db.prepare("SELECT id,user_id FROM instances WHERE auto_update=1 AND ?1 >= last_update_check + 86400").unwrap();
        st.query_map([now as i64], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap()
            .flatten()
            .collect()
    };
    for (id, uid) in due {
        let _ = s.db.lock().unwrap().execute(
            "UPDATE instances SET last_update_check=?1 WHERE id=?2",
            params![now as i64, id],
        );
        let (Some(i), Some(u)) = (get_inst_by_id(s, id), user_by_id(s, uid)) else {
            continue;
        };
        if i.status == "frozen" {
            continue;
        }
        match update_instance(s, &u, &i).await {
            Ok(o) => {
                record(s, id, &o);
                match &o {
                    Outcome::Updated(c) => {
                        notify(
                            s,
                            uid,
                            "updated",
                            &i.name,
                            &format!("updated: {}", c.join(", ")),
                        )
                        .await
                    }
                    Outcome::RolledBack(r) => {
                        notify(s, uid, "update_rolled_back", &i.name, r).await
                    }
                    Outcome::NoChange => {}
                }
            }
            Err(e) => {
                let _ = s.db.lock().unwrap().execute(
                    "UPDATE instances SET update_result=?1 WHERE id=?2",
                    params![json!({"result":"error","reason":e}).to_string(), id],
                );
                notify(s, uid, "update_failed", &i.name, &e).await;
            }
        }
    }
}
