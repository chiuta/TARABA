//! TARABA core: catalog manifests, slot accounting, safe paths.
//! Clean-room: written from public functional descriptions only.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum CoreError {
    #[error("invalid identifier: {0}")]
    BadId(String),
    #[error("not enough free slots (need {need}, free {free})")]
    NoSlots { need: u32, free: u32 },
    #[error("path escapes the instance directory")]
    PathEscape,
    #[error("manifest error: {0}")]
    Manifest(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Container {
    pub image: String,
    pub port: u16,
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    /// Paths inside the container persisted under the instance data dir.
    #[serde(default)]
    pub volumes: Vec<String>,
    /// Base memory limit in MiB (before boost).
    #[serde(default = "default_mem")]
    pub memory_mb: u32,
    /// Base CPU limit in millicores (before boost).
    #[serde(default = "default_cpu")]
    pub cpu_milli: u32,
}
fn default_mem() -> u32 {
    512
}
fn default_cpu() -> u32 {
    500
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YunoHostRef {
    pub app_id: String,
}

fn default_svc_mem() -> u32 {
    256
}
fn default_svc_cpu() -> u32 {
    250
}

/// A button defined by the package: runs a fixed command (argv, no shell) in a container of the instance.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Action {
    pub id: String,
    pub label: String,
    pub cmd: Vec<String>,
    /// Helper service to run in; empty = the app container.
    #[serde(default)]
    pub service: String,
}

/// A helper container deployed with the app (database, cache, ML worker…).
/// It shares the app's slots and is reachable as `${host:<name>}` on the private network.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Service {
    pub name: String,
    pub image: String,
    #[serde(default)]
    pub port: u16,
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    #[serde(default)]
    pub volumes: Vec<String>,
    #[serde(default = "default_svc_mem")]
    pub memory_mb: u32,
    #[serde(default = "default_svc_cpu")]
    pub cpu_milli: u32,
}

/// A flavour of an app with its own slot cost (e.g. "with machine learning").
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Variant {
    pub id: String,
    pub name: String,
    pub slots: u32,
    #[serde(default)]
    pub image: Option<String>,
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    #[serde(default)]
    pub memory_mb: Option<u32>,
    #[serde(default)]
    pub cpu_milli: Option<u32>,
    /// Extra helper containers only this variant needs.
    #[serde(default)]
    pub services: Vec<Service>,
}

/// What an instance really runs after choosing a variant and a version.
#[derive(Debug, Clone, PartialEq)]
pub struct Resolved {
    pub slots: u32,
    pub image: String,
    pub env: BTreeMap<String, String>,
    pub memory_mb: u32,
    pub cpu_milli: u32,
    pub services: Vec<Service>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Manifest {
    pub id: String,
    pub name: String,
    pub category: String,
    pub description: String,
    #[serde(default)]
    pub upstream: String,
    pub license: String,
    /// Slots consumed by one instance.
    pub slots: u32,
    pub container: Container,
    #[serde(default)]
    pub yunohost: Option<YunoHostRef>,
    #[serde(default)]
    pub variants: Vec<Variant>,
    /// Allowed image tags the user may switch between.
    #[serde(default)]
    pub versions: Vec<String>,
    /// Secrets generated once per instance, usable as `${secret:NAME}` in env values.
    #[serde(default)]
    pub generate: Vec<String>,
    #[serde(default)]
    pub services: Vec<Service>,
    /// Package-defined buttons.
    #[serde(default)]
    pub actions: Vec<Action>,
}

impl Manifest {
    pub fn parse(src: &str) -> Result<Self, CoreError> {
        let m: Manifest = toml::from_str(src).map_err(|e| CoreError::Manifest(e.to_string()))?;
        valid_id(&m.id)?;
        if m.slots == 0 {
            return Err(CoreError::Manifest("slots must be >= 1".into()));
        }
        m.container.validate()?;
        for v in &m.variants {
            valid_id(&v.id)?;
            if v.slots == 0 {
                return Err(CoreError::Manifest("variant slots must be >= 1".into()));
            }
            if let Some(i) = &v.image {
                valid_image(i)?;
            }
        }
        for t in &m.versions {
            valid_tag(t)?;
        }
        m.validate_services_and_tokens()?;
        let mut ids = std::collections::BTreeSet::new();
        for a in &m.actions {
            valid_id(&a.id)?;
            if !ids.insert(a.id.clone()) {
                return Err(CoreError::Manifest(format!("duplicate action {}", a.id)));
            }
            if a.label.is_empty() || a.label.len() > 40 {
                return Err(CoreError::Manifest(
                    "action label must be 1..40 chars".into(),
                ));
            }
            if a.cmd.is_empty()
                || a.cmd.len() > 16
                || a.cmd
                    .iter()
                    .any(|x| x.is_empty() || x.len() > 512 || x.contains('\0'))
            {
                return Err(CoreError::Manifest(
                    "action cmd must be 1..16 non-empty arguments".into(),
                ));
            }
            if !a.service.is_empty() {
                valid_id(&a.service)?;
                let known = m
                    .services
                    .iter()
                    .chain(m.variants.iter().flat_map(|v| v.services.iter()))
                    .any(|s| s.name == a.service);
                if !known {
                    return Err(CoreError::Manifest(format!(
                        "action {} refers to unknown service {}",
                        a.id, a.service
                    )));
                }
            }
        }
        Ok(m)
    }

