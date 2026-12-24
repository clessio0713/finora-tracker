//! In un file a parte: il fuso orario vale per tutto il processo.
#![cfg(target_os = "linux")]
use chrono::{Local, NaiveDateTime};
use finora_core::notifications::instant;

#[test]
fn ora_legale_e_ora_doppia() {
    std::env::set_var("TZ", "Europe/Rome");
    let at = |s: &str| instant(&Local, s.parse::<NaiveDateTime>().unwrap()).unwrap();
    // 9:00 in inverno è 8:00 UTC, in estate 7:00 UTC.
    assert_eq!(at("2026-12-24T09:00:00") % 86400, 8 * 3600);
    assert_eq!(at("2026-07-01T09:00:00") % 86400, 7 * 3600);
    // Il 29 marzo 2026 le 2:00 non esistono: vale la prima ora dopo, cioè le 3:00.
    assert_eq!(at("2026-03-29T02:00:00"), at("2026-03-29T03:00:00"));
    // Il 25 ottobre le 2:30 ci sono due volte: vale la prima.
    assert_eq!(at("2026-10-25T03:30:00") - at("2026-10-25T02:30:00"), 2 * 3600);
}
