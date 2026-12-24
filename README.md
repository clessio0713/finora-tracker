# Scadenze 2.0

Tiene insieme abbonamenti, rate, bollette, pagamenti singoli ed entrate. Funziona su Android, Windows, Linux e macOS, in italiano e in inglese, senza account e senza server: i dati restano sul dispositivo.

## Installare

- **Android 7 o successivo**: apri `Scadenze.apk` e conferma. Se hai la 1.0, prima salva una copia dalla 1.0 per sicurezza, poi installa la 2.0 sopra **senza disinstallarla**: al primo avvio l'app recupera le tue voci entro una ventina di secondi. Se non succede, importa la copia. Serve Android System WebView 111 o successivo, che il Play Store aggiorna da solo.
- **Windows 10 e 11**: apri `Scadenze_2.0.0_x64-setup.exe`. L'installer non è firmato con un certificato a pagamento, quindi SmartScreen mostra un avviso: «Ulteriori informazioni», poi «Esegui comunque». Se manca WebView2 lo scarica l'installer.
- **Linux**: il `.deb` per Debian e Ubuntu, il `.rpm` per Fedora, oppure l'`.AppImage` dopo averla resa eseguibile.
- **macOS**: va compilata su un Mac, vedi sotto.

## Usare

**Panoramica** mostra il mese, i ritardi, i prossimi 30 giorni, i budget e le previsioni. «Personalizza» sceglie quali riquadri vedere e in che ordine.

**Voci** è l'elenco. Tocca una voce per vedere lo storico, registrare un pagamento, segnare una disdetta o un cambio di prezzo. «Segna come disdetto» registra la disdetta nell'app: quella vera va fatta dal fornitore.

**Calendario** ha le viste giorno, settimana, mese e anno. **Statistiche** confronta anni e periodi.

**Opzioni** contiene lettura delle email, copie di sicurezza, esportazioni (CSV, PDF, calendario ICS), aspetto, promemoria, budget e categorie.

Sul telefono i promemoria arrivano anche ad app chiusa. Sul computer solo mentre l'app è aperta: per averli sempre, esporta il calendario ICS in quello che usi già.

Salva ogni tanto una copia fuori dal dispositivo. Se disinstalli l'app o perdi il telefono, è l'unico modo per riavere i dati.

## Compilare

Serve [Rust](https://rustup.rs) 1.92 o successivo e la CLI di Tauri: `npm install -g @tauri-apps/cli@2`. I requisiti di ogni sistema sono nella [guida di Tauri](https://v2.tauri.app/start/prerequisites/).

```sh
cargo test                                   # nucleo, database, calcoli
cd crates/app && tauri build                 # pacchetti per il sistema in uso
```

Su Ubuntu servono `libwebkit2gtk-4.1-dev librsvg2-dev libxdo-dev build-essential`. Da Linux l'installer Windows si crea con `mingw-w64` e `nsis`:

```sh
rustup target add x86_64-pc-windows-gnu
cd crates/app && tauri build --target x86_64-pc-windows-gnu --bundles nsis
```

Per Android servono JDK 21, SDK 37 e NDK 28, con `ANDROID_HOME` e `NDK_HOME` impostati:

```sh
rustup target add aarch64-linux-android armv7-linux-androideabi
./crea-apk.sh                                # crea build/Scadenze.apk firmato
```

La firma usa `firma.jks` e `firma.password`, che non sono nel codice sorgente. **Conservali**: senza quella chiave un nuovo APK non può aggiornare l'app installata.

Per iOS il codice Rust e l'interfaccia sono pronti, ma servono un Mac, Xcode e un account Apple Developer: `tauri ios init`, poi `tauri ios build`. Non è mai stato provato.

## Provare l'interfaccia

```sh
cargo build -p scadenze-core --example prova
node prove/ui.cjs                            # Playwright, logica vera, senza Tauri
cargo install tauri-driver --locked && cargo build -p scadenze
dbus-run-session -- xvfb-run -a node prove/app.cjs "$PWD/target/debug/scadenze" ~/.cargo/bin/tauri-driver
```

La struttura del codice è in [docs/ARCHITETTURA.md](docs/ARCHITETTURA.md), le differenze dalla 1.0 in [MODIFICHE.md](MODIFICHE.md).
