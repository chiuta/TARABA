# Inventar de funcționalități pentru comparație și implementare clean-room

Surse (publice, 12 Dec 2026): pagina appbox.co (catalog, FAQ, planuri); README-ul și arborele repo-ului appbox-co/appbox (MIT); documentația/pagini publice Cloudron, Coolify, CapRover, CasaOS, Umbrel, Runtipi, Cosmos Cloud, YunoHost (cunoscut). Doar funcționalități — niciun cod copiat.
Stare TARABA: ✅ făcut · 🟡 parțial · ⬜ de făcut · ➖ în afara scopului.
Prioritate: P1 = necesar pentru paritate cu appbox · P2 = valoare mare, din proiecte similare · P3 = ulterior.

## A. appbox.co (țintă principală)
| # | Funcționalitate | TARABA | Prio |
|---|---|---|---|
| A1 | Catalog 60+ aplicații, instalare cu un clic, „App Store" integrat | ✅ 25 de manifeste cu imagini verificate în registre (`tools/verify_images.py`); porturile/volumele nu au fost rulate | P1 |
| A2 | Panou (Control Center): start/stop/repornire, jurnale | ✅ | P1 |
| A3 | Comutare versiune a aplicației (version switcher) | ✅ `POST /instances/{id}/version`, doar versiuni din manifest, rollback la eșec | P1 |
| A4 | Butoane personalizate per aplicație (acțiuni definite de pachet) | ✅ `[[actions]]` în manifest (argv fix, fără shell, serviciu opțional, 120 s); clientul nu poate schimba comanda; testat cu mock. Niciun manifest din catalog nu are încă acțiuni (nu le-am putut verifica pe containere reale) | P2 |
| A5 | Sloturi de aplicații per plan; costul diferă pe aplicație/variantă (ex. Immich standard 1 slot, cu ML 2) | ✅ variante cu cost propriu în sloturi (`[[variants]]`) | P1 |
| A6 | Per-App Boost (+10% resurse/slot) | ✅ | P1 |
| A7 | „App Freeze" (suspendarea unei aplicații fără ștergere) | ✅ oprește containerele, eliberează sloturile; pornire/repornire/boost/versiune/actualizare/restaurare refuzate cât e înghețată; dezghețarea cere sloturi libere. Verificat cu Docker real | P2 |
| A8 | Categorii excluse pe anumite planuri | ⬜ | P3 |
| A9 | Subdomenii gestionate + domenii proprii (înregistrare A), SSL automat | 🟡 domenii proprii cu verificare DNS ✅; nginx cu redirect HTTPS + emitere `certbot` scrise, **neîncercate** cu un DNS/CA real | P1 |
| A10 | SSH pe containere OS; consolă web; root complet pe VPS | 🟡 terminal interactiv în browser (WebSocket + pty prin `script`, autentificare în primul mesaj, max 10 sesiuni, inactivitate 15 min, refuzat pentru tokeni doar-citire) ✅ testat cu un shell simulat; `docker exec -it` sub pty verificat cu Docker real; fără redimensionare; SSH ⬜ | P2 |
| A11 | VPS KVM Linux (Ubuntu, Debian, Arch, Fedora, Rocky, Alma) și Windows 11 | ➖ (posibil prin libvirt, mult mai târziu) | P3 |
| A12 | Desktop la distanță / aplicații GUI în browser (ex. Firefox) | ⬜ | P3 |
| A13 | Sistem de fișiere partajat între aplicații (`/storage`) | ✅ `/storage` comun tuturor aplicațiilor unui utilizator | P1 |
| A14 | Rețea privată locală între aplicații | ✅ rețea Docker privată per utilizator, acces după alias (`http://app:port`) | P1 |
| A15 | VPN (WireGuard, OpenVPN) ca aplicație; conturi VPN multiple | ⬜ (manifeste + rețea) | P2 |
| A16 | Acces fișiere: FTP over TLS, HTTPS, sync (Syncthing, Resilio), SFTP, WebDAV | 🟡 HTTPS manager de fișiere; restul prin aplicații din catalog | P2 |
| A17 | Autentificare în doi pași în panou | ✅ | P1 |
| A18 | Migrare la plan superior păstrând toate datele | ✅ sloturi per utilizator (`POST /api/admin/users/{id}/slots`); instanțele și datele nu se ating; nu se poate coborî sub consumul curent | P2 |
| A19 | Tichete de suport | ➖ | P3 |
| A20 | Plăți/facturare (card, PayPal, cripto), reducere, rambursare | ➖ intenționat | — |
| A21 | Idempotency-key pe mutații (start/stop/restart/schimbare versiune) | ✅ antet `Idempotency-Key` pe POST (răspunsul se reia, acțiunea nu se repetă) | P1 |
| A22 | Împachetare aplicații comunitare: șablon, test instalare/upgrade/repornire, registry propriu, trimitere spre revizuire | 🟡 validare strictă la parsare + test pe tot catalogul + verificare imagini; șablon/registry/revizuire ⬜ | P2 |
| A23 | Documentație multilingvă (EN/PT), blog, politici | ➖ (docs RO/EN în repo) | P3 |
| A24 | Asistent AI conectat la aplicații/chat (OpenClaw) | ⬜ opțional | P3 |
| A25 | Backup/restaurare per aplicație | ✅ backup, restaurare sigură (swap, datele vechi păstrate), programare (la N ore) + retenție ultimele N; backup-urile bazelor de date sunt doar „crash-consistent" (tar al directorului viu) | P1 |
| A26 | Aplicație mobilă | 🟡 PWA; (appbox nu are o aplicație proprie în sursele consultate) | P1 |

