use crate::{dates::Unit, model::{Category, Flow, Item, Kind, Payment, Price, Rate}, settings::{self, Settings}, Error, Result};
use chrono::NaiveDate;
use rusqlite::{params, Connection, OptionalExtension, Row, Transaction};
use std::{collections::HashMap, path::{Path, PathBuf}};

/// Una migrazione pubblicata non si modifica più: se ne aggiunge un'altra in fondo.
const MIGRATIONS: &[&str] = &[include_str!("../migrations/0001_base.sql"), include_str!("../migrations/0002_notifiche.sql"), include_str!("../migrations/0003_colori.sql"), include_str!("../migrations/0004_icone.sql")];
const KEEP_BACKUPS: usize = 10;

pub struct Db {
    con: Connection,
    dir: Option<PathBuf>,
}

/// Testo di un enum; vuoto se non lo fosse, e i vincoli CHECK dello schema lo rifiutano.
fn enum_text<T: serde::Serialize>(v: &T) -> String {
    serde_json::to_value(v).ok().and_then(|v| v.as_str().map(String::from)).unwrap_or_default()
}
fn enum_from<T: serde::de::DeserializeOwned>(r: &Row, i: usize) -> rusqlite::Result<T> {
    let s: String = r.get(i)?;
    serde_json::from_value(s.into()).map_err(|e| rusqlite::Error::FromSqlConversionFailure(i, rusqlite::types::Type::Text, Box::new(e)))
}

