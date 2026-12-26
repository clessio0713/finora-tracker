use crate::{calendar, dates, db::Db, model::{Flow, Item, Kind}, schedule::{self, Status}, security, settings::Settings, stats, Result};
use chrono::NaiveDate;
use serde_json::json;

pub struct File {
    pub name: String,
    pub mime: &'static str,
    pub bytes: Vec<u8>,
}

#[derive(Debug, Clone, Copy, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum What {
    Json,
    Encrypted,
    Csv,
    PaymentsCsv,
    Ics,
    Pdf,
}

pub fn file(db: &Db, what: What, password: Option<&str>, kind: Option<Kind>, today: NaiveDate) -> Result<File> {
    let (s, items) = (db.settings()?, db.items()?);
    let (ext, mime, bytes) = match what {
        What::Json => ("json", "application/json", backup(db, &s, &items)?),
        What::Encrypted => ("finora", "application/octet-stream", security::encrypt(&backup(db, &s, &items)?, password.unwrap_or_default())?),
        What::Csv => ("csv", "text/csv", items_csv(&items, today).into_bytes()),
        What::PaymentsCsv => ("csv", "text/csv", payments_csv(&items, today).into_bytes()),
        What::Ics => ("ics", "text/calendar", calendar::ics(&items, &s, kind, today).into_bytes()),
        What::Pdf => ("pdf", "application/pdf", pdf(&items, &s, today)),
    };
    let stem = if matches!(what, What::PaymentsCsv) { "finora-pagamenti" } else { "finora" };
    Ok(File { name: format!("{stem}-{today}.{ext}"), mime, bytes })
}

fn backup(db: &Db, s: &Settings, items: &[Item]) -> Result<Vec<u8>> {
    Ok(serde_json::to_vec_pretty(&json!({ "app": "finora", "version": 2, "settings": s, "categories": db.categories()?, "items": items }))?)
}

/// L'apostrofo impedisce ai fogli di calcolo di eseguire un testo che inizia come una formula.
fn cell(v: &str) -> String {
    let guard = if v.starts_with(['=', '+', '-', '@', '\t', '\r']) { "'" } else { "" };
    format!("\"{guard}{}\"", v.replace('"', "\"\""))
}
fn csv(rows: impl IntoIterator<Item = Vec<String>>) -> String {
    let body: Vec<String> = rows.into_iter().map(|r| r.iter().map(|c| cell(c)).collect::<Vec<_>>().join(",")).collect();
    format!("\u{feff}{}\r\n", body.join("\r\n"))
}
fn dec(c: i64) -> String {
    format!("{}.{:02}", c / 100, c % 100)
}
fn text<T: serde::Serialize>(v: T) -> String {
    match serde_json::to_value(v) {
        Ok(serde_json::Value::String(s)) => s,
        Ok(serde_json::Value::Null) | Err(_) => String::new(),
        Ok(v) => v.to_string(),
    }
}
fn items_csv(items: &[Item], today: NaiveDate) -> String {
    let head = ["name", "type", "flow", "category", "amount", "every", "unit", "first_payment", "next_payment", "payments", "paid", "left", "cancelled_on", "website"];
    csv(std::iter::once(head.map(String::from).to_vec()).chain(items.iter().map(|i| {
        let (next, p) = (i.next(today), i.progress(today));
        let now = next.as_ref().map_or_else(|| i.price_at(0, today), |o| o.amount);
        vec![i.name.clone(), text(i.kind), text(i.flow), i.category.clone(), dec(now), i.every.to_string(), text(i.unit), text(i.start), text(next.map(|o| o.due)), text(i.count), text(p.as_ref().map(|p| p.paid)), p.map_or(String::new(), |p| dec(p.left)), text(i.end), i.url.clone()]
    })))
}
/// Ogni scadenza passata o pagata, dalla più recente.
fn payments_csv(items: &[Item], today: NaiveDate) -> String {
    let mut h: Vec<_> = items.iter().flat_map(|i| i.history(today)).collect();
    h.sort_by(|a, b| b.due.cmp(&a.due).then_with(|| a.name.cmp(&b.name)));
    let head = ["due", "paid_on", "name", "type", "flow", "category", "amount", "status"];
    csv(std::iter::once(head.map(String::from).to_vec()).chain(h.into_iter().map(|o| vec![text(o.due), text(o.paid_on), o.name, text(o.kind), text(o.flow), o.category, dec(o.amount), text(o.status)])))
}

