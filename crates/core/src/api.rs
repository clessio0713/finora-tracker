//! Contratto con l'interfaccia. L'elenco in [`commands!`] è l'unica fonte: da lì nascono i comandi Tauri
//! (`crates/app`) e la porta JSON usata dalle prove. Ogni comando ha argomenti e risposta con un tipo.
use crate::{calendar::{self, View}, dates::{self, Unit}, db::Db, email::{self, Found}, export, import, instalments::{self, Progress}, model::{Category, Flow, Item, Kind, Price, Rate}, money, notifications::{self, Notice}, schedule::{self, Occurrence, Status}, security, settings::{self, Settings}, stats, subscriptions::{self, Change, Tip}, Error, Result};
use chrono::{Duration, NaiveDate, NaiveDateTime};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::Path;

/// `nome(argomento: tipo, …) -> risposta;` Il commento in fondo dice cosa fa.
#[macro_export]
macro_rules! commands {
    ($run:ident) => {
        $run! {
            bootstrap() -> Bootstrap;                                   // stato iniziale: impostazioni, categorie, servizi noti
            overview() -> Overview;                                     // panoramica del mese
            items() -> Vec<Summary>;                                    // tutte le voci, riassunte
            item(id: String) -> ItemDetail;                             // una voce con storico e prossime scadenze
            save_item(form: ItemForm) -> Saved;                         // crea o modifica
            delete_item(id: String) -> Item;                            // restituisce la voce intera, per annullare
            restore_item(item: Item) -> ();                             // annulla un'eliminazione
            cancel_item(id: String, end: Option<NaiveDate>) -> ();      // disdetta, o riattivazione senza data
            set_price(id: String, from: NaiveDate, amount: String) -> ();
            delete_price(id: String, from: NaiveDate) -> ();
            pay(id: String, due: NaiveDate, paid_on: Option<NaiveDate>, amount: Option<String>) -> ();
            unpay(id: String, due: NaiveDate) -> ();
            settle(id: String) -> ();                                   // tutti i ritardi risultano saldati
            renew(id: String, due: Option<NaiveDate>, paid_on: NaiveDate, amount: String, update_price: bool) -> ();
            split(total: String, deposit: Option<String>, count: u32, start: NaiveDate, every: u32, unit: Unit) -> Vec<Rate>;
            calendar(view: View, date: NaiveDate) -> CalendarPage;
            stats(year: i32) -> stats::Year;
            compare(a_from: NaiveDate, a_to: NaiveDate, b_from: NaiveDate, b_to: NaiveDate) -> stats::Compare;
            save_settings(settings: Settings, budget: Option<String>) -> Settings;
            save_category(category: Category, budget: Option<String>) -> Vec<Category>;
            delete_category(id: String) -> Vec<Category>;               // le sue voci passano ad «Altro»
            read_email(text: String) -> EmailResult;                    // propone, non salva
            import_confirm(password: Option<String>, merge: bool) -> Imported;
            backups() -> Vec<String>;
            restore_backup(name: String) -> ();
            samples() -> ();
            remove_samples() -> ();
        }
    };
}

pub struct App {
    db: Db,
    /// File scelto dall'utente, in attesa di conferma.
    pending: Option<Vec<u8>>,
    clock: fn() -> NaiveDateTime,
}

/// Dati del modulo: gli importi arrivano come li ha scritti l'utente e diventano centesimi qui.
#[derive(Debug, Deserialize)]
pub struct ItemForm {
    #[serde(default)]
    pub id: String,
    pub name: String,
    pub kind: Kind,
    pub flow: Flow,
    pub category: String,
    #[serde(default)]
    pub amount: String,
    /// Se c'è, l'importo nuovo vale da questa data; altrimenti corregge anche il passato.
    pub price_from: Option<NaiveDate>,
    pub every: u32,
    pub unit: Unit,
    pub start: NaiveDate,
    pub count: Option<u32>,
    pub trial_end: Option<NaiveDate>,
    #[serde(default)]
    pub plan: Vec<FormRate>,
    pub autopay: bool,
    /// Per una voce nuova che parte nel passato: le scadenze già trascorse sono state pagate.
    #[serde(default)]
    pub already_paid: bool,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub cancel_url: String,
    #[serde(default)]
    pub low_use: bool,
    pub remind: Option<Vec<u16>>,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub icon: String,
}
#[derive(Debug, Deserialize)]
pub struct FormRate {
    pub due: NaiveDate,
    pub amount: String,
}

