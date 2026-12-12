# TARABA

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · **Polski** · [Հայերեն](README.hy.md) · [Русинськый](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Samodzielnie hostowana platforma aplikacji: instaluj aplikacje open source kilkoma kliknięciami, w YunoHost lub na własnym serwerze.**

TARABA to platforma i serwer stworzone metodą clean-room na licencji Apache-2.0, które uruchamiają aplikacje z katalogu. W zestawie jest aplikacja webowa (PWA), klient wiersza poleceń i serwer MCP dla agentów AI.

> To tłumaczenie wykonała sztuczna inteligencja i nie sprawdzili go rodzimi użytkownicy języka.

## Funkcje

- 30 gotowych aplikacji (Nextcloud, Vaultwarden, Jellyfin, Immich, WordPress…) oraz własne aplikacje Docker lub Compose
- Prosty model zasobów: sloty na użytkownika, ze wzmocnieniem dla cięższych aplikacji
- Prywatna sieć między aplikacjami, wspólny magazyn, generowane sekrety i pomocnicze bazy danych
- Zaplanowane kopie zapasowe z retencją, przywracanie, kopie zewnętrzne do dowolnego magazynu S3 i aktualizacje z automatycznym wycofaniem
- Własne domeny z HTTPS, terminal w przeglądarce, wykresy zasobów i dziennik audytu
- Użytkownicy z rolami, tokeny API, uwierzytelnianie dwuskładnikowe
- Działa na Dockerze lub Podmanie, lokalnie albo jako pakiet YunoHost

## Szybki start

```sh
cargo build --release
./target/release/taraba-server        # http://127.0.0.1:8080
./target/release/taraba login
./target/release/taraba catalog
```

## Stan

Działający prototyp. Przetestowano z prawdziwym Dockerem na WordPressie z MariaDB. Pakiet YunoHost, certbot i kopie S3 nie były jeszcze testowane na prawdziwych systemach. Szczegóły: docs/FEATURES.md.

Clean-room: stworzone wyłącznie na podstawie publicznych opisów funkcjonalnych, bez kopiowania kodu.

## Licencja

Apache-2.0 — [LICENSE](LICENSE)

## Kod źródłowy / Dokumentacja

- Kod źródłowy: https://github.com/chiuta/taraba
- Dokumentacja: [docs/SPEC.md](docs/SPEC.md), [docs/FEATURES.md](docs/FEATURES.md), [docs/OVERVIEW.md](docs/OVERVIEW.md)
