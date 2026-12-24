# Relazione finale, versione 2.0.0 (24 dicembre 2026)

## Architettura

**Prima.** Una pagina HTML con grafica, calcoli e testi, dati in `localStorage`, un'attività Java che la mostrava su Android. Solo Android e browser.

**Adesso.** Un nucleo Rust senza interfaccia (`crates/core`) con database SQLite e migrazioni, un guscio Tauri 2 (`crates/app`) e un'interfaccia HTML/CSS/JavaScript che disegna e basta (`ui`). I dettagli sono in [ARCHITETTURA.md](ARCHITETTURA.md).

## Funzionalità

Tutte quelle della 1.0 sono conservate; quelle nuove e le quattro differenze volute sono in [MODIFICHE.md](../MODIFICHE.md).

## File

Eliminati: `app/` e `android/` della 1.0, che restano nel primo commit. Riscritti: `README.md`, `crea-apk.sh`, `.gitignore`. Creati: tutto `crates/`, `ui/`, `prove/`, `docs/`, `MODIFICHE.md`, `.github/workflows/scadenze.yml`.

## Test

| Prova | Dove | Esito |
|---|---|---|
| Nucleo: 27 test (date, rate, pagamenti, prezzi, database, migrazioni, importazione, cifratura, email, avvisi) | Linux | 27 su 27 |
| Gli stessi 27 | compilati per Windows, eseguiti con Wine | 27 su 27 |
| Gli stessi 27 | Android 14, emulatore x86_64 | 27 su 27 |
| Interfaccia: 19 scenari, anche a 320, 390, 820 e 1280 px, chiaro/scuro, italiano/inglese | Chromium con il nucleo vero | 19 su 19, tre giri di fila |
| App vera: 7 controlli (avvio, salvataggio, finestra di sistema, riapertura, avviso, rete bloccata, permessi del database) | `.deb` installato e AppImage | 7 su 7 su entrambi |
| Installer Windows: file, collegamenti, voce di disinstallazione | Wine | superato |
| Confronto con la 1.0 su 300 voci casuali: stesse scadenze, stesse rate pagate | Linux | identico |
| Vulnerabilità note nelle 475 dipendenze (RustSec) | | nessuna |
| Prestazioni: 1000 voci e 60.000 pagamenti | Linux | da 50 a 103 ms per schermata |

I test hanno trovato, e sono stati corretti: chiusura all'avvio su Android quando il telefono è molto lento, avvisi in ritardo con i giorni sbagliati, versione errata nell'APK, icona tagliata, ordinamento «per costo» con lo stipendio in cima, calendario troppo largo a 320 px, una vulnerabilità media nell'SQLite incluso.

## Piattaforme

| Sistema | Compilato | Provato |
|---|---|---|
| Linux x86_64 | `.deb`, `.rpm`, AppImage | sì, tranne l'`.rpm`, mai installato |
| Windows x86_64 | installer | nucleo e installer con Wine; **la finestra dell'app mai vista su Windows vero** |
| Android arm64 e armv7 | APK firmato | in parte, su emulatore Android 14: installazione sopra la 1.0, avvio, codice Rust, creazione del database. **Schermate mai viste** |
| macOS | no, serve un Mac | no; la compilazione automatica è pronta in `.github/workflows` |
| iOS | no, servono Mac e account Apple | no |

## Problemi e limiti presenti

- **Android.** Senza accelerazione hardware il motore delle pagine di Android va in crash nell'emulatore, e lo fa nello stesso punto anche con la 1.0. Restano quindi da provare su un telefono: schermate, recupero dei dati della 1.0, notifiche e finestre dei file.
- Il database sul dispositivo non è cifrato; lo sono le copie protette da password.
- Sul computer gli avvisi compaiono solo ad app aperta. Su Android possono arrivare con qualche minuto di ritardo, perché l'app non chiede il permesso per gli allarmi esatti.
- L'installer Windows non è firmato e scarica WebView2 se manca.
- La lettura delle email usa regole e può sbagliare: mostra sempre quello che ha trovato prima di salvare. È stata provata su testi scritti apposta, non su ricevute vere.
- `chrono` e tre librerie degli avvisi su Linux risultano senza manutentori. Non hanno vulnerabilità note.
