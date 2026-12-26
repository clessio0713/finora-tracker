# L'APK di riferimento

`Scadenze.apk` contiene una pagina web (`assets/index.html`) e una piccola attività Java che la mostra. È servito per capire schermate e flussi: qui non c'è codice copiato da lì.

## Corrispondenze

| Riferimento | Finora Tracker |
|---|---|
| `sub`, abbonamento fino a disdetta | `Kind::Subscription` |
| `inst`, numero finito di rate | `Kind::Instalment`, anche con importi e date diversi |
| `id` | UUID versione 4; gli identificativi delle copie importate restano com'erano |
| `name`, massimo 60 caratteri | uguale |
| `amount` in centesimi | `i64` in centesimi, dentro `prices`: ogni prezzo vale da una data |
| `every` 1–60, `unit` settimana o mese | 1–365, anche in giorni |
| `count` 2–600 | uguale |
| `cat` | `category`, più le categorie create dall'utente |
| `url`, pagina di disdetta | `cancel_url`; `url` è il sito ufficiale |
| `low`, «Lo uso poco» | `low_use` |
| `end`, data di disdetta | uguale: le scadenze da quel giorno in poi non esistono |

Il modello è più largo di quello di riferimento perché comprende le funzioni chieste per Scadenze 2: entrate, spese ricorrenti, pagamenti singoli, storico dei prezzi e dei pagamenti, budget.

## Assunzioni

- **Pagato.** Il riferimento considera pagato tutto ciò che è passato. Le voci importate diventano quindi ad addebito automatico.
- **Scadenza di oggi.** Conta come ancora da pagare.
- **Fine mese.** Ogni scadenza si calcola dalla prima: 31 gennaio, 28 febbraio, 31 marzo. Su 300 voci generate a caso le date coincidono con quelle del riferimento (`stesse_scadenze_della_versione_1`).
- **Email.** Le regole di lettura sono state riscritte; possono proporre dati sbagliati, quindi niente si salva senza conferma.
