//! Server locale per provare l'interfaccia con il nucleo vero, senza Tauri. Solo sviluppo.
//! `cargo run --example prova -- CARTELLA_DATI [CARTELLA_FILE]`: i file scelti dall'utente si leggono da CARTELLA_FILE.
use finora_core::{api::App, Result};
use serde_json::{json, Value};
use std::path::PathBuf;

fn shell(app: &mut App, files: &std::path::Path, cmd: &str, a: &Value) -> Result<Value> {
    Ok(match cmd {
        "export_file" => {
            let f = app.export(serde_json::from_value(a["what"].clone())?, a["password"].as_str(), serde_json::from_value(a["kind"].clone())?)?;
            std::fs::write(files.join(&f.name), &f.bytes)?;
            json!({ "saved": true })
        }
        "pick_import" => json!(app.offer_import(std::fs::read(files.join("importa"))?)?),
        "pick_emails" => json!(app.read_emails(&[("a.eml".into(), std::fs::read(files.join("a.eml"))?), ("vuota.txt".into(), b"ciao".to_vec())])?),
        "open_site" => Value::Null,
        "allow_notices" => json!(true),
        _ => app.call(cmd, a)?,
    })
}
fn main() {
    let mut args = std::env::args().skip(1).map(PathBuf::from);
    let data = args.next().expect("cartella dei dati");
    let files = args.next().unwrap_or_else(|| data.clone());
    let mut app = App::open(&data).unwrap().with_clock(|| "2026-12-24T10:00:00".parse().unwrap());
    let ui = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../ui");
    let at = format!("127.0.0.1:{}", std::env::var("PORTA").unwrap_or("8124".into()));
    let srv = tiny_http::Server::http(&*at).unwrap();
    println!("http://{at}");
    for mut r in srv.incoming_requests() {
        let url = r.url().to_string();
        let (status, mime, body) = if let Some(cmd) = url.strip_prefix("/api/") {
            let mut s = String::new();
            r.as_reader().read_to_string(&mut s).unwrap();
            match shell(&mut app, &files, cmd, &serde_json::from_str(&s).unwrap_or(Value::Null)) {
                Ok(v) => (200, "application/json", v.to_string().into_bytes()),
                Err(e) => (400, "application/json", json!(e.failure(app.italian())).to_string().into_bytes()),
            }
        } else {
            let name = if url == "/" { "index.html" } else { &url[1..] };
            let mime = match name.rsplit('.').next() { Some("html") => "text/html", Some("js") => "text/javascript", Some("css") => "text/css", _ => "image/png" };
            match std::fs::read(ui.join(name)) { Ok(b) if !name.contains("..") => (200, mime, b), _ => (404, "text/plain", vec![]) }
        };
        let h = tiny_http::Header::from_bytes("Content-Type", format!("{mime}; charset=utf-8")).unwrap();
        let _ = r.respond(tiny_http::Response::from_data(body).with_status_code(status).with_header(h));
    }
}
