# TARABA

**English** · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русинськый](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Self-hosted app platform: install open-source apps in a few clicks, on YunoHost or on your own server.**

TARABA is a clean-room, Apache-2.0 platform and server that runs apps from a catalog. It comes with a web app (PWA), a command-line client and an MCP server for AI agents.

## Features

- 30 ready-made apps (Nextcloud, Vaultwarden, Jellyfin, Immich, WordPress…) plus your own Docker or Compose apps
- A simple resource model: slots per user, with a boost for heavier apps
- Private network between your apps, shared storage, generated secrets and helper databases
- Scheduled backups with retention, restore, off-site copies to any S3 store, and updates that roll back automatically
- Custom domains with HTTPS, a terminal in the browser, resource graphs and an audit log
- Users with roles, API tokens, two-factor authentication
- Runs on Docker or Podman, locally or as a YunoHost package

## Quick start

```sh
cargo build --release
./target/release/taraba-server        # http://127.0.0.1:8080
./target/release/taraba login
./target/release/taraba catalog
```

## Status

Working prototype. Tested with real Docker on WordPress with MariaDB. The YunoHost package, certbot and S3 copies have not yet been tested on real systems. Details: docs/FEATURES.md.

Clean-room: built only from public functional descriptions, without copying any code.

## License

Apache-2.0 — [LICENSE](LICENSE)

## Source code / Documentation

- Source code: https://github.com/chiuta/taraba
- Documentation: [docs/SPEC.md](docs/SPEC.md), [docs/FEATURES.md](docs/FEATURES.md), [docs/OVERVIEW.md](docs/OVERVIEW.md)

## Calitate și securitate

- Verificat la 2026-12-19 cu toolchain-ul `stable` (rustc/cargo/clippy 1.97.0): `cargo fmt --all --check`: ok. `cargo clippy --workspace --all-targets -- -D warnings`: ok. `cargo test --workspace`: ok, 68 de teste trec (core 15, server 18 + 35 de integrare), 1 ignorat (`docker_e2e`, cere Docker).
- `cargo audit` (0.23.0): 0 vulnerabilități, 0 avertismente; vezi mai jos.

- Raportarea vulnerabilităților: vezi [SECURITY.md](SECURITY.md) (alexio@trom.tf).
- Dependențele sunt urmărite de Dependabot (`.github/dependabot.yml`); actualizările de versiune majoră sunt excluse automat.
- Licență: Apache-2.0.

## Audit dependențe (cargo audit 0.23.0, 2026-12-19)

**Înainte** (209 de crate-uri în `Cargo.lock`, baza RustSec cu 1.662 de advisory-uri): 1 vulnerabilitate, `libsqlite3-sys 0.30.1` (RUSTSEC-2026-0459: SQLite < 3.54 poate returna memorie neinițializată când deschide un fișier de bază de date împreună cu un fișier `-wal` ostil; corectat de la 0.39.0), și 1 avertisment, `unsafe-libyaml 0.2.11` nemenținut (RUSTSEC-2024-0449, adus de `serde_yaml`). **Acum** (202 crate-uri): **0 vulnerabilități, 0 avertismente.**

- `rusqlite 0.32.1` → `0.44.0` (`libsqlite3-sys 0.30.1` → `0.41.0`, cu SQLite 3.55.0 inclus prin `bundled`): fără nicio modificare de cod; toate testele trec ca înainte.
- `serde_yaml 0.9` (depreciat, aduce `unsafe-libyaml`) → `yaml_serde 0.10.7`, forkul întreținut de organizația YAML, cu același API (`Value`, `from_str`); e folosit doar la importul fișierelor Compose (`compose.rs`). Comparat cu `serde_yaml 0.9.34` pe 947 de documente (numere, booleeni, ancore/alias/merge, taguri, adâncime, erori): aceleași valori și aceleași mesaje de eroare. **Rămâne de știut:** `yaml_serde` se sprijină pe `libyaml-rs`, tot o traducere c2rust a libyaml (cod `unsafe`), dar întreținută; un parser în Rust sigur (`serde-saphyr`, `saphyr`) ar cere rescrierea manipulării lui `Value` din `compose.rs`.