    /// Services must be sane and every `${…}` token must refer to something declared.
    pub fn validate_services_and_tokens(&self) -> Result<(), CoreError> {
        for g in &self.generate {
            valid_env_name(g)?;
        }
        let mut all: Vec<&Service> = self.services.iter().collect();
        for v in &self.variants {
            all.extend(v.services.iter());
        }
        let mut names = std::collections::BTreeSet::new();
        for sv in &all {
            valid_id(&sv.name)?;
            if !names.insert(sv.name.clone()) {
                return Err(CoreError::Manifest(format!(
                    "duplicate service {}",
                    sv.name
                )));
            }
            valid_image(&sv.image)?;
            check_env(&sv.env)?;
            check_volumes(&sv.volumes)?;
        }
        let secrets: BTreeMap<String, String> = self
            .generate
            .iter()
            .map(|g| (g.clone(), "x".into()))
            .collect();
        let svc: Vec<String> = names.into_iter().collect();
        let ctx = ExpandCtx {
            app: &self.id,
            public_host: "h.example",
            secrets: &secrets,
            services: &svc,
        };
        let mut envs: Vec<&BTreeMap<String, String>> = vec![&self.container.env];
        envs.extend(all.iter().map(|x| &x.env));
        envs.extend(self.variants.iter().map(|v| &v.env));
        for e in envs {
            for v in e.values() {
                expand(v, &ctx)?;
            }
        }
        Ok(())
    }

    /// Pick a variant ("" = base) and a version ("" = the tag in `image`).
    pub fn resolve(&self, variant: &str, version: &str) -> Result<Resolved, CoreError> {
        let mut r = Resolved {
            slots: self.slots,
            image: self.container.image.clone(),
            env: self.container.env.clone(),
            memory_mb: self.container.memory_mb,
            cpu_milli: self.container.cpu_milli,
            services: self.services.clone(),
        };
        if !variant.is_empty() {
            let v = self
                .variants
                .iter()
                .find(|v| v.id == variant)
                .ok_or_else(|| CoreError::Manifest(format!("unknown variant {variant}")))?;
            r.slots = v.slots;
            if let Some(i) = &v.image {
                r.image = i.clone();
            }
            r.env.extend(v.env.clone());
            if let Some(m) = v.memory_mb {
                r.memory_mb = m;
            }
            if let Some(c) = v.cpu_milli {
                r.cpu_milli = c;
            }
            r.services.extend(v.services.clone());
        }
        if !version.is_empty() {
            if !self.versions.iter().any(|t| t == version) {
                return Err(CoreError::Manifest(format!("unknown version {version}")));
            }
            r.image = image_with_tag(&r.image, version);
        }
        Ok(r)
    }
}

impl Container {
    /// Everything that ends up on a `docker run` command line must be safe.
    pub fn validate(&self) -> Result<(), CoreError> {
        valid_image(&self.image)?;
        check_env(&self.env)?;
        check_volumes(&self.volumes)?;
        if self.port == 0 {
            return Err(CoreError::Manifest("port is 0".into()));
        }
        Ok(())
    }
}

fn valid_env_name(k: &str) -> Result<(), CoreError> {
    let ok = !k.is_empty()
        && k.len() <= 100
        && !k.starts_with(|c: char| c.is_ascii_digit())
        && k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    if ok {
        Ok(())
    } else {
        Err(CoreError::Manifest(format!("bad env/secret name {k:?}")))
    }
}

pub fn check_env(env: &BTreeMap<String, String>) -> Result<(), CoreError> {
    for (k, v) in env {
        valid_env_name(k)?;
        if v.contains(['\n', '\r', '\0']) {
            return Err(CoreError::Manifest(format!("bad env value for {k}")));
        }
    }
    Ok(())
}

pub fn check_volumes(vols: &[String]) -> Result<(), CoreError> {
    for p in vols {
        if !p.starts_with('/')
            || p.contains("..")
            || p.contains(':')
            || p.contains(char::is_whitespace)
        {
            return Err(CoreError::Manifest(format!("bad volume path {p}")));
        }
    }
    Ok(())
}

/// Values available to `${…}` tokens inside env values.
pub struct ExpandCtx<'a> {
    pub app: &'a str,
    pub public_host: &'a str,
    pub secrets: &'a BTreeMap<String, String>,
    pub services: &'a [String],
}

