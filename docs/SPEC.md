# TARABA — specificație clean-room

## Regulile clean-room (obligatorii)
1. Sursa de informare: **doar descrieri publice de funcționalitate** (pagini de marketing, documentație, recenzii). Nu se copiază cod, text, logo, grafică, nume de planuri sau structura exactă a interfeței.
2. Repo-ul public al site-ului appbox (github.com/appbox-co/appbox) este sub licență MIT (verificat 12 Dec 2026) și conține doar site-ul, documentația și panoul de control în lucru. L-am folosit **doar ca sursă de funcționalități** (docs/FEATURES.md); nu s-a copiat cod, text sau structură. Atribuirea MIT ar fi necesară doar dacă s-ar reutiliza cod.
3. Numele „TARABA", logo-ul (icons/icon.svg), textele UI și modelul de sloturi/boost sunt proprii. Valorile (+10%/pas, 0–10 pași) sunt alese de noi.
4. Aplicațiile din catalog sunt proiecte terțe open-source, rulate din imaginile lor oficiale; fiecare manifest își declară licența și link-ul upstream. Nu redistribuim cod terț.
5. Licență: Apache-2.0.

## Matricea de funcționalități
| Funcționalitate (descriere publică) | Stare în TARABA 0.1 |
|---|---|
| Catalog de aplicații cu instalare cu un clic | **Făcut** — manifeste TOML (`catalog/`), 4 exemple; API + UI |
| Control Center / panou web | **Făcut** — PWA (`web/`) |
| Sloturi de aplicații pe plan | **Făcut** — `slots_per_user`, contabilizare, refuz la depășire |
| Boost per aplicație (CPU/RAM) | **Făcut** — 0–10 pași, +10%/pas, 1 slot/pas, redeploy fără pierdere de date |
| 2FA | **Făcut** — TOTP RFC 6238 (testat pe vectorul RFC) |
| Domenii/subdomenii gestionate | **Parțial** — `<app>.<utilizator>.<domeniu>` + generator nginx (`/api/proxy/nginx`); domenii personalizate: de făcut |
| Manager de fișiere | **Parțial** — listare, descărcare, încărcare, protecție anti-traversare; ștergere/mutare/arhivare: de făcut |
| Backup/restaurare | **Parțial** — backup tar.gz pe instanță; restaurare + programare: de făcut |
| Jurnale aplicații | **Făcut** (ultimele 200 de linii) |
| Aplicație mobilă | **Parțial** — PWA instalabilă; APK/IPA (TWA/Capacitor) via CI: de făcut |
| Backend YunoHost | **Scris, netestat** (nu există YunoHost în mediul de dezvoltare) |
| Backend Docker/Podman | **Făcut** (argumente fără shell, port legat doar pe 127.0.0.1); testat doar prin argumente, nu cu un daemon real |
| Consolă web / SSH în container | De făcut (`docker exec` prin WebSocket) |
| VPS-uri KVM / VM Windows | Neabordat (în afara scopului unui host cu YunoHost; posibil prin libvirt) |
| Rețea privată între aplicații + sistem de fișiere partajat | De făcut (rețea docker per utilizator + volum comun) |
| Plăți/planuri comerciale | Neabordat intenționat (instalare personală / asociație) |
| Asistent AI integrat | Neabordat |

## Arhitectură
- `taraba-core`: manifeste, validare id-uri, sloturi/boost, `safe_join`.
- `taraba-server`: axum + SQLite; `Backend` (trait) cu `DockerBackend`, `YunoHostBackend`, `MockBackend`.
- Sesiuni: token aleator, doar hash SHA-256 în baza de date; parole argon2id.
- Date: `$TARABA_DATA/instances/<app>-<user>/volN` (bind mounts), `backups/`.

## Securitate — ce lipsește încă
Limitare a încercărilor de login, expirare sesiuni, rotație token, audit, cote pe disc, TLS intern (se bazează pe nginx/YunoHost). Se recomandă ca instanța să nu fie expusă public înainte de acestea.

## Variabile de mediu
`TARABA_DATA`, `TARABA_CATALOG` (mai multe directoare separate prin `:`), `TARABA_WEB`, `TARABA_LISTEN` (implicit 127.0.0.1:8480), `TARABA_DOMAIN`, `TARABA_BACKEND` (docker|podman|yunohost), `TARABA_SLOTS`, `TARABA_OPEN_REG`,
`TARABA_PUBLIC_IP` (IP-ul public; domeniile proprii trebuie să indice spre el), `TARABA_ACME_EMAIL` (activează emiterea de certificate Let's Encrypt prin `certbot`), `TARABA_TLS_CERT` / `TARABA_TLS_KEY` (certificat pentru `<app>.<utilizator>.<domeniu>`, de ex. wildcard).

## Securitatea comenzilor
Nimic nu trece printr-un shell. Imaginea, variabilele de mediu, volumele, versiunile, numele de domenii și URL-urile surselor Git sunt validate strict (de exemplu o imagine care începe cu `-` este respinsă, iar comanda `docker run` primește `--` înaintea imaginii). Aplicațiile din surse Git externe rulează imagini alese de autorul sursei: adaugă doar surse în care ai încredere.
