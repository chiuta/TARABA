# TARABA

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русинськый](README.rue.md) · **Shqip** · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Platformë aplikacionesh e vetë-pritur: instaloni aplikacione me burim të hapur me disa klikime, në YunoHost ose në serverin tuaj.**

TARABA është një platformë dhe server i ndërtuar me metodën clean-room, nën licencën Apache-2.0, që ekzekuton aplikacione nga një katalog. Vjen me një aplikacion uebi (PWA), një klient për linjën e komandës dhe një server MCP për agjentë të inteligjencës artificiale.

> Ky përkthim është bërë nga inteligjenca artificiale dhe nuk është rishikuar nga folës amtarë.

## Veçoritë

- 30 aplikacione të gatshme (Nextcloud, Vaultwarden, Jellyfin, Immich, WordPress…) plus aplikacionet tuaja Docker ose Compose
- Një model i thjeshtë burimesh: vende (slots) për përdorues, me përforcim për aplikacionet më të rënda
- Rrjet privat mes aplikacioneve, ruajtje e përbashkët, sekrete të gjeneruara dhe baza të dhënash ndihmëse
- Kopje rezervë të planifikuara me ruajtje, rikthim, kopje të jashtme në çdo depo S3 dhe përditësime me kthim automatik pas
- Domene të veta me HTTPS, terminal në shfletues, grafikë burimesh dhe ditar auditimi
- Përdorues me role, tokenë API, vërtetim me dy faktorë
- Funksionon me Docker ose Podman, lokalisht ose si paketë YunoHost

## Fillim i shpejtë

```sh
cargo build --release
./target/release/taraba-server        # http://127.0.0.1:8080
./target/release/taraba login
./target/release/taraba catalog
```

## Gjendja

Prototip funksional. I provuar me Docker të vërtetë në WordPress me MariaDB. Paketa YunoHost, certbot dhe kopjet S3 ende nuk janë provuar në sisteme reale. Detaje: docs/FEATURES.md.

Clean-room: ndërtuar vetëm nga përshkrime funksionale publike, pa kopjuar kod.

## Licenca

Apache-2.0 — [LICENSE](LICENSE)

## Kodi burimor / Dokumentacioni

- Kodi burimor: https://github.com/chiuta/taraba
- Dokumentacioni: [docs/SPEC.md](docs/SPEC.md), [docs/FEATURES.md](docs/FEATURES.md), [docs/OVERVIEW.md](docs/OVERVIEW.md)
