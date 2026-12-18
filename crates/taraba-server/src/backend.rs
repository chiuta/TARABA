//! Deployment backends: Docker/Podman (CLI, no shell), YunoHost, Mock (tests).

use async_trait::async_trait;
use std::collections::BTreeMap;
use std::sync::Mutex;
use tokio::process::Command;

#[derive(Debug, Clone, Copy)]
pub struct Stats {
    pub cpu_percent: f64,
    pub mem_bytes: u64,
    pub mem_limit: u64,
}

#[derive(Debug, Clone)]
pub struct DeploySpec {
    pub name: String,
    pub image: String,
    pub container_port: u16,
    /// None for helper services, which are reachable only on the private network.
    pub host_port: Option<u16>,
    pub env: BTreeMap<String, String>,
    /// (host dir, container path)
    pub volumes: Vec<(String, String)>,
    pub memory_mb: u32,
    pub cpu_milli: u32,
    pub yunohost_app: Option<String>,
    pub domain: String,
    /// Private per-user network; apps reach each other by `alias`.
    pub network: String,
    pub alias: String,
}

#[async_trait]
pub trait Backend: Send + Sync {
    async fn deploy(&self, s: &DeploySpec) -> Result<(), String>;
    /// Create the private network if missing (no-op where unsupported).
    async fn ensure_network(&self, _name: &str) -> Result<(), String> {
        Ok(())
    }
    async fn start(&self, name: &str) -> Result<(), String>;
    async fn stop(&self, name: &str) -> Result<(), String>;
    async fn remove(&self, name: &str) -> Result<(), String>;
    async fn logs(&self, name: &str, lines: u32) -> Result<String, String>;
    async fn status(&self, name: &str) -> Result<String, String>;
    /// Download the newest image for this reference.
    async fn pull(&self, _image: &str) -> Result<(), String> {
        Err("pull is not supported by this backend".into())
    }
    /// Id of the local image for a reference ("" if absent).
    async fn image_id(&self, _image: &str) -> Result<String, String> {
        Ok(String::new())
    }
    /// Id of the image a container was created from ("" if unknown).
    async fn container_image(&self, _name: &str) -> Result<String, String> {
        Ok(String::new())
    }
    /// Live CPU/memory of one container (None = not running / unsupported).
    async fn stats(&self, _name: &str) -> Result<Option<Stats>, String> {
        Ok(None)
    }
    /// argv that opens an interactive shell in a container (run under a pty by the server).
    fn terminal_argv(&self, _name: &str) -> Option<Vec<String>> {
        None
    }
    /// Run a command (argv, no shell) inside a container; returns (exit code, combined output).
    async fn exec(&self, _name: &str, _argv: &[String]) -> Result<(i32, String), String> {
        Err("exec is not supported by this backend".into())
    }
}

async fn run(bin: &str, args: &[String]) -> Result<String, String> {
    let out = Command::new(bin)
        .args(args)
        .output()
        .await
        .map_err(|e| format!("{bin}: {e}"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).into_owned())
    }
}

fn v(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| s.to_string()).collect()
}

pub struct DockerBackend {
    pub bin: String,
}

pub fn docker_run_args(s: &DeploySpec) -> Vec<String> {
    let mut a = v(&["run", "-d", "--restart", "unless-stopped", "--name"]);
    a.push(format!("taraba-{}", s.name));
    if let Some(hp) = s.host_port {
        a.push("-p".into());
        a.push(format!("127.0.0.1:{}:{}", hp, s.container_port));
    }
    a.push("--network".into());
    a.push(s.network.clone());
    a.push("--network-alias".into());
    a.push(s.alias.clone());
    a.push("--memory".into());
    a.push(format!("{}m", s.memory_mb));
    a.push("--cpus".into());
    a.push(format!("{:.2}", s.cpu_milli as f64 / 1000.0));
    for (k, val) in &s.env {
        a.push("-e".into());
        a.push(format!("{k}={val}"));
    }
    for (h, c) in &s.volumes {
        a.push("-v".into());
        a.push(format!("{h}:{c}"));
    }
    a.push("--".into());
    a.push(s.image.clone());
    a
}

