# Architettura

## Prima (1.0)

Una pagina HTML con dentro grafica, calcoli e traduzioni. I dati stavano nella memoria del browser (`localStorage`), in un solo blocco JSON senza schema. L'APK era un'attività Java che mostrava quella pagina in un WebView. Niente database, niente avvisi, niente storico: un cambio di prezzo riscriveva anche il passato.

## Adesso (2.0)

```
ui/                 HTML, CSS e JavaScript: disegna e raccoglie i dati, non calcola
crates/app/         guscio Tauri 2: finestra, file, siti, avvisi, Android
crates/core/        tutta la logica, senza interfaccia e senza rete
  migrations/       schema SQLite, un file per versione
```

L'interfaccia conosce una sola funzione, `call(comando, argomenti)`. Arriva a `api::App::call`, che valida e risponde in JSON. Il server di prova (`crates/core/examples/prova.rs`) espone la stessa funzione a un browser: le prove dell'interfaccia girano così sulla logica vera.

| Modulo richiesto | File |
|---|---|
| Core | `api`, `model`, `schedule`, `dates`, `money`, `error` |
| Database | `db` e `migrations/` |
| Abbonamenti | `subscriptions` (servizi noti, rinnovi, cambi di prezzo, consigli) |
| Rate | `instalments` |
| Calendario | `calendar` |
| Pagamenti | `payments` |
| Notifiche | `notifications` decide cosa e quando; `crates/app` le mostra |
| Statistiche | `stats` |
| Importazione/esportazione | `import`, `export`, `email` |
| Impostazioni | `settings` |
| Sicurezza | `security` |
| Interfaccia | `ui/` |

## Regole dei calcoli

Gli importi sono interi in centesimi. Una scadenza conta nel mese in cui cade, anche se viene pagata dopo. Le scadenze mensili partono sempre dalla prima data: 31 gennaio, 28 febbraio, 31 marzo.

Con l'addebito automatico una scadenza passata risulta pagata. Senza, resta «in ritardo» finché non la segni. Ogni voce ha uno storico dei prezzi: un aumento vale dalla sua data in poi e non tocca il passato.

## Scelte tecniche

**rusqlite invece di SQLx.** Il database è un file locale usato da un solo processo. SQLx serve con molte connessioni in parallelo e richiede un motore asincrono; rusqlite include SQLite nel programma e non chiede niente al sistema.

**Niente Tokio nel nucleo.** Nessuna operazione aspetta la rete. Tauri lo usa al suo interno e tiene i comandi fuori dal thread della finestra.

**JavaScript senza framework né compilazione.** Cinque file caricati come sono: niente dipendenze npm nell'app.

**PDF, CSV e ICS scritti a mano.** Sono formati di testo semplici; ogni libreria avrebbe aggiunto più codice di quello che toglie.

**Tauri 2 e non 3**, che a dicembre 2026 su crates.io è ancora una versione alfa.

## Dati e sicurezza

Il database è `scadenze.db` nella cartella dati dell'app, leggibile solo dall'utente su Linux e macOS. Prima di ogni migrazione, ripristino o sostituzione, e una volta al giorno, viene salvata una copia in `copie/`; restano le ultime dieci. Se il file è di una versione più recente, l'app non lo tocca e lo dice.

Le copie protette usano Argon2id per ricavare la chiave dalla password e XChaCha20-Poly1305 per cifrare. **Il database sul dispositivo e le copie automatiche non sono cifrati**: li protegge il blocco del telefono o dell'account del computer.

La pagina ha una Content Security Policy che blocca ogni collegamento esterno. Su Android l'app non ha il permesso di usare Internet e la copia automatica su Google Drive è disattivata. I siti dei servizi si aprono nel browser, e solo se li tocchi.

Ogni testo dell'utente viene neutralizzato prima di finire nella pagina. Nei CSV le celle che iniziano come una formula vengono precedute da un apostrofo.
