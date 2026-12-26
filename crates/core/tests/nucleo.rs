#![allow(clippy::inconsistent_digit_grouping)] // 12_99 si legge come 12,99
use chrono::{NaiveDate, NaiveDateTime};
use finora_core::{api::App, email, import, model::*, notifications, security, settings::Settings, subscriptions, Error};
use serde_json::{json, Value};

const TODAY: &str = "2026-12-24";
fn d(s: &str) -> NaiveDate { s.parse().unwrap() }
fn clock() -> NaiveDateTime { "2026-12-24T10:00:00".parse().unwrap() }
fn app() -> App { App::memory(clock).unwrap() }
fn item(v: Value) -> Result<Item, Error> {
    let mut base = json!({ "name": "X", "kind": "subscription", "flow": "out", "category": "video", "every": 1, "unit": "m", "start": "2026-01-31", "prices": [{ "from": "2026-01-31", "amount": 1000 }] });
    base.as_object_mut().unwrap().extend(v.as_object().unwrap().clone());
    serde_json::from_value::<Item>(base).unwrap().validated()
}
fn form(v: Value) -> Value {
    let mut base = json!({ "name": "Prova", "kind": "subscription", "flow": "out", "category": "video", "amount": "12,99", "every": 1, "unit": "m", "start": "2026-10-10", "autopay": true });
    base.as_object_mut().unwrap().extend(v.as_object().unwrap().clone());
    json!({ "form": base })
}
fn save(a: &mut App, v: Value) -> String { a.call("save_item", &form(v)).unwrap()["id"].as_str().unwrap().into() }
fn code<T: std::fmt::Debug>(r: Result<T, Error>) -> String { let f = r.unwrap_err().failure(true); f.field.map_or(f.code.into(), |x| format!("invalid_{x}")) }
fn dues(i: &Item, a: &str, b: &str) -> Vec<String> { i.occurrences(d(a), d(b), d(TODAY)).map(|o| o.due.to_string()).collect() }

// ---- Date e rinnovi ----
#[test]
fn fine_mese_bisestili_e_settimane() {
    let i = item(json!({})).unwrap();
    assert_eq!(dues(&i, "2026-01-01", "2026-04-30"), ["2026-01-31", "2026-02-28", "2026-03-31", "2026-04-30"]);
    let leap = item(json!({ "start": "2024-02-29", "every": 12 })).unwrap();
    assert_eq!(dues(&leap, "2024-01-01", "2028-12-31"), ["2024-02-29", "2025-02-28", "2026-02-28", "2027-02-28", "2028-02-29"]);
    let w = item(json!({ "start": "2026-12-28", "unit": "w", "every": 2 })).unwrap();
    assert_eq!(dues(&w, "2026-12-29", "2027-01-31"), ["2027-01-11", "2027-01-25"]);
    let day = item(json!({ "start": "2000-01-01", "unit": "d", "every": 10 })).unwrap();
    assert_eq!(day.dues(d("2099-01-01")).next().unwrap().1, d("2000-01-01") + chrono::Duration::days(36160));
    let end = item(json!({ "end": "2026-03-31" })).unwrap();
    assert_eq!(dues(&end, "2026-01-01", "2026-12-31").len(), 2);
}

#[test]
fn stesse_scadenze_della_versione_1() {
    let f: Value = serde_json::from_str(include_str!("dati/versione1.json")).unwrap();
    let b = import::parse(f["backup"].to_string().as_bytes(), None).unwrap();
    assert_eq!((b.items.len(), &*b.settings.lang, &*b.settings.currency, b.settings.remind.clone()), (300, "en", "USD", vec![5, 0]));
    let today = d(f["today"].as_str().unwrap());
    for (i, e) in b.items.iter().zip(f["expected"].as_array().unwrap()) {
        assert_eq!(json!(dues(i, "2026-01-01", "2028-12-31")), e["dues"], "{i:?}");
        assert_eq!(json!(i.next(today).map(|o| o.due)), e["next"], "{i:?}");
        if let Some(p) = i.progress(today) {
            assert_eq!(json!(p.paid), e["paid"], "{i:?}");
        }
    }
}

