# TARABA

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · **Русинськый** · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Платформа на аплікації, хосьтована самостійно: інсталуйте аплікації з отвореным кодом на пару клікы, на YunoHost або на властнім серверї.**

TARABA — то платформа і сервер, зроблены методом clean-room під ліценцію Apache-2.0, котры запущають аплікації з каталогу. Містить веб-аплікацію (PWA), клієнт командного рядка і MCP-сервер про агентів ШІ.

> Тот переклад зробила штучна інтелігенція і не переглядали го native-говорячі.

## Можности

- 30 готовых аплікацій (Nextcloud, Vaultwarden, Jellyfin, Immich, WordPress…) і ваші властны аплікації Docker або Compose
- Простий модел ресурсів: слоты на хоснователя, з посилёвaньом про тяжшы аплікації
- Приватна сїть міджі аплікаціями, спільне сховиско, створены тайности і помічны бази даных
- Резервны копії по розписі зо зберіганём, відновлёваня, зовнішні копії до будь-якого сховиска S3 і оновлёваня з автоматічным вертаньом назад
- Властны домены з HTTPS, термінал в проглядачі, графікы ресурсів і журнал авдиту
- Хоснователї з ролями, API токены, двофакторова автентифікація
- Робить на Docker або Podman, локално або яко пакет YunoHost

## Скорый старт

```sh
cargo build --release
./target/release/taraba-server        # http://127.0.0.1:8080
./target/release/taraba login
./target/release/taraba catalog
```

## Стан

Робочій прототип. Переперьено з правдивым Docker на WordPress з MariaDB. Пакет YunoHost, certbot і копії S3 ищі не были переперьены на реалных системах. Подробности: docs/FEATURES.md.

Clean-room: зроблено лем з публічных описів функцій, без копіёваня кодa.

## Ліценція

Apache-2.0 — [LICENSE](LICENSE)

## Выходный код / Документація

- Выходный код: https://github.com/chiuta/taraba
- Документація: [docs/SPEC.md](docs/SPEC.md), [docs/FEATURES.md](docs/FEATURES.md), [docs/OVERVIEW.md](docs/OVERVIEW.md)
