use crate::{model::{check_remind, valid_color, Category, Flow}, money, Error, Result};
use serde::{Deserialize, Serialize};

/// Riquadri della panoramica, nell'ordine iniziale.
pub const WIDGETS: &[&str] = &["month", "overdue", "upcoming", "budget", "forecast", "categories", "prices", "tips"];
pub const CURRENCIES: &[&str] = &["EUR", "USD", "GBP", "CHF"];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub lang: String,
    pub currency: String,
    pub theme: String,
    pub accent: String,
    pub notify: bool,
    /// Giorni di anticipo, dal più lontano; 0 = il giorno stesso.
    pub remind: Vec<u16>,
    pub remind_hour: u8,
    pub budget: Option<i64>,
    /// Riquadri visibili, in ordine.
    pub widgets: Vec<String>,
}
impl Default for Settings {
    fn default() -> Self {
        Settings { lang: "it".into(), currency: "EUR".into(), theme: "dark".into(), accent: "#2563eb".into(), notify: true, remind: vec![3, 0], remind_hour: 9, budget: None, widgets: WIDGETS.iter().map(|s| s.to_string()).collect() }
    }
}
impl Settings {
    pub fn validated(mut self) -> Result<Settings> {
        check_remind(&mut self.remind)?;
        let ok = ["it", "en"].contains(&&*self.lang) && CURRENCIES.contains(&&*self.currency) && ["auto", "light", "dark"].contains(&&*self.theme) && valid_color(&self.accent) && self.remind_hour < 24 && self.budget.is_none_or(money::valid);
        if !ok {
            return Err(Error::Invalid("settings"));
        }
        let mut seen = vec![];
        for w in self.widgets {
            if WIDGETS.contains(&&*w) && !seen.contains(&w) {
                seen.push(w);
            }
        }
        self.widgets = seen;
        Ok(self)
    }
    pub fn it(&self) -> bool {
        self.lang == "it"
    }
    pub fn money(&self, c: i64) -> String {
        money::format(c, &self.currency, self.it())
    }
}

/// Categorie di serie: le prime dodici sono quelle della versione 1. Una tinta viva per ognuna, leggibile con
/// il bianco sopra (4,5:1) e distinguibile dallo sfondo scuro (3:1).
pub const BUILTIN: &[(&str, Flow, &str)] = &[
    ("video", Flow::Out, "#e61d1d"), ("music", Flow::Out, "#c31fdc"), ("software", Flow::Out, "#336dec"), ("cloud", Flow::Out, "#097cb1"),
    ("games", Flow::Out, "#8b53ec"), ("news", Flow::Out, "#ae6109"), ("fitness", Flow::Out, "#d3420d"), ("home", Flow::Out, "#0b8558"),
    ("phone", Flow::Out, "#6464e9"), ("insurance", Flow::Out, "#0c818e"), ("shopping", Flow::Out, "#dd1981"), ("other", Flow::Out, "#687590"),
    ("bills", Flow::Out, "#996c04"), ("food", Flow::Out, "#508217"), ("transport", Flow::Out, "#0b8377"), ("health", Flow::Out, "#e51747"), ("taxes", Flow::Out, "#a6653f"),
    ("salary", Flow::In, "#13863d"), ("refund", Flow::In, "#0f8469"), ("other_in", Flow::In, "#27862a"),
];
/// Colori di serie delle versioni precedenti: chi non li aveva cambiati riceve quelli nuovi.
const OLD_COLORS: &[(&str, &str)] = &[
    ("video", "#0f7cb3"),
    ("music", "#7454d4"),
    ("software", "#3269e2"),
    ("cloud", "#0c8097"),
    ("games", "#894ad2"),
    ("news", "#1e70cf"),
    ("fitness", "#0b8379"),
    ("home", "#545fd4"),
    ("phone", "#1a75b6"),
    ("insurance", "#6661f2"),
    ("shopping", "#ac31c5"),
    ("other", "#657092"),
    ("bills", "#206fed"),
    ("food", "#1f777a"),
    ("transport", "#167a9b"),
    ("health", "#e01279"),
    ("taxes", "#9840cf"),
    ("salary", "#137c86"),
    ("refund", "#0b8470"),
    ("other_in", "#2c6eb0"),
];
pub fn refresh_color(c: &mut Category) {
    if let Some(b) = BUILTIN.iter().find(|b| b.0 == c.id).filter(|_| OLD_COLORS.contains(&(c.id.as_str(), c.color.as_str()))) {
        c.color = b.2.into();
    }
}
pub fn builtin_categories() -> Vec<Category> {
    BUILTIN.iter().map(|(id, flow, color)| Category { id: id.to_string(), name: String::new(), flow: *flow, color: color.to_string(), budget: None }).collect()
}