#[derive(Debug, Serialize)]
pub struct Bootstrap {
    pub today: NaiveDate,
    pub version: &'static str,
    pub settings: Settings,
    pub categories: Vec<Category>,
    /// Categorie di serie, che non si eliminano.
    pub builtin: Vec<&'static str>,
    pub widgets: &'static [&'static str],
    pub currencies: &'static [&'static str],
    /// Nome, sito, categoria.
    pub services: &'static [(&'static str, &'static str, &'static str)],
    pub count: usize,
    pub samples: bool,
}
#[derive(Debug, Serialize)]
pub struct Trial {
    pub date: NaiveDate,
    pub item: String,
    pub name: String,
}
#[derive(Debug, Serialize)]
pub struct Overview {
    pub month: NaiveDate,
    pub totals: stats::Totals,
    pub previous: stats::Totals,
    pub overdue: Vec<Occurrence>,
    pub upcoming: Vec<Occurrence>,
    pub trials: Vec<Trial>,
    pub budgets: Vec<stats::Budget>,
    pub forecast: Vec<stats::Month>,
    pub categories: Vec<(String, i64)>,
    pub changes: Vec<Change>,
    pub tips: Vec<Tip>,
}
#[derive(Debug, Serialize)]
pub struct Summary {
    pub id: String,
    pub name: String,
    pub kind: Kind,
    pub flow: Flow,
    pub category: String,
    pub every: u32,
    pub unit: Unit,
    pub count: Option<u32>,
    pub end: Option<NaiveDate>,
    pub trial_end: Option<NaiveDate>,
    pub autopay: bool,
    pub icon: String,
    pub price: i64,
    pub next: Option<Occurrence>,
    pub active: bool,
    pub overdue: usize,
    pub progress: Option<Progress>,
    pub yearly: i64,
}
#[derive(Debug, Serialize)]
pub struct ItemDetail {
    pub item: Item,
    pub summary: Summary,
    pub history: Vec<Occurrence>,
    pub ahead: Vec<Occurrence>,
    pub changes: Vec<Change>,
}
#[derive(Debug, Serialize)]
pub struct Saved {
    pub id: String,
}
#[derive(Debug, Serialize)]
pub struct CalendarPage {
    pub from: NaiveDate,
    pub to: NaiveDate,
    pub occurrences: Vec<Occurrence>,
    pub trials: Vec<Trial>,
    pub totals: stats::Totals,
}
#[derive(Debug, Serialize)]
pub struct EmailResult {
    pub found: Vec<Found>,
    /// Nomi dei file senza un importo riconoscibile.
    pub failed: Vec<String>,
}
#[derive(Debug, Serialize)]
pub struct Imported {
    pub count: usize,
}
#[derive(Debug, Serialize)]
pub struct ImportOffer {
    pub encrypted: bool,
    pub count: Option<usize>,
}

fn cents(s: &str) -> Result<i64> {
    money::parse(s).ok_or(Error::Invalid("amount"))
}
fn opt_cents(s: Option<String>) -> Result<Option<i64>> {
    s.filter(|s| !s.trim().is_empty()).map(|s| cents(&s)).transpose()
}
fn day(d: NaiveDate, field: &'static str) -> Result<NaiveDate> {
    dates::sane(d).then_some(d).ok_or(Error::Invalid(field))
}

impl App {
    pub fn open(dir: &Path) -> Result<App> {
        let app = App { db: Db::open(dir)?, pending: None, clock: || chrono::Local::now().naive_local() };
        // Una copia al giorno, al primo avvio.
        let today = app.today().format("%Y%m%d").to_string();
        if !app.db.items()?.is_empty() && !app.db.backups()?.iter().any(|b| b.starts_with(&today)) {
            app.db.backup("giornaliera")?;
        }
        Ok(app)
    }
    pub fn memory(clock: fn() -> NaiveDateTime) -> Result<App> {
        Ok(App { db: Db::memory()?, pending: None, clock })
    }
    pub fn with_clock(mut self, clock: fn() -> NaiveDateTime) -> App {
        self.clock = clock;
        self
    }
    pub fn db(&mut self) -> &mut Db {
        &mut self.db
    }
    fn today(&self) -> NaiveDate {
        (self.clock)().date()
    }
    /// I messaggi d'errore escono nella lingua scelta.
    pub fn italian(&self) -> bool {
        self.db.settings().unwrap_or_default().it()
    }