## B. Catalogul appbox (nume de aplicații terțe — de transformat în manifeste)
Implementate acum (25): Nextcloud, Jellyfin, Vaultwarden, Syncthing, File Browser, SFTPGo, Navidrome, Audiobookshelf, Calibre-Web, The Lounge, Uptime Kuma, Gogs, Gitea, Jupyter, Firefox, ONLYOFFICE Docs, OpenProject, GitLab CE, PufferPanel, FreshRSS, IT-Tools, Excalidraw, Mealie, linkding, Actual Budget.
**Excluse intenționat:** aplicațiile proprietare din lista appbox (Plex, Emby, Resilio Sync, Tautulli, CortenDesk, Silo) — nu se potrivesc cu filosofia trade-free; se pot adăuga ca aplicații proprii.
**Blocate de C21 (au nevoie de baze de date/Redis):** Immich (în catalog, neîncercat), ~~WordPress~~, Rocket.Chat, ~~Mattermost~~, Chatwoot, Plane, Twenty, ERPNext, Docmost, Discourse, Mautic, n8n (licență non-OSI), Jitsi (mai multe containere), WireGuard/OpenVPN (capabilități de rețea + porturi UDP).

- Fișiere/sync: Nextcloud ✅, Syncthing, Resilio Sync, SFTPGo, File Browser, File Browser Quantum, Kodbox, Rclone, FileZilla, Garage (S3).
- Media: Jellyfin ✅, Plex, Emby, Navidrome, Madsonic, Audiobookshelf, Tautulli, AzuraCast, Immich ✅, Calibre, Silo, Icecast.
- Securitate/VPN: Vaultwarden ✅, WireGuard, OpenVPN, CortenDesk.
- Comunicare: Rocket.Chat, Mattermost, Chatwoot, Jitsi, The Lounge, ZNC, TeamSpeak 3, Matterbridge, Rallly, Chatto.
- Productivitate/proiecte: ERPNext, AFFiNE, Plane, OpenProject, Cal.diy, Twenty, Mautic, OnlyOffice, Docmost, GitLab, Gogs.
- Dezvoltare/automatizare: n8n, Jupyter, Hugo, Nginx+PHP 8.3, LAMP, EmDash.
- CMS/comunitate: WordPress, Discourse, Uptime Kuma, SeAT.
- Baze de date/altele: MariaDB, Serposcope, PufferPanel (servere de jocuri), Firefox în browser.
- Sisteme: Ubuntu, Debian, Fedora, AlmaLinux, Rocky, Arch (containere), Windows 11 (VPS).

