//! Legge sul dispositivo le conferme di pagamento e propone una voce, senza inviare niente.
use crate::{dates::{self, Unit}, model::{Item, Kind}, money, subscriptions::same_service};
use chrono::NaiveDate;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct Found {
    pub name: String,
    pub kind: Kind,
    pub amount: i64,
    pub currency: String,
    pub every: u32,
    pub unit: Unit,
    /// Primo pagamento (per le rate, risale alla prima).
    pub start: NaiveDate,
    pub count: Option<u32>,
    /// Data del pagamento descritto dall'email.
    pub paid_on: NaiveDate,
    pub renewal: Option<Renewal>,
}
/// L'email riguarda una voce già presente.
#[derive(Debug, Clone, Serialize)]
pub struct Renewal {
    pub item: String,
    pub name: String,
    /// Scadenza a cui si riferisce il pagamento.
    pub due: Option<NaiveDate>,
    pub old: i64,
}

#[allow(clippy::expect_used)] // espressioni fisse, tutte provate nei test
mod patterns {
    use regex::Regex;
    use std::sync::LazyLock;
    macro_rules! re {
        ($n:ident, $r:expr) => {
            pub static $n: LazyLock<Regex> = LazyLock::new(|| Regex::new($r).expect("espressione provata nei test"));
        };
    }
    re!(AMOUNT, r"(?i)(€|\$|£|\b(?:EUR|USD|GBP|CHF)\b)\s?(\d[\d.,]*\d|\d)|(\d[\d.,]*\d|\d)\s?(€|\$|£|\b(?:EUR|USD|GBP|CHF)\b)");
    re!(GOOD, r"(?i)total|importo|amount|hai pagato|you paid|you sent|hai inviato|addebit|charged");
    re!(BAD, r"(?i)subtotal|\biva\b|\bvat\b|\btax\b|sconto|discount|spedizione|shipping|risparmi|you saved");
    re!(PART, r"(?i)(?:rata|pagamento|payment|instal?lment)\s*(?:n\.?\s*)?(\d{1,2})\s*(?:di|of|/|su)\s*(\d{1,2})\b");
    re!(MANY, r"(?i)\b(\d{1,2})\s+(?:rate|instal?lments)\b");
    re!(WEEKLY, r"(?i)settimanal|weekly|per week|/week");
    re!(YEARLY, r"(?i)\bannual|\byearly|all'anno|per year|/anno\b|/year\b|\b1 anno");
    re!(HALF, r"(?i)semestral|\b6 mesi|\b6 months");
    re!(QUARTER, r"(?i)trimestral|quarterly|\b3 mesi|\b3 months");
    re!(WHO1, r"(?i)(?:abbonamento|subscription|iscrizione)\s+(?:a|to)\s+([^\n.,;:!()]{2,40})");
    re!(WHO2, r"(?i)(?:hai (?:pagato|inviato)|you (?:paid|sent)|pagamento|payment)\b[^\n]{0,40}?\s(?:a|to)\s+([^\n.,;:!()]{2,40})");
    re!(WHO3, r"(?im)^(?:commerciante|venditore|merchant|seller)\s*:?\s*([^\n]{2,40})");
    re!(D_ISO, r"\b(20\d\d)-(\d\d)-(\d\d)\b");
    re!(D_NUM, r"\b(\d{1,2})[/.](\d{1,2})[/.](20\d\d)\b");
    re!(D_DMY, r"(?i)\b(\d{1,2})\s+([a-z]{3,9})\.?,?\s+(20\d\d)\b");
    re!(D_MDY, r"(?i)\b([a-z]{3,9})\.?\s+(\d{1,2}),?\s+(20\d\d)\b");
    re!(HEADER, r"(?im)^(from|subject|mime-version|content-type):");
}
use patterns::*;

fn month(w: &str) -> Option<u32> {
    const IT: [&str; 12] = ["gen", "feb", "mar", "apr", "mag", "giu", "lug", "ago", "set", "ott", "nov", "dic"];
    const EN: [&str; 12] = ["jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec"];
    let k = w.get(..3)?.to_lowercase();
    IT.iter().position(|m| *m == k).or_else(|| EN.iter().position(|m| *m == k)).map(|i| i as u32 + 1)
}
fn find_date(t: &str) -> Option<NaiveDate> {
    let ymd = |y: &str, m: u32, d: &str| NaiveDate::from_ymd_opt(y.parse().ok()?, m, d.parse().ok()?);
    D_ISO.captures(t).and_then(|c| ymd(&c[1], c[2].parse().ok()?, &c[3]))
        .or_else(|| D_NUM.captures(t).and_then(|c| ymd(&c[3], c[2].parse().ok()?, &c[1])))
        .or_else(|| D_DMY.captures_iter(t).find_map(|c| ymd(&c[3], month(&c[2])?, &c[1])))
        .or_else(|| D_MDY.captures_iter(t).find_map(|c| ymd(&c[3], month(&c[1])?, &c[2])))
}

