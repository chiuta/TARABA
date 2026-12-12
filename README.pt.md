# TARABA

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · **Português** · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русинськый](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Plataforma de aplicações auto-hospedada: instale aplicações de código aberto com alguns cliques, no YunoHost ou no seu próprio servidor.**

O TARABA é uma plataforma e servidor clean-room, com licença Apache-2.0, que executa aplicações de um catálogo. Inclui uma aplicação web (PWA), um cliente de linha de comandos e um servidor MCP para agentes de IA.

> Esta tradução foi produzida por IA e não foi revista por falantes nativos.

## Funcionalidades

- 30 aplicações prontas (Nextcloud, Vaultwarden, Jellyfin, Immich, WordPress…) e as suas próprias aplicações Docker ou Compose
- Um modelo de recursos simples: espaços por utilizador, com reforço para aplicações mais pesadas
- Rede privada entre as aplicações, armazenamento partilhado, segredos gerados e bases de dados auxiliares
- Cópias de segurança agendadas com retenção, restauro, cópias externas para qualquer armazenamento S3 e atualizações com reversão automática
- Domínios próprios com HTTPS, terminal no navegador, gráficos de recursos e registo de auditoria
- Utilizadores com perfis, tokens de API, autenticação de dois fatores
- Funciona com Docker ou Podman, localmente ou como pacote YunoHost

## Início rápido

```sh
cargo build --release
./target/release/taraba-server        # http://127.0.0.1:8080
./target/release/taraba login
./target/release/taraba catalog
```

## Estado

Protótipo funcional. Testado com Docker real em WordPress com MariaDB. O pacote YunoHost, o certbot e as cópias S3 ainda não foram testados em sistemas reais. Detalhes: docs/FEATURES.md.

Clean-room: construído apenas a partir de descrições funcionais públicas, sem copiar código.

## Licença

Apache-2.0 — [LICENSE](LICENSE)

## Código-fonte / Documentação

- Código-fonte: https://github.com/chiuta/taraba
- Documentação: [docs/SPEC.md](docs/SPEC.md), [docs/FEATURES.md](docs/FEATURES.md), [docs/OVERVIEW.md](docs/OVERVIEW.md)
