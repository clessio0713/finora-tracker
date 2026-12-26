#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
//! Guscio Tauri: finestra, file, siti e avvisi. La logica è tutta in `finora-core`.
use finora_core::{api::{App, EmailResult, ImportOffer}, error::Failure, export::What, model::Kind, Error, Result};
use std::io::Write;
use std::sync::{Mutex, MutexGuard};
use tauri::{AppHandle, Manager, State};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_fs::{FilePath, FsExt, OpenOptions};
use tauri_plugin_notification::NotificationExt;
use tauri_plugin_opener::OpenerExt;

/// Se il database non si apre (per esempio è di una versione più nuova) l'app parte lo stesso e lo dice.
struct Core(std::result::Result<Mutex<App>, Error>);
type Answer<T> = std::result::Result<T, Failure>;

impl Core {
    fn lock(&self) -> std::result::Result<MutexGuard<'_, App>, &Error> {
        // Un panico a metà comando non lascia dati a metà: ogni scrittura è una transazione.
        self.0.as_ref().map(|m| m.lock().unwrap_or_else(|e| e.into_inner()))
    }
    fn run<T>(&self, f: impl FnOnce(&mut App) -> Result<T>) -> Answer<T> {
        let mut app = self.lock().map_err(|e| e.failure(true))?;
        f(&mut app).map_err(|e| {
            eprintln!("{e}");
            e.failure(app.italian())
        })
    }
    fn fail(&self, e: Error) -> Failure {
        eprintln!("{e}");
        e.failure(self.lock().map_or(true, |a| a.italian()))
    }
}

/// Un comando Tauri tipizzato per ogni riga del contratto. `async` li tiene fuori dal thread della finestra.
macro_rules! tauri_commands {
    ($($name:ident($($arg:ident: $ty:ty),*) -> $ret:ty;)*) => {
        mod contract {
            use super::{Answer, Core};
            use chrono::NaiveDate;
            use finora_core::{api::*, calendar::View, dates::Unit, model::*, settings::Settings, stats};
            $(
                #[tauri::command(async, rename_all = "snake_case")]
                #[allow(clippy::too_many_arguments)] // gli argomenti sono quelli del contratto
                pub fn $name(handle: tauri::AppHandle, core: tauri::State<Core>, $($arg: $ty),*) -> Answer<$ret> {
                    let out = core.run(|a| a.$name($($arg),*))?;
                    #[cfg(mobile)]
                    super::reschedule(&handle);
                    let _ = handle;
                    Ok(out)
                }
            )*
        }
        fn handler() -> impl Fn(tauri::ipc::Invoke) -> bool + Send + Sync + 'static {
            tauri::generate_handler![$(contract::$name,)* export_file, pick_import, pick_emails, open_site, allow_notices]
        }
    };
}
finora_core::commands!(tauri_commands);

// ---- Comandi che usano il dispositivo: file, browser, permessi ----

#[derive(serde::Serialize)]
struct Exported {
    saved: bool,
}
#[tauri::command(async, rename_all = "snake_case")]
fn export_file(handle: AppHandle, core: State<Core>, what: What, password: Option<String>, kind: Option<Kind>) -> Answer<Exported> {
    let f = core.run(|a| a.export(what, password.as_deref(), kind))?;
    let Some(path) = handle.dialog().file().set_file_name(&f.name).blocking_save_file() else { return Ok(Exported { saved: false }) };
    write(&handle, path, &f.bytes).map_err(|e| core.fail(e))?;
    Ok(Exported { saved: true })
}
/// `None` = l'utente ha chiuso la finestra senza scegliere.
#[tauri::command(async)]
fn pick_import(handle: AppHandle, core: State<Core>) -> Answer<Option<ImportOffer>> {
    let Some(path) = handle.dialog().file().blocking_pick_file() else { return Ok(None) };
    let bytes = read(&handle, path).map_err(|e| core.fail(e))?;
    core.run(|a| a.offer_import(bytes)).map(Some)
}
#[tauri::command(async)]
fn pick_emails(handle: AppHandle, core: State<Core>) -> Answer<Option<EmailResult>> {
    let Some(paths) = handle.dialog().file().blocking_pick_files() else { return Ok(None) };
    let files = paths.into_iter().map(|p| Ok((name(&p), read(&handle, p)?))).collect::<Result<Vec<_>>>().map_err(|e| core.fail(e))?;
    core.run(|a| a.read_emails(&files)).map(Some)
}
#[tauri::command(async)]
fn open_site(handle: AppHandle, core: State<Core>, url: String) -> Answer<()> {
    // Solo pagine web: mai file o altri programmi.
    let low = url.to_lowercase();
    if !(low.starts_with("https://") || low.starts_with("http://")) {
        return Err(core.fail(Error::Invalid("url")));
    }
    handle.opener().open_url(url, None::<&str>).map_err(|e| core.fail(Error::Io(std::io::Error::other(e))))
}
/// Chiede il permesso delle notifiche dove serve. `false` = negato.
#[tauri::command(async)]
fn allow_notices(handle: AppHandle) -> bool {
    permitted(&handle)
}