/// Tokens: `${secret:NAME}`, `${host:SERVICE}`, `${public_host}`, `${public_url}`. Anything else is an error.
pub fn expand(v: &str, c: &ExpandCtx) -> Result<String, CoreError> {
    let mut out = String::new();
    let mut rest = v;
    while let Some(i) = rest.find("${") {
        out.push_str(&rest[..i]);
        let after = &rest[i + 2..];
        let end = after
            .find('}')
            .ok_or_else(|| CoreError::Manifest(format!("unterminated token in {v:?}")))?;
        let tok = &after[..end];
        let val = match tok.split_once(':') {
            None if tok == "public_host" => c.public_host.to_string(),
            None if tok == "public_url" => format!("https://{}", c.public_host),
            Some(("secret", n)) => c
                .secrets
                .get(n)
                .ok_or_else(|| CoreError::Manifest(format!("undeclared secret {n}")))?
                .clone(),
            Some(("host", n)) if c.services.iter().any(|s| s == n) => format!("{}-{}", c.app, n),
            _ => return Err(CoreError::Manifest(format!("unknown token ${{{tok}}}"))),
        };
        out.push_str(&val);
        rest = &after[end + 1..];
    }
    out.push_str(rest);
    Ok(out)
}

/// Registry/name[:tag][@digest]; must not start with '-' (would be read as a docker option).
pub fn valid_image(s: &str) -> Result<(), CoreError> {
    let ok = !s.is_empty()
        && s.len() <= 200
        && !s.starts_with(['-', '/', '.'])
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || "./:_@-".contains(c));
    if ok {
        Ok(())
    } else {
        Err(CoreError::Manifest(format!("bad image reference {s:?}")))
    }
}

pub fn valid_tag(s: &str) -> Result<(), CoreError> {
    let ok = !s.is_empty()
        && s.len() <= 128
        && !s.starts_with(['-', '.'])
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || "._-".contains(c));
    if ok {
        Ok(())
    } else {
        Err(CoreError::Manifest(format!("bad tag {s:?}")))
    }
}

/// Replace (or add) the tag of an image reference.
pub fn image_with_tag(image: &str, tag: &str) -> String {
    let base = image.split('@').next().unwrap_or(image);
    let slash = base.rfind('/').map_or(0, |i| i + 1);
    let name = match base[slash..].find(':') {
        Some(i) => &base[..slash + i],
        None => base,
    };
    format!("{name}:{tag}")
}

/// Public DNS name: 2+ labels of [a-z0-9-], each 1..=63, total <= 253.
pub fn valid_domain(d: &str) -> Result<(), CoreError> {
    let labels: Vec<&str> = d.split('.').collect();
    let ok = d.len() <= 253
        && labels.len() >= 2
        && labels.iter().all(|l| {
            !l.is_empty()
                && l.len() <= 63
                && !l.starts_with('-')
                && !l.ends_with('-')
                && l.chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        })
        && !labels.last().unwrap().chars().all(|c| c.is_ascii_digit());
    if ok {
        Ok(())
    } else {
        Err(CoreError::BadId(d.to_string()))
    }
}

