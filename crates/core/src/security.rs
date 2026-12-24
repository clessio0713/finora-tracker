//! Copie protette da password: Argon2id per la chiave, XChaCha20-Poly1305 per i dati.
use crate::{Error, Result};
use argon2::Argon2;
use chacha20poly1305::{aead::{Aead, KeyInit, Payload}, XChaCha20Poly1305, XNonce};

const MAGIC: &[u8] = b"FINORA-CIFRATO-1\n";
/// Copie protette fatte con Scadenze 2.0, il nome precedente.
const OLD_MAGIC: &[u8] = b"SCADENZE-CIFRATO-1\n";
pub const MIN_PASSWORD: usize = 8;

fn key(password: &str, salt: &[u8]) -> Result<[u8; 32]> {
    let mut k = [0; 32];
    Argon2::default().hash_password_into(password.as_bytes(), salt, &mut k).map_err(|_| Error::BadPassword)?;
    Ok(k)
}
pub fn is_encrypted(b: &[u8]) -> bool {
    b.starts_with(MAGIC) || b.starts_with(OLD_MAGIC)
}
pub fn encrypt(plain: &[u8], password: &str) -> Result<Vec<u8>> {
    if password.chars().count() < MIN_PASSWORD {
        return Err(Error::Invalid("password"));
    }
    let mut rnd = [0u8; 40];
    getrandom::fill(&mut rnd).map_err(|_| Error::BadFile)?;
    let (salt, nonce) = rnd.split_at(16);
    let c = XChaCha20Poly1305::new(&key(password, salt)?.into());
    let body = c.encrypt(XNonce::from_slice(nonce), Payload { msg: plain, aad: MAGIC }).map_err(|_| Error::BadFile)?;
    Ok([MAGIC, &rnd, &body].concat())
}
pub fn decrypt(b: &[u8], password: &str) -> Result<Vec<u8>> {
    let magic = if b.starts_with(OLD_MAGIC) { OLD_MAGIC } else { MAGIC };
    let rest = b.strip_prefix(magic).filter(|r| r.len() > 40).ok_or(Error::BadFile)?;
    let (salt, rest) = rest.split_at(16);
    let (nonce, body) = rest.split_at(24);
    let c = XChaCha20Poly1305::new(&key(password, salt)?.into());
    c.decrypt(XNonce::from_slice(nonce), Payload { msg: body, aad: magic }).map_err(|_| Error::BadPassword)
}