/// Funziona anche con gli indirizzi `content://` di Android.
fn write(app: &AppHandle, path: FilePath, bytes: &[u8]) -> Result<()> {
    let mut how = OpenOptions::new();
    how.write(true).create(true).truncate(true);
    let mut f = app.fs().open(path, how)?;
    f.write_all(bytes)?;
    f.flush()?;
    Ok(())
}
fn read(app: &AppHandle, path: FilePath) -> Result<Vec<u8>> {
    Ok(app.fs().read(path)?)
}
fn name(p: &FilePath) -> String {
    p.to_string().rsplit(['/', '\\']).next().unwrap_or_default().to_string()
}

#[cfg(desktop)]
fn permitted(_: &AppHandle) -> bool {
    true
}
#[cfg(mobile)]
fn permitted(app: &AppHandle) -> bool {
    use tauri_plugin_notification::PermissionState::Granted;
    let n = app.notification();
    matches!(n.permission_state(), Ok(Granted)) || matches!(n.request_permission(), Ok(Granted))
}

/// Sul computer gli avvisi li mostra l'app, finché è aperta.
#[cfg(desktop)]
fn watch(app: AppHandle) {
    std::thread::spawn(move || loop {
        std::thread::sleep(std::time::Duration::from_secs(5));
        let due = app.state::<Core>().run(|a| a.notices_now()).unwrap_or_default();
        for n in due {
            if let Err(e) = app.notification().builder().title(n.title).body(n.body).show() {
                eprintln!("avviso non mostrato: {e}");
            }
        }
        std::thread::sleep(std::time::Duration::from_secs(600));
    });
}

/// Canale di Android: l'utente può silenziarlo o cambiarne il suono dalle impostazioni di sistema.
#[cfg(mobile)]
const CHANNEL: &str = "scadenze";
#[cfg(target_os = "android")]
fn create_channel(app: &AppHandle) {
    use tauri_plugin_notification::{Channel, Importance};
    let it = app.state::<Core>().lock().map_or(true, |a| a.italian());
    let (name, about) = if it { ("Promemoria delle scadenze", "Avvisi prima di una scadenza e quando un pagamento è in ritardo") } else { ("Due date reminders", "Alerts before a due date and when a payment is overdue") };
    if let Err(e) = app.notification().create_channel(Channel::builder(CHANNEL, name).description(about).importance(Importance::High).build()) {
        eprintln!("canale non creato: {e}");
    }
}

/// Sul telefono gli avvisi si consegnano al sistema, che li mostra anche ad app chiusa.
#[cfg(mobile)]
fn reschedule(app: &AppHandle) {
    use finora_core::notifications::{instant, Notice};
    use tauri_plugin_notification::Schedule;
    static LAST: Mutex<Option<Vec<Notice>>> = Mutex::new(None);
    let app = app.clone();
    std::thread::spawn(move || {
        let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
        let Ok(plan) = app.state::<Core>().run(|a| a.notices_ahead()) else { return };
        if last.as_ref() == Some(&plan) {
            return;
        }
        // Mai cancellare tutto e poi riscrivere: se l'app viene chiusa nel mezzo, i promemoria si perdono.
        // Ogni avviso prende il posto del precedente con lo stesso numero; alla fine si tolgono quelli in più.
        for (id, n) in plan.iter().enumerate() {
            let Some(date) = instant(&chrono::Local, n.at).and_then(|t| time::OffsetDateTime::from_unix_timestamp(t).ok()) else { continue };
            let when = Schedule::At { date, repeating: false, allow_while_idle: true };
            if let Err(e) = app.notification().builder().id(id as i32 + 1).channel_id(CHANNEL).icon("ic_notifica").title(&n.title).body(&n.body).schedule(when).auto_cancel().show() {
                eprintln!("avviso non programmato: {e}");
            }
        }
        let extra: Vec<i32> = (plan.len() as i32 + 1..=60).collect();
        if let Err(e) = app.notification().cancel(extra) {
            eprintln!("avvisi vecchi non tolti: {e}");
        }
        *last = Some(plan);
    });
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let end = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let core = App::open(&app.path().app_data_dir()?).map(Mutex::new);
            app.manage(Core(core));
            #[cfg(desktop)]
            watch(app.handle().clone());
            #[cfg(target_os = "android")]
            create_channel(app.handle());
            Ok(())
        })
        .invoke_handler(handler())
        .run(tauri::generate_context!());
    if let Err(e) = end {
        eprintln!("Finora Tracker non può partire: {e}");
        std::process::exit(1);
    }
}
