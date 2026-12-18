//! Import of a (restricted) Docker Compose file as a TARABA app.
//!
//! Only what can be run safely is accepted: images, published ports, environment, named/anonymous volumes.
//! Host bind mounts, privileged mode, extra capabilities, devices, host networking and `build:` are refused.

use crate::{valid_id, Container, CoreError, Manifest, Service};
use serde_yaml::Value;
use std::collections::BTreeMap;

#[derive(Debug)]
pub struct ComposeImport {
    pub manifest: Manifest,
    pub warnings: Vec<String>,
}

const IGNORED: &[&str] = &[
    "restart",
    "healthcheck",
    "labels",
    "container_name",
    "networks",
    "depends_on",
    "deploy",
    "logging",
    "stop_grace_period",
    "hostname",
    "tty",
    "stdin_open",
    "pull_policy",
    "platform",
    "profiles",
];
const REFUSED: &[(&str, &str)] = &[
    ("privileged", "privileged containers are not allowed"),
    ("cap_add", "extra capabilities are not allowed"),
    ("devices", "device access is not allowed"),
    (
        "network_mode",
        "custom network modes (e.g. host) are not allowed",
    ),
    ("pid", "sharing the host PID namespace is not allowed"),
    ("ipc", "sharing IPC namespaces is not allowed"),
    ("security_opt", "security options are not allowed"),
    ("volumes_from", "volumes_from is not supported"),
    ("build", "build: is not supported; use a published image"),
    (
        "command",
        "command: is not supported; the image's default command is used",
    ),
    ("entrypoint", "entrypoint: is not supported"),
    (
        "env_file",
        "env_file is not supported; put values under environment",
    ),
    ("sysctls", "sysctls are not allowed"),
    ("userns_mode", "userns_mode is not allowed"),
    ("extra_hosts", "extra_hosts is not supported"),
    (
        "secrets",
        "compose secrets are not supported; use ${secret:NAME} after import",
    ),
    ("configs", "compose configs are not supported"),
];

fn bad<T>(m: impl Into<String>) -> Result<T, CoreError> {
    Err(CoreError::Manifest(m.into()))
}

fn scalar(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}

/// "8080:80", "80", "127.0.0.1:8080:80/tcp", 80, {target: 80}
fn port_of(v: &Value) -> Result<Option<u16>, CoreError> {
    let txt = match v {
        Value::Mapping(m) => m.get("target").and_then(scalar),
        other => scalar(other),
    }
    .ok_or_else(|| CoreError::Manifest("bad port entry".into()))?;
    if txt.ends_with("/udp") {
        return Ok(None);
    }
    let t = txt.split('/').next().unwrap_or("");
    let last = t.rsplit(':').next().unwrap_or("");
    last.parse::<u16>()
        .map(Some)
        .map_err(|_| CoreError::Manifest(format!("bad port {txt:?}")))
}

fn env_of(v: Option<&Value>) -> Result<BTreeMap<String, String>, CoreError> {
    let mut out = BTreeMap::new();
    match v {
        None | Some(Value::Null) => {}
        Some(Value::Mapping(m)) => {
            for (k, val) in m {
                let k = scalar(k).ok_or_else(|| CoreError::Manifest("bad env key".into()))?;
                let val = scalar(val).ok_or_else(|| {
                    CoreError::Manifest(format!(
                        "env {k} has no value (host pass-through is not supported)"
                    ))
                })?;
                out.insert(k, val);
            }
        }
        Some(Value::Sequence(s)) => {
            for e in s {
                let e = scalar(e).ok_or_else(|| CoreError::Manifest("bad env entry".into()))?;
                let (k, val) = e
                    .split_once('=')
                    .ok_or_else(|| CoreError::Manifest(format!("env {e} has no value")))?;
                out.insert(k.to_string(), val.to_string());
            }
        }
        _ => return bad("environment must be a map or a list"),
    }
    for (k, v) in &out {
        if v.contains('$') {
            return bad(format!(
                "env {k}: '$' interpolation is not supported; write the literal value"
            ));
        }
    }
    Ok(out)
}

