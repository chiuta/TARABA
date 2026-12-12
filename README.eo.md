# TARABA

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русинськый](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · **Esperanto** · [Latina](README.la.md)

**Memgastigata aplikaĵa platformo: instalu malfermitkodajn aplikaĵojn per kelkaj klakoj, en YunoHost aŭ en via propra servilo.**

TARABA estas platformo kaj servilo kreitaj per la metodo clean-room, sub la permesilo Apache-2.0, kiuj rulas aplikaĵojn el katalogo. Ĝi venas kun retaplikaĵo (PWA), komandlinia kliento kaj MCP-servilo por artefaritaj agentoj.

> Ĉi tiu traduko estis farita de artefarita inteligento kaj ne estis kontrolita de denaskaj parolantoj.

## Funkcioj

- 30 pretaj aplikaĵoj (Nextcloud, Vaultwarden, Jellyfin, Immich, WordPress…) kaj viaj propraj Docker- aŭ Compose-aplikaĵoj
- Simpla rimeda modelo: lokoj (slots) por uzanto, kun plifortigo por pli pezaj aplikaĵoj
- Privata reto inter aplikaĵoj, komuna stokado, generitaj sekretoj kaj helpaj datumbazoj
- Planitaj savkopioj kun konservado, restarigo, eksteraj kopioj al ajna S3-stokejo kaj ĝisdatigoj kun aŭtomata retropaŝo
- Propraj domajnoj kun HTTPS, terminalo en la retumilo, rimedaj grafikoj kaj kontrola protokolo
- Uzantoj kun roloj, API-ĵetonoj, dufaktora aŭtentigo
- Funkcias per Docker aŭ Podman, loke aŭ kiel YunoHost-pakaĵo

## Rapida komenco

```sh
cargo build --release
./target/release/taraba-server        # http://127.0.0.1:8080
./target/release/taraba login
./target/release/taraba catalog
```

## Stato

Funkcianta prototipo. Testita per reala Docker sur WordPress kun MariaDB. La YunoHost-pakaĵo, certbot kaj S3-kopioj ankoraŭ ne estis testitaj sur realaj sistemoj. Detaloj: docs/FEATURES.md.

Clean-room: kreita nur laŭ publikaj funkciaj priskriboj, sen kopii kodon.

## Permesilo

Apache-2.0 — [LICENSE](LICENSE)

## Fontkodo / Dokumentaro

- Fontkodo: https://github.com/chiuta/taraba
- Dokumentaro: [docs/SPEC.md](docs/SPEC.md), [docs/FEATURES.md](docs/FEATURES.md), [docs/OVERVIEW.md](docs/OVERVIEW.md)
