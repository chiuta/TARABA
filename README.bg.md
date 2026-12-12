# TARABA

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · **Български** · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русинськый](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Самостоятелно хоствана платформа за приложения: инсталирайте приложения с отворен код с няколко клика, на YunoHost или на собствен сървър.**

TARABA е платформа и сървър, създадени по метода clean-room под лиценз Apache-2.0, които стартират приложения от каталог. Включва уеб приложение (PWA), клиент за командния ред и MCP сървър за ИИ агенти.

> Този превод е направен от ИИ и не е проверен от носители на езика.

## Възможности

- 30 готови приложения (Nextcloud, Vaultwarden, Jellyfin, Immich, WordPress…) и вашите собствени приложения с Docker или Compose
- Прост модел на ресурсите: слотове за потребител с усилване за по-тежките приложения
- Частна мрежа между приложенията, споделено хранилище, генерирани тайни и помощни бази данни
- Планирани резервни копия със съхранение, възстановяване, външни копия към всяко S3 хранилище и обновявания с автоматично връщане
- Собствени домейни с HTTPS, терминал в браузъра, графики на ресурсите и журнал за одит
- Потребители с роли, API токени, двуфакторно удостоверяване
- Работи с Docker или Podman, локално или като пакет за YunoHost

## Бърз старт

```sh
cargo build --release
./target/release/taraba-server        # http://127.0.0.1:8080
./target/release/taraba login
./target/release/taraba catalog
```

## Състояние

Работещ прототип. Тестван с истински Docker върху WordPress с MariaDB. Пакетът за YunoHost, certbot и S3 копията още не са тествани на реални системи. Подробности: docs/FEATURES.md.

Clean-room: създадено само по публични функционални описания, без копиране на код.

## Лиценз

Apache-2.0 — [LICENSE](LICENSE)

## Изходен код / Документация

- Изходен код: https://github.com/chiuta/taraba
- Документация: [docs/SPEC.md](docs/SPEC.md), [docs/FEATURES.md](docs/FEATURES.md), [docs/OVERVIEW.md](docs/OVERVIEW.md)
