# Finora

*Le tue scadenze, sempre sotto controllo.*

Abbonamenti, rate, bollette ed entrate in un solo posto, in italiano e in inglese. Niente account, niente server: i dati restano sul dispositivo.

**[Scarica Finora 1.0.2 per Android](https://github.com/clessio0713/finora-tracker/raw/main/scarica/Finora-1.0.2.apk)**: gratis, open source, senza pubblicità.

<p>
<img src="docs/immagini/panoramica.png" width="30%" alt="Panoramica: uscite del mese, ritardi, budget e previsioni">
<img src="docs/immagini/calendario.png" width="30%" alt="Calendario del mese con le scadenze">
<img src="docs/immagini/voci.png" width="30%" alt="Elenco di abbonamenti, rate e bollette">
</p>

- **Ti avvisa prima**: promemoria per ogni scadenza, anche con l'app in secondo piano.
- **Sai quanto spendi**: totale del mese, budget, previsione dei prossimi 12 mesi, aumenti di prezzo.
- **Rate sotto controllo**: quante ne mancano e quanto resta da pagare.
- **I dati restano tuoi**: su Android l'app non ha nemmeno il permesso di usare Internet.

*In English: Finora tracks subscriptions, instalments and bills. Free, open source, offline, no account. The app is available in Italian and English.*

## Installare

**[Scarica Finora 1.0.2 per Android](https://github.com/clessio0713/finora-tracker/raw/main/scarica/Finora-1.0.2.apk)** (18 MB). L'impronta del file è in [scarica/SHA256SUMS](scarica/SHA256SUMS). Per computer va compilata, vedi sotto.

- **Android 7 o successivo**: apri `Finora-1.0.2.apk`. Serve Android System WebView 111 o successivo, che il Play Store aggiorna da solo.
- **Windows 10 e 11**: apri `Finora_1.0.2_x64-setup.exe`. Non ha una firma a pagamento, quindi SmartScreen avvisa: «Ulteriori informazioni», poi «Esegui comunque».
- **Linux**: `.deb`, `.rpm` o `.AppImage`.

## Portare i dati da Scadenze

Finora prende il posto di «Scadenze». È un'app nuova, con un altro identificativo (`it.clessio.finora`): si installa accanto alla vecchia e non ne legge i dati da sola.

1. In Scadenze, salva una copia dei dati (Opzioni, «Salva copia», o l'esportazione JSON della 1.0).
2. In Finora apri Opzioni, «Ripristina da file» e scegli quella copia.
3. Controlla che ci sia tutto, poi disinstalla Scadenze.

## Compilare

Serve [Rust](https://rustup.rs) 1.92 o successivo e la CLI di Tauri: `npm install -g @tauri-apps/cli@2`. I requisiti di ogni sistema sono nella [guida di Tauri](https://v2.tauri.app/start/prerequisites/).

```sh
cargo test                         # calcoli, database, contratto con l'interfaccia
cd crates/app && tauri build       # pacchetti per il sistema in uso
```

### Android

Servono JDK 21, Android SDK 36 e 37, build-tools 36 e NDK 28. Si installano con `sdkmanager`, dai [command-line tools](https://developer.android.com/tools/sdkmanager):

```sh
export ANDROID_HOME=$HOME/Android/Sdk
sdkmanager "platforms;android-36" "platforms;android-37.0" "build-tools;36.0.0" "platform-tools" "ndk;28.2.13676358"
export NDK_HOME=$ANDROID_HOME/ndk/28.2.13676358
rustup target add aarch64-linux-android armv7-linux-androideabi
```

La chiave di firma non è nel repository, e non va messa lì. La prima volta creane una:

```sh
openssl rand -base64 24 > firma.password
keytool -genkeypair -keystore firma.jks -storepass:file firma.password -alias finora -keyalg RSA -keysize 4096 -validity 10000 -dname "CN=Finora"
./crea-apk.sh                      # crea build/Finora.apk, allineato e firmato
```

`firma.jks` e `firma.password` sono in `.gitignore`. **Conservali**: senza quella chiave un nuovo APK non può aggiornare l'app installata.

### Windows da Linux, macOS, iOS

L'installer Windows si crea anche da Linux, con `mingw-w64` e `nsis`: `tauri build --target x86_64-pc-windows-gnu --bundles nsis`.

macOS e iOS richiedono un Mac con Xcode; iOS anche un account Apple Developer (`tauri ios init`, poi `tauri ios build`). Non sono mai stati compilati.

### Icone

Il disegno è `icona/finora.svg`. Da lì nascono il PNG 1024×1024 e tutte le icone:

```sh
node icona/crea.cjs && cd crates/app && tauri icon ../../icona/icona.json
```

## Provare l'interfaccia

```sh
cargo build -p finora-core --example prova
node prove/ui.cjs                  # Playwright con la logica vera, compreso il contrasto WCAG AA
node prove/telefono.cjs            # ogni pagina e finestra in una schermata, su più misure
cargo install tauri-driver --locked && cargo build -p finora
dbus-run-session -- xvfb-run -a node prove/app.cjs "$PWD/target/debug/finora" ~/.cargo/bin/tauri-driver
```

La struttura è in [docs/ARCHITETTURA.md](docs/ARCHITETTURA.md), il rapporto con l'APK di partenza in [docs/RIFERIMENTO.md](docs/RIFERIMENTO.md), stato e limiti in [docs/STATO.md](docs/STATO.md).

## Licenza

[MIT](LICENSE): puoi usare, modificare e ridistribuire Finora, anche a pagamento, lasciando la nota di copyright.

Le icone dei servizi vengono da [Simple Icons](https://simpleicons.org) (CC0 1.0) e [Tabler Icons](https://tabler.io/icons) (MIT). Dove manca un'icona libera c'è una sigla. I marchi appartengono ai rispettivi proprietari: qui servono solo a riconoscere il servizio, e Finora non è affiliata a nessuno di loro.
