# TARABA

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · **Српски** · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русинськый](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Платформа за апликације која се сама хостује: инсталирајте апликације отвореног кода у неколико кликова, на YunoHost-у или на сопственом серверу.**

TARABA је платформа и сервер направљени clean-room методом, под лиценцом Apache-2.0, који покрећу апликације из каталога. Долази са веб апликацијом (PWA), клијентом за командну линију и MCP сервером за АИ агенте.

> Овај превод је направила вештачка интелигенција и нису га прегледали изворни говорници.

## Могућности

- 30 готових апликација (Nextcloud, Vaultwarden, Jellyfin, Immich, WordPress…) и ваше сопствене Docker или Compose апликације
- Једноставан модел ресурса: слотови по кориснику, са појачањем за захтевније апликације
- Приватна мрежа између апликација, заједничко складиште, генерисане тајне и помоћне базе података
- Резервне копије по распореду са чувањем, враћање, спољне копије на било које S3 складиште и ажурирања са аутоматским враћањем
- Сопствени домени са HTTPS-ом, терминал у прегледачу, графикони ресурса и дневник ревизије
- Корисници са улогама, API токени, двофакторска аутентификација
- Ради на Docker-у или Podman-у, локално или као YunoHost пакет

## Брзи почетак

```sh
cargo build --release
./target/release/taraba-server        # http://127.0.0.1:8080
./target/release/taraba login
./target/release/taraba catalog
```

## Стање

Радни прототип. Тестирано са правим Docker-ом на WordPress-у са MariaDB-ом. YunoHost пакет, certbot и S3 копије још нису тестирани на стварним системима. Детаљи: docs/FEATURES.md.

Clean-room: направљено само на основу јавних функционалних описа, без копирања кода.

## Лиценца

Apache-2.0 — [LICENSE](LICENSE)

## Изворни код / Документација

- Изворни код: https://github.com/chiuta/taraba
- Документација: [docs/SPEC.md](docs/SPEC.md), [docs/FEATURES.md](docs/FEATURES.md), [docs/OVERVIEW.md](docs/OVERVIEW.md)
