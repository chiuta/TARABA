# TARABA

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · **Slovenčina** · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русинськый](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Samostatne hostovaná platforma aplikácií: nainštalujte open-source aplikácie na pár kliknutí, na YunoHost alebo na vlastnom serveri.**

TARABA je platforma a server vytvorené metódou clean-room pod licenciou Apache-2.0, ktoré spúšťajú aplikácie z katalógu. Obsahuje webovú aplikáciu (PWA), klienta príkazového riadka a server MCP pre AI agentov.

> Tento preklad vytvorila umelá inteligencia a nekontrolovali ho rodení hovoriaci.

## Funkcie

- 30 hotových aplikácií (Nextcloud, Vaultwarden, Jellyfin, Immich, WordPress…) a vaše vlastné aplikácie Docker alebo Compose
- Jednoduchý model zdrojov: sloty na používateľa s posilnením pre náročnejšie aplikácie
- Súkromná sieť medzi aplikáciami, spoločné úložisko, vygenerované tajomstvá a pomocné databázy
- Plánované zálohy s uchovávaním, obnova, externé kópie do akéhokoľvek úložiska S3 a aktualizácie s automatickým návratom
- Vlastné domény s HTTPS, terminál v prehliadači, grafy zdrojov a auditný denník
- Používatelia s rolami, tokeny API, dvojfaktorové overenie
- Beží na Dockeri alebo Podmane, lokálne alebo ako balík YunoHost

## Rýchly štart

```sh
cargo build --release
./target/release/taraba-server        # http://127.0.0.1:8080
./target/release/taraba login
./target/release/taraba catalog
```

## Stav

Funkčný prototyp. Otestované so skutočným Dockerom na WordPresse s MariaDB. Balík YunoHost, certbot a kópie S3 zatiaľ neboli otestované na skutočných systémoch. Podrobnosti: docs/FEATURES.md.

Clean-room: vytvorené iba z verejných funkčných popisov, bez kopírovania kódu.

## Licencia

Apache-2.0 — [LICENSE](LICENSE)

## Zdrojový kód / Dokumentácia

- Zdrojový kód: https://github.com/chiuta/taraba
- Dokumentácia: [docs/SPEC.md](docs/SPEC.md), [docs/FEATURES.md](docs/FEATURES.md), [docs/OVERVIEW.md](docs/OVERVIEW.md)
