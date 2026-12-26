# Architettura


```
ui/                 HTML, CSS e JavaScript: disegna e raccoglie i dati, non calcola
crates/app/         guscio Tauri 2: finestra, file, siti, avvisi, Android
crates/core/        tutta la logica, senza interfaccia e senza rete
  migrations/       schema SQLite, un file per versione
```

## Contratto tra interfaccia e Rust

I comandi sono elencati una volta sola, nella macro `commands!` di `crates/core/src/api.rs`, con il tipo di ogni argomento e della risposta. Da quell'elenco nascono i comandi Tauri e la porta JSON che usano le prove: non possono divergere. I cinque comandi che toccano il dispositivo (file, browser, permessi) sono in `crates/app/src/lib.rs`.

Un errore arriva all'interfaccia così, con la frase già nella lingua dell'utente:

```json
{ "code": "invalid", "field": "amount", "message": "Importo non valido. Scrivilo come 12,99." }
```

I dettagli tecnici vanno solo nel registro. Nel codice di produzione `unwrap`, `expect` e `panic!` sono vietati da Clippy; l'unica eccezione sono le espressioni regolari fisse di `email.rs`, compilate tutte da un test.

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

Non esistono importi in virgola mobile. Gli unici `f32` sono le coordinate del testo nel PDF.

«Oggi» è la data locale del dispositivo. Un avviso è salvato come ora locale e diventa un istante solo quando lo si programma: se quell'ora non esiste, per l'ora legale, vale la prima dopo; se esiste due volte, la prima. Se cambi fuso orario, gli avvisi si riallineano alla prima apertura dell'app.

Con l'addebito automatico una scadenza passata risulta pagata. Senza, resta «in ritardo» finché non la segni. Ogni voce ha uno storico dei prezzi: un aumento vale dalla sua data in poi e non tocca il passato.

## Scelte tecniche

**rusqlite invece di SQLx.** Il database è un file locale usato da un solo processo. SQLx serve con molte connessioni in parallelo e richiede un motore asincrono. Con rusqlite la connessione sta dietro un `Mutex` e i comandi girano fuori dal thread della finestra, che non si blocca mai. All'apertura si impostano `foreign_keys = ON` e `journal_mode = WAL`.

**SQLCipher, valutato e rimandato.** rusqlite lo offre con la funzione `bundled-sqlcipher`. Richiede OpenSSL compilato per ogni piattaforma e, soprattutto, un posto sicuro per la chiave: su Android il Keystore, che Tauri non espone. Una chiave scritta accanto al database non proteggerebbe niente. Per adottarlo: si salva la chiave nel Keystore, si crea un database cifrato con `sqlcipher_export` e si sostituisce il file. Solo `db.rs` cambierebbe.

**Niente Tokio nel nucleo.** Nessuna operazione aspetta la rete. Tauri lo usa al suo interno e tiene i comandi fuori dal thread della finestra.

**JavaScript senza framework né compilazione.** Cinque file caricati come sono: niente dipendenze npm nell'app.

**PDF, CSV e ICS scritti a mano.** Sono formati di testo semplici; ogni libreria avrebbe aggiunto più codice di quello che toglie.

**Tauri 2 e non 3**, che a dicembre 2026 su crates.io è ancora una versione alfa.

## Dati e sicurezza

Il database è `finora.db` nella cartella dati dell'app, leggibile solo dall'utente su Linux e macOS. Prima di ogni migrazione, ripristino o sostituzione, e una volta al giorno, viene salvata una copia in `copie/`; restano le ultime dieci. Se il file è di una versione più recente, l'app non lo tocca e lo dice.

Le copie protette usano Argon2id per ricavare la chiave dalla password e XChaCha20-Poly1305 per cifrare. **Il database sul dispositivo e le copie automatiche non sono cifrati**: li protegge il blocco del telefono o dell'account del computer.

La pagina ha una Content Security Policy che blocca ogni collegamento esterno. Su Android l'app non ha il permesso di usare Internet e la copia automatica su Google Drive è disattivata. I siti dei servizi si aprono nel browser, e solo se li tocchi.

