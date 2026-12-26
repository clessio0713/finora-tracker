# Stato di Finora Tracker 1.0.2 (24 dicembre 2026)

## Cosa è stato compilato e provato

| Sistema | Compilato qui | Provato |
|---|---|---|
| Linux x86_64 | `.deb`, `.rpm`, AppImage | app vera, 8 controlli su 8 con `.deb` e AppImage; l'`.rpm` mai installato |
| Windows x86_64 | installer, creato da Linux | installer e 32 test del nucleo con Wine; **finestra dell'app mai vista su Windows** |
| Android arm64, armv7 | APK firmato | app vera su emulatore Android 14 con `prove/android.cjs`: avvio, modulo, permesso, pagine in una schermata, salvataggio e rilettura di una copia, riapertura, notifica con l'app in secondo piano; usata anche su un telefono 720×1600 |
| macOS | su GitHub Actions | mai aperto |
| iOS | no | no |

## Prove

- **Nucleo**: 33 test (32 su Windows, dove quello sul cambio d'ora non si applica). Coprono date e fine mese, rate, pagamenti, prezzi, importi, database, migrazioni, WAL e vincoli, importazione da Scadenze 1 e 2, cifratura, email, avvisi, errori strutturati.
- **Interfaccia**: 20 scenari in Chromium con il nucleo vero, da 320 a 1280 px, nei due temi e nelle due lingue. Uno misura il contrasto di 2.944 testi, anche con un colore principale scelto male: tutti rispettano WCAG AA.
- **Telefono**: 296 controlli su quattro combinazioni di misura e lingua: ogni pagina e finestra sta in una schermata.
- **Dipendenze**: nessuna vulnerabilità nota su 475 pacchetti (RustSec). `chrono` e tre librerie usate su Linux per gli avvisi non hanno più manutentori.

## Limiti

- **Android.** La notifica è stata provata spostando avanti l'orologio dell'emulatore. Sui telefoni che limitano le app in background può arrivare tardi o non arrivare.
- Il database sul dispositivo non è cifrato (vedi SQLCipher in [ARCHITETTURA.md](ARCHITETTURA.md)); lo sono le copie protette da password.
- Sul computer gli avvisi escono solo ad app aperta.
- L'installer Windows non è firmato e scarica WebView2 se manca.
- Le email sono state provate su testi scritti apposta, non su ricevute vere.
