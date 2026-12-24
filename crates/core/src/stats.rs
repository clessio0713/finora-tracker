use crate::{dates, model::{Category, Flow, Item, Kind}, schedule::{self, Occurrence, Status}, Error, Result};
use chrono::NaiveDate;
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Debug, Default, Clone, Serialize, PartialEq)]
pub struct Totals {
    pub out: i64,
    pub income: i64,
    pub out_paid: i64,
    pub out_left: i64,
    pub income_left: i64,
}
pub fn totals<'a>(occ: impl IntoIterator<Item = &'a Occurrence>) -> Totals {
    let mut t = Totals::default();
    for o in occ {
        let open = o.status != Status::Paid;
        match o.flow {
            Flow::Out => {
                t.out += o.amount;
                *(if open { &mut t.out_left } else { &mut t.out_paid }) += o.amount;
            }
            Flow::In => {
                t.income += o.amount;
                if open {
                    t.income_left += o.amount;
                }
            }
        }
    }
    t
}

/// Uscite per categoria, dalla più alta.
pub fn by_category(occ: &[Occurrence]) -> Vec<(String, i64)> {
    let mut m = BTreeMap::new();
    for o in occ.iter().filter(|o| o.flow == Flow::Out) {
        *m.entry(o.category.clone()).or_insert(0) += o.amount;
    }
    let mut v: Vec<_> = m.into_iter().collect();
    v.sort_by_key(|c| std::cmp::Reverse(c.1));
    v
}

#[derive(Debug, Serialize)]
pub struct Month {
    pub month: NaiveDate,
    #[serde(flatten)]
    pub t: Totals,
}
pub fn by_month(items: &[Item], first: NaiveDate, n: i32, today: NaiveDate) -> Vec<Month> {
    let occ = schedule::all(items, first, dates::plus(dates::months(first, n), -1), today);
    (0..n)
        .map(|k| {
            let m = dates::months(first, k);
            Month { month: m, t: totals(occ.iter().filter(|o| dates::month_start(o.due) == m)) }
        })
        .collect()
}

#[derive(Debug, Serialize)]
pub struct Budget {
    /// `None` = budget generale.
    pub category: Option<String>,
    pub limit: i64,
    /// Previsto per tutto il mese, pagato e da pagare.
    pub planned: i64,
    pub paid: i64,
}
pub fn budgets(occ: &[Occurrence], cats: &[Category], general: Option<i64>) -> Vec<Budget> {
    let row = |category: Option<String>, limit| {
        let t = totals(occ.iter().filter(|o| category.as_ref().is_none_or(|c| *c == o.category)));
        Budget { category, limit, planned: t.out, paid: t.out_paid }
    };
    let mut v: Vec<_> = general.into_iter().map(|l| row(None, l)).collect();
    v.extend(cats.iter().filter(|c| c.flow == Flow::Out).filter_map(|c| Some(row(Some(c.id.clone()), c.budget?))));
    v
}

#[derive(Debug, Serialize)]
pub struct Top {
    pub item: String,
    pub name: String,
    pub category: String,
    pub yearly: i64,
}
/// Abbonamenti attivi, dal più caro nei prossimi 12 mesi.
pub fn top_subscriptions(items: &[Item], today: NaiveDate) -> Vec<Top> {
    let mut v: Vec<_> = items.iter().filter(|i| i.kind == Kind::Subscription && i.flow == Flow::Out)
        .map(|i| Top { item: i.id.clone(), name: i.name.clone(), category: i.category.clone(), yearly: i.yearly(today, false) }).filter(|t| t.yearly > 0).collect();
    v.sort_by_key(|x| std::cmp::Reverse(x.yearly));
    v.truncate(10);
    v
}

#[derive(Debug, Serialize)]
pub struct Year {
    pub year: i32,
    pub total: Totals,
    pub previous: Totals,
    pub months: Vec<Month>,
    pub previous_months: Vec<Month>,
    pub categories: Vec<(String, i64)>,
    pub top: Vec<Top>,
    /// Totale dei 12 mesi da oggi, uscite ed entrate.
    pub ahead: Totals,
    pub debt: i64,
}
pub fn year(items: &[Item], y: i32, today: NaiveDate) -> Result<Year> {
    let jan = NaiveDate::from_ymd_opt(y, 1, 1).filter(|_| (2001..2100).contains(&y)).ok_or(Error::Invalid("year"))?;
    let before = dates::months(jan, -12);
    let span = |d| schedule::all(items, d, dates::plus(dates::months(d, 12), -1), today);
    let (cur, prev) = (span(jan), span(before));
    Ok(Year {
        year: y,
        total: totals(&cur),
        previous: totals(&prev),
        months: by_month(items, jan, 12, today),
        previous_months: by_month(items, before, 12, today),
        categories: by_category(&cur),
        top: top_subscriptions(items, today),
        ahead: totals(&schedule::all(items, today, dates::year_ahead(today), today)),
        debt: items.iter().filter(|i| i.kind == Kind::Instalment && i.flow == Flow::Out).filter_map(|i| i.progress(today)).map(|p| p.left).sum(),
    })
}

#[derive(Debug, Serialize)]
pub struct Compare {
    pub a: Totals,
    pub b: Totals,
    /// Categoria, uscite nel periodo A, uscite nel periodo B.
    pub categories: Vec<(String, i64, i64)>,
}
pub fn compare(items: &[Item], a: (NaiveDate, NaiveDate), b: (NaiveDate, NaiveDate), today: NaiveDate) -> Compare {
    let (oa, ob) = (schedule::all(items, a.0, a.1, today), schedule::all(items, b.0, b.1, today));
    let mut m: BTreeMap<String, (i64, i64)> = BTreeMap::new();
    for (c, v) in by_category(&oa) {
        m.entry(c).or_default().0 = v;
    }
    for (c, v) in by_category(&ob) {
        m.entry(c).or_default().1 = v;
    }
    let mut categories: Vec<_> = m.into_iter().map(|(c, (x, y))| (c, x, y)).collect();
    categories.sort_by_key(|(_, x, y)| -(x.max(y)));
    Compare { a: totals(&oa), b: totals(&ob), categories }
}
