/// Importi sempre in centesimi interi.
pub const MAX: i64 = 10_000_000_000;

pub fn valid(c: i64) -> bool {
    (1..=MAX).contains(&c)
}

/// Accetta 1.234,56 / 1,234.56 / 12,99 / 12. `None` se non è un importo positivo.
pub fn parse(s: &str) -> Option<i64> {
    let s: String = s.chars().filter(|c| !c.is_whitespace() && *c != '\'' && *c != '’').collect();
    if !s.starts_with(|c: char| c.is_ascii_digit()) || !s.chars().all(|c| c.is_ascii_digit() || c == '.' || c == ',') {
        return None;
    }
    let (whole, dec) = match s.rfind(['.', ',']) {
        Some(i) if (1..=2).contains(&(s.len() - i - 1)) => (&s[..i], &s[i + 1..]),
        _ => (&s[..], ""),
    };
    let groups: Vec<&str> = whole.split(['.', ',']).collect();
    if groups.len() > 1 && (groups[0].is_empty() || groups[0].len() > 3 || groups[1..].iter().any(|g| g.len() != 3)) {
        return None;
    }
    let units: i64 = groups.concat().parse().ok()?;
    let cents: i64 = format!("{dec:0<2}").parse().ok()?;
    let v = units.checked_mul(100)?.checked_add(cents)?;
    valid(v).then_some(v)
}

pub fn format(cents: i64, cur: &str, it: bool) -> String {
    let (thousands, dec) = if it { ('.', ',') } else { (',', '.') };
    let units = (cents.abs() / 100).to_string();
    let mut n = String::new();
    for (i, c) in units.chars().enumerate() {
        if i > 0 && (units.len() - i).is_multiple_of(3) {
            n.push(thousands);
        }
        n.push(c);
    }
    let sign = if cents < 0 { "-" } else { "" };
    let sym = match cur {
        "EUR" => "€",
        "USD" => "$",
        "GBP" => "£",
        c => c,
    };
    let n = format!("{sign}{n}{dec}{:02}", cents.abs() % 100);
    if it {
        format!("{n} {sym}")
    } else if sym.len() == 3 && sym != "€" {
        format!("{sym} {n}")
    } else {
        format!("{sym}{n}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parses() {
        for (s, v) in [("1.234,56", Some(123456)), ("1,234.56", Some(123456)), ("12,9", Some(1290)), ("12", Some(1200)), ("1.234", Some(123400)), ("0,29", Some(29)), ("1 234,50", Some(123450)),
            ("0", None), ("-5", None), ("abc", None), ("", None), ("1,2,3", None), ("99999999999999999999", None), (",50", None), ("12.", None)] {
            assert_eq!(parse(s), v, "{s}");
        }
    }
    #[test]
    fn formats() {
        assert_eq!(format(123456789, "EUR", true), "1.234.567,89 €");
        assert_eq!(format(-5, "EUR", false), "€-0.05");
        assert_eq!(format(100000, "CHF", false), "CHF 1,000.00");
    }
}