// ---- Rate ----
#[test]
fn rate_personalizzate() {
    use finora_core::{dates::Unit, instalments::split};
    let v = split(100_00, 0, 3, d("2026-01-31"), 1, Unit::M).unwrap();
    assert_eq!(v.iter().map(|r| r.amount).collect::<Vec<_>>(), [33_33, 33_33, 33_34]);
    assert_eq!(v[1].due, d("2026-02-28"));
    let v = split(1000_00, 250_00, 4, d("2026-01-10"), 1, Unit::M).unwrap();
    assert_eq!(v.iter().map(|r| r.amount).collect::<Vec<_>>(), [250_00, 250_00, 250_00, 250_00]);
    for (t, dep, n) in [(2, 0, 3), (100, 100, 2), (0, 0, 2), (100, 0, 1)] {
        assert!(split(t, dep, n, d("2026-01-01"), 1, Unit::M).is_err());
    }
    let mut a = app();
    let id = save(&mut a, json!({ "kind": "instalment", "category": "home", "autopay": false, "plan": [{ "due": "2027-02-15", "amount": "100" }, { "due": "2026-12-01", "amount": "300,50" }, { "due": "2027-06-30", "amount": "49.50" }] }));
    let s = &a.call("item", &json!({ "id": id })).unwrap()["summary"];
    assert_eq!((&s["overdue"], &s["progress"]["left"], &s["next"]["due"], &s["next"]["amount"]), (&json!(1), &json!(450_00), &json!("2027-02-15"), &json!(100_00)));
    let twice = form(json!({ "kind": "instalment", "plan": [{ "due": "2027-02-15", "amount": "1" }, { "due": "2027-02-15", "amount": "2" }] }));
    assert_eq!(code(a.call("save_item", &twice)), "invalid_plan");
}

// ---- Pagamenti ----
#[test]
fn pagamenti_ritardi_e_storico() {
    let mut a = app();
    let id = save(&mut a, json!({ "kind": "recurring", "category": "home", "autopay": false }));
    let state = |a: &mut App| { let v = a.call("item", &json!({ "id": id })).unwrap(); (v["summary"]["overdue"].as_u64().unwrap(), v["history"].as_array().unwrap().iter().filter(|o| o["status"] == "paid").count()) };
    assert_eq!(state(&mut a), (3, 0));
    a.call("pay", &json!({ "id": id, "due": "2026-11-10", "amount": "20" })).unwrap();
    assert_eq!(state(&mut a), (2, 1));
    assert_eq!(code(a.call("pay", &json!({ "id": id, "due": "2026-11-11" }))), "not_found");
    assert_eq!(code(a.call("pay", &json!({ "id": id, "due": "2026-11-10", "amount": "-3" }))), "invalid_amount");
    a.call("pay", &json!({ "id": id, "due": "2027-01-10" })).unwrap(); // in anticipo
    let v = a.call("item", &json!({ "id": id })).unwrap();
    assert_eq!((&v["summary"]["next"]["due"], &v["history"][0]["paid_on"]), (&json!("2027-02-10"), &json!(TODAY)));
    a.call("unpay", &json!({ "id": id, "due": "2026-11-10" })).unwrap();
    assert_eq!(state(&mut a).0, 3);
    a.call("settle", &json!({ "id": id })).unwrap();
    assert_eq!(state(&mut a).0, 0);
    // Voce nuova che parte nel passato, già in regola
    let ok = save(&mut a, json!({ "kind": "recurring", "category": "home", "autopay": false, "already_paid": true, "start": "2020-01-01" }));
    assert_eq!(a.call("item", &json!({ "id": ok })).unwrap()["summary"]["overdue"], 0);
}

