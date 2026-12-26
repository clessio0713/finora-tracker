use crate::{dates::{self, Unit}, money, Error, Result};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Subscription,
    Instalment,
    Recurring,
    Single,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Flow {
    Out,
    In,
}
/// Prezzo valido da una certa scadenza in poi. Il primo vale anche per le date precedenti.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Price {
    pub from: NaiveDate,
    pub amount: i64,
}
/// Rata di un piano personalizzato.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Rate {
    pub due: NaiveDate,
    pub amount: i64,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Payment {
    pub due: NaiveDate,
    pub paid_on: NaiveDate,
    pub amount: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Item {
    #[serde(default)]
    pub id: String,
    pub name: String,
    pub kind: Kind,
    pub flow: Flow,
    pub category: String,
    pub every: u32,
    pub unit: Unit,
    pub start: NaiveDate,
    #[serde(default)]
    pub count: Option<u32>,
    /// Disdetta: le scadenze da questa data in poi non esistono.
    #[serde(default)]
    pub end: Option<NaiveDate>,
    #[serde(default)]
    pub trial_end: Option<NaiveDate>,
    #[serde(default)]
    pub prices: Vec<Price>,
    #[serde(default)]
    pub plan: Vec<Rate>,
    /// Addebito automatico: alla scadenza si considera pagato.
    #[serde(default)]
    pub autopay: bool,
    /// Le scadenze precedenti a questa data sono già state saldate.
    #[serde(default)]
    pub settled_until: Option<NaiveDate>,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub cancel_url: String,
    #[serde(default)]
    pub low_use: bool,
    /// Giorni di anticipo dei promemoria; `None` = quelli generali.
    #[serde(default)]
    pub remind: Option<Vec<u16>>,
    #[serde(default)]
    pub note: String,
    /// Icona scelta dalla raccolta; vuota = la trova l'interfaccia dal nome.
    #[serde(default)]
    pub icon: String,
    #[serde(default)]
    pub sample: bool,
    #[serde(default)]
    pub payments: Vec<Payment>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Category {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    pub flow: Flow,
    pub color: String,
    #[serde(default)]
    pub budget: Option<i64>,
}

pub fn valid_id(s: &str) -> bool {
    !s.is_empty() && s.len() <= 60 && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}
/// UUID versione 4 (RFC 9562).
pub fn new_id() -> Result<String> {
    let mut b = [0u8; 16];
    getrandom::fill(&mut b).map_err(|_| Error::Io(std::io::Error::other("numeri casuali non disponibili")))?;
    b[6] = b[6] & 0x0f | 0x40;
    b[8] = b[8] & 0x3f | 0x80;
    let h: String = b.iter().map(|b| format!("{b:02x}")).collect();
    Ok(format!("{}-{}-{}-{}-{}", &h[..8], &h[8..12], &h[12..16], &h[16..20], &h[20..]))
}
pub fn valid_color(s: &str) -> bool {
    s.len() == 7 && s.starts_with('#') && s[1..].chars().all(|c| c.is_ascii_hexdigit())
}
fn text(s: &str, max: usize) -> String {
    s.trim().chars().filter(|c| !c.is_control() || *c == '\n').take(max).collect()
}
fn check_url(s: &mut String) -> Result<()> {
    *s = s.trim().to_string();
    let l = s.to_ascii_lowercase();
    let ok = s.is_empty() || ((l.starts_with("https://") || l.starts_with("http://")) && s.len() <= 500 && !s.contains(char::is_whitespace));
    ok.then_some(()).ok_or(Error::Invalid("url"))
}
pub fn check_remind(r: &mut Vec<u16>) -> Result<()> {
    r.sort_unstable_by(|a, b| b.cmp(a));
    r.dedup();
    (r.len() <= 5 && r.iter().all(|d| *d <= 60)).then_some(()).ok_or(Error::Invalid("remind"))
}

impl Item {
    /// Confine di fiducia: ogni voce, da modulo, file o migrazione, passa di qui prima del database.
    pub fn validated(mut self) -> Result<Item> {
        let bad = |c: bool, f: &'static str| if c { Err(Error::Invalid(f)) } else { Ok(()) };
        if self.id.is_empty() {
            self.id = new_id()?;
        }
        bad(!valid_id(&self.id), "id")?;
        bad(!self.icon.is_empty() && !valid_id(&self.icon), "icon")?;
        self.name = text(&self.name, 60).replace('\n', " ");
        self.note = text(&self.note, 1000);
        bad(self.name.is_empty(), "name")?;
        check_url(&mut self.url)?;
        check_url(&mut self.cancel_url)?;
        bad(!(1..=365).contains(&self.every), "every")?;
        if let Some(r) = &mut self.remind {
            check_remind(r)?;
        }
        match self.kind {
            Kind::Single => {
                self.count = Some(1);
                (self.every, self.unit) = (1, Unit::M);
                self.plan.clear();
            }
            Kind::Instalment => {
                self.plan.sort_by_key(|r| r.due);
                if let Some(first) = self.plan.first() {
                    self.start = first.due;
                    self.count = Some(self.plan.len() as u32);
                    bad(self.plan.windows(2).any(|w| w[0].due == w[1].due) || self.plan.iter().any(|r| !money::valid(r.amount) || !dates::sane(r.due)), "plan")?;
                    self.prices = vec![Price { from: self.start, amount: self.plan[0].amount }];
                }
                bad(!self.count.is_some_and(|c| (2..=600).contains(&c)), "count")?;
            }
            Kind::Subscription | Kind::Recurring => {
                self.count = None;
                self.plan.clear();
            }
        }
        if self.kind != Kind::Subscription {
            self.trial_end = None;
            self.low_use = false;
            self.cancel_url.clear();
        }
        bad(!dates::sane(self.start), "start")?;
        bad(self.trial_end.is_some_and(|t| !dates::sane(t) || t > self.start), "trial_end")?;
        bad(self.end.is_some_and(|e| !dates::sane(e)) || self.settled_until.is_some_and(|e| !dates::sane(e)), "end")?;
        self.prices.sort_by_key(|p| p.from);
        bad(self.prices.is_empty() || self.prices.len() > 500 || self.prices.iter().any(|p| !money::valid(p.amount) || !dates::sane(p.from)) || self.prices.windows(2).any(|w| w[0].from == w[1].from), "amount")?;
        self.payments.sort_by_key(|p| p.due);
        bad(self.payments.iter().any(|p| !money::valid(p.amount) || !dates::sane(p.due) || !dates::sane(p.paid_on)) || self.payments.windows(2).any(|w| w[0].due == w[1].due), "payment")?;
        Ok(self)
    }
}

impl Category {
    pub fn validated(mut self) -> Result<Category> {
        if self.id.is_empty() {
            self.id = new_id()?;
        }
        self.name = text(&self.name, 40).replace('\n', " ");
        let builtin = crate::settings::BUILTIN.iter().any(|b| b.0 == self.id);
        if !valid_id(&self.id) || (!builtin && self.name.is_empty()) {
            return Err(Error::Invalid("name"));
        }
        if !valid_color(&self.color) {
            return Err(Error::Invalid("color"));
        }
        if self.budget.is_some_and(|b| !money::valid(b)) {
            return Err(Error::Invalid("budget"));
        }
        Ok(self)
    }
}