## C. Funcționalități ale proiectelor similare, absente la appbox (valoroase pentru YunoHost/local)
| # | Funcționalitate | Sursă | TARABA | Prio |
|---|---|---|---|---|
| C1 | Backup per aplicație + backup de platformă (utilizatori, domenii), cu legături între ele; restaurare individuală; migrare completă pe alt server | 🟡 backup per aplicație + de platformă (`VACUUM INTO`) ✅; restaurare de platformă și migrare ⬜ | 🟡 | P1 |
| C2 | Destinații backup externe (S3 etc.) | 🟡 copie automată (manuală și programată) către orice depozit compatibil S3, semnată SigV4 prin `curl`, credențiale doar pe stdin; testat cu un server HTTP local, **neîncercat cu AWS/MinIO/Backblaze reale**; fără ștergere/retenție la distanță, fără restaurare din depozit, secretul stă în clar în baza de date; SFTP ⬜ | P2 |
| C3 | Actualizări automate ale aplicațiilor, cu backup înainte de actualizare | Cloudron | ✅ manual + automat zilnic: pull, comparare id imagine, backup, recreare, verificare 10 s, **revenire automată** (date + imagine veche). Testat cu MockBackend; **neîncercat cu Docker real** | P1 |
| C4 | Directoare/SSO central (LDAP), un singur cont pentru toate aplicațiile | Cloudron, YunoHost | ⬜ | P2 |
| C5 | Bază de date gestionată central per aplicație, credențiale păstrate la upgrade | Cloudron | ⬜ | P2 |
| C6 | Server de e-mail integrat (conturi, alias-uri, liste, anti-spam, webmail) | Cloudron | ⬜ | P3 |
| C7 | Multi-domeniu; jurnal de audit; firewall integrat | Cloudron | 🟡 multi-domeniu ✅, jurnal de audit ✅ (orice cerere care modifică ceva: utilizator, metodă, cale, status; fără corpuri; ultimele 5000); firewall ⬜ | P2 |
| C8 | Deploy din Git (GitHub/GitLab/Gitea), pachete de build (Dockerfile, Compose, static, Nixpacks), webhook-uri | Coolify, CapRover | ⬜ | P2 |
| C9 | Importă proiecte Docker Compose existente; instalare aplicație personalizată; surse externe de aplicații (repo-uri Git ca „store") | ✅ import Compose (refuză privileged, cap_add, bind mounts, build etc.) ✅; aplicații proprii ✅; surse Git (`/api/sources`, doar https) scrise dar **neîncercate** | P1 |
| C10 | Limite RAM/CPU per aplicație din UI | CasaOS | ✅ (prin boost) | P1 |
| C11 | Notificări (e-mail, Discord, Telegram) la evenimente de server/deploy | Coolify | 🟡 webhook JSON (https, fără adrese private/loopback/link-local, DNS verificat) la backup eșuat / actualizare / revenire; formate Discord, Slack și Telegram ✅ (verificat doar formatul mesajului, nu livrarea către serviciile reale), buton de test; e-mail ⬜ | P2 |
| C12 | Tokeni API (+ CLI + MCP) | 🟡 tokeni API cu nume, scope `read`/`full`, expirare, revocare, max 20, stocați doar ca hash, nu pot crea alți tokeni ✅; sesiuni cu expirare 30 zile + logout ✅; CLI `taraba` (login, catalog, list, install, start/stop/restart/delete, logs, backup/restore, update, exec, schedule, tokeni) ✅ încercat cu un server real și un `docker` simulat; server MCP (`taraba mcp`, stdio; fără ștergere/restaurare; `exec` doar cu `TARABA_MCP_ALLOW_EXEC=1`) ✅ verificat manual cu mesaje JSON-RPC, **neîncercat cu un client MCP real** | P2 |
| C13 | Cluster / mai multe servere, Docker Swarm | CapRover, Coolify | ⬜ | P3 |
| C14 | HTTPS automat Let's Encrypt, redirect HTTP→HTTPS; șablon nginx editabil per aplicație | 🟡 vezi A9; șablon nginx editabil per aplicație ⬜ | ⬜ | P1 |
| C15 | Monitorizare resurse (CPU/RAM/disc per aplicație), grafice | CapRover (NetData), Cloudron | ✅ valori live din `docker stats` (format verificat pe Docker real), disc, istoric 24 h la 5 minute cu grafic CPU în interfață (RAM se stochează, nu e desenată) | P2 |
| C16 | Acces de la distanță fără port-forwarding; aplicație mobilă de acces | Umbrel, CasaOS | 🟡 PWA | P2 |
| C17 | Aplicații „externe" (linkuri către servicii din afara serverului) | CasaOS | ✅ `/api/external`, doar http(s) fără credențiale, max 50 | P3 |
| C18 | Echipe/proiecte/medii (mai mulți utilizatori, permisiuni pe resurse) | Coolify | 🟡 utilizatori create de administrator, roluri `member` / `viewer` (doar citire; fără secrete și terminal) / `admin`, ștergere utilizator ✅; echipe, proiecte, medii, partajare între utilizatori ⬜ | P2 |
| C19 | Pachete YunoHost: instalare, upgrade, backup/restaurare, SSO/LDAP, permisiuni | YunoHost | 🟡 netestat | P1 |
| C21 | Secrete generate la instalare și dependențe între aplicații | Cloudron | ✅ `generate`, `[[services]]`, `${secret:}`/`${host:}`; verificat real cu WordPress + MariaDB | P1 |
| C20 | Fără blocare (lock-in): aplicațiile rămân funcționale dacă scoți platforma | CapRover | ✅ (containere + bind mounts) | P1 |

## D. Ordine propusă de implementare
1. **P1 rapid:** A21 (idempotency), A13+A14 (rețea privată + stocare partajată), A25/C1 (restaurare + backup platformă), C14/A9 (ACME + domenii proprii), A3 (versiuni), A5 (variante), C9 (compose/aplicații proprii + surse externe), 20+ manifeste din B.
2. **P2:** consolă web/SSH (A10), actualizări automate (C3), destinații backup externe (C2), tokeni API + CLI + MCP (C12), notificări (C11), monitorizare (C15), roluri/SSO (C4/C18), validator de pachete (A22), VPN (A15), A7.
3. **P3:** e-mail, cluster, VPS/libvirt, asistent AI.
