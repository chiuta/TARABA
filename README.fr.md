# TARABA

[English](README.md) · [Română](README.ro.md) · **Français** · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русинськый](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Plateforme d'applications auto-hébergée : installez des applications libres en quelques clics, sur YunoHost ou sur votre propre serveur.**

TARABA est une plateforme et un serveur clean-room sous licence Apache-2.0 qui exécute des applications issues d'un catalogue. Elle fournit une application web (PWA), un client en ligne de commande et un serveur MCP pour agents IA.

> Cette traduction a été produite par une IA et n'a pas été relue par des locuteurs natifs.

## Fonctionnalités

- 30 applications prêtes à l'emploi (Nextcloud, Vaultwarden, Jellyfin, Immich, WordPress…) et vos propres applications Docker ou Compose
- Un modèle de ressources simple : des emplacements par utilisateur, avec un boost pour les applications plus lourdes
- Réseau privé entre vos applications, stockage partagé, secrets générés et bases de données auxiliaires
- Sauvegardes planifiées avec rétention, restauration, copies externes vers tout stockage S3 et mises à jour avec retour arrière automatique
- Domaines personnalisés en HTTPS, terminal dans le navigateur, graphiques de ressources et journal d'audit
- Utilisateurs avec rôles, jetons d'API, authentification à deux facteurs
- Fonctionne avec Docker ou Podman, en local ou comme paquet YunoHost

## Démarrage rapide

```sh
cargo build --release
./target/release/taraba-server        # http://127.0.0.1:8080
./target/release/taraba login
./target/release/taraba catalog
```

## État

Prototype fonctionnel. Testé avec un vrai Docker sur WordPress et MariaDB. Le paquet YunoHost, certbot et les copies S3 n'ont pas encore été testés sur de vrais systèmes. Détails : docs/FEATURES.md.

Clean-room : conçu uniquement à partir de descriptions fonctionnelles publiques, sans copier de code.

## Licence

Apache-2.0 — [LICENSE](LICENSE)

## Code source / Documentation

- Code source: https://github.com/chiuta/taraba
- Documentation: [docs/SPEC.md](docs/SPEC.md), [docs/FEATURES.md](docs/FEATURES.md), [docs/OVERVIEW.md](docs/OVERVIEW.md)
