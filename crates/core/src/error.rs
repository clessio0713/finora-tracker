use serde::Serialize;
use std::fmt;

#[derive(Debug)]
pub enum Error {
    /// Dato non valido; il testo è il nome del campo.
    Invalid(&'static str),
    NotFound,
    BadFile,
    BadPassword,
    /// Il database è stato scritto da una versione più recente.
    TooNew,
    Db(rusqlite::Error),
    Io(std::io::Error),
}

pub type Result<T> = std::result::Result<T, Error>;

/// Errore come arriva all'interfaccia: un codice stabile, il campo da correggere e una frase per l'utente.
/// I dettagli tecnici restano nel registro.
#[derive(Debug, Clone, Serialize)]
pub struct Failure {
    pub code: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field: Option<&'static str>,
    pub message: &'static str,
}

impl Error {
    pub fn code(&self) -> &'static str {
        match self {
            Error::Invalid(_) => "invalid",
            Error::NotFound => "not_found",
            Error::BadFile => "bad_file",
            Error::BadPassword => "bad_password",
            Error::TooNew => "too_new",
            Error::Db(_) => "db",
            Error::Io(_) => "io",
        }
    }
    pub fn failure(&self, italian: bool) -> Failure {
        let field = if let Error::Invalid(f) = self { Some(*f) } else { None };
        let (it, en) = match (self, field.unwrap_or_default()) {
            (_, "name") => ("Scrivi un nome.", "Enter a name."),
            (_, "amount") => ("Importo non valido. Scrivilo come 12,99.", "Invalid amount. Write it like 12.99."),
            (_, "start" | "end" | "from" | "date" | "paid_on" | "payment") => ("Data non valida: serve tra il 2000 e il 2099.", "Invalid date: use 2000 to 2099."),
            (_, "count") => ("Le rate devono essere da 2 a 600.", "Instalments must be 2 to 600."),
            (_, "every") => ("La frequenza deve essere da 1 a 365.", "Frequency must be 1 to 365."),
            (_, "url") => ("Gli indirizzi devono iniziare con http:// o https://.", "Addresses must start with http:// or https://."),
            (_, "trial_end") => ("La prova deve finire entro il primo pagamento.", "The trial must end by the first payment."),
            (_, "plan") => ("Il piano ha date ripetute o importi non validi.", "The plan has repeated dates or invalid amounts."),
            (_, "remind") => ("Promemoria: al massimo 5 numeri tra 0 e 60.", "Reminders: up to 5 numbers from 0 to 60."),
            (_, "category" | "flow") => ("Scegli una categoria adatta.", "Choose a suitable category."),
            (_, "password") => ("La password deve avere almeno 8 caratteri.", "The password needs at least 8 characters."),
            (_, "period") => ("Controlla le date: il periodo non può finire prima di iniziare.", "Check the dates: a period cannot end before it starts."),
            (Error::Invalid(_), _) => ("Controlla i dati inseriti.", "Check the values you entered."),
            (Error::NotFound, _) => ("Voce non trovata.", "Entry not found."),
            (Error::BadFile, _) => ("Il file non è una copia valida. Non ho cambiato niente.", "This file is not a valid copy. Nothing was changed."),
            (Error::BadPassword, _) => ("Password sbagliata o file rovinato.", "Wrong password or damaged file."),
            (Error::TooNew, _) => ("I dati vengono da una versione più recente: aggiorna Finora Tracker.", "The data comes from a newer version: update Finora Tracker."),
            (Error::Db(_), _) => ("Errore del database. Non ho salvato.", "Database error. Not saved."),
            (Error::Io(_), _) => ("Lettura o scrittura del file non riuscita.", "Could not read or write the file."),
        };
        Failure { code: self.code(), field, message: if italian { it } else { en } }
    }
}
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Error::Invalid(v) => write!(f, "invalid: {v}"),
            Error::Db(e) => write!(f, "db: {e}"),
            Error::Io(e) => write!(f, "io: {e}"),
            _ => f.write_str(self.code()),
        }
    }
}
impl std::error::Error for Error {}
impl From<rusqlite::Error> for Error {
    fn from(e: rusqlite::Error) -> Self {
        Error::Db(e)
    }
}
impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::Io(e)
    }
}
impl From<serde_json::Error> for Error {
    fn from(e: serde_json::Error) -> Self {
        Error::Io(e.into())
    }
}