pub fn read(raw: &[u8], items: &[Item], today: NaiveDate) -> Option<Found> {
    let head = String::from_utf8_lossy(&raw[..raw.len().min(20_000)]);
    let (mut text, mut sender, mut subject, mut sent) = (String::from_utf8_lossy(raw).into_owned(), String::new(), String::new(), None);
    if HEADER.find_iter(&head).count() >= 2 {
        if let Some(m) = mail_parser::MessageParser::default().parse(raw) {
            subject = m.subject().unwrap_or_default().to_string();
            let from = m.from().and_then(|a| a.first());
            sender = from.and_then(|a| a.name()).unwrap_or_default().to_string();
            sent = m.date().and_then(|d| NaiveDate::from_ymd_opt(d.year.into(), d.month.into(), d.day.into()));
            text = format!("{subject}\n{}", m.body_text(0).unwrap_or_default());
        }
    }
    let lines: Vec<String> = text.lines().map(|l| l.split_whitespace().collect::<Vec<_>>().join(" ")).filter(|l| !l.is_empty()).collect();
    let t = lines.join("\n");

    let mut best: Option<(i32, i64, String)> = None;
    for (i, l) in lines.iter().enumerate() {
        let prev = if i > 0 { lines[i - 1].as_str() } else { "" };
        for c in AMOUNT.captures_iter(l) {
            let Some(amount) = money::parse(c.get(2).or(c.get(3))?.as_str()) else { continue };
            let sym = c.get(1).or(c.get(4))?.as_str().to_uppercase();
            // Conta solo il testo prima dell'importo: su una riga sola possono starci subtotale e totale.
            let before = &l[..c.get(0)?.start()];
            let label = AMOUNT.find_iter(before).last().map_or(before, |m| &before[m.end()..]);
            // La parola «totale» sta spesso nella riga prima.
            let near = if label.trim().is_empty() { format!("{prev} {l}") } else { label.to_string() };
            let score = if BAD.is_match(&near) { -2 } else if GOOD.is_match(&near) { 2 } else { 0 };
            if best.as_ref().is_none_or(|b| score > b.0) {
                let cur = match &*sym { "€" => "EUR", "$" => "USD", "£" => "GBP", s => s }.to_string();
                best = Some((score, amount, cur));
            }
        }
    }
    let (_, amount, currency) = best?;

    let num = |c: &regex::Captures, i: usize| c[i].parse::<u32>().unwrap_or(0);
    let (part, count) = PART.captures(&t).map(|c| (num(&c, 1), num(&c, 2))).or_else(|| MANY.captures(&t).map(|c| (1, num(&c, 1)))).unwrap_or((1, 0));
    let inst = count >= 2 && (1..=count).contains(&part);
    let unit = if WEEKLY.is_match(&t) { Unit::W } else { Unit::M };
    let every = if unit == Unit::W || inst { 1 } else if YEARLY.is_match(&t) { 12 } else if HALF.is_match(&t) { 6 } else if QUARTER.is_match(&t) { 3 } else { 1 };
    let who = [&*WHO1, &*WHO2, &*WHO3].iter().find_map(|r| r.captures(&t)).map(|c| c[1].trim().to_string());
    let name: String = who.or(Some(sender).filter(|s| !s.is_empty())).unwrap_or(subject).chars().take(60).collect();
    let paid_on = sent.or_else(|| find_date(&t)).filter(|d| dates::sane(*d)).unwrap_or(today);
    let start = if inst { if unit == Unit::W { dates::plus(paid_on, -7 * i64::from(part - 1)) } else { dates::months(paid_on, 1 - part as i32) } } else { paid_on };

    let renewal = items.iter().filter(|i| i.end.is_none() && same_service(&i.name, &name)).min_by_key(|i| (i.kind == Kind::Instalment) != inst).map(|i| {
        // La scadenza più vicina al pagamento, entro dieci giorni.
        let near = i.dues(dates::plus(paid_on, -10)).take_while(|(_, d)| *d <= dates::plus(paid_on, 10)).min_by_key(|(_, d)| (*d - paid_on).num_days().abs());
        Renewal { item: i.id.clone(), name: i.name.clone(), due: near.map(|(_, d)| d), old: near.map_or_else(|| i.price_at(0, paid_on), |(n, d)| i.price_at(n, d)) }
    });
    Some(Found { name, kind: if inst { Kind::Instalment } else { Kind::Subscription }, amount, currency, every, unit, start, count: inst.then_some(count), paid_on, renewal })
}

#[cfg(test)]
mod tests {
    /// Le espressioni sono fisse: se si compilano qui, si compilano sempre.
    #[test]
    fn espressioni_valide() {
        use super::patterns::*;
        for r in [&AMOUNT, &GOOD, &BAD, &PART, &MANY, &WEEKLY, &YEARLY, &HALF, &QUARTER, &WHO1, &WHO2, &WHO3, &D_ISO, &D_NUM, &D_DMY, &D_MDY, &HEADER] {
            std::sync::LazyLock::force(r);
        }
    }
}
