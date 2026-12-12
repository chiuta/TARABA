# TARABA

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · **Türkçe** · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русинськый](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Kendi sunucunuzda barındırılan uygulama platformu: açık kaynaklı uygulamaları YunoHost'ta veya kendi sunucunuzda birkaç tıkla kurun.**

TARABA, bir katalogdaki uygulamaları çalıştıran, Apache-2.0 lisanslı, clean-room yöntemiyle geliştirilmiş bir platform ve sunucudur. Bir web uygulaması (PWA), bir komut satırı istemcisi ve yapay zekâ ajanları için bir MCP sunucusuyla birlikte gelir.

> Bu çeviri yapay zekâ ile üretilmiştir ve anadili konuşanlar tarafından gözden geçirilmemiştir.

## Özellikler

- 30 hazır uygulama (Nextcloud, Vaultwarden, Jellyfin, Immich, WordPress…) ve kendi Docker veya Compose uygulamalarınız
- Basit bir kaynak modeli: kullanıcı başına slotlar, ağır uygulamalar için güçlendirme
- Uygulamalar arasında özel ağ, ortak depolama, üretilen sırlar ve yardımcı veritabanları
- Saklama süreli zamanlanmış yedekler, geri yükleme, herhangi bir S3 deposuna harici kopyalar ve otomatik geri alınan güncellemeler
- HTTPS'li özel alan adları, tarayıcıda terminal, kaynak grafikleri ve denetim günlüğü
- Rollü kullanıcılar, API belirteçleri, iki faktörlü kimlik doğrulama
- Docker veya Podman üzerinde, yerelde ya da YunoHost paketi olarak çalışır

## Hızlı başlangıç

```sh
cargo build --release
./target/release/taraba-server        # http://127.0.0.1:8080
./target/release/taraba login
./target/release/taraba catalog
```

## Durum

Çalışan prototip. Gerçek Docker ile MariaDB'li WordPress üzerinde test edildi. YunoHost paketi, certbot ve S3 kopyaları henüz gerçek sistemlerde denenmedi. Ayrıntılar: docs/FEATURES.md.

Clean-room: yalnızca herkese açık işlevsel tanımlardan, kod kopyalamadan geliştirildi.

## Lisans

Apache-2.0 — [LICENSE](LICENSE)

## Kaynak kodu / Belgeler

- Kaynak kodu: https://github.com/chiuta/taraba
- Belgeler: [docs/SPEC.md](docs/SPEC.md), [docs/FEATURES.md](docs/FEATURES.md), [docs/OVERVIEW.md](docs/OVERVIEW.md)