#[async_trait]
impl Backend for DockerBackend {
    async fn ensure_network(&self, name: &str) -> Result<(), String> {
        let have = run(
            &self.bin,
            &["network".into(), "inspect".into(), name.into()],
        )
        .await
        .is_ok();
        if have {
            return Ok(());
        }
        run(
            &self.bin,
            &[
                "network".into(),
                "create".into(),
                "--internal=false".into(),
                name.into(),
            ],
        )
        .await
        .map(|_| ())
    }
    async fn deploy(&self, s: &DeploySpec) -> Result<(), String> {
        run(&self.bin, &docker_run_args(s)).await.map(|_| ())
    }
    async fn start(&self, n: &str) -> Result<(), String> {
        run(&self.bin, &["start".into(), format!("taraba-{n}")])
            .await
            .map(|_| ())
    }
    async fn stop(&self, n: &str) -> Result<(), String> {
        run(&self.bin, &["stop".into(), format!("taraba-{n}")])
            .await
            .map(|_| ())
    }
    async fn remove(&self, n: &str) -> Result<(), String> {
        run(
            &self.bin,
            &["rm".into(), "-f".into(), format!("taraba-{n}")],
        )
        .await
        .map(|_| ())
    }
    async fn logs(&self, n: &str, lines: u32) -> Result<String, String> {
        run(
            &self.bin,
            &[
                "logs".into(),
                "--tail".into(),
                lines.to_string(),
                format!("taraba-{n}"),
            ],
        )
        .await
    }
    async fn status(&self, n: &str) -> Result<String, String> {
        run(
            &self.bin,
            &[
                "inspect".into(),
                "-f".into(),
                "{{.State.Status}}".into(),
                format!("taraba-{n}"),
            ],
        )
        .await
        .map(|s| s.trim().to_string())
    }
    async fn pull(&self, image: &str) -> Result<(), String> {
        run(&self.bin, &["pull".into(), "-q".into(), image.into()])
            .await
            .map(|_| ())
    }
    async fn image_id(&self, image: &str) -> Result<String, String> {
        Ok(run(
            &self.bin,
            &[
                "image".into(),
                "inspect".into(),
                "-f".into(),
                "{{.Id}}".into(),
                image.into(),
            ],
        )
        .await
        .map(|s| s.trim().to_string())
        .unwrap_or_default())
    }
    async fn container_image(&self, n: &str) -> Result<String, String> {
        Ok(run(
            &self.bin,
            &[
                "inspect".into(),
                "-f".into(),
                "{{.Image}}".into(),
                format!("taraba-{n}"),
            ],
        )
        .await
        .map(|s| s.trim().to_string())
        .unwrap_or_default())
    }
    async fn stats(&self, n: &str) -> Result<Option<Stats>, String> {
        let out = match run(
            &self.bin,
            &[
                "stats".into(),
                "--no-stream".into(),
                "--format".into(),
                "{{.CPUPerc}}|{{.MemUsage}}".into(),
                format!("taraba-{n}"),
            ],
        )
        .await
        {
            Ok(o) => o,
            Err(_) => return Ok(None),
        };
        let Some((cpu, mem)) = out.trim().split_once('|') else {
            return Ok(None);
        };
        let (Some(c), Some((m, l))) = (
            crate::monitor::parse_cpu(cpu),
            crate::monitor::parse_mem_usage(mem),
        ) else {
            return Ok(None);
        };
        Ok(Some(Stats {
            cpu_percent: c,
            mem_bytes: m,
            mem_limit: l,
        }))
    }
    fn terminal_argv(&self, n: &str) -> Option<Vec<String>> {
        Some(vec![
            self.bin.clone(),
            "exec".into(),
            "-it".into(),
            "-e".into(),
            "TERM=xterm-256color".into(),
            format!("taraba-{n}"),
            "/bin/sh".into(),
        ])
    }
    async fn exec(&self, n: &str, argv: &[String]) -> Result<(i32, String), String> {
        let mut args = vec!["exec".to_string(), format!("taraba-{n}")];
        args.extend(argv.iter().cloned());
        let out = Command::new(&self.bin)
            .args(&args)
            .output()
            .await
            .map_err(|e| e.to_string())?;
        let mut text = String::from_utf8_lossy(&out.stdout).into_owned();
        text.push_str(&String::from_utf8_lossy(&out.stderr));
        Ok((out.status.code().unwrap_or(-1), text))
    }
}

/// Delegates installs to the host's YunoHost (requires running as root on a YunoHost box).
pub struct YunoHostBackend;

#[async_trait]
impl Backend for YunoHostBackend {
    async fn deploy(&self, s: &DeploySpec) -> Result<(), String> {
        let app = s
            .yunohost_app
            .clone()
            .ok_or("no YunoHost package for this app")?;
        let args = format!("domain={}&path=/", s.domain);
        run(
            "yunohost",
            &[
                "app".into(),
                "install".into(),
                app,
                "--args".into(),
                args,
                "--no-remove-on-failure".into(),
            ],
        )
        .await
        .map(|_| ())
    }
    async fn start(&self, n: &str) -> Result<(), String> {
        run("systemctl", &["start".into(), n.into()])
            .await
            .map(|_| ())
    }
    async fn stop(&self, n: &str) -> Result<(), String> {
        run("systemctl", &["stop".into(), n.into()])
            .await
            .map(|_| ())
    }
    async fn remove(&self, n: &str) -> Result<(), String> {
        run("yunohost", &["app".into(), "remove".into(), n.into()])
            .await
            .map(|_| ())
    }
    async fn logs(&self, n: &str, lines: u32) -> Result<String, String> {
        run(
            "journalctl",
            &[
                "-u".into(),
                n.into(),
                "-n".into(),
                lines.to_string(),
                "--no-pager".into(),
            ],
        )
        .await
    }
    async fn status(&self, n: &str) -> Result<String, String> {
        run("systemctl", &["is-active".into(), n.into()])
            .await
            .map(|s| s.trim().to_string())
    }
}

