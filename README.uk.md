# TARABA

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · **Українська** · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русинськый](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Самостійно розміщувана платформа застосунків: встановлюйте застосунки з відкритим кодом кількома кліками, на YunoHost або на власному сервері.**

TARABA — це платформа й сервер за методом clean-room під ліцензією Apache-2.0, що запускає застосунки з каталогу. До неї входять вебзастосунок (PWA), клієнт командного рядка та MCP-сервер для ШІ-агентів.

> Цей переклад виконано ШІ, його не перевіряли носії мови.

## Можливості

- 30 готових застосунків (Nextcloud, Vaultwarden, Jellyfin, Immich, WordPress…) і ваші власні застосунки Docker або Compose
- Проста модель ресурсів: слоти на користувача з підсиленням для важчих застосунків
- Приватна мережа між застосунками, спільне сховище, згенеровані секрети та допоміжні бази даних
- Резервні копії за розкладом зі зберіганням, відновлення, зовнішні копії в будь-яке сховище S3 та оновлення з автоматичним відкатом
- Власні домени з HTTPS, термінал у браузері, графіки ресурсів і журнал аудиту
- Користувачі з ролями, токени API, двофакторна автентифікація
- Працює на Docker або Podman, локально або як пакет YunoHost

## Швидкий старт

```sh
cargo build --release
./target/release/taraba-server        # http://127.0.0.1:8080
./target/release/taraba login
./target/release/taraba catalog
```

## Стан

Робочий прототип. Перевірено з реальним Docker на WordPress із MariaDB. Пакет YunoHost, certbot і копії S3 ще не перевірено на реальних системах. Подробиці: docs/FEATURES.md.

Clean-room: створено лише за публічними описами функцій, без копіювання коду.

## Ліцензія

Apache-2.0 — [LICENSE](LICENSE)

## Вихідний код / Документація

- Вихідний код: https://github.com/chiuta/taraba
- Документація: [docs/SPEC.md](docs/SPEC.md), [docs/FEATURES.md](docs/FEATURES.md), [docs/OVERVIEW.md](docs/OVERVIEW.md)
