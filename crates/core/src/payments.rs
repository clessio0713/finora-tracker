use crate::{model::{Item, Payment}, schedule::Occurrence, dates, money, Error, Result};
use chrono::NaiveDate;

impl Item {
    /// Registra un pagamento. La scadenza deve esistere davvero.
    pub fn pay(&mut self, due: NaiveDate, paid_on: NaiveDate, amount: Option<i64>) -> Result<()> {
        let (n, _) = self.dues(due).next().filter(|(_, d)| *d == due).ok_or(Error::NotFound)?;
        let amount = amount.unwrap_or_else(|| self.price_at(n, due));
        if !money::valid(amount) {
            return Err(Error::Invalid("amount"));
        }
        if !dates::sane(paid_on) {
            return Err(Error::Invalid("payment"));
        }
        self.payments.retain(|p| p.due != due);
        self.payments.push(Payment { due, paid_on, amount });
        self.payments.sort_by_key(|p| p.due);
        Ok(())
    }
    pub fn unpay(&mut self, due: NaiveDate) -> Result<()> {
        let before = self.payments.len();
        self.payments.retain(|p| p.due != due);
        (self.payments.len() < before).then_some(()).ok_or(Error::NotFound)
    }
    /// Storico dal più recente: scadenze passate più i pagamenti fatti in anticipo o su date poi cambiate.
    pub fn history(&self, today: NaiveDate) -> Vec<Occurrence> {
        let mut v: Vec<_> = self.occurrences(self.start, dates::plus(today, -1), today).collect();
        for p in &self.payments {
            if !v.iter().any(|o| o.due == p.due) {
                let n = self.dues(p.due).next().filter(|(_, d)| *d == p.due).map_or(0, |(n, _)| n);
                v.push(self.occurrence(n, p.due, today));
            }
        }
        v.sort_by_key(|o| std::cmp::Reverse(o.due));
        v
    }
}
