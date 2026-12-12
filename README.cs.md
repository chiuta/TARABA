# TARABA

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · **Čeština** · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русинськый](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Samostatně hostovaná platforma aplikací: nainstalujte open-source aplikace několika kliknutími, na YunoHostu nebo na vlastním serveru.**

TARABA je platforma a server vytvořené metodou clean-room pod licencí Apache-2.0, které spouštějí aplikace z katalogu. Součástí je webová aplikace (PWA), klient příkazové řádky a server MCP pro AI agenty.

> Tento překlad vytvořila umělá inteligence a nekontrolovali jej rodilí mluvčí.

## Funkce

- 30 hotových aplikací (Nextcloud, Vaultwarden, Jellyfin, Immich, WordPress…) a vaše vlastní aplikace Docker nebo Compose
- Jednoduchý model prostředků: sloty na uživatele s posílením pro náročnější aplikace
- Soukromá síť mezi aplikacemi, sdílené úložiště, generovaná tajemství a pomocné databáze
- Plánované zálohy s uchováváním, obnova, externí kopie do libovolného úložiště S3 a aktualizace s automatickým návratem
- Vlastní domény s HTTPS, terminál v prohlížeči, grafy prostředků a auditní deník
- Uživatelé s rolemi, tokeny API, dvoufázové ověření
- Běží na Dockeru nebo Podmanu, lokálně nebo jako balíček YunoHost

## Rychlý start

```sh
cargo build --release
./target/release/taraba-server        # http://127.0.0.1:8080
./target/release/taraba login
./target/release/taraba catalog
```

## Stav

Funkční prototyp. Otestováno se skutečným Dockerem na WordPressu s MariaDB. Balíček YunoHost, certbot a kopie S3 zatím nebyly otestovány na skutečných systémech. Podrobnosti: docs/FEATURES.md.

Clean-room: vytvořeno pouze z veřejných funkčních popisů, bez kopírování kódu.

## Licence

Apache-2.0 — [LICENSE](LICENSE)

## Zdrojový kód / Dokumentace

- Zdrojový kód: https://github.com/chiuta/taraba
- Dokumentace: [docs/SPEC.md](docs/SPEC.md), [docs/FEATURES.md](docs/FEATURES.md), [docs/OVERVIEW.md](docs/OVERVIEW.md)