// ---- PDF: testo e linee con i caratteri standard, senza librerie ----
fn winansi(s: &str) -> Vec<u8> {
    s.chars().map(|c| match c { '€' => 0x80, '’' => 0x92, '–' => 0x96, '…' => 0x85, c if (' '..='~').contains(&c) || ('\u{a0}'..='\u{ff}').contains(&c) => c as u8, _ => b'?' }).collect()
}
fn show(s: &str) -> String {
    winansi(s).iter().map(|b| match b { b'(' | b')' | b'\\' => format!("\\{}", *b as char), 32..=126 => (*b as char).to_string(), b => format!("\\{b:03o}") }).collect()
}
/// Larghezza Helvetica di un importo, per allinearlo a destra.
fn width(s: &str, size: f32) -> f32 {
    s.chars().map(|c| match c { '.' | ',' | ' ' => 0.278, '-' => 0.333, 'C' | 'H' => 0.722, 'F' => 0.611, _ => 0.556 }).sum::<f32>() * size
}
fn cut(s: &str, n: usize) -> String {
    if s.chars().count() <= n { s.into() } else { s.chars().take(n - 1).collect::<String>() + "…" }
}
fn pdf(items: &[Item], s: &Settings, today: NaiveDate) -> Vec<u8> {
    let it = s.it();
    let l = |a: &'static str, b: &'static str| if it { a } else { b };
    let day = |d: NaiveDate| d.format(if it { "%d/%m/%Y" } else { "%d %b %Y" }).to_string();
    let (mut pages, mut y) = (vec![String::new()], 790.0f32);
    let mut line = |cells: &[(f32, bool, &str)], size: f32, bold: bool, gap: f32| {
        if y < 60.0 {
            pages.push(String::new());
            y = 790.0;
        }
        let Some(p) = pages.last_mut() else { return };
        for (x, right, t) in cells {
            let x = if *right { x - width(t, size) } else { *x };
            p.push_str(&format!("BT /F{} {size} Tf {x:.1} {y:.1} Td ({}) Tj ET\n", if bold { 2 } else { 1 }, show(t)));
        }
        if gap > 0.0 && size < 12.0 {
            p.push_str(&format!("0.8 G 45 {:.1} m 550 {:.1} l S\n", y - 5.0, y - 5.0));
        }
        y -= size + gap;
    };
    let ahead = stats::totals(&schedule::all(items, today, dates::year_ahead(today), today));
    line(&[(45.0, false, &format!("Finora Tracker, {}", day(today)))], 18.0, true, 10.0);
    line(&[(45.0, false, &format!("{}: {} {}, {} {}", l("Prossimi 12 mesi", "Next 12 months"), s.money(ahead.out), l("in uscita", "out"), s.money(ahead.income), l("in entrata", "in")))], 12.0, false, 14.0);
    let head = [(45.0, false, l("Nome", "Name")), (240.0, false, l("Tipo", "Type")), (330.0, false, l("Prossima", "Next due")), (470.0, true, l("Importo", "Amount")), (550.0, true, l("12 mesi", "12 months"))];
    line(&head, 10.0, true, 8.0);
    for i in items.iter().filter(|i| i.active(today)) {
        let kind = match (i.flow, i.kind) {
            (Flow::In, _) => l("Entrata", "Income"),
            (_, Kind::Subscription) => l("Abbonamento", "Subscription"),
            (_, Kind::Instalment) => l("Rate", "Instalments"),
            (_, Kind::Recurring) => l("Ricorrente", "Recurring"),
            (_, Kind::Single) => l("Singolo", "One-off"),
        };
        let Some(o) = i.next(today).or_else(|| i.overdue(today).into_iter().next()) else { continue };
        let due = if o.status == Status::Overdue { format!("{} (!)", day(o.due)) } else { day(o.due) };
        line(&[(45.0, false, &cut(&i.name, 36)), (240.0, false, kind), (330.0, false, &due), (470.0, true, &s.money(o.amount)), (550.0, true, &s.money(i.yearly(today, false)))], 10.0, false, 8.0);
    }

    let n = pages.len();
    let mut objs = vec![
        "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
        format!("<< /Type /Pages /Count {n} /Kids [{}] >>", (0..n).map(|i| format!("{} 0 R", 5 + i * 2)).collect::<Vec<_>>().join(" ")),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".into(),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>".into(),
    ];
    for (i, p) in pages.iter().enumerate() {
        objs.push(format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Resources << /Font << /F1 3 0 R /F2 4 0 R >> >> /Contents {} 0 R >>", 6 + i * 2));
        objs.push(format!("<< /Length {} >>\nstream\n{p}endstream", p.len()));
    }
    let (mut out, mut at) = (String::from("%PDF-1.4\n"), vec![]);
    for (i, o) in objs.iter().enumerate() {
        at.push(out.len());
        out.push_str(&format!("{} 0 obj\n{o}\nendobj\n", i + 1));
    }
    let xref = out.len();
    out.push_str(&format!("xref\n0 {}\n0000000000 65535 f \n", objs.len() + 1));
    for a in at {
        out.push_str(&format!("{a:010} 00000 n \n"));
    }
    out.push_str(&format!("trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n", objs.len() + 1));
    out.into_bytes()
}
