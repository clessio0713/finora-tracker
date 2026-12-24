//! Tutta la logica di Finora. L'interfaccia parla solo con [`api::App`].
#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unreachable, clippy::todo))]
pub mod api;
pub mod calendar;
pub mod dates;
pub mod db;
pub mod email;
pub mod error;
pub mod export;
pub mod import;
pub mod instalments;
pub mod model;
pub mod money;
pub mod notifications;
pub mod payments;
pub mod schedule;
pub mod security;
pub mod settings;
pub mod stats;
pub mod subscriptions;

pub use error::{Error, Result};
