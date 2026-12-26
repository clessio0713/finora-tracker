//! Da una voce alle sue scadenze. Tutto il resto (calendario, statistiche, avvisi) parte da qui.
use crate::{dates::{self, Unit}, model::{Flow, Item, Kind}};
use chrono::{Datelike, NaiveDate};
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Paid,
    Due,
    Overdue,
}

#[derive(Debug, Clone, Serialize)]
pub struct Occurrence {
    pub item: String,
    pub name: String,
    pub kind: Kind,
    pub flow: Flow,
    pub category: String,
    pub due: NaiveDate,
    /// Pagato davvero, se registrato; altrimenti previsto.
    pub amount: i64,
    pub n: u32,
    pub of: Option<u32>,
    pub status: Status,
    pub paid_on: Option<NaiveDate>,
    pub autopay: bool,
    pub icon: String,
}

impl Item {
    /// Scadenza numero `n` (da 0), sempre calcolata dalla prima: il 31 torna 31 dopo febbraio.
    pub fn due(&self, n: u32) -> Option<NaiveDate> {
        if self.count.is_some_and(|c| n >= c) {
            return None;
        }
        let d = if self.plan.is_empty() { dates::add(self.start, n.checked_mul(self.every)?, self.unit)? } else { self.plan.get(n as usize)?.due };
        (d.year() < 2200 && self.end.is_none_or(|e| d < e)).then_some(d)
    }
    /// Indice da cui conviene partire per arrivare a `from` senza ripassare anni di scadenze.
    fn near(&self, from: NaiveDate) -> u32 {
        if !self.plan.is_empty() || from <= self.start {
            return 0;
        }
        let days = (from - self.start).num_days();
        let step = match self.unit {
            Unit::D => i64::from(self.every),
            Unit::W => i64::from(self.every) * 7,
            Unit::M => i64::from(self.every) * 31,
        };
        (days / step) as u32
    }
    pub fn dues(&self, from: NaiveDate) -> impl Iterator<Item = (u32, NaiveDate)> + '_ {
        (self.near(from)..).map_while(|n| Some((n, self.due(n)?))).skip_while(move |(_, d)| *d < from)
    }
    pub fn price_at(&self, n: u32, d: NaiveDate) -> i64 {
        if let Some(r) = self.plan.get(n as usize) {
            return r.amount;
        }
        self.prices.iter().rev().find(|p| p.from <= d).or(self.prices.first()).map_or(0, |p| p.amount)
    }
    pub fn occurrence(&self, n: u32, due: NaiveDate, today: NaiveDate) -> Occurrence {
        let pay = self.payments.binary_search_by_key(&due, |p| p.due).ok().map(|i| &self.payments[i]);
        let settled = (self.autopay && due < today) || self.settled_until.is_some_and(|s| due < s);
        Occurrence {
            item: self.id.clone(),
            name: self.name.clone(),
            kind: self.kind,
            flow: self.flow,
            category: self.category.clone(),
            due,
            amount: pay.map_or_else(|| self.price_at(n, due), |p| p.amount),
            n,
            of: self.count,
            status: if pay.is_some() || settled { Status::Paid } else if due < today { Status::Overdue } else { Status::Due },
            paid_on: pay.map(|p| p.paid_on),
            autopay: self.autopay,
            icon: self.icon.clone(),
        }
    }
    pub fn occurrences(&self, from: NaiveDate, to: NaiveDate, today: NaiveDate) -> impl Iterator<Item = Occurrence> + '_ {
        self.dues(from).take_while(move |(_, d)| *d <= to).map(move |(n, d)| self.occurrence(n, d, today))
    }
    /// Prossima scadenza ancora da pagare, da oggi in poi.
    pub fn next(&self, today: NaiveDate) -> Option<Occurrence> {
        self.dues(today).map(|(n, d)| self.occurrence(n, d, today)).find(|o| o.status != Status::Paid)
    }
    pub fn overdue(&self, today: NaiveDate) -> Vec<Occurrence> {
        if self.autopay {
            return vec![];
        }
        let from = self.settled_until.map_or(self.start, |s| s.max(self.start));
        self.occurrences(from, dates::plus(today, -1), today).filter(|o| o.status == Status::Overdue).collect()
    }
    /// Una voce è attiva finché ha qualcosa da pagare.
    pub fn active(&self, today: NaiveDate) -> bool {
        self.next(today).is_some() || !self.overdue(today).is_empty()
    }
}

pub fn all(items: &[Item], from: NaiveDate, to: NaiveDate, today: NaiveDate) -> Vec<Occurrence> {
    let mut v: Vec<_> = items.iter().flat_map(|i| i.occurrences(from, to, today)).collect();
    v.sort_by(|a, b| a.due.cmp(&b.due).then_with(|| a.name.cmp(&b.name)));
    v
}
