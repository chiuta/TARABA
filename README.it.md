# TARABA

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · **Italiano** · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русинськый](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Piattaforma di app self-hosted: installa app open source in pochi clic, su YunoHost o sul tuo server.**

TARABA è una piattaforma e un server clean-room, con licenza Apache-2.0, che esegue app da un catalogo. Include un'app web (PWA), un client da riga di comando e un server MCP per agenti IA.

> Questa traduzione è stata prodotta da un'IA e non è stata rivista da madrelingua.

## Funzionalità

- 30 app pronte (Nextcloud, Vaultwarden, Jellyfin, Immich, WordPress…) più le tue app Docker o Compose
- Un modello di risorse semplice: slot per utente, con un boost per le app più pesanti
- Rete privata tra le app, archiviazione condivisa, segreti generati e database ausiliari
- Backup pianificati con retention, ripristino, copie esterne su qualsiasi storage S3 e aggiornamenti con rollback automatico
- Domini personalizzati con HTTPS, terminale nel browser, grafici delle risorse e registro di audit
- Utenti con ruoli, token API, autenticazione a due fattori
- Funziona con Docker o Podman, in locale o come pacchetto YunoHost

## Avvio rapido

```sh
cargo build --release
./target/release/taraba-server        # http://127.0.0.1:8080
./target/release/taraba login
./target/release/taraba catalog
```

## Stato

Prototipo funzionante. Testato con Docker reale su WordPress con MariaDB. Il pacchetto YunoHost, certbot e le copie S3 non sono ancora stati provati su sistemi reali. Dettagli: docs/FEATURES.md.

Clean-room: realizzato solo a partire da descrizioni funzionali pubbliche, senza copiare codice.

## Licenza

Apache-2.0 — [LICENSE](LICENSE)

## Codice sorgente / Documentazione

- Codice sorgente: https://github.com/chiuta/taraba
- Documentazione: [docs/SPEC.md](docs/SPEC.md), [docs/FEATURES.md](docs/FEATURES.md), [docs/OVERVIEW.md](docs/OVERVIEW.md)
