# TARABA

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · **ייִדיש** · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русинськый](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**אַ זעלבסט־געהאָסטעט אַפּלאַקאַציע־פּלאַטפֿאָרמע: אינסטאַלירט אָפֿענע אַפּליקאַציעס מיט עטלעכע קליקס, אויף YunoHost אָדער אויף אײַער אײגענעם סערווער.**

TARABA איז אַ פּלאַטפֿאָרמע און סערווער, געמאַכט לויט דער clean-room מעטאָד אונטער דער Apache-2.0 ליצענץ, וואָס לויפֿט אַפּליקאַציעס פֿון אַ קאַטאַלאָג. עס קומט מיט אַ וועב־אַפּליקאַציע (PWA), אַ באַפֿעל־שורה־קליענט און אַן MCP סערווער פֿאַר קינסטלעכע אינטעליגענץ אַגענטן.

> די איבערזעצונג איז געמאַכט געוואָרן דורך קינסטלעכער אינטעליגענץ און איז נישט איבערגעקוקט געוואָרן דורך געבוירענע רעדנער.

## מעגלעכקייטן

- 30 גרייטע אַפּליקאַציעס (Nextcloud, Vaultwarden, Jellyfin, Immich, WordPress…) און אײַערע אײגענע Docker אָדער Compose אַפּליקאַציעס
- אַן אײַנפֿאַכער מאָדעל פֿון רעסורסן: סלאָטן פּער באַניצער, מיט אַ פֿאַרשטאַרקונג פֿאַר שווערערע אַפּליקאַציעס
- פּריוואַטער נעץ צווישן די אַפּליקאַציעס, געמײנזאַמע אָפּהיטונג, געשאַפֿענע סודות און הילף־דאַטנבאַזעס
- פּלאַנירטע באַקאַפּס מיט אָפּהיטונג, צוריקשטעלן, דרויסנדיקע קאָפּיעס צו יעדער S3 אָפּהיטונג, און דערהײַנטיקונגען מיט אויטאָמאַטישן צוריקשטעל
- אײגענע דאָמענען מיט HTTPS, טערמינאַל אין בראַוזער, רעסורס־גראַפֿיקס און אַן אַודיט־זשורנאַל
- באַניצער מיט ראָלעס, API טאָקענס, צוויי־פֿאַקטאָר אויטענטיפֿיקאַציע
- לויפֿט אויף Docker אָדער Podman, לאָקאַל אָדער ווי אַ YunoHost פּעקל

## שנעלער אָנהייב

```sh
cargo build --release
./target/release/taraba-server        # http://127.0.0.1:8080
./target/release/taraba login
./target/release/taraba catalog
```

## סטאַטוס

אַרבעטנדיקער פּראָטאָטיפּ. געפּרוּווט מיט אמתן Docker אויף WordPress מיט MariaDB. דאָס YunoHost פּעקל, certbot און S3 קאָפּיעס זײַנען נאָך נישט געפּרוּווט געוואָרן אויף עכטע סיסטעמען. פּרטים: docs/FEATURES.md.

Clean-room: געמאַכט בלויז לויט עפֿנטלעכע פֿונקציאָנעלע באַשרײַבונגען, אָן קאָפּירן קיין קאָד.

## ליצענץ

Apache-2.0 — [LICENSE](LICENSE)

## מקור־קאָד / דאָקומענטאַציע

- מקור־קאָד: https://github.com/chiuta/taraba
- דאָקומענטאַציע: [docs/SPEC.md](docs/SPEC.md), [docs/FEATURES.md](docs/FEATURES.md), [docs/OVERVIEW.md](docs/OVERVIEW.md)