    // ---- Comandi ----

    pub fn bootstrap(&mut self) -> Result<Bootstrap> {
        let items = self.db.items()?;
        Ok(Bootstrap {
            today: self.today(), version: env!("CARGO_PKG_VERSION"), settings: self.db.settings()?, categories: self.db.categories()?, builtin: settings::BUILTIN.iter().map(|b| b.0).collect(), widgets: settings::WIDGETS, currencies: settings::CURRENCIES,
            services: subscriptions::SERVICES, count: items.len(), samples: items.iter().any(|i| i.sample),
        })
    }
    pub fn overview(&mut self) -> Result<Overview> {
        let today = self.today();
        let (items, s, cats) = (self.db.items()?, self.db.settings()?, self.db.categories()?);
        let first = dates::month_start(today);
        let month = schedule::all(&items, first, dates::month_end(today), today);
        let prev = schedule::all(&items, dates::months(first, -1), dates::plus(first, -1), today);
        let mut overdue: Vec<_> = items.iter().flat_map(|i| i.overdue(today)).collect();
        overdue.sort_by_key(|o| o.due);
        let (since, until) = (dates::months(today, -12), dates::months(today, 12));
        let mut changes: Vec<_> = items.iter().filter(|i| i.end.is_none()).flat_map(|i| i.changes()).filter(|c| (since..=until).contains(&c.from)).collect();
        changes.sort_by_key(|c| std::cmp::Reverse(c.from));
        Ok(Overview {
            month: first,
            totals: stats::totals(&month),
            previous: stats::totals(&prev),
            overdue,
            upcoming: schedule::all(&items, today, dates::plus(today, 30), today).into_iter().filter(|o| o.status != Status::Paid).collect(),
            trials: trials(&items, |t| t >= today),
            budgets: stats::budgets(&month, &cats, s.budget),
            forecast: stats::by_month(&items, first, 12, today),
            categories: stats::by_category(&month),
            changes,
            tips: subscriptions::tips(&items, today),
        })
    }
    pub fn items(&mut self) -> Result<Vec<Summary>> {
        let today = self.today();
        Ok(self.db.items()?.iter().map(|i| summary(i, today)).collect())
    }
    pub fn item(&mut self, id: String) -> Result<ItemDetail> {
        let today = self.today();
        let i = self.db.item(&id)?;
        let history = i.history(today).into_iter().take(400).collect();
        let ahead = i.dues(today).map(|(n, d)| i.occurrence(n, d, today)).filter(|o| o.status != Status::Paid).take(if i.count.is_some() { 600 } else { 6 }).collect();
        Ok(ItemDetail { summary: summary(&i, today), history, ahead, changes: i.changes(), item: i })
    }
    pub fn delete_item(&mut self, id: String) -> Result<Item> {
        let i = self.db.item(&id)?;
        self.db.remove(&i.id)?;
        Ok(i)
    }
    pub fn restore_item(&mut self, item: Item) -> Result<()> {
        let i = item.validated()?;
        if self.db.item(&i.id).is_ok() {
            return Err(Error::Invalid("id"));
        }
        self.db.put(&i)
    }
    pub fn cancel_item(&mut self, id: String, end: Option<NaiveDate>) -> Result<()> {
        let end = end.map(|d| day(d, "end")).transpose()?;
        self.edit(&id, |i| {
            i.end = end;
            Ok(())
        })
    }
    pub fn set_price(&mut self, id: String, from: NaiveDate, amount: String) -> Result<()> {
        let (from, amount) = (day(from, "from")?, cents(&amount)?);
        self.edit(&id, |i| i.set_price(from, amount))
    }
    pub fn delete_price(&mut self, id: String, from: NaiveDate) -> Result<()> {
        self.edit(&id, |i| {
            // Il prezzo di partenza non si toglie: senza, la voce non avrebbe importo.
            let n = i.prices.iter().skip(1).position(|p| p.from == from).ok_or(Error::NotFound)?;
            i.prices.remove(n + 1);
            Ok(())
        })
    }
    pub fn pay(&mut self, id: String, due: NaiveDate, paid_on: Option<NaiveDate>, amount: Option<String>) -> Result<()> {
        let (paid_on, amount) = (paid_on.unwrap_or(self.today()), opt_cents(amount)?);
        self.edit(&id, |i| i.pay(due, paid_on, amount))
    }
    pub fn unpay(&mut self, id: String, due: NaiveDate) -> Result<()> {
        self.edit(&id, |i| i.unpay(due))
    }
    pub fn settle(&mut self, id: String) -> Result<()> {
        let today = self.today();
        self.edit(&id, |i| {
            i.settled_until = Some(today);
            Ok(())
        })
    }
    /// Pagamento riconosciuto da un'email, con l'eventuale nuovo prezzo.
    pub fn renew(&mut self, id: String, due: Option<NaiveDate>, paid_on: NaiveDate, amount: String, update_price: bool) -> Result<()> {
        let (paid_on, amount) = (day(paid_on, "paid_on")?, cents(&amount)?);
        self.edit(&id, |i| {
            if update_price {
                i.set_price(due.unwrap_or(paid_on), amount)?;
            }
            due.map_or(Ok(()), |d| i.pay(d, paid_on, Some(amount)))
        })
    }
    pub fn split(&mut self, total: String, deposit: Option<String>, count: u32, start: NaiveDate, every: u32, unit: Unit) -> Result<Vec<Rate>> {
        instalments::split(cents(&total)?, opt_cents(deposit)?.unwrap_or(0), count, day(start, "start")?, every, unit)
    }
    pub fn calendar(&mut self, view: View, date: NaiveDate) -> Result<CalendarPage> {
        let (from, to) = calendar::range(view, day(date, "date")?);
        let items = self.db.items()?;
        let occurrences = schedule::all(&items, from, to, self.today());
        Ok(CalendarPage { from, to, trials: trials(&items, |t| (from..=to).contains(&t)), totals: stats::totals(&occurrences), occurrences })
    }
    pub fn stats(&mut self, year: i32) -> Result<stats::Year> {
        stats::year(&self.db.items()?, year, self.today())
    }
    pub fn compare(&mut self, a_from: NaiveDate, a_to: NaiveDate, b_from: NaiveDate, b_to: NaiveDate) -> Result<stats::Compare> {
        for d in [a_from, a_to, b_from, b_to] {
            day(d, "period")?;
        }
        if a_from > a_to || b_from > b_to {
            return Err(Error::Invalid("period"));
        }
        Ok(stats::compare(&self.db.items()?, (a_from, a_to), (b_from, b_to), self.today()))
    }
    /// Senza `budget` resta quello in `settings`; un testo vuoto lo toglie.
    pub fn save_settings(&mut self, mut settings: Settings, budget: Option<String>) -> Result<Settings> {
        if budget.is_some() {
            settings.budget = opt_cents(budget)?;
        }
        let s = settings.validated()?;
        self.db.save_settings(&s)?;
        Ok(s)
    }
    pub fn save_category(&mut self, mut category: Category, budget: Option<String>) -> Result<Vec<Category>> {
        category.budget = opt_cents(budget)?;
        self.db.save_category(&category.validated()?)?;
        self.db.categories()
    }
    pub fn delete_category(&mut self, id: String) -> Result<Vec<Category>> {
        self.db.remove_category(&id)?;
        self.db.categories()
    }
    pub fn read_email(&mut self, text: String) -> Result<EmailResult> {
        self.read_emails(&[(String::new(), text.into_bytes())])
    }
    pub fn import_confirm(&mut self, password: Option<String>, merge: bool) -> Result<Imported> {
        let bytes = self.pending.clone().ok_or(Error::NotFound)?;
        let count = import::parse(&bytes, password.as_deref())?.apply(&mut self.db, merge)?;
        self.pending = None;
        Ok(Imported { count })
    }
    pub fn backups(&mut self) -> Result<Vec<String>> {
        self.db.backups()
    }
    pub fn restore_backup(&mut self, name: String) -> Result<()> {
        self.db.restore_backup(&name)
    }
    pub fn samples(&mut self) -> Result<()> {
        let v = samples(self.today())?;
        self.db.put_all(&v)
    }
    pub fn remove_samples(&mut self) -> Result<()> {
        self.db.remove_samples()
    }

