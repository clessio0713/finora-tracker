# Modifiche

## 2.0.0

Riscritta in Rust con Tauri 2 e database SQLite.

**Conservate**: abbonamenti, rate, calendario, totale e riepilogo del mese, statistiche annuali, categorie, consigli di risparmio, esportazione CSV, PDF e ICS, copia e ripristino, lettura locale delle email, italiano e inglese. I file di copia della 1.0 si importano, e su Android i dati passano da soli.

**Nuove**: entrate, spese ricorrenti e pagamenti singoli; rate con importi e date liberi e acconto; pagamenti da segnare, ritardi e storico; budget del mese e limiti per categoria; storico dei prezzi e aumenti; prove gratuite; rinnovi riconosciuti dalle email; viste giorno, settimana e anno; notifiche; previsioni e confronto fra periodi; copie automatiche e copie protette da password; categorie personali; tema e colore a scelta; riquadri personalizzabili.

**Cambiate**:

- Il PDF lo crea Rust e si salva come file, mentre la 1.0 usava la finestra di stampa. Così è uguale su ogni sistema.
- Il CSV ha più colonne: entrate, pagamenti e storico non entravano nel formato vecchio.
- Le voci della 1.0 diventano ad addebito automatico, perché la 1.0 considerava pagato tutto ciò che era passato.
- La versione web (PWA) non fa parte della 2.0: la logica ora è un programma, non una pagina. Quella della 1.0 continua a funzionare per conto suo.
