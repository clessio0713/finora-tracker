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

/// Categorie di serie: le prime dodici sono quelle della versione 1. Tinte dal ciano al viola, leggibili con testo
/// bianco sopra (4,5:1) e distinguibili dallo sfondo scuro (3:1).
pub const BUILTIN: &[(&str, Flow, &str)] = &[
    ("video", Flow::Out, "#0f7cb3"), ("music", Flow::Out, "#7454d4"), ("software", Flow::Out, "#3269e2"), ("cloud", Flow::Out, "#0c8097"),
    ("games", Flow::Out, "#894ad2"), ("news", Flow::Out, "#1e70cf"), ("fitness", Flow::Out, "#0b8379"), ("home", Flow::Out, "#545fd4"),
    ("phone", Flow::Out, "#1a75b6"), ("insurance", Flow::Out, "#6661f2"), ("shopping", Flow::Out, "#ac31c5"), ("other", Flow::Out, "#657092"),
    ("bills", Flow::Out, "#206fed"), ("food", Flow::Out, "#1f777a"), ("transport", Flow::Out, "#167a9b"), ("health", Flow::Out, "#e01279"), ("taxes", Flow::Out, "#9840cf"),
    ("salary", Flow::In, "#137c86"), ("refund", Flow::In, "#0b8470"), ("other_in", Flow::In, "#2c6eb0"),
];
pub fn builtin_categories() -> Vec<Category> {
    BUILTIN.iter().map(|(id, flow, color)| Category { id: id.to_string(), name: String::new(), flow: *flow, color: color.to_string(), budget: None }).collect()
}