/// Lowercase letters, digits and '-', 1..=40 chars, not starting/ending with '-'.
pub fn valid_id(s: &str) -> Result<(), CoreError> {
    let ok = !s.is_empty()
        && s.len() <= 40
        && !s.starts_with('-')
        && !s.ends_with('-')
        && s.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
    if ok {
        Ok(())
    } else {
        Err(CoreError::BadId(s.to_string()))
    }
}

pub mod compose;

pub const MAX_BOOST: u32 = 10;

/// Slots used by an instance: base cost + one per boost step.
pub fn slot_cost(base: u32, boost: u32) -> u32 {
    base + boost.min(MAX_BOOST)
}

/// Resource limits after boost: each step adds 10% to the base.
pub fn boosted(base: u32, boost: u32) -> u32 {
    base + base * boost.min(MAX_BOOST) / 10
}

pub fn check_slots(total: u32, used: u32, need: u32) -> Result<(), CoreError> {
    let free = total.saturating_sub(used);
    if need > free {
        Err(CoreError::NoSlots { need, free })
    } else {
        Ok(())
    }
}

/// Join `rel` to `root` refusing absolute paths and `..` components.
pub fn safe_join(root: &Path, rel: &str) -> Result<PathBuf, CoreError> {
    let mut out = root.to_path_buf();
    for c in Path::new(rel).components() {
        match c {
            Component::Normal(p) => out.push(p),
            Component::CurDir => {}
            _ => return Err(CoreError::PathEscape),
        }
    }
    Ok(out)
}

