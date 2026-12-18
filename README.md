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

- `cargo fmt --check`: ok (după `cargo fmt`). `cargo clippy -j1 -- -D warnings`: ok. `cargo test -j1`: ok (toate suitele trec). Rulat cu toolchain-ul `stable` (rustc/cargo 1.97.0), la 2026-12-18.
- `cargo audit`: nerulat (nu este instalat în mediul de verificare).

- Raportarea vulnerabilităților: vezi [SECURITY.md](SECURITY.md) (alexio@trom.tf).
- Dependențele sunt urmărite de Dependabot (`.github/dependabot.yml`); actualizările de versiune majoră sunt excluse automat.
- Licență: Apache-2.0.

## Audit dependențe (cargo audit, 2026-12-18)

`cargo update` (6 pachete). **Rămâne**: `libsqlite3-sys 0.30.1` → ≥0.39 (RUSTSEC-2026-0459), necesită actualizarea majoră a `rusqlite`/`sqlx`; `unsafe-libyaml` nemenținut. `cargo check` trece.
