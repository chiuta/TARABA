# TARABA

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · **Русский** · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русинськый](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Самостоятельно размещаемая платформа приложений: устанавливайте приложения с открытым кодом в несколько кликов, на YunoHost или на собственном сервере.**

TARABA — платформа и сервер по методу clean-room под лицензией Apache-2.0, запускающие приложения из каталога. В комплекте веб-приложение (PWA), клиент командной строки и MCP-сервер для ИИ-агентов.

> Этот перевод выполнен ИИ и не проверялся носителями языка.

## Возможности

- 30 готовых приложений (Nextcloud, Vaultwarden, Jellyfin, Immich, WordPress…) и ваши собственные приложения Docker или Compose
- Простая модель ресурсов: слоты на пользователя с усилением для более тяжёлых приложений
- Закрытая сеть между приложениями, общее хранилище, сгенерированные секреты и вспомогательные базы данных
- Резервные копии по расписанию с хранением, восстановление, внешние копии в любое хранилище S3 и обновления с автоматическим откатом
- Собственные домены с HTTPS, терминал в браузере, графики ресурсов и журнал аудита
- Пользователи с ролями, токены API, двухфакторная аутентификация
- Работает на Docker или Podman, локально или как пакет YunoHost

## Быстрый старт

```sh
cargo build --release
./target/release/taraba-server        # http://127.0.0.1:8080
./target/release/taraba login
./target/release/taraba catalog
```

## Состояние

Рабочий прототип. Проверено с настоящим Docker на WordPress с MariaDB. Пакет YunoHost, certbot и копии S3 ещё не проверены на реальных системах. Подробности: docs/FEATURES.md.

Clean-room: создано только по публичным описаниям функций, без копирования кода.

## Лицензия

Apache-2.0 — [LICENSE](LICENSE)

## Исходный код / Документация

- Исходный код: https://github.com/chiuta/taraba
- Документация: [docs/SPEC.md](docs/SPEC.md), [docs/FEATURES.md](docs/FEATURES.md), [docs/OVERVIEW.md](docs/OVERVIEW.md)
