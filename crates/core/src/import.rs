use crate::{db::Db, model::{Category, Flow, Item, Kind, Price}, security, settings::{self, Settings}, Error, Result};
use serde::Deserialize;
use serde_json::Value;
use std::collections::HashSet;

/// Contenuto di una copia, già validato.
#[derive(Debug)]
pub struct Backup {
    pub settings: Settings,
    pub categories: Vec<Category>,
    pub items: Vec<Item>,
}

/// Voce della versione 1 (`Scadenze.apk` 1.0): `localStorage` o copia JSON.
#[derive(Deserialize)]
struct OldItem {
    id: String,
    r#type: String,
    name: String,
    amount: i64,
    every: u32,
    unit: crate::dates::Unit,
    start: chrono::NaiveDate,
    count: Option<u32>,
    #[serde(default)]
    cat: String,
    #[serde(default)]
    url: String,
    #[serde(default)]
    low: bool,
    #[serde(default)]
    end: Option<chrono::NaiveDate>,
    #[serde(default)]
    sample: bool,
}
impl OldItem {
    fn convert(self) -> Result<Item> {
        let cat = if settings::BUILTIN[..12].iter().any(|b| b.0 == self.cat) { self.cat } else { "other".into() };
        Item {
            id: self.id,
            name: self.name,
            kind: match &*self.r#type { "sub" => Kind::Subscription, "inst" => Kind::Instalment, _ => return Err(Error::BadFile) },
            flow: Flow::Out,
            category: cat,
            every: self.every,
            unit: self.unit,
            start: self.start,
            count: self.count,
            end: self.end,
            trial_end: None,
            prices: vec![Price { from: self.start, amount: self.amount }],
            plan: vec![],
            // La versione 1 considerava pagata ogni scadenza passata.
            autopay: true,
            settled_until: None,
            url: String::new(),
            cancel_url: self.url,
            low_use: self.low,
            remind: None,
            note: String::new(),
            icon: String::new(),
            sample: self.sample,
            payments: vec![],
        }.validated()
    }
}

fn field<T: serde::de::DeserializeOwned>(v: &Value, k: &str) -> Result<T> {
    serde_json::from_value(v.get(k).cloned().unwrap_or(Value::Null)).map_err(|_| Error::BadFile)
}

/// Legge una copia di Finora, di Scadenze 2 o di Scadenze 1. Un solo dato non valido annulla tutto.
pub fn parse(bytes: &[u8], password: Option<&str>) -> Result<Backup> {
    let plain = if security::is_encrypted(bytes) { security::decrypt(bytes, password.ok_or(Error::BadPassword)?)? } else { bytes.to_vec() };
    let v: Value = serde_json::from_slice(&plain).map_err(|_| Error::BadFile)?;
    let b = if ["finora", "scadenze"].iter().any(|n| v["app"] == *n) {
        if v["version"].as_u64().is_none_or(|n| n > 2) {
            return Err(Error::TooNew);
        }
        let mut settings = field::<Settings>(&v, "settings")?.validated()?;
        // Il giallo era il colore di serie di Scadenze, non una scelta.
        if settings.accent == "#ffd23f" { settings.accent = Settings::default().accent; }
        Backup {
            settings,
            categories: field::<Vec<Category>>(&v, "categories")?.into_iter().map(Category::validated).collect::<Result<_>>()?,
            items: field::<Vec<Item>>(&v, "items")?.into_iter().map(Item::validated).collect::<Result<_>>()?,
        }
    } else {
        let mut s = Settings::default();
        if v["lang"] == "en" { s.lang = "en".into(); }
        if let Some(c) = v["cur"].as_str().filter(|c| settings::CURRENCIES.contains(c)) { s.currency = c.into(); }
        if let Some(d) = v["before"].as_u64().filter(|d| *d <= 30) { s.remind = if d == 0 { vec![0] } else { vec![d as u16, 0] }; }
        Backup { settings: s, categories: settings::builtin_categories(), items: field::<Vec<OldItem>>(&v, "items")?.into_iter().map(OldItem::convert).collect::<Result<_>>()? }
    };
    b.check()
}

impl Backup {
    fn check(mut self) -> Result<Backup> {
        let unique = |n: usize, ids: HashSet<&str>| ids.len() == n;
        if !unique(self.items.len(), self.items.iter().map(|i| &*i.id).collect()) || !unique(self.categories.len(), self.categories.iter().map(|c| &*c.id).collect()) {
            return Err(Error::BadFile);
        }
        self.categories.iter_mut().for_each(settings::refresh_color);
        // Le categorie di serie ci sono sempre, con il loro verso.
        for b in settings::builtin_categories() {
            match self.categories.iter().find(|c| c.id == b.id) {
                Some(c) if c.flow != b.flow => return Err(Error::BadFile),
                Some(_) => {}
                None => self.categories.push(b),
            }
        }
        let ok = self.items.iter().all(|i| self.categories.iter().any(|c| c.id == i.category && c.flow == i.flow));
        ok.then_some(self).ok_or(Error::BadFile)
    }
    /// Sostituisce i dati, oppure aggiunge solo le voci che mancano. Prima fa sempre una copia.
    pub fn apply(&self, db: &mut Db, merge: bool) -> Result<usize> {
        db.backup("prima-del-ripristino")?;
        if !merge {
            db.replace(&self.settings, &self.categories, &self.items)?;
            return Ok(self.items.len());
        }
        let have: HashSet<String> = db.items()?.into_iter().map(|i| i.id).collect();
        let cats: HashSet<String> = db.categories()?.into_iter().map(|c| c.id).collect();
        let new: Vec<Item> = self.items.iter().filter(|i| !have.contains(&i.id)).cloned().collect();
        for c in self.categories.iter().filter(|c| !cats.contains(&c.id)) {
            db.save_category(c)?;
        }
        db.put_all(&new)?;
        Ok(new.len())
    }
}
