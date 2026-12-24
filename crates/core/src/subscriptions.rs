use crate::{dates, model::{Flow, Item, Kind, Price}, money, Error, Result};
use chrono::NaiveDate;
use serde::Serialize;

/// Siti ufficiali dei servizi più comuni, proposti mentre si scrive il nome.
pub const SERVICES: &[(&str, &str, &str)] = &[
    ("Netflix", "https://www.netflix.com", "video"),
    ("Disney+", "https://www.disneyplus.com", "video"),
    ("Amazon Prime", "https://www.amazon.it/prime", "shopping"),
    ("NOW", "https://www.nowtv.it", "video"),
    ("DAZN", "https://www.dazn.com", "video"),
    ("YouTube Premium", "https://www.youtube.com/premium", "video"),
    ("Apple TV+", "https://tv.apple.com", "video"),
    ("Spotify", "https://www.spotify.com", "music"),
    ("Apple Music", "https://music.apple.com", "music"),
    ("Tidal", "https://tidal.com", "music"),
    ("Audible", "https://www.audible.it", "music"),
    ("iCloud+", "https://www.icloud.com", "cloud"),
    ("Google One", "https://one.google.com", "cloud"),
    ("Dropbox", "https://www.dropbox.com", "cloud"),
    ("Microsoft 365", "https://www.microsoft.com/microsoft-365", "software"),
    ("Adobe Creative Cloud", "https://www.adobe.com", "software"),
    ("Canva", "https://www.canva.com", "software"),
    ("Notion", "https://www.notion.so", "software"),
    ("GitHub", "https://github.com", "software"),
    ("ChatGPT", "https://chatgpt.com", "software"),
    ("Claude", "https://claude.ai", "software"),
    ("PlayStation Plus", "https://www.playstation.com", "games"),
    ("Xbox Game Pass", "https://www.xbox.com", "games"),
    ("Nintendo Switch Online", "https://www.nintendo.com", "games"),
];

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Change {
    pub item: String,
    pub name: String,
    pub from: NaiveDate,
    pub old: i64,
    pub new: i64,
}

impl Item {
    /// Nuovo prezzo dalla data indicata; un valore uguale al precedente non crea una voce inutile.
    pub fn set_price(&mut self, from: NaiveDate, amount: i64) -> Result<()> {
        if !money::valid(amount) || !dates::sane(from) || !self.plan.is_empty() {
            return Err(Error::Invalid("amount"));
        }
        if from <= self.start {
            // Dalla prima scadenza in poi: è il prezzo di partenza.
            self.prices.retain(|p| p.from > self.start);
        }
        self.prices.retain(|p| p.from != from);
        self.prices.push(Price { from: from.max(self.start), amount });
        self.prices.sort_by_key(|p| p.from);
        self.prices.dedup_by(|b, a| a.amount == b.amount);
        Ok(())
    }
    pub fn changes(&self) -> Vec<Change> {
        self.prices.windows(2).map(|w| Change { item: self.id.clone(), name: self.name.clone(), from: w[1].from, old: w[0].amount, new: w[1].amount }).collect()
    }
    /// Costo dei 12 mesi che iniziano oggi, disdetta esclusa se `ignore_end`.
    pub fn yearly(&self, today: NaiveDate, ignore_end: bool) -> i64 {
        let sum = |i: &Item| i.occurrences(today, dates::year_ahead(today), today).map(|o| o.amount).sum();
        if ignore_end && self.end.is_some() { sum(&Item { end: None, ..self.clone() }) } else { sum(self) }
    }
}

#[derive(Debug, Serialize, PartialEq)]
#[serde(tag = "tip", rename_all = "snake_case")]
pub enum Tip {
    LowUse { name: String, amount: i64 },
    Duplicates { category: String, names: Vec<String>, amount: i64 },
    Saved { name: String, amount: i64 },
}

pub fn tips(items: &[Item], today: NaiveDate) -> Vec<Tip> {
    let subs = || items.iter().filter(|i| i.kind == Kind::Subscription && i.flow == Flow::Out);
    let live: Vec<_> = subs().filter(|i| i.end.is_none()).collect();
    let mut out: Vec<_> = live.iter().filter(|i| i.low_use).map(|i| Tip::LowUse { name: i.name.clone(), amount: i.yearly(today, false) }).collect();
    for cat in ["video", "music", "cloud", "news", "fitness"] {
        let g: Vec<_> = live.iter().filter(|i| i.category == cat).collect();
        if g.len() > 1 {
            out.push(Tip::Duplicates { category: cat.into(), names: g.iter().map(|i| i.name.clone()).collect(), amount: g.iter().map(|i| i.yearly(today, false)).sum() });
        }
    }
    out.extend(subs().filter(|i| i.end.is_some_and(|e| e <= today)).map(|i| Tip::Saved { name: i.name.clone(), amount: i.yearly(today, true) }));
    out
}

/// Confronto prudente dei nomi: serve a riconoscere un rinnovo da un'email.
pub fn same_service(a: &str, b: &str) -> bool {
    let norm = |s: &str| -> Vec<String> {
        s.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty() && !["srl", "spa", "inc", "ltd", "llc", "ab", "eu", "italia", "com", "it", "s", "r", "l", "p", "a"].contains(w)).map(String::from).collect()
    };
    let (a, b) = (norm(a), norm(b));
    let (short, long) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    !short.is_empty() && short.iter().map(|w| w.chars().count()).sum::<usize>() >= 3 && long.windows(short.len()).any(|w| w == short)
}
