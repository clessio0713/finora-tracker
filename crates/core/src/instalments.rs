use crate::{dates::{self, Unit}, model::{Item, Rate}, money, schedule::Status, Error, Result};
use chrono::NaiveDate;
use serde::Serialize;

#[derive(Debug, Serialize, PartialEq)]
pub struct Progress {
    pub paid: u32,
    pub of: u32,
    pub paid_amount: i64,
    pub left: i64,
}

impl Item {
    pub fn progress(&self, today: NaiveDate) -> Option<Progress> {
        let mut p = Progress { paid: 0, of: self.count?, paid_amount: 0, left: 0 };
        for (n, d) in self.dues(self.start) {
            let o = self.occurrence(n, d, today);
            if o.status == Status::Paid {
                p.paid += 1;
                p.paid_amount += o.amount;
            } else {
                p.left += o.amount;
            }
        }
        Some(p)
    }
}

/// Divide un totale in rate con eventuale acconto. I centesimi che avanzano vanno sull'ultima rata.
pub fn split(total: i64, deposit: i64, count: u32, start: NaiveDate, every: u32, unit: Unit) -> Result<Vec<Rate>> {
    if !money::valid(total) || deposit < 0 || deposit >= total {
        return Err(Error::Invalid("amount"));
    }
    if !(2..=600).contains(&count) || !(1..=365).contains(&every) {
        return Err(Error::Invalid("count"));
    }
    let (rest, k) = (total - deposit, i64::from(count) - i64::from(deposit > 0));
    let each = rest / k;
    if each == 0 {
        return Err(Error::Invalid("amount"));
    }
    (0..count)
        .map(|n| {
            let due = dates::add(start, n * every, unit).filter(|d| dates::sane(*d)).ok_or(Error::Invalid("start"))?;
            let amount = if n == 0 && deposit > 0 { deposit } else if n == count - 1 { rest - each * (k - 1) } else { each };
            Ok(Rate { due, amount })
        })
        .collect()
}