fn vols_of(v: Option<&Value>) -> Result<Vec<String>, CoreError> {
    let mut out = vec![];
    let Some(Value::Sequence(seq)) = v else {
        return if matches!(v, None | Some(Value::Null)) {
            Ok(out)
        } else {
            bad("volumes must be a list")
        };
    };
    for e in seq {
        let (source, target): (String, String) = match e {
            Value::String(s) => {
                let parts: Vec<&str> = s.split(':').collect();
                match parts.as_slice() {
                    [t] => (String::new(), t.to_string()),
                    [src, t, ..] => (src.to_string(), t.to_string()),
                    _ => return bad("empty volume"),
                }
            }
            Value::Mapping(m) => {
                if m.get("type").and_then(scalar).as_deref() == Some("bind") {
                    return bad("bind mounts are not allowed");
                }
                (
                    m.get("source").and_then(scalar).unwrap_or_default(),
                    m.get("target").and_then(scalar).unwrap_or_default(),
                )
            }
            _ => return bad("bad volume entry"),
        };
        if source.starts_with(['/', '.', '~']) {
            return bad(format!(
                "host bind mount {source:?} is not allowed; use a named volume"
            ));
        }
        out.push(target);
    }
    crate::check_volumes(&out)?;
    Ok(out)
}

struct Svc {
    name: String,
    image: String,
    ports: Vec<u16>,
    env: BTreeMap<String, String>,
    vols: Vec<String>,
}

fn parse_service(raw_name: &str, v: &Value) -> Result<Svc, CoreError> {
    let Value::Mapping(m) = v else {
        return bad(format!("service {raw_name} must be a mapping"));
    };
    let name = raw_name.to_lowercase().replace('_', "-");
    valid_id(&name)?;
    for (k, _) in m {
        let k = scalar(k).unwrap_or_default();
        if let Some((_, why)) = REFUSED.iter().find(|(r, _)| *r == k) {
            return bad(format!("service {raw_name}: {why}"));
        }
        let known = [
            "image",
            "ports",
            "expose",
            "environment",
            "volumes",
            "user",
            "working_dir",
        ]
        .contains(&k.as_str())
            || IGNORED.contains(&k.as_str());
        if !known {
            return bad(format!("service {raw_name}: unsupported key {k:?}"));
        }
    }
    let image = m
        .get("image")
        .and_then(scalar)
        .ok_or_else(|| CoreError::Manifest(format!("service {raw_name} has no image")))?;
    crate::valid_image(&image)?;
    let mut ports = vec![];
    for key in ["ports", "expose"] {
        if let Some(Value::Sequence(s)) = m.get(key) {
            for p in s {
                if let Some(p) = port_of(p)? {
                    ports.push((key == "ports", p));
                }
            }
        }
    }
    // published ports first
    ports.sort_by_key(|(published, _)| !*published);
    let mut warnings_unused = vec![];
    for k in ["user", "working_dir"] {
        if m.contains_key(k) {
            warnings_unused.push(k);
        }
    }
    Ok(Svc {
        name,
        image,
        ports: ports.iter().map(|(_, p)| *p).collect(),
        env: env_of(m.get("environment"))?,
        vols: vols_of(m.get("volumes"))?,
    })
}

/// Replace hostname references to sibling services (`@db:5432`, `redis://cache`, or a bare `db`) with `${host:db}`.
fn rewrite_hosts(val: &str, names: &[String]) -> (String, bool) {
    let mut out = val.to_string();
    let mut changed = false;
    for n in names {
        if out == *n {
            out = format!("${{host:{n}}}");
            changed = true;
            continue;
        }
        for pre in ["@", "//"] {
            let needle = format!("{pre}{n}");
            let mut from = 0;
            while let Some(i) = out[from..].find(&needle) {
                let at = from + i;
                let end = at + needle.len();
                let next = out[end..].chars().next();
                if matches!(next, None | Some(':') | Some('/') | Some('?')) {
                    out = format!("{}{}${{host:{n}}}{}", &out[..at], pre, &out[end..]);
                    changed = true;
                    from = at + pre.len() + n.len() + 7;
                } else {
                    from = end;
                }
            }
        }
        if let Some(rest) = out.strip_prefix(&format!("{n}:")) {
            if rest.chars().all(|c| c.is_ascii_digit()) {
                out = format!("${{host:{n}}}:{rest}");
                changed = true;
            }
        }
    }
    (out, changed)
}

