# Stato di Finora 1.0.0 (24 dicembre 2026)

## Cosa è stato compilato e provato

| Sistema | Compilato qui | Provato |
|---|---|---|
| Linux x86_64 | `.deb`, `.rpm`, AppImage | app vera, 8 controlli su 8 con `.deb` e AppImage; l'`.rpm` mai installato |
| Windows x86_64 | installer, creato da Linux | installer e 32 test del nucleo con Wine; **finestra dell'app mai vista su Windows** |
| Android arm64, armv7 | APK firmato | in parte, su emulatore Android 14: installazione, avvio, database, canale di notifica. **Schermate mai viste** |
| macOS, iOS | no, serve un Mac | no |

## Prove

- **Nucleo**: 33 test (32 su Windows, dove quello sul cambio d'ora non si applica). Coprono date e fine mese, rate, pagamenti, prezzi, importi, database, migrazioni, WAL e vincoli, importazione da Scadenze 1 e 2, cifratura, email, avvisi, errori strutturati.
- **Interfaccia**: 20 scenari in Chromium con il nucleo vero, da 320 a 1280 px, nei due temi e nelle due lingue. Uno misura il contrasto di 2.944 testi, anche con un colore principale scelto male: tutti rispettano WCAG AA.
- **Dipendenze**: nessuna vulnerabilità nota su 475 pacchetti (RustSec). `chrono` e tre librerie usate su Linux per gli avvisi non hanno più manutentori.

## Limiti

- **Android.** Senza accelerazione hardware il motore delle pagine va in crash nell'emulatore, anche con l'APK di riferimento. Restano da provare su un telefono schermate, notifiche e finestre dei file.
- Il database sul dispositivo non è cifrato (vedi SQLCipher in [ARCHITETTURA.md](ARCHITETTURA.md)); lo sono le copie protette da password.
- Sul computer gli avvisi escono solo ad app aperta.
- L'installer Windows non è firmato e scarica WebView2 se manca.
- Le email sono state provate su testi scritti apposta, non su ricevute vere.