// ---- Prezzi, prova gratuita, rinnovi ----
#[test]
fn storico_dei_prezzi() {
    let mut a = app();
    let id = save(&mut a, json!({}));
    a.call("save_item", &form(json!({ "id": id, "amount": "15,99", "price_from": "2027-01-10" }))).unwrap();
    let v = a.call("item", &json!({ "id": id })).unwrap();
    assert_eq!(v["changes"], json!([{ "item": id, "name": "Prova", "from": "2027-01-10", "old": 1299, "new": 1599 }]));
    assert_eq!(v["history"][0]["amount"], 1299);
    assert_eq!(v["summary"]["price"], 1599);
    // Salvare senza cambiare importo non tocca lo storico
    a.call("save_item", &form(json!({ "id": id, "amount": "15,99", "name": "Nuovo nome" }))).unwrap();
    assert_eq!(a.call("item", &json!({ "id": id })).unwrap()["changes"].as_array().unwrap().len(), 1);
    assert_eq!(a.call("overview", &json!({})).unwrap()["changes"].as_array().unwrap().len(), 1);
    a.call("delete_price", &json!({ "id": id, "from": "2027-01-10" })).unwrap();
    assert_eq!(a.call("item", &json!({ "id": id })).unwrap()["summary"]["price"], 1299);
    assert_eq!(code(a.call("delete_price", &json!({ "id": id, "from": "2026-10-10" }))), "not_found");
    // Senza data il nuovo importo corregge tutto
    a.call("save_item", &form(json!({ "id": id, "amount": "10" }))).unwrap();
    assert_eq!(a.call("item", &json!({ "id": id })).unwrap()["history"][0]["amount"], 1000);
}
#[test]
fn prova_gratuita_e_disdetta() {
    let mut a = app();
    let id = save(&mut a, json!({ "start": "2027-01-05", "trial_end": "2027-01-04" }));
    assert_eq!(a.call("calendar", &json!({ "view": "month", "date": "2027-01-15" })).unwrap()["trials"][0]["date"], "2027-01-04");
    assert_eq!(code(a.call("save_item", &form(json!({ "start": "2027-01-05", "trial_end": "2027-01-06" })))), "invalid_trial_end");
    a.call("cancel_item", &json!({ "id": id, "end": TODAY })).unwrap();
    let o = a.call("overview", &json!({})).unwrap();
    assert_eq!((&o["trials"], &o["tips"][0]["tip"], &o["tips"][0]["amount"]), (&json!([]), &json!("saved"), &json!(12 * 1299)));
    a.call("cancel_item", &json!({ "id": id, "end": null })).unwrap();
    assert_eq!(a.call("item", &json!({ "id": id })).unwrap()["summary"]["active"], true);
}