pub fn from_compose(
    yaml: &str,
    id: &str,
    name: &str,
    main: Option<&str>,
) -> Result<ComposeImport, CoreError> {
    valid_id(id)?;
    let root: Value =
        serde_yaml::from_str(yaml).map_err(|e| CoreError::Manifest(format!("YAML: {e}")))?;
    let Value::Mapping(root) = root else {
        return bad("compose file must be a mapping");
    };
    for (k, v) in &root {
        match scalar(k).unwrap_or_default().as_str() {
            "services" | "version" | "name" | "networks" => {}
            "volumes" => match v {
                Value::Null => {}
                Value::Mapping(m)
                    if m.values().all(|x| {
                        matches!(x, Value::Null) || matches!(x, Value::Mapping(mm) if mm.is_empty())
                    }) => {}
                _ => return bad("top-level volumes with options/external are not supported"),
            },
            other => return bad(format!("unsupported top-level key {other:?}")),
        }
    }
    let Some(Value::Mapping(services)) = root.get("services") else {
        return bad("no services");
    };
    if services.is_empty() || services.len() > 8 {
        return bad("a compose file must have 1 to 8 services");
    }
    let mut svcs = vec![];
    for (k, v) in services {
        svcs.push(parse_service(&scalar(k).unwrap_or_default(), v)?);
    }

    let main_name =
        match main {
            Some(m) => m.to_lowercase().replace('_', "-"),
            None => {
                let with_ports: Vec<&Svc> = svcs.iter().filter(|s| !s.ports.is_empty()).collect();
                match with_ports.as_slice() {
                    [one] => one.name.clone(),
                    [] => {
                        if svcs.len() == 1 {
                            svcs[0].name.clone()
                        } else {
                            return bad("no service publishes a port; pass `main`");
                        }
                    }
                    _ => return bad(
                        "more than one service publishes ports; pass `main` to choose the web app",
                    ),
                }
            }
        };
    let main_svc = svcs
        .iter()
        .find(|s| s.name == main_name)
        .ok_or_else(|| CoreError::Manifest(format!("no service named {main_name}")))?;
    let port = *main_svc
        .ports
        .first()
        .ok_or_else(|| CoreError::Manifest("the main service has no port".into()))?;
    let helper_names: Vec<String> = svcs
        .iter()
        .filter(|s| s.name != main_name)
        .map(|s| s.name.clone())
        .collect();

    let mut warnings = vec![];
    let mut fix = |who: &str, env: &BTreeMap<String, String>| -> BTreeMap<String, String> {
        env.iter()
            .map(|(k, v)| {
                let (nv, ch) = rewrite_hosts(v, &helper_names);
                if ch {
                    warnings.push(format!(
                        "{who}: {k} now points to the helper service through ${{host:…}}"
                    ));
                }
                let up = k.to_uppercase();
                if ["PASSWORD", "PASSWD", "SECRET", "TOKEN"]
                    .iter()
                    .any(|w| up.contains(w))
                    && !nv.contains("${")
                    && !nv.is_empty()
                {
                    warnings.push(format!(
                        "{who}: {k} is a literal secret; consider a generated ${{secret:NAME}}"
                    ));
                }
                (k.clone(), nv)
            })
            .collect()
    };
    let main_env = fix(&main_name, &main_svc.env);
    let mut services = vec![];
    for s in svcs.iter().filter(|s| s.name != main_name) {
        services.push(Service {
            name: s.name.clone(),
            image: s.image.clone(),
            port: s.ports.first().copied().unwrap_or(0),
            env: fix(&s.name, &s.env),
            volumes: s.vols.clone(),
            memory_mb: 256,
            cpu_milli: 250,
        });
    }
    let manifest = Manifest {
        id: id.into(),
        name: name.trim().into(),
        category: "custom".into(),
        description: "Importat din Docker Compose".into(),
        upstream: String::new(),
        license: "necunoscută".into(),
        slots: 1,
        container: Container {
            image: main_svc.image.clone(),
            port,
            env: main_env,
            volumes: main_svc.vols.clone(),
            memory_mb: 512,
            cpu_milli: 500,
        },
        yunohost: None,
        variants: vec![],
        versions: vec![],
        generate: vec![],
        services,
        actions: vec![],
    };
    manifest.container.validate()?;
    manifest.validate_services_and_tokens()?;
    Ok(ComposeImport { manifest, warnings })
}

