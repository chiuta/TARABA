# TARABA

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · **Romani čhib** · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русинськый](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Platforma e aplikaciengiri so hostuinel pe peste: instalin e aplikacie open-source ande cikne klikuri, pe YunoHost vaj pe ćiro kuć server.**

TARABA si platforma thaj server clean-room, tela licenca Apache-2.0, so kerel e aplikacie andar jek katalogo. Avel e webosko aplikacia (PWA), jek klijento e komandako rindo thaj jek MCP server vaš AI agentura.

> Kava prevodo kerda lo AI thaj ni dikhle les manuša save vorbinen e čhibaka.

## Šajipena

- 30 gata aplikacie (Nextcloud, Vaultwarden, Jellyfin, Immich, WordPress…) thaj ćire aplikacie Docker vaj Compose
- Jek sasto model e resursengiro: slotuja pe manuš, e boost vaš e buhlja aplikacie
- Privatno rețea maškar e aplikacie, jekhetano spremište, generime sekretura thaj ajutoritorne bazi e datenge
- Backup-ura pe vrama e retenciaya, restaurisaripen, avrutne kopie ando sa savo S3 spremište thaj aktualizacie e automatično boldipnaske palal
- Ćire domene e HTTPS-esa, terminal ando browseri, grafikura e resursengere thaj jurnalo e auditoski
- Manuša e rolenca, API tokenura, duj-faktorosko autentifikacia
- Phirel pe Docker vaj Podman, lokalno vaj sar YunoHost pakheto

## Zuralo startipen

```sh
cargo build --release
./target/release/taraba-server        # http://127.0.0.1:8080
./target/release/taraba login
./target/release/taraba catalog
```

## Sikavipen

Funkcionalno prototipo. Testimo e čačo Docker pe WordPress e MariaDB-esa. YunoHost pakheto, certbot thaj S3 kopie ma si još testime pe čače sistemura. Detalja: docs/FEATURES.md.

Clean-room: kerdo samo andar e publično funkcionalna opisurja, bi te kopirinel kodo.

## Licenca

Apache-2.0 — [LICENSE](LICENSE)

## Kodo / Dokumentacia

- Kodo: https://github.com/chiuta/taraba
- Dokumentacia: [docs/SPEC.md](docs/SPEC.md), [docs/FEATURES.md](docs/FEATURES.md), [docs/OVERVIEW.md](docs/OVERVIEW.md)
