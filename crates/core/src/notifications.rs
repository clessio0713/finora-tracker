//! Decide quali avvisi mostrare e quando. A mostrarli pensa il sistema operativo.
use crate::{dates, model::{Flow, Item}, schedule::Status, settings::Settings};
use chrono::{NaiveDate, NaiveDateTime};
use serde::Serialize;

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Notice {
    pub key: String,
    pub at: NaiveDateTime,
    /// Dopo questo giorno l'avviso non ha più senso.
    pub until: NaiveDate,
    pub title: String,
    pub body: String,
}

fn when(it: bool, days: u16) -> String {
    match (it, days) {
        (true, 0) => "oggi".into(),
        (true, 1) => "domani".into(),
        (true, n) => format!("tra {n} giorni"),
        (false, 0) => "today".into(),
        (false, 1) => "tomorrow".into(),
        (false, n) => format!("in {n} days"),
    }
}

/// Avvisi con orario tra `from` e `to` compresi, in ordine di tempo.
pub fn plan(items: &[Item], s: &Settings, from: NaiveDateTime, to: NaiveDateTime, today: NaiveDate) -> Vec<Notice> {
    if !s.notify {
        return vec![];
    }
    let it = s.it();
    // Un avviso mostrato in ritardo (app chiusa) deve dire i giorni che mancano davvero.
    let left = |due: NaiveDate, r: u16| when(it, (due - today).num_days().clamp(0, r.into()) as u16);
    let mut out = vec![];
    let mut push = |key: String, day: NaiveDate, until: NaiveDate, title: &str, body: String| {
        let Some(at) = day.and_hms_opt(s.remind_hour.into(), 0, 0) else { return };
        if at >= from && at <= to {
            out.push(Notice { key, at, until, title: title.into(), body });
        }
    };
    for i in items {
        let remind = i.remind.as_deref().unwrap_or(&s.remind);
        let far = remind.iter().max().copied().unwrap_or(0);
        for o in i.occurrences(dates::plus(from.date(), -1), dates::plus(to.date(), far.into()), today).filter(|o| o.status != Status::Paid) {
            for r in remind {
                let body = match (it, o.flow) {
                    (true, Flow::Out) => format!("{} da pagare {}", s.money(o.amount), left(o.due, *r)),
                    (true, Flow::In) => format!("{} in entrata {}", s.money(o.amount), left(o.due, *r)),
                    (false, Flow::Out) => format!("{} due {}", s.money(o.amount), left(o.due, *r)),
                    (false, Flow::In) => format!("{} incoming {}", s.money(o.amount), left(o.due, *r)),
                };
                push(format!("{}|{}|{r}", i.id, o.due), dates::plus(o.due, -i64::from(*r)), o.due, &i.name, body);
            }
            if !i.autopay && o.flow == Flow::Out && !remind.is_empty() {
                let body = if it { format!("{}: pagamento in ritardo da ieri", s.money(o.amount)) } else { format!("{}: payment overdue since yesterday", s.money(o.amount)) };
                push(format!("{}|{}|late", i.id, o.due), dates::plus(o.due, 1), dates::plus(o.due, 1), &i.name, body);
            }
        }
        if let Some(t) = i.trial_end.filter(|_| i.end.is_none()) {
            for r in remind {
                let body = if it { format!("La prova gratuita finisce {}", left(t, *r)) } else { format!("Free trial ends {}", left(t, *r)) };
                push(format!("{}|trial|{t}|{r}", i.id), dates::plus(t, -i64::from(*r)), t, &i.name, body);
            }
        }
    }
    out.sort_by(|a, b| a.at.cmp(&b.at).then_with(|| a.title.cmp(&b.title)).then_with(|| a.key.cmp(&b.key)));
    out
}

/// Istante assoluto di un avviso. Se quell'ora non esiste (ora legale) vale la prima dopo; se esiste due volte, la prima.
pub fn instant<T: chrono::TimeZone>(tz: &T, at: NaiveDateTime) -> Option<i64> {
    [0, 1, 2].iter().find_map(|h| {
        let t = tz.from_local_datetime(&(at + chrono::Duration::hours(*h)));
        // chrono scambia le due ore doppie: si prende la minore senza fidarsi dell'ordine.
        Some(t.clone().earliest()?.timestamp().min(t.latest()?.timestamp()))
    })
}
