# TARABA

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · **Deutsch** · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русинськый](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Selbst gehostete App-Plattform: Open-Source-Apps mit wenigen Klicks installieren, auf YunoHost oder auf dem eigenen Server.**

TARABA ist eine Clean-Room-Plattform und ein Server unter Apache-2.0, der Apps aus einem Katalog ausführt. Dazu gehören eine Web-App (PWA), ein Kommandozeilen-Client und ein MCP-Server für KI-Agenten.

> Diese Übersetzung wurde von einer KI erstellt und nicht von Muttersprachlern geprüft.

## Funktionen

- 30 fertige Apps (Nextcloud, Vaultwarden, Jellyfin, Immich, WordPress…) sowie eigene Docker- oder Compose-Apps
- Ein einfaches Ressourcenmodell: Slots pro Benutzer, mit Boost für anspruchsvollere Apps
- Privates Netzwerk zwischen den Apps, gemeinsamer Speicher, generierte Geheimnisse und Hilfsdatenbanken
- Geplante Backups mit Aufbewahrung, Wiederherstellung, externe Kopien auf jeden S3-Speicher und Updates mit automatischem Rollback
- Eigene Domains mit HTTPS, Terminal im Browser, Ressourcendiagramme und Audit-Protokoll
- Benutzer mit Rollen, API-Tokens, Zwei-Faktor-Authentifizierung
- Läuft mit Docker oder Podman, lokal oder als YunoHost-Paket

## Schnellstart

```sh
cargo build --release
./target/release/taraba-server        # http://127.0.0.1:8080
./target/release/taraba login
./target/release/taraba catalog
```

## Status

Funktionsfähiger Prototyp. Mit echtem Docker an WordPress mit MariaDB getestet. Das YunoHost-Paket, certbot und S3-Kopien wurden noch nicht auf echten Systemen getestet. Details: docs/FEATURES.md.

Clean-Room: nur aus öffentlichen Funktionsbeschreibungen entwickelt, ohne Code zu kopieren.

## Lizenz

Apache-2.0 — [LICENSE](LICENSE)

## Quellcode / Dokumentation

- Quellcode: https://github.com/chiuta/taraba
- Dokumentation: [docs/SPEC.md](docs/SPEC.md), [docs/FEATURES.md](docs/FEATURES.md), [docs/OVERVIEW.md](docs/OVERVIEW.md)
