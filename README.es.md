# TARABA

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · **Español** · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русинськый](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Plataforma de aplicaciones autoalojada: instala aplicaciones de código abierto en unos clics, en YunoHost o en tu propio servidor.**

TARABA es una plataforma y servidor clean-room, con licencia Apache-2.0, que ejecuta aplicaciones de un catálogo. Incluye una aplicación web (PWA), un cliente de línea de comandos y un servidor MCP para agentes de IA.

> Esta traducción fue generada por una IA y no ha sido revisada por hablantes nativos.

## Funciones

- 30 aplicaciones listas (Nextcloud, Vaultwarden, Jellyfin, Immich, WordPress…) y tus propias aplicaciones Docker o Compose
- Un modelo de recursos sencillo: ranuras por usuario, con un refuerzo para las aplicaciones más pesadas
- Red privada entre tus aplicaciones, almacenamiento compartido, secretos generados y bases de datos auxiliares
- Copias de seguridad programadas con retención, restauración, copias externas a cualquier almacén S3 y actualizaciones con reversión automática
- Dominios propios con HTTPS, terminal en el navegador, gráficos de recursos y registro de auditoría
- Usuarios con roles, tokens de API, autenticación de dos factores
- Funciona con Docker o Podman, en local o como paquete de YunoHost

## Inicio rápido

```sh
cargo build --release
./target/release/taraba-server        # http://127.0.0.1:8080
./target/release/taraba login
./target/release/taraba catalog
```

## Estado

Prototipo funcional. Probado con Docker real en WordPress con MariaDB. El paquete de YunoHost, certbot y las copias S3 aún no se han probado en sistemas reales. Detalles: docs/FEATURES.md.

Clean-room: construido solo a partir de descripciones funcionales públicas, sin copiar código.

## Licencia

Apache-2.0 — [LICENSE](LICENSE)

## Código fuente / Documentación

- Código fuente: https://github.com/chiuta/taraba
- Documentación: [docs/SPEC.md](docs/SPEC.md), [docs/FEATURES.md](docs/FEATURES.md), [docs/OVERVIEW.md](docs/OVERVIEW.md)