// ---- Statistiche e budget ----
#[test]
fn statistiche_budget_e_confronti() {
    let mut a = app();
    save(&mut a, json!({ "start": "2025-01-10", "amount": "10" }));
    save(&mut a, json!({ "start": "2026-06-10", "amount": "5", "category": "music" }));
    save(&mut a, json!({ "name": "Stipendio", "kind": "recurring", "flow": "in", "category": "salary", "start": "2026-01-27", "amount": "1.500,00", "autopay": false, "already_paid": true }));
    let y = a.call("stats", &json!({ "year": 2026 })).unwrap();
    assert_eq!((&y["total"]["out"], &y["previous"]["out"], &y["total"]["income"], &y["months"][5]["out"]), (&json!(155_00), &json!(120_00), &json!(18_000_00), &json!(15_00)));
    assert_eq!(y["categories"], json!([["video", 120_00], ["music", 35_00]]));
    assert_eq!(y["top"][0]["yearly"], 120_00);
    let c = a.call("compare", &json!({ "a_from": "2026-05-01", "a_to": "2026-05-31", "b_from": "2026-06-01", "b_to": "2026-06-30" })).unwrap();
    assert_eq!((&c["a"]["out"], &c["b"]["out"], &c["categories"]), (&json!(10_00), &json!(15_00), &json!([["video", 1000, 1000], ["music", 0, 500]])));
    assert_eq!(code(a.call("compare", &json!({ "a_from": "2026-05-31", "a_to": "2026-05-01", "b_from": "2026-06-01", "b_to": "2026-06-30" }))), "invalid_period");
    assert_eq!(code(a.call("stats", &json!({ "year": 999999 }))), "invalid_year");
    let s = a.call("bootstrap", &json!({})).unwrap()["settings"].clone();
    a.call("save_settings", &json!({ "settings": s, "budget": "12" })).unwrap();
    a.call("save_category", &json!({ "category": { "id": "video", "flow": "out", "color": "#112233" }, "budget": "20" })).unwrap();
    let b = a.call("overview", &json!({})).unwrap()["budgets"].clone();
    assert_eq!(b, json!([{ "category": null, "limit": 1200, "planned": 1500, "paid": 1500 }, { "category": "video", "limit": 2000, "planned": 1000, "paid": 1000 }]));
}

// ---- Validazione ----
#[test]
fn dati_non_validi_rifiutati() {
    for (v, e) in [(json!({ "name": "  " }), "invalid_name"), (json!({ "amount": "abc" }), "invalid_amount"), (json!({ "start": "1999-01-01" }), "invalid_start"), (json!({ "every": 0 }), "invalid_every"),
        (json!({ "url": "javascript:alert(1)" }), "invalid_url"), (json!({ "category": "salary" }), "invalid_category"), (json!({ "category": "inventata" }), "invalid_category"), (json!({ "kind": "instalment", "count": 1 }), "invalid_count"),
        (json!({ "remind": [61] }), "invalid_remind"), (json!({ "start": "2026-02-30" }), "invalid_arguments"), (json!({ "id": "non-esiste" }), "not_found")] {
        assert_eq!(code(app().call("save_item", &form(v.clone()))), e, "{v}");
    }
    assert_eq!(code(app().call("esegui", &json!({}))), "invalid_command");
    let mut a = app();
    save(&mut a, json!({ "name": "'); DROP TABLE items; --" }));
    assert_eq!(a.call("items", &json!({})).unwrap()[0]["name"], "'); DROP TABLE items; --");
}
#[test]
fn categorie_personali() {
    let mut a = app();
    let c = a.call("save_category", &json!({ "category": { "name": "Animali", "flow": "out", "color": "#abcdef" } })).unwrap();
    let id = c.as_array().unwrap().iter().find(|c| c["name"] == "Animali").unwrap()["id"].clone();
    save(&mut a, json!({ "category": id }));
    a.call("delete_category", &json!({ "id": id })).unwrap();
    assert_eq!(a.call("items", &json!({})).unwrap()[0]["category"], "other");
    assert_eq!(code(a.call("delete_category", &json!({ "id": "other" }))), "invalid_category");
    assert_eq!(code(a.call("save_category", &json!({ "category": { "id": "video", "flow": "in", "color": "#abcdef" } }))), "invalid_flow");
}