Ogni testo dell'utente viene neutralizzato prima di finire nella pagina. Nei CSV le celle che iniziano come una formula vengono precedute da un apostrofo.

## Notifiche

`notifications` decide quali avvisi servono e quando; mostrarli tocca al sistema.

**Android.** Il permesso `POST_NOTIFICATIONS` (da Android 13) si chiede dopo aver salvato una voce, quando c'è qualcosa da ricordare, e di nuovo salvando le opzioni con gli avvisi attivi: se lì viene negato, l'opzione si spegne. Gli avvisi passano dal canale «Promemoria delle scadenze», che si può silenziare dalle impostazioni di Android. A ogni modifica si riprogrammano i prossimi 60, per due mesi al massimo; dopo un riavvio li ripristina il sistema (`RECEIVE_BOOT_COMPLETED`). Gli allarmi sono esatti (`USE_EXACT_ALARM`, da Android 13, e `SCHEDULE_EXACT_ALARM` su Android 12): quelli normali possono arrivare anche con un'ora di ritardo. Sul Play Store il primo permesso è riservato a sveglie e calendari: per pubblicarla lì va motivato o sostituito. Alcuni produttori fermano le app in background: in quel caso va tolta la limitazione della batteria. Se l'app resta chiusa più di due mesi gli avvisi finiscono.

**iOS.** Il sistema tiene al massimo 64 notifiche locali programmate per app: il limite di 60 ci sta dentro. Il permesso si chiede allo stesso modo. Mai provato.

**Computer.** Gli avvisi li mostra l'app, quindi solo mentre è aperta. Uno perso esce alla riapertura, una volta sola e con i giorni giusti.

## Design system

I colori sono variabili CSS in cima a `ui/style.css`. Il tema di serie è quello scuro.

| Uso | Scuro | Chiaro |
|---|---|---|
| Sfondo e schede | `#090D1A`, `#11182E` | `#F3F6FD`, `#FFFFFF` |
| Azioni, elementi attivi | blu `#2563EB` | blu `#2563EB` |
| Pagato, in tempo, entrate | ciano `#22D3EE` | ciano scuro `#0E7490` |
| Tipo di voce | viola `#B197FC` | viola `#6D28D9` |
| Oggi | ambra `#FBBF24` | `#92400E` |
| Scaduto | rosa `#FB7185` | `#BE123C` |

Il ciano `#06B6D4` e il viola `#8B5CF6` del marchio, usati come testo, non arrivano a 4,5:1 in tutti i casi: per i testi si usano le varianti in tabella, più chiare o più scure. Ogni stato ha anche una parola e un segno, mai solo un colore. L'utente può cambiare il colore principale: i testi si adattano per restare a 4,5:1, e `prove/ui.cjs` lo controlla su ogni schermata.

### Telefono: tutto in una schermata

Sotto i 900 px di larghezza nessuna pagina scorre. Le sezioni diventano riquadri con il dato più utile e si aprono in una finestra; titolo e pulsanti di una finestra restano sempre fermi. Il modulo di una voce ha tre facciate (dati, rate personalizzate, altre opzioni), una alla volta. Scorrono solo gli elenchi che crescono con i dati: voci, scadenze, storico, categorie.

`prove/telefono.cjs` lo controlla a 360×640, 360×738 e 412×915: niente da scorrere, niente fuori schermo, nessun menu o data troncati, nessun pulsante schiacciato, «Salva» visibile anche con la tastiera aperta.

### Icone dei servizi

`ui/servizi.js` contiene circa 1500 icone in 22 sezioni. È generato da `icona/servizi/crea.cjs`, che legge le sezioni da `sezioni.cjs`: per aggiungere un servizio si modifica quel file e si rilancia lo script. L'interfaccia riconosce il servizio dal nome («Spotify Family» è Spotify); se l'utente ne sceglie un'altra, la chiave finisce nella colonna `icon` della voce. Il colore della voce è quello del marchio, e sopra va il bianco o il blu scuro, quello che si legge a 4,5:1.
