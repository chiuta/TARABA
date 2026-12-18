//! Passwords (argon2id), session tokens (SHA-256 at rest), TOTP (RFC 6238).

use argon2::password_hash::{
    rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString,
};
use argon2::Argon2;
use hmac::{Hmac, Mac};
use rand::RngCore;
use sha1::Sha1;
use sha2::{Digest, Sha256};

pub fn hash_password(pw: &str) -> String {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(pw.as_bytes(), &salt)
        .expect("hash")
        .to_string()
}

pub fn verify_password(pw: &str, hash: &str) -> bool {
    PasswordHash::new(hash)
        .map(|h| Argon2::default().verify_password(pw.as_bytes(), &h).is_ok())
        .unwrap_or(false)
}

pub fn new_token() -> String {
    let mut b = [0u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut b);
    hex::encode(b)
}

/// 32-char alphanumeric secret for generated database passwords etc.
pub fn random_secret() -> String {
    use rand::distributions::{Alphanumeric, DistString};
    Alphanumeric.sample_string(&mut rand::rngs::OsRng, 32)
}

pub fn token_hash(t: &str) -> String {
    hex::encode(Sha256::digest(t.as_bytes()))
}

pub fn new_totp_secret() -> String {
    let mut b = [0u8; 20];
    rand::rngs::OsRng.fill_bytes(&mut b);
    base32::encode(base32::Alphabet::Rfc4648 { padding: false }, &b)
}

pub fn hotp(key: &[u8], counter: u64, digits: u32) -> u32 {
    let mut m = <Hmac<Sha1> as Mac>::new_from_slice(key).expect("key");
    m.update(&counter.to_be_bytes());
    let r = m.finalize().into_bytes();
    let o = (r[19] & 0xf) as usize;
    let n = u32::from_be_bytes([r[o] & 0x7f, r[o + 1], r[o + 2], r[o + 3]]);
    n % 10u32.pow(digits)
}

/// Accepts the previous, current and next 30 s step.
pub fn totp_check(secret_b32: &str, code: &str, now_unix: u64) -> bool {
    let Some(key) = base32::decode(base32::Alphabet::Rfc4648 { padding: false }, secret_b32) else {
        return false;
    };
    let Ok(code) = code.trim().parse::<u32>() else {
        return false;
    };
    let step = now_unix / 30;
    (step.saturating_sub(1)..=step + 1).any(|c| hotp(&key, c, 6) == code)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rfc6238_vector() {
        // RFC 6238, SHA-1, T=59 -> 94287082 (8 digits)
        assert_eq!(hotp(b"12345678901234567890", 59 / 30, 8), 94287082);
    }
    #[test]
    fn password_roundtrip() {
        let h = hash_password("s3cret");
        assert!(verify_password("s3cret", &h));
        assert!(!verify_password("nope", &h));
    }
    #[test]
    fn totp_window() {
        let secret = new_totp_secret();
        let key = base32::decode(base32::Alphabet::Rfc4648 { padding: false }, &secret).unwrap();
        let code = format!("{:06}", hotp(&key, 1000, 6));
        assert!(totp_check(&secret, &code, 1000 * 30 + 5));
        assert!(!totp_check(&secret, &code, 1010 * 30));
    }
}