// ---- Avvisi ----
#[test]
fn avvisi_una_volta_sola() {
    let mut a = app();
    save(&mut a, json!({ "name": "Tra tre", "start": "2026-12-27" }));
    save(&mut a, json!({ "name": "In ritardo", "kind": "single", "autopay": false, "start": "2026-12-23" }));
    save(&mut a, json!({ "name": "Propri", "start": "2026-12-31", "remind": [7] }));
    save(&mut a, json!({ "name": "Prova", "start": "2027-01-01", "trial_end": "2026-12-27" }));
    let n = a.notices_now().unwrap();
    let mut t: Vec<_> = n.iter().map(|n| (&*n.title, &*n.body)).collect();
    t.sort();
    assert_eq!(t, [("In ritardo", "12,99 €: pagamento in ritardo da ieri"), ("Propri", "12,99 € da pagare tra 7 giorni"), ("Prova", "La prova gratuita finisce tra 3 giorni"), ("Tra tre", "12,99 € da pagare tra 3 giorni")]);
    assert!(a.notices_now().unwrap().is_empty());
    let ahead = a.notices_ahead().unwrap();
    assert!(ahead.len() <= 60 && ahead.iter().all(|n| n.at > clock()) && ahead.windows(2).all(|w| w[0].at <= w[1].at));
    assert_eq!((ahead[0].title.as_str(), ahead[0].at), ("Prova", "2026-12-27T09:00:00".parse().unwrap()));
    let off = Settings { notify: false, ..Settings::default() };
    assert!(notifications::plan(&a.db().items().unwrap(), &off, clock(), clock(), d(TODAY)).is_empty());
}

