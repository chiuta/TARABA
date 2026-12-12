# TARABA

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · **Ελληνικά** · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русинськый](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Πλατφόρμα εφαρμογών αυτο-φιλοξενίας: εγκαταστήστε εφαρμογές ανοιχτού κώδικα με λίγα κλικ, στο YunoHost ή στον δικό σας διακομιστή.**

Το TARABA είναι μια πλατφόρμα και ένας διακομιστής clean-room, με άδεια Apache-2.0, που εκτελεί εφαρμογές από έναν κατάλογο. Περιλαμβάνει εφαρμογή ιστού (PWA), πρόγραμμα-πελάτη γραμμής εντολών και διακομιστή MCP για πράκτορες τεχνητής νοημοσύνης.

> Αυτή η μετάφραση παρήχθη από τεχνητή νοημοσύνη και δεν έχει ελεγχθεί από φυσικούς ομιλητές.

## Δυνατότητες

- 30 έτοιμες εφαρμογές (Nextcloud, Vaultwarden, Jellyfin, Immich, WordPress…) και δικές σας εφαρμογές Docker ή Compose
- Απλό μοντέλο πόρων: θέσεις ανά χρήστη, με ενίσχυση για βαρύτερες εφαρμογές
- Ιδιωτικό δίκτυο μεταξύ των εφαρμογών, κοινός χώρος αποθήκευσης, παραγόμενα μυστικά και βοηθητικές βάσεις δεδομένων
- Προγραμματισμένα αντίγραφα ασφαλείας με διατήρηση, επαναφορά, εξωτερικά αντίγραφα σε οποιονδήποτε χώρο S3 και ενημερώσεις με αυτόματη επαναφορά
- Προσαρμοσμένα domains με HTTPS, τερματικό στον περιηγητή, γραφήματα πόρων και αρχείο καταγραφής ελέγχου
- Χρήστες με ρόλους, διακριτικά API, έλεγχος ταυτότητας δύο παραγόντων
- Τρέχει σε Docker ή Podman, τοπικά ή ως πακέτο YunoHost

## Γρήγορη εκκίνηση

```sh
cargo build --release
./target/release/taraba-server        # http://127.0.0.1:8080
./target/release/taraba login
./target/release/taraba catalog
```

## Κατάσταση

Λειτουργικό πρωτότυπο. Δοκιμάστηκε με πραγματικό Docker σε WordPress με MariaDB. Το πακέτο YunoHost, το certbot και τα αντίγραφα S3 δεν έχουν δοκιμαστεί ακόμη σε πραγματικά συστήματα. Λεπτομέρειες: docs/FEATURES.md.

Clean-room: φτιαγμένο μόνο από δημόσιες λειτουργικές περιγραφές, χωρίς αντιγραφή κώδικα.

## Άδεια

Apache-2.0 — [LICENSE](LICENSE)

## Πηγαίος κώδικας / Τεκμηρίωση

- Πηγαίος κώδικας: https://github.com/chiuta/taraba
- Τεκμηρίωση: [docs/SPEC.md](docs/SPEC.md), [docs/FEATURES.md](docs/FEATURES.md), [docs/OVERVIEW.md](docs/OVERVIEW.md)
