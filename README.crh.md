# TARABA

[English](README.md) · [Română](README.ro.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · **Qırımtatarca** · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русинськый](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Öz serverde barındırılğan ilâve platforması: açıq kodlı ilâvelerni birkaç basuv bilen YunoHost'ta yaki öz serverinde ornatıñ.**

TARABA — katalogdan ilâvelerni işletken, Apache-2.0 lisenziyalı, clean-room usulında yapılğan platforma ve serverdir. İçinde web ilâvesi (PWA), komanda satırı müşterisi ve yapay zekâ ajanları içün MCP server bar.

> Bu tercime yapay zekâ tarafından yapıldı ve ana tilinde laf etkenler tarafından teşkerilmedi.

## İmkânlar

- 30 azır ilâve (Nextcloud, Vaultwarden, Jellyfin, Immich, WordPress…) ve öz Docker yaki Compose ilâveleriñiz
- Basit çeşme modeli: er bir qullanıcı içün slotlar, eñ yükleli ilâveler içün küçlendirme
- İlâvelerniñ arasında hususiy ağ, ortaq saqlav, yaratılğan sırlar ve yardımcı veri bazaları
- Saqlav müddetli planlanğan yedekler, keri yükleme, ğer bir S3 saqlavına tış kopiyalar ve avtomatik keri alınğan yañartmalar
- HTTPS bilen öz domenler, brauzerde terminal, çeşme grafikleri ve teşkerüv jurnalı
- Rollü qullanıcılar, API belgileri, eki faktörlü kimlik tasdiqı
- Docker yaki Podman üstünde, yerinde yaki YunoHost paketi olaraq çalışa

## Tez başlañız

```sh
cargo build --release
./target/release/taraba-server        # http://127.0.0.1:8080
./target/release/taraba login
./target/release/taraba catalog
```

## Hal

Çalışqan prototip. Kerçek Docker bilen MariaDB'li WordPress üzerinde sınaldı. YunoHost paketi, certbot ve S3 kopiyaları älâ kerçek sistemlerde sınalmadı. Tafsilât: docs/FEATURES.md.

Clean-room: yalñız açıq vazife tasvirlerinden, kod kopiyalamadan yapıldı.

## Lisenziya

Apache-2.0 — [LICENSE](LICENSE)

## Menba kodu / Vesiqalar

- Menba kodu: https://github.com/chiuta/taraba
- Vesiqalar: [docs/SPEC.md](docs/SPEC.md), [docs/FEATURES.md](docs/FEATURES.md), [docs/OVERVIEW.md](docs/OVERVIEW.md)
