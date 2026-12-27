//! Catalog, custom apps and instance lifecycle (install, boost, version, files, logs).

use crate::backend::DeploySpec;
use crate::{authed, be, err, find_app, inst_dir, ApiError, User, R, S};
use axum::{
    body::Body,
    extract::{Multipart, Path, Query, State},
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use rusqlite::{params, OptionalExtension};
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use taraba_core::{
    boosted, check_slots, expand, instance_host, safe_join, valid_id, Container, ExpandCtx,
    Manifest, MAX_BOOST,
};

pub struct Inst {
    pub id: i64,
    pub name: String,
    pub app_id: String,
    pub boost: u32,
    pub status: String,
    pub variant: String,
    pub version: String,
}

const COLS: &str = "id,name,app_id,boost,status,variant,version";

fn row(r: &rusqlite::Row) -> rusqlite::Result<Inst> {
    Ok(Inst {
        id: r.get(0)?,
        name: r.get(1)?,
        app_id: r.get(2)?,
        boost: r.get(3)?,
        status: r.get(4)?,
        variant: r.get(5)?,
        version: r.get(6)?,
    })
}

pub(crate) fn get_inst(s: &S, uid: i64, id: i64) -> Result<Inst, ApiError> {
    s.db.lock()
        .unwrap()
        .query_row(
            &format!("SELECT {COLS} FROM instances WHERE id=?1 AND user_id=?2"),
            [id, uid],
            row,
        )
        .optional()?
        .ok_or(ApiError(StatusCode::NOT_FOUND, "no such instance".into()))
}

pub(crate) fn get_inst_by_id(s: &S, id: i64) -> Option<Inst> {
    s.db.lock()
        .unwrap()
        .query_row(
            &format!("SELECT {COLS} FROM instances WHERE id=?1"),
            [id],
            row,
        )
        .optional()
        .ok()
        .flatten()
}

pub(crate) fn user_instances(s: &S, uid: i64) -> Result<Vec<Inst>, ApiError> {
    let db = s.db.lock().unwrap();
    let mut st = db.prepare(&format!(
        "SELECT {COLS} FROM instances WHERE user_id=?1 ORDER BY id"
    ))?;
    let rows = st.query_map([uid], row)?;
    Ok(rows.collect::<Result<_, _>>()?)
}

/// Slots an instance occupies: its variant's cost plus one per boost step.
fn inst_cost(s: &S, uid: i64, i: &Inst) -> u32 {
    let base = find_app(s, uid, &i.app_id)
        .map(|m| {
            m.resolve(&i.variant, &i.version)
                .map(|r| r.slots)
                .unwrap_or(m.slots)
        })
        .unwrap_or(1);
    if i.status == "frozen" {
        return 0;
    } // App Freeze: a suspended app does not hold slots
    base + i.boost.min(MAX_BOOST)
}

/// Slots of this user's plan: the per-user override, else the server default.
pub(crate) fn user_slots(s: &S, uid: i64) -> u32 {
    s.db.lock()
        .unwrap()
        .query_row("SELECT slots FROM users WHERE id=?1", [uid], |r| {
            r.get::<_, Option<u32>>(0)
        })
        .ok()
        .flatten()
        .unwrap_or(s.cfg.slots_per_user)
}

pub(crate) fn not_frozen(i: &Inst) -> Result<(), ApiError> {
    if i.status == "frozen" {
        return err(
            StatusCode::CONFLICT,
            "instance is frozen: unfreeze it first",
        );
    }
    Ok(())
}

pub(crate) fn used_slots(s: &S, uid: i64) -> Result<u32, ApiError> {
    Ok(user_instances(s, uid)?
        .iter()
        .map(|i| inst_cost(s, uid, i))
        .sum())
}

fn net_name(user: &str) -> String {
    format!("taraba-net-{user}")
}
pub(crate) fn shared_dir(s: &S, user: &str) -> std::path::PathBuf {
    s.cfg.data_dir.join("shared").join(user)
}

/// Names of the containers of an instance: the app first, then its helper services.
pub(crate) fn container_names(s: &S, uid: i64, i: &Inst) -> Vec<String> {
    let mut v = vec![i.name.clone()];
    if let Some(m) = find_app(s, uid, &i.app_id) {
        if let Ok(r) = m.resolve(&i.variant, &i.version) {
            v.extend(r.services.iter().map(|x| format!("{}-{}", i.name, x.name)));
        }
    }
    v
}

/// Load the instance's generated secrets, creating the ones that don't exist yet.
fn secrets_for(s: &S, iid: i64, names: &[String]) -> Result<BTreeMap<String, String>, ApiError> {
    let db = s.db.lock().unwrap();
    let mut out = BTreeMap::new();
    for n in names {
        let have: Option<String> = db
            .query_row(
                "SELECT value FROM instance_secrets WHERE instance_id=?1 AND name=?2",
                params![iid, n],
                |r| r.get(0),
            )
            .optional()?;
        let v = match have {
            Some(v) => v,
            None => {
                let v = crate::auth::random_secret();
                db.execute(
                    "INSERT INTO instance_secrets VALUES(?1,?2,?3)",
                    params![iid, n, v],
                )?;
                v
            }
        };
        out.insert(n.clone(), v);
    }
    Ok(out)
}

fn expand_env(
    env: &BTreeMap<String, String>,
    c: &ExpandCtx,
) -> Result<BTreeMap<String, String>, ApiError> {
    env.iter()
        .map(|(k, v)| Ok((k.clone(), expand(v, c)?)))
        .collect()
}

/// Helper services first, the app last (it may need them at startup).
pub(crate) fn specs_for(s: &S, u: &User, i: &Inst) -> Result<Vec<DeploySpec>, ApiError> {
    let m = find_app(s, u.id, &i.app_id)
        .ok_or(ApiError(StatusCode::NOT_FOUND, "app not in catalog".into()))?;
    let r = m.resolve(&i.variant, &i.version)?;
    let secrets = secrets_for(s, i.id, &m.generate)?;
    let host = instance_host(&m.id, &u.name, &s.cfg.base_domain);
    let svc_names: Vec<String> = r.services.iter().map(|x| x.name.clone()).collect();
    let ctx = ExpandCtx {
        app: &m.id,
        public_host: &host,
        secrets: &secrets,
        services: &svc_names,
    };
    let base = inst_dir(s, &i.name);
    let network = net_name(&u.name);
    let mut out = vec![];
    for sv in &r.services {
        let dir = base.join(format!("svc-{}", sv.name));
        out.push(DeploySpec {
            name: format!("{}-{}", i.name, sv.name),
            image: sv.image.clone(),
            container_port: sv.port,
            host_port: None,
            env: expand_env(&sv.env, &ctx)?,
            volumes: sv
                .volumes
                .iter()
                .enumerate()
                .map(|(n, c)| {
                    (
                        dir.join(format!("vol{n}")).to_string_lossy().into_owned(),
                        c.clone(),
                    )
                })
                .collect(),
            memory_mb: sv.memory_mb,
            cpu_milli: sv.cpu_milli,
            yunohost_app: None,
            domain: host.clone(),
            network: network.clone(),
            alias: format!("{}-{}", m.id, sv.name),
        });
    }
    let mut volumes: Vec<(String, String)> = m
        .container
        .volumes
        .iter()
        .enumerate()
        .map(|(n, c)| {
            (
                base.join(format!("vol{n}")).to_string_lossy().into_owned(),
                c.clone(),
            )
        })
        .collect();
    // Storage shared by every app of this user.
    volumes.push((
        shared_dir(s, &u.name).to_string_lossy().into_owned(),
        "/storage".into(),
    ));
    out.push(DeploySpec {
        name: i.name.clone(),
        image: r.image.clone(),
        container_port: m.container.port,
        host_port: Some(20000 + i.id as u16),
        env: expand_env(&r.env, &ctx)?,
        volumes,
        memory_mb: boosted(r.memory_mb, i.boost),
        cpu_milli: boosted(r.cpu_milli, i.boost),
        yunohost_app: m.yunohost.as_ref().map(|y| y.app_id.clone()),
        domain: host,
        network,
        alias: m.id.clone(),
    });
    Ok(out)
}

pub(crate) async fn deploy_instance(s: &S, u: &User, i: &Inst) -> Result<(), ApiError> {
    let specs = specs_for(s, u, i)?;
    deploy_specs(s, &specs).await
}

pub(crate) async fn deploy_specs(s: &S, specs: &[DeploySpec]) -> Result<(), ApiError> {
    for sp in specs {
        for (h, _) in &sp.volumes {
            tokio::fs::create_dir_all(h)
                .await
                .map_err(|e| be(e.to_string()))?;
        }
    }
    s.backend
        .ensure_network(&specs[0].network)
        .await
        .map_err(be)?;
    let mut done: Vec<&str> = vec![];
    for sp in specs {
        if let Err(e) = s.backend.deploy(sp).await {
            for n in done.iter().rev() {
                let _ = s.backend.remove(n).await;
            }
            return Err(be(e));
        }
        done.push(&sp.name);
    }
    Ok(())
}

pub(crate) async fn remove_all(s: &S, uid: i64, i: &Inst) -> Result<(), ApiError> {
    for n in container_names(s, uid, i) {
        s.backend.remove(&n).await.map_err(be)?;
    }
    Ok(())
}

/// Remove and recreate the containers (data is in bind mounts, so it survives).
async fn redeploy(s: &S, u: &User, i: &Inst) -> Result<(), ApiError> {
    remove_all(s, u.id, i).await?;
    deploy_instance(s, u, i).await
}

fn view(s: &S, u: &User, i: &Inst) -> Value {
    let port = find_app(s, u.id, &i.app_id)
        .map(|m| m.container.port)
        .unwrap_or(0);
    // The port published by the backend on this machine. With the default domain nothing
    // serves `app.user.localhost`, so that address is the one to open.
    let local_url = format!("http://127.0.0.1:{}", 20000 + i.id as u16);
    let url = if s.cfg.base_domain == "localhost" {
        local_url.clone()
    } else {
        format!(
            "https://{}",
            instance_host(&i.app_id, &u.name, &s.cfg.base_domain)
        )
    };
    json!({ "id": i.id, "name": i.name, "app": i.app_id, "boost": i.boost, "status": i.status,
        "variant": i.variant, "version": i.version,
        "url": url, "local_url": local_url,
        "internal": format!("http://{}:{}", i.app_id, port),
        "schedule": schedule_of(s, i.id), "update": update_of(s, i.id) })
}

fn schedule_of(s: &S, id: i64) -> Value {
    s.db.lock()
        .unwrap()
        .query_row(
            "SELECT backup_every,backup_keep,last_backup,last_error FROM instances WHERE id=?1",
            [id],
            |r| {
                Ok(
                    json!({ "every_hours": r.get::<_, i64>(0)?, "keep": r.get::<_, i64>(1)?,
            "last_backup": r.get::<_, i64>(2)?, "last_error": r.get::<_, String>(3)? }),
                )
            },
        )
        .unwrap_or(Value::Null)
}

fn update_of(s: &S, id: i64) -> Value {
    s.db.lock().unwrap().query_row("SELECT auto_update,last_update_check,update_result FROM instances WHERE id=?1", [id],
        |r| Ok(json!({ "auto": r.get::<_, i64>(0)? == 1, "last_check": r.get::<_, i64>(1)?,
            "last_result": serde_json::from_str::<Value>(&r.get::<_, String>(2)?).unwrap_or(Value::Null) }))).unwrap_or(Value::Null)
}

pub async fn catalog(State(s): State<S>, h: HeaderMap) -> R {
    let u = authed(&s, &h)?;
    let mut all = serde_json::to_value(&*s.catalog.read().unwrap()).unwrap();
    let customs: Vec<String> = {
        let db = s.db.lock().unwrap();
        let mut st = db.prepare("SELECT json FROM custom_apps WHERE user_id=?1 ORDER BY app_id")?;
        let rows = st.query_map([u.id], |r| r.get::<_, String>(0))?;
        rows.collect::<Result<_, _>>()?
    };
    for j in customs {
        if let Ok(v) = serde_json::from_str::<Value>(&j) {
            all.as_array_mut().unwrap().push(v);
        }
    }
    Ok(Json(all))
}

pub async fn system(State(s): State<S>, h: HeaderMap) -> R {
    let u = authed(&s, &h)?;
    let used = used_slots(&s, u.id)?;
    let total = user_slots(&s, u.id);
    Ok(Json(json!({ "slots_total": total, "slots_used": used,
        "slots_free": total.saturating_sub(used), "user": u.name, "admin": u.admin })))
}

// ---------- custom apps (single image, user-defined) ----------

#[derive(Deserialize)]
pub struct CustomApp {
    id: String,
    name: String,
    image: String,
    port: u16,
    #[serde(default)]
    env: BTreeMap<String, String>,
    #[serde(default)]
    volumes: Vec<String>,
}

/// Validate and save a user-defined app (from the form or from a compose import).
fn store_custom(s: &S, u: &User, m: Manifest) -> Result<Manifest, ApiError> {
    valid_id(&m.id)?;
    if m.name.trim().is_empty() || m.name.len() > 80 || m.name.contains(char::is_control) {
        return err(StatusCode::BAD_REQUEST, "bad name");
    }
    if s.catalog.read().unwrap().iter().any(|x| x.id == m.id) {
        return err(StatusCode::CONFLICT, "id used by the catalog");
    }
    m.container.validate()?;
    m.validate_services_and_tokens()?;
    let n: i64 = s.db.lock().unwrap().query_row(
        "SELECT COUNT(*) FROM custom_apps WHERE user_id=?1",
        [u.id],
        |r| r.get(0),
    )?;
    if n >= 20 {
        return err(StatusCode::BAD_REQUEST, "at most 20 custom apps");
    }
    let r = s.db.lock().unwrap().execute(
        "INSERT INTO custom_apps VALUES(?1,?2,?3)",
        params![u.id, m.id, serde_json::to_string(&m).unwrap()],
    );
    if r.is_err() {
        return err(StatusCode::CONFLICT, "custom app exists");
    }
    Ok(m)
}

pub async fn custom_create(State(s): State<S>, h: HeaderMap, Json(c): Json<CustomApp>) -> R {
    let u = authed(&s, &h)?;
    let m = Manifest {
        id: c.id,
        name: c.name.trim().to_string(),
        category: "custom".into(),
        description: "Aplicație proprie".into(),
        upstream: String::new(),
        license: "necunoscută".into(),
        slots: 1,
        container: Container {
            image: c.image,
            port: c.port,
            env: c.env,
            volumes: c.volumes,
            memory_mb: 512,
            cpu_milli: 500,
        },
        yunohost: None,
        variants: vec![],
        versions: vec![],
        generate: vec![],
        services: vec![],
        actions: vec![],
    };
    Ok(Json(
        serde_json::to_value(store_custom(&s, &u, m)?).unwrap(),
    ))
}

#[derive(Deserialize)]
pub struct ComposeBody {
    id: String,
    name: String,
    compose: String,
    #[serde(default)]
    main: Option<String>,
}

pub async fn custom_compose(State(s): State<S>, h: HeaderMap, Json(c): Json<ComposeBody>) -> R {
    let u = authed(&s, &h)?;
    if c.compose.len() > 64 * 1024 {
        return err(StatusCode::BAD_REQUEST, "compose file too large");
    }
    let imp = taraba_core::compose::from_compose(&c.compose, &c.id, &c.name, c.main.as_deref())?;
    let m = store_custom(&s, &u, imp.manifest)?;
    Ok(Json(json!({ "app": m, "warnings": imp.warnings })))
}

pub async fn custom_list(State(s): State<S>, h: HeaderMap) -> R {
    let u = authed(&s, &h)?;
    let db = s.db.lock().unwrap();
    let mut st = db.prepare("SELECT json FROM custom_apps WHERE user_id=?1 ORDER BY app_id")?;
    let rows = st.query_map([u.id], |r| r.get::<_, String>(0))?;
    let v: Vec<Value> = rows
        .flatten()
        .filter_map(|j| serde_json::from_str(&j).ok())
        .collect();
    Ok(Json(Value::Array(v)))
}

pub async fn custom_delete(State(s): State<S>, h: HeaderMap, Path(id): Path<String>) -> R {
    let u = authed(&s, &h)?;
    if user_instances(&s, u.id)?.iter().any(|i| i.app_id == id) {
        return err(StatusCode::CONFLICT, "app has an instance; delete it first");
    }
    let n = s.db.lock().unwrap().execute(
        "DELETE FROM custom_apps WHERE user_id=?1 AND app_id=?2",
        params![u.id, id],
    )?;
    if n == 0 {
        return err(StatusCode::NOT_FOUND, "no such custom app");
    }
    Ok(Json(json!({ "ok": true })))
}

// ---------- instances ----------

pub async fn list_instances(State(s): State<S>, h: HeaderMap) -> R {
    let u = authed(&s, &h)?;
    let items = user_instances(&s, u.id)?;
    Ok(Json(Value::Array(
        items.iter().map(|i| view(&s, &u, i)).collect(),
    )))
}

#[derive(Deserialize)]
pub struct NewInst {
    app: String,
    #[serde(default)]
    boost: u32,
    #[serde(default)]
    variant: String,
    #[serde(default)]
    version: String,
}

pub async fn create_instance(State(s): State<S>, h: HeaderMap, Json(n): Json<NewInst>) -> R {
    let u = authed(&s, &h)?;
    let m =
        find_app(&s, u.id, &n.app).ok_or(ApiError(StatusCode::NOT_FOUND, "unknown app".into()))?;
    let r = m.resolve(&n.variant, &n.version)?;
    if n.boost > MAX_BOOST {
        return err(StatusCode::BAD_REQUEST, "boost too high");
    }
    check_slots(
        user_slots(&s, u.id),
        used_slots(&s, u.id)?,
        r.slots + n.boost,
    )?;
    if user_instances(&s, u.id)?.iter().any(|i| i.app_id == m.id) {
        return err(StatusCode::CONFLICT, "app already installed");
    }
    let name = format!("{}-{}", m.id, u.name);
    let id = {
        let db = s.db.lock().unwrap();
        db.execute("INSERT INTO instances(user_id,name,app_id,boost,status,variant,version) VALUES(?1,?2,?3,?4,'running',?5,?6)",
            params![u.id, name, m.id, n.boost, n.variant, n.version])?;
        db.last_insert_rowid()
    };
    let inst = get_inst(&s, u.id, id)?;
    if let Err(e) = deploy_instance(&s, &u, &inst).await {
        s.db.lock()
            .unwrap()
            .execute("DELETE FROM instances WHERE id=?1", [id])?;
        return Err(e);
    }
    Ok(Json(view(&s, &u, &inst)))
}

pub async fn action(State(s): State<S>, h: HeaderMap, Path((id, act)): Path<(i64, String)>) -> R {
    let u = authed(&s, &h)?;
    let i = get_inst(&s, u.id, id)?;
    let names = container_names(&s, u.id, &i);
    if matches!(act.as_str(), "start" | "restart") {
        not_frozen(&i)?;
    }
    let new = match act.as_str() {
        "freeze" => {
            for n in &names {
                s.backend.stop(n).await.map_err(be)?;
            }
            "frozen"
        }
        "unfreeze" => {
            if i.status != "frozen" {
                return err(StatusCode::CONFLICT, "instance is not frozen");
            }
            // it needs its slots back
            let m = find_app(&s, u.id, &i.app_id)
                .ok_or(ApiError(StatusCode::NOT_FOUND, "app".into()))?;
            let r = m.resolve(&i.variant, &i.version)?;
            check_slots(
                user_slots(&s, u.id),
                used_slots(&s, u.id)?,
                r.slots + i.boost,
            )?;
            for n in names.iter().rev() {
                s.backend.start(n).await.map_err(be)?;
            }
            "running"
        }
        "start" => {
            for n in names.iter().rev() {
                s.backend.start(n).await.map_err(be)?;
            }
            "running"
        }
        "stop" => {
            for n in &names {
                s.backend.stop(n).await.map_err(be)?;
            }
            "stopped"
        }
        "restart" => {
            for n in &names {
                s.backend.stop(n).await.map_err(be)?;
            }
            for n in names.iter().rev() {
                s.backend.start(n).await.map_err(be)?;
            }
            "running"
        }
        _ => return err(StatusCode::NOT_FOUND, "unknown action"),
    };
    s.db.lock().unwrap().execute(
        "UPDATE instances SET status=?1 WHERE id=?2",
        params![new, id],
    )?;
    Ok(Json(json!({ "status": new })))
}

pub async fn delete_instance(State(s): State<S>, h: HeaderMap, Path(id): Path<i64>) -> R {
    let u = authed(&s, &h)?;
    let i = get_inst(&s, u.id, id)?;
    remove_all(&s, u.id, &i).await?;
    let db = s.db.lock().unwrap();
    db.execute("DELETE FROM domains WHERE instance_id=?1", [id])?;
    db.execute("DELETE FROM instance_secrets WHERE instance_id=?1", [id])?;
    db.execute("DELETE FROM instances WHERE id=?1", [id])?;
    Ok(Json(json!({ "ok": true })))
}

/// Apply a change to boost/version, redeploy, and roll the row back if the redeploy fails.
async fn change_and_redeploy(s: &S, u: &User, old: Inst, boost: u32, version: String) -> R {
    not_frozen(&old)?;
    s.db.lock().unwrap().execute(
        "UPDATE instances SET boost=?1, version=?2 WHERE id=?3",
        params![boost, version, old.id],
    )?;
    let new = get_inst(s, u.id, old.id)?;
    if let Err(e) = redeploy(s, u, &new).await {
        let _ = s.db.lock().unwrap().execute(
            "UPDATE instances SET boost=?1, version=?2 WHERE id=?3",
            params![old.boost, old.version, old.id],
        );
        let _ = deploy_instance(s, u, &old).await; // best effort: bring the old one back
        return Err(e);
    }
    s.db.lock().unwrap().execute(
        "UPDATE instances SET status='running' WHERE id=?1",
        [old.id],
    )?;
    Ok(Json(view(s, u, &get_inst(s, u.id, old.id)?)))
}

#[derive(Deserialize)]
pub struct BoostBody {
    boost: u32,
}

pub async fn set_boost(
    State(s): State<S>,
    h: HeaderMap,
    Path(id): Path<i64>,
    Json(b): Json<BoostBody>,
) -> R {
    let u = authed(&s, &h)?;
    let i = get_inst(&s, u.id, id)?;
    if b.boost > MAX_BOOST {
        return err(StatusCode::BAD_REQUEST, "boost too high");
    }
    let used_other = used_slots(&s, u.id)? - inst_cost(&s, u.id, &i);
    let m = find_app(&s, u.id, &i.app_id).ok_or(ApiError(StatusCode::NOT_FOUND, "app".into()))?;
    let r = m.resolve(&i.variant, &i.version)?;
    check_slots(user_slots(&s, u.id), used_other, r.slots + b.boost)?;
    let v = i.version.clone();
    change_and_redeploy(&s, &u, i, b.boost, v).await
}

#[derive(Deserialize)]
pub struct VersionBody {
    version: String,
}

pub async fn set_version(
    State(s): State<S>,
    h: HeaderMap,
    Path(id): Path<i64>,
    Json(b): Json<VersionBody>,
) -> R {
    let u = authed(&s, &h)?;
    let i = get_inst(&s, u.id, id)?;
    let m = find_app(&s, u.id, &i.app_id).ok_or(ApiError(StatusCode::NOT_FOUND, "app".into()))?;
    m.resolve(&i.variant, &b.version)?; // rejects versions not listed in the manifest
    let boost = i.boost;
    change_and_redeploy(&s, &u, i, boost, b.version).await
}

#[derive(Deserialize)]
pub struct LogQ {
    #[serde(default)]
    service: String,
}

pub async fn logs(
    State(s): State<S>,
    h: HeaderMap,
    Path(id): Path<i64>,
    Query(q): Query<LogQ>,
) -> R {
    let u = authed(&s, &h)?;
    let i = get_inst(&s, u.id, id)?;
    let target = if q.service.is_empty() {
        i.name.clone()
    } else {
        format!("{}-{}", i.name, q.service)
    };
    if !container_names(&s, u.id, &i).contains(&target) {
        return err(StatusCode::NOT_FOUND, "no such service");
    }
    Ok(Json(
        json!({ "logs": s.backend.logs(&target, 200).await.map_err(be)? }),
    ))
}

/// Generated secrets (e.g. database passwords) — visible only to the instance owner.
pub async fn secrets(State(s): State<S>, h: HeaderMap, Path(id): Path<i64>) -> R {
    let u = authed(&s, &h)?;
    get_inst(&s, u.id, id)?;
    let db = s.db.lock().unwrap();
    let mut st =
        db.prepare("SELECT name,value FROM instance_secrets WHERE instance_id=?1 ORDER BY name")?;
    let m: BTreeMap<String, String> = st
        .query_map([id], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<Result<_, _>>()?;
    Ok(Json(serde_json::to_value(m).unwrap()))
}

// ---------- files ----------

/// The containers own the content of the instance directory, so they can plant symbolic links
/// (`ln -s /etc/shadow /data/x`). The lexical `safe_join` is not enough: resolve the path on the host
/// and refuse anything that ends up outside the instance directory.
/// For paths that do not exist yet (an upload target), the deepest existing ancestor is checked.
fn inside_instance(root: &std::path::Path, p: &std::path::Path) -> Result<(), ApiError> {
    let escape = || {
        ApiError(
            StatusCode::BAD_REQUEST,
            "path escapes the instance directory (symbolic link)".into(),
        )
    };
    let root = match std::fs::canonicalize(root) {
        Ok(r) => r,
        Err(_) => return Ok(()),
    }; // nothing on disk yet
    let mut cur = p;
    loop {
        if std::fs::symlink_metadata(cur).is_ok() {
            let real = std::fs::canonicalize(cur).map_err(|_| escape())?; // dangling link = refuse
            return if real.starts_with(&root) {
                Ok(())
            } else {
                Err(escape())
            };
        }
        match cur.parent() {
            Some(up) if up != cur => cur = up,
            _ => return Err(escape()),
        }
    }
}

#[derive(Deserialize)]
pub struct PathQ {
    #[serde(default)]
    path: String,
}

pub async fn files_list(
    State(s): State<S>,
    h: HeaderMap,
    Path(id): Path<i64>,
    Query(q): Query<PathQ>,
) -> R {
    let u = authed(&s, &h)?;
    let i = get_inst(&s, u.id, id)?;
    let dir = safe_join(&inst_dir(&s, &i.name), &q.path)?;
    inside_instance(&inst_dir(&s, &i.name), &dir)?;
    let mut rd = tokio::fs::read_dir(&dir)
        .await
        .map_err(|_| ApiError(StatusCode::NOT_FOUND, "no such dir".into()))?;
    let mut out = vec![];
    while let Ok(Some(e)) = rd.next_entry().await {
        let md = e.metadata().await.ok();
        out.push(json!({ "name": e.file_name().to_string_lossy(),
            "dir": md.as_ref().map(|m| m.is_dir()).unwrap_or(false),
            "size": md.map(|m| m.len()).unwrap_or(0) }));
    }
    Ok(Json(Value::Array(out)))
}

pub async fn files_download(
    State(s): State<S>,
    h: HeaderMap,
    Path(id): Path<i64>,
    Query(q): Query<PathQ>,
) -> Result<Response, ApiError> {
    let u = authed(&s, &h)?;
    let i = get_inst(&s, u.id, id)?;
    let p = safe_join(&inst_dir(&s, &i.name), &q.path)?;
    inside_instance(&inst_dir(&s, &i.name), &p)?;
    let data = tokio::fs::read(&p)
        .await
        .map_err(|_| ApiError(StatusCode::NOT_FOUND, "no such file".into()))?;
    Ok((
        [(header::CONTENT_TYPE, "application/octet-stream")],
        Body::from(data),
    )
        .into_response())
}

pub async fn files_upload(
    State(s): State<S>,
    h: HeaderMap,
    Path(id): Path<i64>,
    Query(q): Query<PathQ>,
    mut mp: Multipart,
) -> R {
    let u = authed(&s, &h)?;
    let i = get_inst(&s, u.id, id)?;
    let dir = safe_join(&inst_dir(&s, &i.name), &q.path)?;
    inside_instance(&inst_dir(&s, &i.name), &dir)?; // before creating anything through a planted link
    tokio::fs::create_dir_all(&dir)
        .await
        .map_err(|e| be(e.to_string()))?;
    inside_instance(&inst_dir(&s, &i.name), &dir)?;
    let mut n = 0;
    while let Some(f) = mp
        .next_field()
        .await
        .map_err(|e| ApiError(StatusCode::BAD_REQUEST, e.to_string()))?
    {
        let fname = f.file_name().unwrap_or("").to_string();
        let leaf = std::path::Path::new(&fname)
            .file_name()
            .and_then(|x| x.to_str())
            .unwrap_or("")
            .to_string();
        if leaf.is_empty() || leaf == ".." {
            return err(StatusCode::BAD_REQUEST, "bad file name");
        }
        let bytes = f
            .bytes()
            .await
            .map_err(|e| ApiError(StatusCode::BAD_REQUEST, e.to_string()))?;
        let target = dir.join(leaf);
        // never write through a link: `tokio::fs::write` would follow it to a file outside the instance
        if std::fs::symlink_metadata(&target).is_ok_and(|m| m.file_type().is_symlink()) {
            return err(
                StatusCode::BAD_REQUEST,
                "refusing to overwrite a symbolic link",
            );
        }
        tokio::fs::write(target, bytes)
            .await
            .map_err(|e| be(e.to_string()))?;
        n += 1;
    }
    Ok(Json(json!({ "uploaded": n })))
}

// ---------- console (non-interactive exec) ----------

#[derive(Deserialize)]
pub struct ExecBody {
    #[serde(default)]
    service: String,
    cmd: Vec<String>,
}

pub async fn exec(
    State(s): State<S>,
    h: HeaderMap,
    Path(id): Path<i64>,
    Json(b): Json<ExecBody>,
) -> R {
    let u = authed(&s, &h)?;
    let i = get_inst(&s, u.id, id)?;
    if b.cmd.is_empty()
        || b.cmd.len() > 32
        || b.cmd.iter().any(|a| a.len() > 4096 || a.contains('\0'))
    {
        return err(StatusCode::BAD_REQUEST, "cmd must be 1..32 arguments");
    }
    let target = if b.service.is_empty() {
        i.name.clone()
    } else {
        format!("{}-{}", i.name, b.service)
    };
    if !container_names(&s, u.id, &i).contains(&target) {
        return err(StatusCode::NOT_FOUND, "no such service");
    }
    let (code, mut out) = tokio::time::timeout(
        std::time::Duration::from_secs(30),
        s.backend.exec(&target, &b.cmd),
    )
    .await
    .map_err(|_| be("command timed out after 30 s".into()))?
    .map_err(be)?;
    if out.len() > 256 * 1024 {
        out.truncate(256 * 1024);
        out.push_str("\n[truncated]");
    }
    Ok(Json(json!({ "exit": code, "output": out })))
}

// ---------- package-defined actions ----------

pub async fn list_actions(State(s): State<S>, h: HeaderMap, Path(id): Path<i64>) -> R {
    let u = authed(&s, &h)?;
    let i = get_inst(&s, u.id, id)?;
    let m = find_app(&s, u.id, &i.app_id).ok_or(ApiError(StatusCode::NOT_FOUND, "app".into()))?;
    Ok(Json(json!(m
        .actions
        .iter()
        .map(|a| json!({"id": a.id, "label": a.label}))
        .collect::<Vec<_>>())))
}

pub async fn run_action(
    State(s): State<S>,
    h: HeaderMap,
    Path((id, aid)): Path<(i64, String)>,
) -> R {
    let u = authed(&s, &h)?;
    let i = get_inst(&s, u.id, id)?;
    not_frozen(&i)?;
    let m = find_app(&s, u.id, &i.app_id).ok_or(ApiError(StatusCode::NOT_FOUND, "app".into()))?;
    let a = m
        .actions
        .iter()
        .find(|a| a.id == aid)
        .ok_or(ApiError(StatusCode::NOT_FOUND, "no such action".into()))?;
    let target = if a.service.is_empty() {
        i.name.clone()
    } else {
        format!("{}-{}", i.name, a.service)
    };
    let (code, mut out) = tokio::time::timeout(
        std::time::Duration::from_secs(120),
        s.backend.exec(&target, &a.cmd),
    )
    .await
    .map_err(|_| be("action timed out after 120 s".into()))?
    .map_err(be)?;
    if out.len() > 256 * 1024 {
        out.truncate(256 * 1024);
        out.push_str("\n[truncated]");
    }
    Ok(Json(json!({ "exit": code, "output": out })))
}