#[cfg(test)]
mod tests {
    use super::*;

    const WP: &str = r#"
services:
  web:
    image: wordpress:6-apache
    ports: ["8080:80"]
    environment:
      WORDPRESS_DB_HOST: db:3306
      WORDPRESS_DB_USER: wp
      WORDPRESS_DB_PASSWORD: hunter2hunter2
      WORDPRESS_DB_NAME: wp
    volumes:
      - wp_data:/var/www/html
    depends_on: [db]
    restart: unless-stopped
  db:
    image: mariadb:11
    environment:
      - MARIADB_DATABASE=wp
      - MARIADB_USER=wp
      - MARIADB_PASSWORD=hunter2hunter2
      - MARIADB_RANDOM_ROOT_PASSWORD=1
    volumes:
      - db_data:/var/lib/mysql
volumes:
  wp_data:
  db_data:
"#;

    #[test]
    fn imports_a_two_service_app() {
        let r = from_compose(WP, "mysite", "My site", None).unwrap();
        let m = r.manifest;
        assert_eq!(
            (m.container.image.as_str(), m.container.port),
            ("wordpress:6-apache", 80)
        );
        assert_eq!(m.container.env["WORDPRESS_DB_HOST"], "${host:db}:3306");
        assert_eq!(m.container.volumes, vec!["/var/www/html"]);
        assert_eq!(m.services.len(), 1);
        assert_eq!(m.services[0].name, "db");
        assert_eq!(m.services[0].env["MARIADB_USER"], "wp");
        assert!(r.warnings.iter().any(|w| w.contains("literal secret")));
        assert!(r.warnings.iter().any(|w| w.contains("${host:")));
        m.resolve("", "").unwrap();
    }

    #[test]
    fn refuses_dangerous_or_unsupported() {
        let cases = [
            ("privileged: true", "privileged"),
            ("cap_add: [NET_ADMIN]", "capabilities"),
            ("network_mode: host", "network modes"),
            ("devices: ['/dev/sda:/dev/sda']", "device"),
            ("volumes: ['/etc:/host-etc']", "bind mount"),
            ("volumes: ['./data:/data']", "bind mount"),
            ("build: .", "build"),
            ("command: sh -c 'rm -rf /'", "command"),
            ("security_opt: ['seccomp=unconfined']", "security"),
            (
                "environment: {TOKEN: '${SECRET_FROM_HOST}'}",
                "interpolation",
            ),
            ("some_future_key: 1", "unsupported key"),
        ];
        for (extra, needle) in cases {
            let y = format!(
                "services:\n  a:\n    image: x/y\n    ports: ['80:80']\n    {}\n",
                extra
            );
            let e = from_compose(&y, "a1", "A", None)
                .err()
                .unwrap_or_else(|| panic!("accepted: {extra}"))
                .to_string();
            assert!(e.contains(needle), "{extra} -> {e}");
        }
        assert!(from_compose(
            "services:\n  a:\n    image: --privileged\n",
            "a1",
            "A",
            None
        )
        .is_err());
    }

    #[test]
    fn needs_a_clear_main_service() {
        let y = "services:\n  a:\n    image: x/a\n    ports: ['80:80']\n  b:\n    image: x/b\n    ports: ['81:81']\n";
        assert!(from_compose(y, "x1", "X", None)
            .unwrap_err()
            .to_string()
            .contains("more than one"));
        assert_eq!(
            from_compose(y, "x1", "X", Some("b"))
                .unwrap()
                .manifest
                .container
                .port,
            81
        );
    }

    #[test]
    fn hostname_rewrite_is_conservative() {
        let n = vec!["db".to_string(), "cache".to_string()];
        assert_eq!(
            rewrite_hosts("postgres://u:p@db:5432/db", &n).0,
            "postgres://u:p@${host:db}:5432/db"
        );
        assert_eq!(
            rewrite_hosts("redis://cache", &n).0,
            "redis://${host:cache}"
        );
        assert_eq!(rewrite_hosts("db_name", &n).0, "db_name");
        assert_eq!(rewrite_hosts("mydb", &n).0, "mydb");
        assert_eq!(rewrite_hosts("db", &n).0, "${host:db}");
    }
}
