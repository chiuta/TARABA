# TARABA

Platformă și server auto-găzduite pentru instalarea aplicațiilor cu un clic (clean-room, Apache-2.0). Rulează local sau pe YunoHost; interfața web este o PWA instalabilă pe telefon.

```
cargo run -p taraba-server            # http://127.0.0.1:8480
cargo test --all
```
Primul cont creat devine administrator; apoi înregistrarea se închide (`TARABA_OPEN_REG=1` o redeschide).
Detalii, reguli clean-room și stadiul funcționalităților: [docs/SPEC.md](docs/SPEC.md) · inventar complet comparativ: [docs/FEATURES.md](docs/FEATURES.md). Pachet YunoHost: `ynh/`.

Verificare imagini din catalog: `python3 tools/verify_images.py catalog`.


## Versiunea 0.3

- Backup programat (la N ore) cu retenție și webhook la eșec; actualizări manuale/automate cu backup și revenire automată; consolă neinteractivă (argv, fără shell); import Docker Compose; secrete generate și servicii auxiliare (baze de date) cu rețea privată.
- Verificat: `cargo clippy --all-targets -- -D warnings` curat; 14 + 8 + 24 teste; test real cu Docker (WordPress + MariaDB) trecut.
- **Neverificat:** pachetul și backend-ul YunoHost, certbot/ACME, clonarea surselor Git, rollback-ul cu Docker real, manifestele altele decât WordPress (porturi/volume), Immich.

- Tokeni API (read/full, expirare, revocare), expirarea sesiunilor la 30 de zile și logout. 25 de teste de integrare.

- CLI `taraba` (crates/taraba-cli): `TARABA_URL` + `TARABA_TOKEN`, apoi `taraba list`, `taraba install vaultwarden`, `taraba help`.

- Backup extern S3-compatibil: `POST /api/admin/offsite` (admin). Copierea se face după fiecare backup.

## Terminal și MCP

- Terminal în browser: butonul „Terminal" de la fiecare instanță (WebSocket; serverul are nevoie de `script` din util-linux).
- Agenți AI: adaugă în clientul MCP `{"command":"taraba","args":["mcp"],"env":{"TARABA_URL":"https://…","TARABA_TOKEN":"<token creat din Securitate>"}}`. Un token `read` limitează agentul la citire.
- Interfața web are acum ecrane pentru tokeni API, webhook și backup extern S3 (administrator).

## Versiunea 0.5

- App Freeze, butoane definite de pachet (`[[actions]]`), monitorizare resurse cu grafic CPU 24 h, jurnal de audit, utilizatori cu roluri (`member`, `viewer`, `admin`) și sloturi per utilizator, notificări în format Discord/Slack/Telegram, linkuri externe.
- Teste: 15 + 12 unitare, 33 de integrare, plus testul real cu Docker (statistici, exec, backup/restaurare, freeze/unfreeze reale).
- Baze de date create de versiuni vechi se completează automat cu coloanele noi.
