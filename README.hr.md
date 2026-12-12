# TARABA

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · **Hrvatski** · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русинськый](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Samostalno hostirana platforma za aplikacije: instalirajte aplikacije otvorenog koda u nekoliko klikova, na YunoHostu ili na vlastitom poslužitelju.**

TARABA je platforma i poslužitelj izrađeni metodom clean-room pod licencijom Apache-2.0 koji pokreću aplikacije iz kataloga. Dolazi s web aplikacijom (PWA), klijentom naredbenog retka i MCP poslužiteljem za AI agente.

> Ovaj prijevod izradila je umjetna inteligencija i nisu ga pregledali izvorni govornici.

## Mogućnosti

- 30 gotovih aplikacija (Nextcloud, Vaultwarden, Jellyfin, Immich, WordPress…) i vaše vlastite Docker ili Compose aplikacije
- Jednostavan model resursa: slotovi po korisniku, uz pojačanje za zahtjevnije aplikacije
- Privatna mreža među aplikacijama, zajednička pohrana, generirane tajne i pomoćne baze podataka
- Zakazane sigurnosne kopije s zadržavanjem, vraćanje, vanjske kopije na bilo koju S3 pohranu i ažuriranja s automatskim povratom
- Vlastite domene s HTTPS-om, terminal u pregledniku, grafikoni resursa i revizijski dnevnik
- Korisnici s ulogama, API tokeni, dvofaktorska autentifikacija
- Radi na Dockeru ili Podmanu, lokalno ili kao YunoHost paket

## Brzi početak

```sh
cargo build --release
./target/release/taraba-server        # http://127.0.0.1:8080
./target/release/taraba login
./target/release/taraba catalog
```

## Stanje

Radni prototip. Testirano sa stvarnim Dockerom na WordPressu s MariaDB-om. YunoHost paket, certbot i S3 kopije još nisu testirani na stvarnim sustavima. Detalji: docs/FEATURES.md.

Clean-room: izrađeno samo prema javnim funkcionalnim opisima, bez kopiranja koda.

## Licencija

Apache-2.0 — [LICENSE](LICENSE)

## Izvorni kod / Dokumentacija

- Izvorni kod: https://github.com/chiuta/taraba
- Dokumentacija: [docs/SPEC.md](docs/SPEC.md), [docs/FEATURES.md](docs/FEATURES.md), [docs/OVERVIEW.md](docs/OVERVIEW.md)