// ---- Esportazione e importazione ----
fn export(a: &App, v: Value) -> Vec<u8> {
    let what = serde_json::from_value(v["what"].clone()).unwrap();
    a.export(what, v["password"].as_str(), serde_json::from_value(v["kind"].clone()).unwrap()).unwrap().bytes
}
#[test]
fn copia_e_ripristino_identici() {
    let mut a = app();
    a.call("samples", &json!({})).unwrap();
    let id = save(&mut a, json!({ "remind": [10, 2], "note": "riga 1\nriga 2", "cancel_url": "https://esempio.it/x" }));
    a.call("pay", &json!({ "id": id, "due": "2026-11-10", "amount": "9,99" })).unwrap();
    a.call("save_category", &json!({ "category": { "name": "Mia", "flow": "in", "color": "#abcdef" } })).unwrap();
    let before = (a.db().items().unwrap(), a.db().categories().unwrap());
    for (what, pw) in [("json", Value::Null), ("encrypted", json!("password lunga"))] {
        let bytes = export(&a, json!({ "what": what, "password": pw }));
        let mut b = app();
        assert_eq!(b.offer_import(bytes).unwrap().encrypted, what == "encrypted");
        if what == "encrypted" {
            assert_eq!(code(b.call("import_confirm", &json!({ "password": "sbagliata!", "merge": false }))), "bad_password");
        }
        b.call("import_confirm", &json!({ "password": pw, "merge": false })).unwrap();
        assert_eq!((b.db().items().unwrap(), b.db().categories().unwrap()), before);
        assert_eq!(code(b.call("import_confirm", &json!({ "merge": false }))), "not_found");
    }
    // Unire non duplica
    a.offer_import(export(&a, json!({ "what": "json" }))).unwrap();
    assert_eq!(a.call("import_confirm", &json!({ "merge": true })).unwrap()["count"], 0);
}
#[test]
fn file_non_validi_non_cambiano_niente() {
    let mut a = app();
    save(&mut a, json!({}));
    let good: Value = serde_json::from_slice(&export(&a, json!({ "what": "json" }))).unwrap();
    let with = |f: fn(&mut Value)| { let mut v = good.clone(); f(&mut v); v.to_string().into_bytes() };
    let dup = with(|v| { let i = v["items"][0].clone(); v["items"].as_array_mut().unwrap().push(i) });
    for (b, e) in [(b"ciao".to_vec(), "bad_file"), (b"{}".to_vec(), "bad_file"), (dup, "bad_file"), (with(|v| v["items"][0]["prices"][0]["amount"] = json!(-1)), "invalid_amount"), (with(|v| v["items"][0]["category"] = json!("boh")), "bad_file"),
        (with(|v| v["version"] = json!(3)), "too_new"), (with(|v| v["categories"][0]["flow"] = json!("in")), "bad_file"), (br#"{"items":[{"name":"x"}]}"#.to_vec(), "bad_file")] {
        assert_eq!(code(a.offer_import(b)), e);
    }
    assert_eq!(a.db().items().unwrap().len(), 1);
}
#[test]
fn cifratura() {
    let c = security::encrypt(b"segreto", "password lunga").unwrap();
    assert!(!c.windows(7).any(|w| w == b"segreto"));
    assert_eq!(security::decrypt(&c, "password lunga").unwrap(), b"segreto");
    let mut bad = c.clone();
    *bad.last_mut().unwrap() ^= 1;
    assert!(security::decrypt(&bad, "password lunga").is_err());
    assert!(security::decrypt(&c[..30], "password lunga").is_err());
    assert!(security::encrypt(b"x", "corta").is_err());
}
#[test]
fn csv_ics_pdf() {
    let mut a = app();
    save(&mut a, json!({ "name": "=1+\"a\"", "kind": "instalment", "category": "home", "count": 3, "start": "2026-12-10" }));
    save(&mut a, json!({ "name": format!("Caffè, tè; {}", "🎬".repeat(30)), "start": "2027-01-10", "trial_end": "2027-01-09" }));
    let csv = String::from_utf8(export(&a, json!({ "what": "csv" }))).unwrap();
    assert!(csv.starts_with('\u{feff}') && csv.contains(r#""'=1+""a""","instalment","out","home","12.99","1","m","2026-12-10","2027-01-10","3","1","25.98","","""#), "{csv}");
    let pay = String::from_utf8(export(&a, json!({ "what": "payments_csv" }))).unwrap();
    assert_eq!(pay.lines().count(), 2, "{pay}");
    let ics = String::from_utf8(export(&a, json!({ "what": "ics" }))).unwrap();
    assert!(ics.split("\r\n").all(|l| l.len() <= 75 && !l.contains('\n')));
    let flat = ics.replace("\r\n ", "");
    assert!(flat.contains("SUMMARY:Caffè\\, tè\\; ") && flat.contains("(2/3)") && flat.contains("fine della prova gratuita"));
    assert!(flat.contains("TRIGGER:-PT63H") && flat.contains("TRIGGER:PT9H"), "3 giorni prima e il giorno stesso, alle 9");
    assert_eq!(flat.matches("BEGIN:VEVENT").count(), 2 + 12 + 1);
    let only = String::from_utf8(export(&a, json!({ "what": "ics", "kind": "instalment" }))).unwrap();
    assert_eq!(only.matches("BEGIN:VEVENT").count(), 2);
    let pdf = export(&a, json!({ "what": "pdf" }));
    assert!(pdf.starts_with(b"%PDF-1.4") && pdf.ends_with(b"%%EOF\n"));
}

// ---- Email ----
fn read(a: &mut App, s: &[u8]) -> Option<email::Found> { email::read(s, &a.db().items().unwrap(), d(TODAY)) }
#[test]
fn email_di_pagamento() {
    let mut a = app();
    let f = read(&mut a, "Hai pagato 12,99 € EUR a Cinema Srl.\n3 dicembre 2026".as_bytes()).unwrap();
    assert_eq!((&*f.name, f.kind, f.amount, &*f.currency, f.start), ("Cinema Srl", Kind::Subscription, 1299, "EUR", d("2026-12-03")));
    let f = read(&mut a, "Rata 2 di 3\nImporto\n33,25 €\nCommerciante: Negozio\n10/12/2026".as_bytes()).unwrap();
    assert_eq!((&*f.name, f.kind, f.amount, f.count, f.start), ("Negozio", Kind::Instalment, 3325, Some(3), d("2026-11-10")));
    let f = read(&mut a, b"You sent $9.99 USD to Music Inc\nDec 5, 2026").unwrap();
    assert_eq!((&*f.name, f.amount, &*f.currency, f.start), ("Music Inc", 999, "USD", d("2026-12-05")));
    let f = read(&mut a, "Subtotale 40,98 € IVA 9,01 € Totale 49,99 €".as_bytes()).unwrap();
    assert_eq!(f.amount, 4999);
    assert!(read(&mut a, b"Ciao, ci vediamo domani").is_none());
    assert!(read(&mut a, &[0xff, 0xfe, 0, 1, 2]).is_none());
}
#[test]
fn email_mime_html() {
    // HTML in base64 e intestazioni codificate, come nelle ricevute vere.
    let html = "PHN0eWxlPnB7fTwvc3R5bGU+PHRhYmxlPjx0cj48dGQ+U3VidG90YWxlPC90ZD48dGQ+4oKsIDQwLDk4PC90ZD48L3RyPjx0cj48dGQ+VG90YWxlPC90ZD48dGQ+4oKsJm5ic3A7NDksOTk8L3RkPjwvdHI+PC90YWJsZT48cD5BYmJvbmFtZW50byBhbm51YWxlPC9wPg==";
    let eml = format!("From: =?UTF-8?Q?Caff=C3=A8_Club?= <a@b.it>\r\nSubject: Ricevuta\r\nDate: Wed, 02 Dec 2026 10:00:00 +0100\r\nMIME-Version: 1.0\r\nContent-Type: multipart/alternative; boundary=\"x\"\r\n\r\n--x\r\nContent-Type: text/html; charset=utf-8\r\nContent-Transfer-Encoding: base64\r\n\r\n{html}\r\n--x--\r\n");
    let f = read(&mut app(), eml.as_bytes()).unwrap();
    assert_eq!((&*f.name, f.amount, f.every, f.start), ("Caffè Club", 4999, 12, d("2026-12-02")));
}
#[test]
fn rinnovo_e_aumento_da_email() {
    let mut a = app();
    let id = save(&mut a, json!({ "name": "Cinema" }));
    let v = a.call("read_email", &json!({ "text": "Hai pagato 14,99 € a CINEMA S.r.l. il 11/12/2026" })).unwrap();
    let r = &v["found"][0];
    assert_eq!((&r["renewal"]["item"], &r["renewal"]["due"], &r["renewal"]["old"]), (&json!(id), &json!("2026-12-10"), &json!(1299)));
    a.call("renew", &json!({ "id": id, "due": "2026-12-10", "paid_on": "2026-12-11", "amount": "14,99", "update_price": true })).unwrap();
    let i = a.call("item", &json!({ "id": id })).unwrap();
    assert_eq!((&i["changes"][0]["new"], &i["history"][0]["paid_on"], &i["summary"]["price"]), (&json!(1499), &json!("2026-12-11"), &json!(1499)));
    assert!(subscriptions::same_service("Netflix", "NETFLIX.COM") && !subscriptions::same_service("Apple Music", "Apple TV+") && !subscriptions::same_service("NOW", "Snow Shop"));
}

#[test]
fn eliminare_e_annullare() {
    let mut a = app();
    let id = save(&mut a, json!({}));
    let before = a.db().items().unwrap();
    let full = a.call("delete_item", &json!({ "id": id })).unwrap();
    assert!(a.db().items().unwrap().is_empty());
    a.call("restore_item", &json!({ "item": full })).unwrap();
    assert_eq!(a.db().items().unwrap(), before);
    assert_eq!(code(a.call("restore_item", &json!({ "item": full }))), "invalid_id");
}

/// App rimasta chiusa: un solo avviso, con i giorni che mancano davvero.
#[test]
fn avvisi_persi() {
    let mut a = app();
    save(&mut a, json!({ "name": "Oggi", "start": TODAY }));
    save(&mut a, json!({ "name": "Domani", "start": "2026-12-25" }));
    let n = a.notices_now().unwrap();
    let mut t: Vec<_> = n.iter().map(|n| &*n.body).collect();
    t.sort();
    assert_eq!(t, ["12,99 € da pagare domani", "12,99 € da pagare oggi"]);
}

/// Dieci anni di uso intenso: 1000 voci non devono rallentare la schermata iniziale.
#[test]
fn prestazioni() {
    let mut a = app();
    let v: Vec<Item> = (0..1000).map(|n| {
        let mut i = item(json!({ "name": format!("Voce {n}"), "start": "2016-01-31", "autopay": false, "settled_until": TODAY })).unwrap();
        for m in 0..60 { i.pay(finora_core::dates::months(d("2016-01-31"), m), d("2020-01-01"), None).unwrap(); }
        i
    }).collect();
    a.db().put_all(&v).unwrap();
    for (cmd, args) in [("overview", json!({})), ("stats", json!({ "year": 2026 })), ("items", json!({})), ("calendar", json!({ "view": "year", "date": TODAY }))] {
        let t = std::time::Instant::now();
        a.call(cmd, &args).unwrap();
        let ms = t.elapsed().as_millis();
        println!("{cmd}: {ms} ms");
        assert!(cfg!(debug_assertions) || ms < 500, "{cmd}: {ms} ms");
    }
}

// ---- Contratto con l'interfaccia ----
#[test]
fn errori_leggibili() {
    let mut a = app();
    let e = a.call("save_item", &form(json!({ "amount": "abc" }))).unwrap_err();
    assert_eq!(serde_json::to_value(e.failure(true)).unwrap(), json!({ "code": "invalid", "field": "amount", "message": "Importo non valido. Scrivilo come 12,99." }));
    assert_eq!(serde_json::to_value(Error::NotFound.failure(false)).unwrap(), json!({ "code": "not_found", "message": "Entry not found." }));
    // I dettagli del database non arrivano a schermo.
    let raw = Error::from(rusqlite::Error::InvalidPath("/segreto".into()));
    assert!(!format!("{:?}", raw.failure(true)).contains("segreto") && raw.to_string().contains("segreto"));
}
#[test]
fn identificativi_uuid() {
    let mut a = app();
    let ids: std::collections::HashSet<String> = (0..50).map(|_| save(&mut a, json!({}))).collect();
    assert_eq!(ids.len(), 50);
    for id in ids {
        let g: Vec<_> = id.split('-').map(str::len).collect();
        assert!(g == [8, 4, 4, 4, 12] && id.as_bytes()[14] == b'4' && b"89ab".contains(&id.as_bytes()[19]), "{id}");
    }
}
#[test]
fn copie_di_scadenze_2() {
    let mut a = app();
    save(&mut a, json!({}));
    let mut v: Value = serde_json::from_slice(&export(&a, json!({ "what": "json" }))).unwrap();
    assert_eq!(v["app"], "finora");
    v["app"] = json!("scadenze");
    v["settings"]["accent"] = json!("#ffd23f");
    let mut b = app();
    b.offer_import(v.to_string().into_bytes()).unwrap();
    b.call("import_confirm", &json!({ "merge": false })).unwrap();
    assert_eq!((b.db().items().unwrap(), b.db().settings().unwrap().accent.as_str()), (a.db().items().unwrap(), "#2563eb"));
    // File protetto creato davvero da Scadenze 2.0.
    let old = include_bytes!("dati/scadenze2.cifrato");
    assert!(b.offer_import(old.to_vec()).unwrap().encrypted);
    assert_eq!(b.call("import_confirm", &json!({ "password": "password lunga", "merge": false })).unwrap()["count"], 10);
}

#[test]
fn icona_del_servizio() {
    let mut a = app();
    let id = save(&mut a, json!({ "icon": "s-netflix" }));
    assert_eq!(a.call("item", &json!({ "id": id })).unwrap()["ahead"][0]["icon"], "s-netflix");
    assert_eq!(a.call("items", &json!({})).unwrap()[0]["icon"], "s-netflix");
    assert_eq!(code(a.call("save_item", &form(json!({ "icon": "<svg onload=x>" })))), "invalid_icon");
}
