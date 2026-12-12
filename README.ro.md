# TARABA

[English](README.md) · **Română** · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русинськый](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Platformă de aplicații auto-găzduită: instalezi aplicații open-source în câteva clicuri, pe YunoHost sau pe propriul server.**

TARABA este o platformă și un server clean-room, sub Apache-2.0, care rulează aplicații dintr-un catalog. Vine cu o aplicație web (PWA), un client în linie de comandă și un server MCP pentru agenți AI.

## Funcționalități

- 30 de aplicații gata făcute (Nextcloud, Vaultwarden, Jellyfin, Immich, WordPress…) plus propriile aplicații Docker sau Compose
- Un model simplu de resurse: sloturi pe utilizator, cu boost pentru aplicațiile mai grele
- Rețea privată între aplicații, stocare comună, secrete generate și baze de date auxiliare
- Backup programat cu retenție, restaurare, copii externe către orice depozit S3 și actualizări cu revenire automată
- Domenii proprii cu HTTPS, terminal în browser, grafice de resurse și jurnal de audit
- Utilizatori cu roluri, tokeni API, autentificare în doi pași
- Rulează pe Docker sau Podman, local sau ca pachet YunoHost

## Pornire rapidă

```sh
cargo build --release
./target/release/taraba-server        # http://127.0.0.1:8080
./target/release/taraba login
./target/release/taraba catalog
```

## Stare

Prototip funcțional. Testat cu Docker real pe WordPress cu MariaDB. Pachetul YunoHost, certbot și copiile S3 nu au fost încă testate pe sisteme reale. Detalii: docs/FEATURES.md.

Clean-room: construit doar din descrieri funcționale publice, fără cod copiat.

## Licență

Apache-2.0 — [LICENSE](LICENSE)

## Cod sursă / Documentație

- Cod sursă: https://github.com/chiuta/taraba
- Documentație: [docs/SPEC.md](docs/SPEC.md), [docs/FEATURES.md](docs/FEATURES.md), [docs/OVERVIEW.md](docs/OVERVIEW.md)