impl Db {
    pub fn open(dir: &Path) -> Result<Db> {
        std::fs::create_dir_all(dir)?;
        let file = dir.join("finora.db");
        let existed = file.exists();
        let con = Connection::open(&file)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700))?;
            std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o600))?;
        }
        Db { con, dir: Some(dir.to_path_buf()) }.prepare(existed)
    }
    pub fn memory() -> Result<Db> {
        Db { con: Connection::open_in_memory()?, dir: None }.prepare(false)
    }
    fn prepare(mut self, existed: bool) -> Result<Db> {
        self.con.busy_timeout(std::time::Duration::from_secs(5))?;
        self.con.pragma_update(None, "foreign_keys", true)?;
        // WAL: una lettura non aspetta una scrittura. In memoria non esiste e SQLite lo ignora.
        self.con.pragma_update_and_check(None, "journal_mode", "WAL", |_| Ok(()))?;
        let have = self.version()?;
        if have > MIGRATIONS.len() {
            return Err(Error::TooNew);
        }
        if existed && have > 0 && have < MIGRATIONS.len() {
            self.backup("migrazione")?;
        }
        for (i, sql) in MIGRATIONS.iter().enumerate().skip(have) {
            let tx = self.con.transaction()?;
            tx.execute_batch(sql)?;
            tx.pragma_update(None, "user_version", i as i64 + 1)?;
            tx.commit()?;
        }
        if have == 0 {
            let tx = self.con.transaction()?;
            write_categories(&tx, &settings::builtin_categories())?;
            tx.commit()?;
        }
        Ok(self)
    }
    pub fn version(&self) -> Result<usize> {
        Ok(self.con.pragma_query_value(None, "user_version", |r| r.get::<_, i64>(0))? as usize)
    }

    pub fn settings(&self) -> Result<Settings> {
        let j: Option<String> = self.con.query_row("SELECT json FROM settings", [], |r| r.get(0)).optional()?;
        Ok(j.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default())
    }
    pub fn save_settings(&self, s: &Settings) -> Result<()> {
        write_settings(&self.con, s)
    }
    pub fn categories(&self) -> Result<Vec<Category>> {
        let mut q = self.con.prepare("SELECT id, name, flow, color, budget FROM categories ORDER BY pos, name")?;
        let v = q.query_map([], |r| Ok(Category { id: r.get(0)?, name: r.get(1)?, flow: enum_from(r, 2)?, color: r.get(3)?, budget: r.get(4)? }))?;
        Ok(v.collect::<rusqlite::Result<_>>()?)
    }
    pub fn save_category(&mut self, c: &Category) -> Result<()> {
        let old = self.categories()?;
        // Cambiare verso a una categoria in uso mescolerebbe entrate e uscite.
        if old.iter().any(|o| o.id == c.id && o.flow != c.flow) {
            return Err(Error::Invalid("flow"));
        }
        self.con.execute(
            "INSERT INTO categories (id, name, flow, color, budget, pos) VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT (id) DO UPDATE SET name = ?2, color = ?4, budget = ?5",
            params![c.id, c.name, enum_text(&c.flow), c.color, c.budget, old.len() as i64],
        )?;
        Ok(())
    }
    /// Le voci della categoria eliminata passano ad «Altro».
    pub fn remove_category(&mut self, id: &str) -> Result<()> {
        if settings::BUILTIN.iter().any(|b| b.0 == id) {
            return Err(Error::Invalid("category"));
        }
        let tx = self.con.transaction()?;
        let flow: Flow = tx.query_row("SELECT flow FROM categories WHERE id = ?1", [id], |r| enum_from(r, 0)).optional()?.ok_or(Error::NotFound)?;
        tx.execute("UPDATE items SET category = ?2 WHERE category = ?1", [id, if flow == Flow::In { "other_in" } else { "other" }])?;
        tx.execute("DELETE FROM categories WHERE id = ?1", [id])?;
        tx.commit()?;
        Ok(())
    }

    pub fn items(&self) -> Result<Vec<Item>> {
        self.load(None)
    }
    pub fn item(&self, id: &str) -> Result<Item> {
        self.load(Some(id))?.pop().ok_or(Error::NotFound)
    }
    fn load(&self, id: Option<&str>) -> Result<Vec<Item>> {
        fn rows<T>(con: &Connection, sql: &str, id: Option<&str>, f: impl Fn(&Row) -> rusqlite::Result<T>) -> Result<HashMap<String, Vec<T>>> {
            let mut m: HashMap<String, Vec<T>> = HashMap::new();
            let mut q = con.prepare_cached(sql)?;
            let mut r = q.query([id])?;
            while let Some(r) = r.next()? {
                m.entry(r.get(0)?).or_default().push(f(r)?);
            }
            Ok(m)
        }
        let mut prices = rows(&self.con, "SELECT item_id, valid_from, amount FROM prices WHERE ?1 IS NULL OR item_id = ?1 ORDER BY item_id, valid_from", id, |r| Ok(Price { from: r.get(1)?, amount: r.get(2)? }))?;
        let mut plan = rows(&self.con, "SELECT item_id, due, amount FROM plan WHERE ?1 IS NULL OR item_id = ?1 ORDER BY item_id, due", id, |r| Ok(Rate { due: r.get(1)?, amount: r.get(2)? }))?;
        let mut payments = rows(&self.con, "SELECT item_id, due, paid_on, amount FROM payments WHERE ?1 IS NULL OR item_id = ?1 ORDER BY item_id, due", id, |r| Ok(Payment { due: r.get(1)?, paid_on: r.get(2)?, amount: r.get(3)? }))?;
        let mut q = self.con.prepare_cached(
            "SELECT id, name, kind, flow, category, every, unit, start, count, end_on, trial_end, autopay, settled_until, url, cancel_url, low_use, remind, note, sample, icon
             FROM items WHERE ?1 IS NULL OR id = ?1 ORDER BY name COLLATE NOCASE, id")?;
        let v = q.query_map([id], |r| {
            let id: String = r.get(0)?;
            let remind: Option<String> = r.get(16)?;
            Ok(Item {
                prices: prices.remove(&id).unwrap_or_default(),
                plan: plan.remove(&id).unwrap_or_default(),
                payments: payments.remove(&id).unwrap_or_default(),
                id,
                name: r.get(1)?,
                kind: enum_from::<Kind>(r, 2)?,
                flow: enum_from::<Flow>(r, 3)?,
                category: r.get(4)?,
                every: r.get(5)?,
                unit: enum_from::<Unit>(r, 6)?,
                start: r.get(7)?,
                count: r.get(8)?,
                end: r.get(9)?,
                trial_end: r.get(10)?,
                autopay: r.get(11)?,
                settled_until: r.get(12)?,
                url: r.get(13)?,
                cancel_url: r.get(14)?,
                low_use: r.get(15)?,
                remind: remind.and_then(|j| serde_json::from_str(&j).ok()),
                note: r.get(17)?,
                sample: r.get(18)?,
                icon: r.get(19)?,
            })
        })?;
        Ok(v.collect::<rusqlite::Result<_>>()?)
    }
    pub fn put(&mut self, i: &Item) -> Result<()> {
        self.put_all(std::slice::from_ref(i))
    }
    /// Tutte o nessuna.
    pub fn put_all(&mut self, items: &[Item]) -> Result<()> {
        let tx = self.con.transaction()?;
        for i in items {
            write_item(&tx, i)?;
        }
        tx.commit()?;
        Ok(())
    }
    pub fn remove(&mut self, id: &str) -> Result<()> {
        let n = self.con.execute("DELETE FROM items WHERE id = ?1", [id])?;
        (n == 1).then_some(()).ok_or(Error::NotFound)
    }
    pub fn remove_samples(&mut self) -> Result<()> {
        self.con.execute("DELETE FROM items WHERE sample = 1", [])?;
        Ok(())
    }
    /// Sostituisce tutto il contenuto in un'unica transazione.
    pub fn replace(&mut self, s: &Settings, cats: &[Category], items: &[Item]) -> Result<()> {
        let tx = self.con.transaction()?;
        tx.execute_batch("DELETE FROM items; DELETE FROM categories; DELETE FROM notified;")?;
        write_settings(&tx, s)?;
        write_categories(&tx, cats)?;
        for i in items {
            write_item(&tx, i)?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn was_notified(&self, key: &str) -> Result<bool> {
        Ok(self.con.query_row("SELECT 1 FROM notified WHERE key = ?1", [key], |_| Ok(())).optional()?.is_some())
    }
    pub fn mark_notified(&self, key: &str, on: NaiveDate) -> Result<()> {
        self.con.execute("INSERT OR IGNORE INTO notified (key, shown_on) VALUES (?1, ?2)", params![key, on])?;
        self.con.execute("DELETE FROM notified WHERE shown_on < ?1", [crate::dates::months(on, -6)])?;
        Ok(())
    }

    // ---- Copie automatiche sul dispositivo ----
    fn backup_dir(&self) -> Option<PathBuf> {
        self.dir.as_ref().map(|d| d.join("copie"))
    }
    /// Copia coerente anche a database aperto; restano le ultime dieci.
    pub fn backup(&self, why: &str) -> Result<()> {
        let Some(dir) = self.backup_dir() else { return Ok(()) };
        std::fs::create_dir_all(&dir)?;
        let file = dir.join(format!("{}-{why}.db", chrono::Local::now().format("%Y%m%d-%H%M%S%3f")));
        self.con.execute("VACUUM INTO ?1", [file.to_string_lossy()])?;
        let all = self.backups()?;
        for old in all.iter().skip(KEEP_BACKUPS) {
            std::fs::remove_file(dir.join(old))?;
        }
        Ok(())
    }
    /// Nomi delle copie, dalla più recente.
    pub fn backups(&self) -> Result<Vec<String>> {
        let Some(dir) = self.backup_dir().filter(|d| d.exists()) else { return Ok(vec![]) };
        let mut v: Vec<String> = std::fs::read_dir(dir)?.filter_map(|e| e.ok()?.file_name().into_string().ok()).filter(|n| n.ends_with(".db")).collect();
        v.sort_unstable_by(|a, b| b.cmp(a));
        Ok(v)
    }
    pub fn restore_backup(&mut self, name: &str) -> Result<()> {
        // Il nome deve essere uno di quelli elencati: niente percorsi arbitrari.
        let file = self.backups()?.into_iter().find(|n| n == name).and_then(|n| Some(self.backup_dir()?.join(n))).ok_or(Error::NotFound)?;
        // Si lavora su un duplicato, così l'eventuale migrazione non tocca la copia.
        let mut con = Connection::open_in_memory()?;
        con.restore("main", file, None::<fn(rusqlite::backup::Progress)>)?;
        let old = Db { con, dir: None }.prepare(false)?;
        let (s, c, i) = (old.settings()?, old.categories()?, old.items()?);
        self.backup("prima-del-ripristino")?;
        self.replace(&s, &c, &i)
    }
}

fn write_settings(con: &Connection, s: &Settings) -> Result<()> {
    let j = serde_json::to_string(s)?;
    con.execute("INSERT INTO settings (id, json) VALUES (1, ?1) ON CONFLICT (id) DO UPDATE SET json = ?1", [j])?;
    Ok(())
}
fn write_categories(tx: &Transaction, cats: &[Category]) -> Result<()> {
    for (pos, c) in cats.iter().enumerate() {
        tx.execute("INSERT INTO categories (id, name, flow, color, budget, pos) VALUES (?1, ?2, ?3, ?4, ?5, ?6)", params![c.id, c.name, enum_text(&c.flow), c.color, c.budget, pos as i64])?;
    }
    Ok(())
}
fn write_item(tx: &Transaction, i: &Item) -> Result<()> {
    // Cancellare e riscrivere elimina anche prezzi, piano e pagamenti precedenti (ON DELETE CASCADE).
    tx.prepare_cached("DELETE FROM items WHERE id = ?1")?.execute([&i.id])?;
    let flow: Option<Flow> = tx.query_row("SELECT flow FROM categories WHERE id = ?1", [&i.category], |r| enum_from(r, 0)).optional()?;
    if flow != Some(i.flow) {
        return Err(Error::Invalid("category"));
    }
    tx.prepare_cached("INSERT INTO items VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19, ?20)")?.execute(params![
        i.id, i.name, enum_text(&i.kind), enum_text(&i.flow), i.category, i.every, enum_text(&i.unit), i.start, i.count, i.end, i.trial_end, i.autopay, i.settled_until, i.url, i.cancel_url, i.low_use,
        i.remind.as_ref().map(serde_json::to_string).transpose()?, i.note, i.sample, i.icon
    ])?;
    let mut q = tx.prepare_cached("INSERT INTO prices VALUES (?1, ?2, ?3)")?;
    for p in &i.prices {
        q.execute(params![i.id, p.from, p.amount])?;
    }
    let mut q = tx.prepare_cached("INSERT INTO plan VALUES (?1, ?2, ?3)")?;
    for p in &i.plan {
        q.execute(params![i.id, p.due, p.amount])?;
    }
    let mut q = tx.prepare_cached("INSERT INTO payments VALUES (?1, ?2, ?3, ?4)")?;
    for p in &i.payments {
        q.execute(params![i.id, p.due, p.paid_on, p.amount])?;
    }
    Ok(())
}
