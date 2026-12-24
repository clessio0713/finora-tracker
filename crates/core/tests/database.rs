use finora_core::{api::App, db::Db, Error};
use serde_json::{json, Value};

fn form() -> Value {
    json!({ "form": { "name": "Prova", "kind": "subscription", "flow": "out", "category": "video", "amount": "12,99", "every": 1, "unit": "m", "start": "2026-10-10", "autopay": true } })
}

#[test]
fn i_dati_restano_dopo_la_chiusura() {
    let dir = tempfile::tempdir().unwrap();
    App::open(dir.path()).unwrap().call("save_item", &form()).unwrap();
    let mut a = App::open(dir.path()).unwrap();
    assert_eq!(a.call("items", &json!({})).unwrap()[0]["name"], "Prova");
    assert_eq!(a.call("backups", &json!({})).unwrap().as_array().unwrap().len(), 1, "copia giornaliera");
    drop(a);
    assert_eq!(App::open(dir.path()).unwrap().call("backups", &json!({})).unwrap().as_array().unwrap().len(), 1, "una sola al giorno");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(std::fs::metadata(dir.path().join("finora.db")).unwrap().permissions().mode() & 0o777, 0o600);
    }
}

#[test]
fn migrazione_da_schema_1_con_copia() {
    let dir = tempfile::tempdir().unwrap();
    {
        let con = rusqlite::Connection::open(dir.path().join("finora.db")).unwrap();
        con.execute_batch(include_str!("../migrations/0001_base.sql")).unwrap();
        con.execute_batch("INSERT INTO categories VALUES ('video', '', 'out', '#112233', NULL, 0);
            INSERT INTO items VALUES ('a', 'Vecchia', 'subscription', 'out', 'video', 1, 'm', '2026-01-01', NULL, NULL, NULL, 1, NULL, '', '', 0, NULL, '', 0);
            INSERT INTO prices VALUES ('a', '2026-01-01', 500); PRAGMA user_version = 1;").unwrap();
    }
    let db = Db::open(dir.path()).unwrap();
    assert_eq!((db.version().unwrap(), db.items().unwrap()[0].name.as_str()), (2, "Vecchia"));
    assert!(!db.was_notified("x").unwrap());
    assert!(db.backups().unwrap()[0].contains("migrazione"));
}

#[test]
fn database_piu_recente_non_viene_toccato() {
    let dir = tempfile::tempdir().unwrap();
    drop(Db::open(dir.path()).unwrap());
    rusqlite::Connection::open(dir.path().join("finora.db")).unwrap().pragma_update(None, "user_version", 99).unwrap();
    assert!(matches!(Db::open(dir.path()), Err(Error::TooNew)));
}

#[test]
fn ripristino_di_una_copia_locale() {
    let dir = tempfile::tempdir().unwrap();
    let mut a = App::open(dir.path()).unwrap();
    a.call("save_item", &form()).unwrap();
    a.db().backup("prova").unwrap();
    let id = a.call("items", &json!({})).unwrap()[0]["id"].clone();
    a.call("delete_item", &json!({ "id": id })).unwrap();
    let name = a.call("backups", &json!({})).unwrap()[0].clone();
    a.call("restore_backup", &json!({ "name": name })).unwrap();
    assert_eq!(a.call("items", &json!({})).unwrap()[0]["id"], id);
    assert_eq!(a.call("restore_backup", &json!({ "name": "../finora.db" })).unwrap_err().code(), "not_found");
    for _ in 0..15 {
        a.db().backup("tante").unwrap();
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    assert_eq!(a.db().backups().unwrap().len(), 10);
}

#[test]
fn copia_della_versione_1() {
    let f: Value = serde_json::from_str(include_str!("dati/versione1.json")).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let mut a = App::open(dir.path()).unwrap();
    assert_eq!(a.offer_import(f["backup"].to_string().into_bytes()).unwrap().count, Some(300));
    assert_eq!(a.call("import_confirm", &json!({ "merge": false })).unwrap()["count"], 300);
    assert_eq!(a.db().settings().unwrap().currency, "USD");
}

#[test]
fn pragma_e_vincoli() {
    let dir = tempfile::tempdir().unwrap();
    let mut a = App::open(dir.path()).unwrap();
    a.call("save_item", &form()).unwrap();
    let con = rusqlite::Connection::open(dir.path().join("finora.db")).unwrap();
    let mode: String = con.pragma_query_value(None, "journal_mode", |r| r.get(0)).unwrap();
    assert_eq!(mode, "wal");
    // Legge mentre l'app è aperta, e le chiavi esterne reggono: togliendo la voce spariscono anche i prezzi.
    let n = |t: &str| con.query_row(&format!("SELECT count(*) FROM {t}"), [], |r| r.get::<_, i64>(0)).unwrap();
    assert_eq!((n("items"), n("prices")), (1, 1));
    let id = a.call("items", &json!({})).unwrap()[0]["id"].clone();
    a.call("delete_item", &json!({ "id": id })).unwrap();
    assert_eq!((n("items"), n("prices")), (0, 0));
    #[cfg(unix)]
    for f in ["finora.db-wal", "finora.db-shm"] {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(std::fs::metadata(dir.path().join(f)).unwrap().permissions().mode() & 0o077, 0, "{f}");
    }
}
