# TARABA

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русинськый](README.rue.md) · [Shqip](README.sq.md) · **Македонски** · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Платформа за апликации што се хостира самостојно: инсталирајте апликации со отворен код со неколку кликања, на YunoHost или на ваш сопствен сервер.**

TARABA е платформа и сервер изработени со методот clean-room, под лиценца Apache-2.0, што стартуваат апликации од каталог. Доаѓа со веб-апликација (PWA), клиент за командна линија и MCP сервер за агенти со вештачка интелигенција.

> Овој превод е направен од вештачка интелигенција и не е прегледан од мајчин говорители.

## Можности

- 30 готови апликации (Nextcloud, Vaultwarden, Jellyfin, Immich, WordPress…) и ваши сопствени апликации со Docker или Compose
- Едноставен модел на ресурси: слотови по корисник, со засилување за потешките апликации
- Приватна мрежа меѓу апликациите, заедничко складиште, генерирани тајни и помошни бази на податоци
- Закажани резервни копии со чување, враќање, надворешни копии на кое било S3 складиште и ажурирања со автоматско враќање назад
- Сопствени домени со HTTPS, терминал во прелистувачот, графикони на ресурси и дневник за ревизија
- Корисници со улоги, API токени, двофакторска автентикација
- Работи на Docker или Podman, локално или како YunoHost пакет

## Брз почеток

```sh
cargo build --release
./target/release/taraba-server        # http://127.0.0.1:8080
./target/release/taraba login
./target/release/taraba catalog
```

## Состојба

Работен прототип. Тестирано со вистински Docker на WordPress со MariaDB. YunoHost пакетот, certbot и S3 копиите сè уште не се тестирани на вистински системи. Детали: docs/FEATURES.md.

Clean-room: изработено само од јавни функционални описи, без копирање код.

## Лиценца

Apache-2.0 — [LICENSE](LICENSE)

## Изворен код / Документација

- Изворен код: https://github.com/chiuta/taraba
- Документација: [docs/SPEC.md](docs/SPEC.md), [docs/FEATURES.md](docs/FEATURES.md), [docs/OVERVIEW.md](docs/OVERVIEW.md)