/// Test double. `pending` maps an image to the id `pull` will bring; `running` remembers which image id
/// each container was created from; containers whose image id is in `crash_ids` report "exited".
#[derive(Default)]
pub struct MockBackend {
    pub calls: Mutex<Vec<String>>,
    pub pending: Mutex<std::collections::HashMap<String, String>>,
    pub local: Mutex<std::collections::HashMap<String, String>>,
    pub running: Mutex<std::collections::HashMap<String, String>>,
    pub crash_ids: Mutex<std::collections::HashSet<String>>,
}

impl MockBackend {
    fn id_of(&self, image: &str) -> String {
        if image.starts_with("id-") {
            return image.to_string();
        } // an id given directly (rollback)
        self.local
            .lock()
            .unwrap()
            .get(image)
            .cloned()
            .unwrap_or_else(|| format!("id-{image}-v1"))
    }
}

#[async_trait]
impl Backend for MockBackend {
    async fn deploy(&self, s: &DeploySpec) -> Result<(), String> {
        self.calls
            .lock()
            .unwrap()
            .push(format!("deploy {} {} {}", s.name, s.image, s.memory_mb));
        let id = self.id_of(&s.image);
        self.running.lock().unwrap().insert(s.name.clone(), id);
        Ok(())
    }
    async fn pull(&self, image: &str) -> Result<(), String> {
        self.calls.lock().unwrap().push(format!("pull {image}"));
        if let Some(id) = self.pending.lock().unwrap().get(image).cloned() {
            self.local.lock().unwrap().insert(image.to_string(), id);
        }
        Ok(())
    }
    async fn image_id(&self, image: &str) -> Result<String, String> {
        Ok(self.id_of(image))
    }
    async fn stats(&self, n: &str) -> Result<Option<Stats>, String> {
        Ok(self
            .running
            .lock()
            .unwrap()
            .contains_key(n)
            .then_some(Stats {
                cpu_percent: 12.5,
                mem_bytes: 100_000_000,
                mem_limit: 512_000_000,
            }))
    }
    fn terminal_argv(&self, n: &str) -> Option<Vec<String>> {
        // test shell: prints the container name, then behaves like sh
        Some(vec![
            "/bin/sh".into(),
            "-c".into(),
            format!("echo mock-terminal-{n}; exec cat"),
        ])
    }
    async fn container_image(&self, n: &str) -> Result<String, String> {
        Ok(self
            .running
            .lock()
            .unwrap()
            .get(n)
            .cloned()
            .unwrap_or_default())
    }
    async fn exec(&self, n: &str, argv: &[String]) -> Result<(i32, String), String> {
        self.calls
            .lock()
            .unwrap()
            .push(format!("exec {n} {}", argv.join(" ")));
        Ok((0, format!("ran {}", argv.join(" "))))
    }
    async fn ensure_network(&self, n: &str) -> Result<(), String> {
        self.calls.lock().unwrap().push(format!("network {n}"));
        Ok(())
    }
    async fn start(&self, n: &str) -> Result<(), String> {
        self.calls.lock().unwrap().push(format!("start {n}"));
        Ok(())
    }
    async fn stop(&self, n: &str) -> Result<(), String> {
        self.calls.lock().unwrap().push(format!("stop {n}"));
        Ok(())
    }
    async fn remove(&self, n: &str) -> Result<(), String> {
        self.calls.lock().unwrap().push(format!("remove {n}"));
        Ok(())
    }
    async fn logs(&self, n: &str, _l: u32) -> Result<String, String> {
        Ok(format!("log of {n}"))
    }
    async fn status(&self, n: &str) -> Result<String, String> {
        let id = self
            .running
            .lock()
            .unwrap()
            .get(n)
            .cloned()
            .unwrap_or_default();
        Ok(if self.crash_ids.lock().unwrap().contains(&id) {
            "exited".into()
        } else {
            "running".into()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn docker_args_bind_localhost_only() {
        let s = DeploySpec {
            name: "x-1".into(),
            image: "img".into(),
            container_port: 80,
            host_port: Some(20001),
            env: BTreeMap::from([("A".into(), "b".into())]),
            volumes: vec![("/d".into(), "/data".into())],
            memory_mb: 256,
            cpu_milli: 250,
            yunohost_app: None,
            domain: "d".into(),
            network: "taraba-net-u".into(),
            alias: "x".into(),
        };
        let a = docker_run_args(&s);
        assert!(a.contains(&"127.0.0.1:20001:80".to_string()));
        assert!(a.contains(&"0.25".to_string()));
        assert_eq!(a.last().unwrap(), "img");
        assert_eq!(a[a.len() - 2], "--"); // image can never be parsed as an option
        let i = a.iter().position(|x| x == "--network").unwrap();
        assert_eq!(a[i + 1], "taraba-net-u");
        assert_eq!(
            a[a.iter().position(|x| x == "--network-alias").unwrap() + 1],
            "x"
        );
    }
}