/// Public host for an instance: `<app>.<box>.<base_domain>`.
pub fn instance_host(app: &str, box_name: &str, base_domain: &str) -> String {
    format!("{app}.{box_name}.{base_domain}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids() {
        assert!(valid_id("nextcloud").is_ok());
        assert!(valid_id("a-b1").is_ok());
        for bad in ["", "-a", "a-", "A", "a b", "a/b", "../x"] {
            assert!(valid_id(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn slots_and_boost() {
        assert_eq!(slot_cost(2, 3), 5);
        assert_eq!(slot_cost(2, 99), 12);
        assert_eq!(boosted(1000, 5), 1500);
        assert!(check_slots(4, 3, 2).is_err());
        assert!(check_slots(4, 2, 2).is_ok());
    }

    #[test]
    fn paths() {
        let r = Path::new("/data/i1");
        assert_eq!(
            safe_join(r, "a/b.txt").unwrap(),
            Path::new("/data/i1/a/b.txt")
        );
        assert_eq!(safe_join(r, "../x"), Err(CoreError::PathEscape));
        assert_eq!(safe_join(r, "/etc/passwd"), Err(CoreError::PathEscape));
    }

    #[test]
    fn image_safety_and_tags() {
        assert!(valid_image("docker.io/library/nextcloud:stable").is_ok());
        for bad in ["--privileged", "-v", "a b", "x;rm", "", "/abs", "a$(x)"] {
            assert!(valid_image(bad).is_err(), "{bad}");
        }
        assert_eq!(
            image_with_tag("docker.io/x/y:latest", "1.2"),
            "docker.io/x/y:1.2"
        );
        assert_eq!(
            image_with_tag("localhost:5000/y", "2"),
            "localhost:5000/y:2"
        );
        assert_eq!(image_with_tag("y@sha256:ab", "3"), "y:3");
    }

    #[test]
    fn domains() {
        assert!(valid_domain("cloud.example.org").is_ok());
        for bad in [
            "localhost",
            "a..b",
            "-a.org",
            "A.org",
            "a.org/x",
            "1.2.3.4",
            "a b.org",
        ] {
            assert!(valid_domain(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn variants_and_versions() {
        let m = Manifest::parse(include_str!("../../../fixtures/demo-ml.toml")).unwrap();
        let base = m.resolve("", "").unwrap();
        assert_eq!(base.slots, 3);
        let ml = m.resolve("ml", "").unwrap();
        assert!(ml.slots > base.slots);
        assert!(m.resolve("nope", "").is_err());
        let v = m.versions[0].clone();
        assert!(m.resolve("", &v).unwrap().image.ends_with(&format!(":{v}")));
        assert!(m.resolve("", "9.9.9-bogus").is_err());
    }

    #[test]
    fn manifest_rejects_injection() {
        let bad = "id='x'\nname='x'\ncategory='c'\ndescription='d'\nlicense='l'\nslots=1\n[container]\nimage='--privileged'\nport=80\n";
        assert!(Manifest::parse(bad).is_err());
        let bad_vol = bad
            .replace("--privileged", "ok")
            .replace("port=80", "port=80\nvolumes=['/a:/b']");
        assert!(Manifest::parse(&bad_vol).is_err());
    }

    #[test]
    fn token_expansion() {
        let secrets = BTreeMap::from([("DB".to_string(), "s3".to_string())]);
        let svc = vec!["db".to_string()];
        let c = ExpandCtx {
            app: "wp",
            public_host: "wp.u.example.org",
            secrets: &secrets,
            services: &svc,
        };
        assert_eq!(
            expand("postgres://u:${secret:DB}@${host:db}/x", &c).unwrap(),
            "postgres://u:s3@wp-db/x"
        );
        assert_eq!(
            expand("${public_url}", &c).unwrap(),
            "https://wp.u.example.org"
        );
        for bad in [
            "${secret:NOPE}",
            "${host:cache}",
            "${env:HOME}",
            "${public_host",
            "${}",
        ] {
            assert!(expand(bad, &c).is_err(), "{bad}");
        }
        assert_eq!(expand("no tokens $5", &c).unwrap(), "no tokens $5");
    }

    #[test]
    fn manifest_services_are_checked() {
        let base = "id='a'\nname='A'\ncategory='c'\ndescription='d'\nlicense='l'\nslots=1\ngenerate=['PW']\n[container]\nimage='x/y'\nport=80\n";
        let ok = format!("{base}[container.env]\nDB='${{host:db}}'\nPW='${{secret:PW}}'\n[[services]]\nname='db'\nimage='postgres:16'\n");
        let m = Manifest::parse(&ok).unwrap();
        assert_eq!(m.resolve("", "").unwrap().services.len(), 1);
        let undeclared = format!("{base}[container.env]\nDB='${{host:db}}'\n");
        assert!(Manifest::parse(&undeclared).is_err());
        let evil = format!("{base}[[services]]\nname='db'\nimage='--privileged'\n");
        assert!(Manifest::parse(&evil).is_err());
        let dup = format!(
            "{base}[[services]]\nname='db'\nimage='a/b'\n[[services]]\nname='db'\nimage='a/c'\n"
        );
        assert!(Manifest::parse(&dup).is_err());
    }

    #[test]
    fn manifest_parse() {
        let m = Manifest::parse(include_str!("../../../catalog/vaultwarden.toml")).unwrap();
        assert_eq!(m.id, "vaultwarden");
        assert!(Manifest::parse("id='X'").is_err());
    }
}

#[cfg(test)]
mod action_tests {
    use super::*;
    const BASE: &str = "id='a'\nname='A'\ncategory='x'\ndescription='d'\nlicense='MIT'\nslots=1\n[container]\nimage='docker.io/x/y:1'\nport=80\nvolumes=['/data']\n";
    #[test]
    fn actions_are_validated() {
        let ok = format!(
            "{BASE}[[actions]]\nid='reindex'\nlabel='Reindex'\ncmd=['app','reindex','--all']\n"
        );
        assert_eq!(Manifest::parse(&ok).unwrap().actions.len(), 1);
        for bad in [
            "id='x'\nlabel='L'\ncmd=[]",
            "id='x'\nlabel=''\ncmd=['a']",
            "id='x'\nlabel='L'\ncmd=['a']\nservice='nope'",
            "id='X y'\nlabel='L'\ncmd=['a']",
        ] {
            assert!(
                Manifest::parse(&format!("{BASE}[[actions]]\n{bad}\n")).is_err(),
                "{bad}"
            );
        }
        let dup = format!("{BASE}[[actions]]\nid='x'\nlabel='L'\ncmd=['a']\n[[actions]]\nid='x'\nlabel='M'\ncmd=['b']\n");
        assert!(Manifest::parse(&dup).is_err());
    }
}