    fn edit(&mut self, id: &str, f: impl FnOnce(&mut Item) -> Result<()>) -> Result<()> {
        let mut i = self.db.item(id)?;
        f(&mut i)?;
        self.db.put(&i.validated()?)
    }

    pub fn save_item(&mut self, form: ItemForm) -> Result<Saved> {
        let (f, today) = (form, self.today());
        // Prima il nome: è il campo più in alto del modulo.
        if f.name.trim().is_empty() {
            return Err(Error::Invalid("name"));
        }
        let old = if f.id.is_empty() { None } else { Some(self.db.item(&f.id)?) };
        let plan = f.plan.into_iter().map(|r| Ok(Rate { due: r.due, amount: cents(&r.amount)? })).collect::<Result<Vec<_>>>()?;
        let mut item = Item {
            id: f.id, name: f.name, kind: f.kind, flow: f.flow, category: f.category, every: f.every, unit: f.unit, start: f.start, count: f.count, trial_end: f.trial_end,
            autopay: f.autopay, url: f.url, cancel_url: f.cancel_url, low_use: f.low_use, remind: f.remind, note: f.note, icon: f.icon, sample: false,
            end: None, prices: vec![], plan, settled_until: None, payments: vec![],
        };
        if item.plan.is_empty() || item.kind != Kind::Instalment {
            item.plan.clear();
            let amount = cents(&f.amount)?;
            item.prices = vec![Price { from: item.start, amount }];
            if let Some(o) = old.as_ref().filter(|o| o.plan.is_empty()) {
                if let Some(from) = f.price_from {
                    item.prices = o.prices.clone();
                    item.set_price(from, amount)?;
                } else if amount == current_price(o, today) {
                    item.prices = o.prices.clone();
                }
            }
        }
        match old {
            Some(o) => {
                item.settled_until = if o.autopay && !item.autopay { Some(today) } else { o.settled_until };
                item.end = o.end;
                item.payments = o.payments;
            }
            None if !item.autopay && f.already_paid => item.settled_until = Some(today),
            None => {}
        }
        let item = item.validated()?;
        self.db.put(&item)?;
        Ok(Saved { id: item.id })
    }

