# TARABA

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · **Magyar** · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русинськый](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Saját szerveren futtatható alkalmazásplatform: nyílt forráskódú alkalmazásokat telepíthetsz néhány kattintással, YunoHoston vagy a saját szervereden.**

A TARABA egy clean-room, Apache-2.0 licencű platform és szerver, amely egy katalógusból futtat alkalmazásokat. Része egy webalkalmazás (PWA), egy parancssori kliens és egy MCP-szerver mesterséges intelligencia ágenseknek.

> Ezt a fordítást mesterséges intelligencia készítette, anyanyelvi beszélők nem ellenőrizték.

## Funkciók

- 30 kész alkalmazás (Nextcloud, Vaultwarden, Jellyfin, Immich, WordPress…), valamint saját Docker- vagy Compose-alkalmazások
- Egyszerű erőforrásmodell: felhasználónként helyek (slotok), a nehezebb alkalmazásokhoz boosttal
- Privát hálózat az alkalmazások között, közös tároló, generált titkok és segédadatbázisok
- Ütemezett mentések megőrzési szabállyal, visszaállítás, külső másolatok bármely S3-tárolóra és automatikusan visszagörgetett frissítések
- Saját domainek HTTPS-sel, terminál a böngészőben, erőforrás-grafikonok és auditnapló
- Szerepkörös felhasználók, API-tokenek, kétlépcsős hitelesítés
- Docker vagy Podman alatt fut, helyben vagy YunoHost-csomagként

## Gyors kezdés

```sh
cargo build --release
./target/release/taraba-server        # http://127.0.0.1:8080
./target/release/taraba login
./target/release/taraba catalog
```

## Állapot

Működő prototípus. Valódi Dockerrel tesztelve WordPress és MariaDB példán. A YunoHost-csomagot, a certbotot és az S3-másolatokat még nem próbáltuk ki valódi rendszereken. Részletek: docs/FEATURES.md.

Clean-room: kizárólag nyilvános funkcionális leírások alapján készült, kód másolása nélkül.

## Licenc

Apache-2.0 — [LICENSE](LICENSE)

## Forráskód / Dokumentáció

- Forráskód: https://github.com/chiuta/taraba
- Dokumentáció: [docs/SPEC.md](docs/SPEC.md), [docs/FEATURES.md](docs/FEATURES.md), [docs/OVERVIEW.md](docs/OVERVIEW.md)
