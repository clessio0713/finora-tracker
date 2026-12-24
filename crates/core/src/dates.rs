use chrono::{Datelike, Days, Months, NaiveDate};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Unit {
    D,
    W,
    M,
}

/// Aggiunge `n` periodi. A fine mese si accorcia (31 gennaio + 1 mese = 28 febbraio).
pub fn add(d: NaiveDate, n: u32, unit: Unit) -> Option<NaiveDate> {
    match unit {
        Unit::D => d.checked_add_days(Days::new(n.into())),
        Unit::W => d.checked_add_days(Days::new(u64::from(n) * 7)),
        Unit::M => d.checked_add_months(Months::new(n)),
    }
}

/// Fuori dal calendario la data resta com'è: con [`sane`] in ingresso non succede.
pub fn plus(d: NaiveDate, days: i64) -> NaiveDate {
    d.checked_add_signed(chrono::Duration::days(days)).unwrap_or(d)
}
pub fn month_start(d: NaiveDate) -> NaiveDate {
    d.with_day(1).unwrap_or(d)
}
pub fn months(d: NaiveDate, n: i32) -> NaiveDate {
    let m = Months::new(n.unsigned_abs());
    if n < 0 { d.checked_sub_months(m) } else { d.checked_add_months(m) }.unwrap_or(d)
}
pub fn month_end(d: NaiveDate) -> NaiveDate {
    plus(months(month_start(d), 1), -1)
}
/// Ultimo giorno dei 12 mesi che iniziano oggi.
pub fn year_ahead(today: NaiveDate) -> NaiveDate {
    plus(months(today, 12), -1)
}
/// Date accettate in ingresso: tengono i calcoli lontani dai limiti del calendario.
pub fn sane(d: NaiveDate) -> bool {
    (2000..2100).contains(&d.year())
}