    // ---- Funzioni usate dal guscio (Tauri o server di prova), che legge e scrive i file ----

    pub fn export(&self, what: export::What, password: Option<&str>, kind: Option<Kind>) -> Result<export::File> {
        export::file(&self.db, what, password, kind, self.today())
    }
    /// Controlla il file scelto e dice cosa contiene; per applicarlo serve `import_confirm`.
    pub fn offer_import(&mut self, bytes: Vec<u8>) -> Result<ImportOffer> {
        let encrypted = security::is_encrypted(&bytes);
        let count = if encrypted { None } else { Some(import::parse(&bytes, None)?.items.len()) };
        self.pending = Some(bytes);
        Ok(ImportOffer { encrypted, count })
    }
    pub fn read_emails(&self, files: &[(String, Vec<u8>)]) -> Result<EmailResult> {
        let (items, today) = (self.db.items()?, self.today());
        let mut r = EmailResult { found: vec![], failed: vec![] };
        for (name, bytes) in files {
            match email::read(bytes, &items, today) {
                Some(f) => r.found.push(f),
                None => r.failed.push(name.clone()),
            }
        }
        Ok(r)
    }
    /// Avvisi da mostrare adesso (computer). Ognuno esce una volta sola.
    pub fn notices_now(&self) -> Result<Vec<Notice>> {
        let now = (self.clock)();
        let mut out = vec![];
        for n in notifications::plan(&self.db.items()?, &self.db.settings()?, now - Duration::days(61), now, now.date()) {
            if n.until >= now.date() && !self.db.was_notified(&n.key)? {
                self.db.mark_notified(&n.key, now.date())?;
                // Più avvisi persi per la stessa scadenza: basta l'ultimo.
                let same = |k: &str| k.rsplit_once('|').map(|x| x.0.to_string());
                out.retain(|o: &Notice| same(&o.key) != same(&n.key));
                out.push(n);
            }
        }
        Ok(out)
    }
    /// Avvisi da affidare al sistema (telefono), i primi 60 dei prossimi due mesi.
    pub fn notices_ahead(&self) -> Result<Vec<Notice>> {
        let now = (self.clock)();
        Ok(notifications::plan(&self.db.items()?, &self.db.settings()?, now, now + Duration::days(60), now.date()).into_iter().take(60).collect())
    }
}

