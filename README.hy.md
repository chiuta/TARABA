# TARABA

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · **Հայերեն** · [Русинськый](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Ինքնուրույն հյուրընկալվող հավելվածների հարթակ. տեղադրեք բաց կոդով հավելվածներ մի քանի սեղմումով՝ YunoHost-ում կամ ձեր սեփական սերվերում։**

TARABA-ն clean-room մեթոդով ստեղծված հարթակ և սերվեր է՝ Apache-2.0 արտոնագրով, որը գործարկում է կատալոգի հավելվածները։ Ներառում է վեբ հավելված (PWA), հրամանային տողի հաճախորդ և MCP սերվեր արհեստական բանականության գործակալների համար։

> Այս թարգմանությունը կատարվել է արհեստական բանականությամբ և չի ստուգվել մայրենի խոսողների կողմից։

## Հնարավորություններ

- 30 պատրաստի հավելված (Nextcloud, Vaultwarden, Jellyfin, Immich, WordPress…) և ձեր սեփական Docker կամ Compose հավելվածները
- Ռեսուրսների պարզ մոդել. սլոտեր յուրաքանչյուր օգտատիրոջ համար, ծանր հավելվածների համար՝ ուժեղացմամբ
- Փակ ցանց հավելվածների միջև, ընդհանուր պահոց, ստեղծված գաղտնիքներ և օժանդակ տվյալների bazaներ
- Ժամանակացույցով պահուստային պատճեններ պահպանման կանոնով, վերականգնում, արտաքին պատճեններ ցանկացած S3 պահոցում և ավտոմատ հետադարձով թարմացումներ
- Սեփական դոմեյններ HTTPS-ով, տերմինալ դիտարկիչում, ռեսուրսների գրաֆիկներ և աուդիտի մատյան
- Դերերով օգտատերեր, API թոքեններ, երկգործոն նույնականացում
- Աշխատում է Docker-ով կամ Podman-ով, տեղում կամ որպես YunoHost փաթեթ

## Արագ մեկնարկ

```sh
cargo build --release
./target/release/taraba-server        # http://127.0.0.1:8080
./target/release/taraba login
./target/release/taraba catalog
```

## Կարգավիճակ

Աշխատող նախատիպ։ Փորձարկվել է իրական Docker-ով՝ WordPress-ի և MariaDB-ի վրա։ YunoHost փաթեթը, certbot-ը և S3 պատճենները դեռ չեն փորձարկվել իրական համակարգերում։ Մանրամասներ՝ docs/FEATURES.md։

Clean-room. ստեղծված է միայն հանրային ֆունկցիոնալ նկարագրություններից՝ առանց կոդ պատճենելու։

## Արտոնագիր

Apache-2.0 — [LICENSE](LICENSE)

## Սկզբնաղբյուր կոդ / Փաստաթղթեր

- Սկզբնաղբյուր կոդ: https://github.com/chiuta/taraba
- Փաստաթղթեր: [docs/SPEC.md](docs/SPEC.md), [docs/FEATURES.md](docs/FEATURES.md), [docs/OVERVIEW.md](docs/OVERVIEW.md)
