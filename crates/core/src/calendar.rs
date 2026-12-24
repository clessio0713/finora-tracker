use crate::{dates, model::{Item, Kind}, schedule, settings::Settings};
use chrono::{Datelike, NaiveDate, Utc};

#[derive(Debug, Clone, Copy, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum View {
    Day,
    Week,
    Month,
    Year,
}

/// Primo e ultimo giorno mostrati da una vista. La settimana inizia di lunedì.
pub fn range(view: View, d: NaiveDate) -> (NaiveDate, NaiveDate) {
    let monday = dates::plus(d, -i64::from(d.weekday().num_days_from_monday()));
    match view {
        View::Day => (d, d),
        View::Week => (monday, dates::plus(monday, 6)),
        View::Month => (dates::month_start(d), dates::month_end(d)),
        View::Year => {
            let jan = d.with_ordinal(1).unwrap_or(d);
            (jan, dates::plus(dates::months(jan, 12), -1))
        }
    }
}

/// Righe di 75 byte al massimo (RFC 5545), senza spezzare i caratteri.
fn fold(line: &str, out: &mut String) {
    let mut used = 0;
    for c in line.chars() {
        if used + c.len_utf8() > 74 {
            out.push_str("\r\n ");
            used = 1;
        }
        out.push(c);
        used += c.len_utf8();
    }
    out.push_str("\r\n");
}
fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace(';', "\\;").replace(',', "\\,").replace('\r', "").replace('\n', "\\n")
}

/// Scadenze dei prossimi 12 mesi ancora da pagare, con gli avvisi. `kind` limita il tipo di voce.
pub fn ics(items: &[Item], s: &Settings, kind: Option<Kind>, today: NaiveDate) -> String {
    let stamp = Utc::now().format("%Y%m%dT%H%M%SZ").to_string();
    let mut out = String::new();
    for l in ["BEGIN:VCALENDAR", "VERSION:2.0", "PRODID:-//Finora//Finora 1//IT", "CALSCALE:GREGORIAN"] {
        fold(l, &mut out);
    }
    let mut event = |uid: String, d: NaiveDate, title: String, remind: &[u16]| {
        let title = esc(&title);
        for l in ["BEGIN:VEVENT".into(), format!("UID:{uid}@finora"), format!("DTSTAMP:{stamp}"), format!("DTSTART;VALUE=DATE:{}", d.format("%Y%m%d")), format!("SUMMARY:{title}"), "TRANSP:TRANSPARENT".into()] {
            fold(&l, &mut out);
        }
        for r in remind {
            // Gli eventi durano tutto il giorno: l'avviso si conta dalla mezzanotte.
            let hours = i64::from(s.remind_hour) - i64::from(*r) * 24;
            let trigger = if hours < 0 { format!("-PT{}H", -hours) } else { format!("PT{hours}H") };
            for l in ["BEGIN:VALARM".into(), "ACTION:DISPLAY".into(), format!("DESCRIPTION:{title}"), format!("TRIGGER:{trigger}"), "END:VALARM".into()] {
                fold(&l, &mut out);
            }
        }
        fold("END:VEVENT", &mut out);
    };
    for i in items.iter().filter(|i| kind.is_none_or(|k| k == i.kind)) {
        let remind = i.remind.as_deref().unwrap_or(&s.remind);
        for o in i.occurrences(today, dates::year_ahead(today), today).filter(|o| o.status != schedule::Status::Paid) {
            let part = o.of.filter(|c| *c > 1).map_or(String::new(), |c| format!(" ({}/{c})", o.n + 1));
            event(format!("{}-{}", i.id, o.due), o.due, format!("{} {}{part}", i.name, s.money(o.amount)), remind);
        }
        if let Some(t) = i.trial_end.filter(|t| *t >= today && i.end.is_none()) {
            event(format!("{}-trial", i.id), t, if s.it() { format!("{}: fine della prova gratuita", i.name) } else { format!("{}: free trial ends", i.name) }, remind);
        }
    }
    fold("END:VCALENDAR", &mut out);
    out
}