macro_rules! dispatch {
    ($($name:ident($($arg:ident: $ty:ty),*) -> $ret:ty;)*) => {
        impl App {
            /// La stessa API in JSON, per il server di prova e i test. L'app usa i comandi Tauri tipizzati.
            pub fn call(&mut self, cmd: &str, args: &Value) -> Result<Value> {
                $({
                    #[derive(Deserialize)]
                    struct Args { $($arg: $ty),* }
                    if cmd == stringify!($name) {
                        let Args { $($arg),* } = serde_json::from_value(args.clone()).map_err(|_| Error::Invalid("arguments"))?;
                        let out: $ret = self.$name($($arg),*)?;
                        return Ok(serde_json::to_value(out)?);
                    }
                })*
                Err(Error::Invalid("command"))
            }
        }
    };
}
commands!(dispatch);

fn trials(items: &[Item], when: impl Fn(NaiveDate) -> bool) -> Vec<Trial> {
    items.iter().filter(|i| i.end.is_none()).filter_map(|i| i.trial_end.filter(|t| when(*t)).map(|date| Trial { date, item: i.id.clone(), name: i.name.clone() })).collect()
}
fn current_price(i: &Item, today: NaiveDate) -> i64 {
    let next = i.dues(today).next();
    next.map_or_else(|| i.price_at(0, today), |(n, d)| i.price_at(n, d))
}
fn summary(i: &Item, today: NaiveDate) -> Summary {
    Summary {
        id: i.id.clone(), name: i.name.clone(), kind: i.kind, flow: i.flow, category: i.category.clone(), every: i.every, unit: i.unit, count: i.count, end: i.end, trial_end: i.trial_end, autopay: i.autopay, icon: i.icon.clone(),
        price: current_price(i, today), next: i.next(today), active: i.active(today), overdue: i.overdue(today).len(), progress: i.progress(today), yearly: i.yearly(today, false),
    }
}

fn samples(today: NaiveDate) -> Result<Vec<Item>> {
    let make = |name: &str, kind, category: &str, amount, every, in_days, past: i32| Item {
        id: String::new(), name: name.into(), kind, flow: Flow::Out, category: category.into(), every, unit: Unit::M,
        start: dates::months(dates::plus(today, in_days), -(every as i32) * past), count: None, end: None, trial_end: None, prices: vec![], plan: vec![], autopay: true, settled_until: None,
        url: String::new(), cancel_url: String::new(), low_use: false, remind: None, note: String::new(), icon: String::new(), sample: true, payments: vec![],
    }
    .priced(amount);
    use Kind::*;
    let mut v = vec![
        make("Cineteca Plus", Subscription, "video", 1299, 1, 3, 14),
        Item { low_use: true, ..make("SerieBox", Subscription, "video", 899, 1, 9, 6) },
        make("Ondaradio", Subscription, "music", 1099, 1, 5, 20),
        make("Nuvola 200 GB", Subscription, "cloud", 2999, 12, 21, 1),
        Item { trial_end: Some(dates::plus(today, 6)), ..make("Palestra Centro", Subscription, "fitness", 3900, 1, 6, 0) },
        Item { count: Some(6), ..make("Lavatrice", Instalment, "home", 6650, 1, 9, 2) },
        Item { count: Some(12), ..make("Telefono", Instalment, "shopping", 3325, 1, 16, 7) },
        Item { autopay: false, settled_until: Some(dates::plus(today, -10)), ..make("Affitto", Recurring, "home", 65000, 1, -2, 12) },
        Item { autopay: false, ..make("Dentista", Single, "health", 12000, 1, 12, 0) },
        Item { flow: Flow::In, ..make("Stipendio", Recurring, "salary", 165000, 1, 4, 12) },
    ];
    let from = dates::months(v[0].start, 12);
    v[0].set_price(from, 1499)?;
    v.into_iter().map(Item::validated).collect()
}
impl Item {
    fn priced(mut self, amount: i64) -> Item {
        self.prices = vec![Price { from: self.start, amount }];
        self
    }
}
