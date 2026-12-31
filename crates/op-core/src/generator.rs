//! Cryptographically secure password generator (OS CSPRNG + unbiased rejection sampling)
//! and an entropy estimator used by the Watchtower security report.

use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use crate::crypto::fill_random;
use crate::error::{Error, Result};

const LOWER: &str = "abcdefghijklmnopqrstuvwxyz";
const UPPER: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const DIGITS: &str = "0123456789";
const SYMBOLS: &str = "!@#$%^&*()-_=+[]{};:,.?/~";
const AMBIGUOUS: &str = "Il1O0o|`'\"";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeneratorOptions {
    pub length: usize,
    pub lowercase: bool,
    pub uppercase: bool,
    pub digits: bool,
    pub symbols: bool,
    pub avoid_ambiguous: bool,
}

impl Default for GeneratorOptions {
    fn default() -> Self {
        GeneratorOptions { length: 20, lowercase: true, uppercase: true, digits: true, symbols: true, avoid_ambiguous: false }
    }
}

/// Uniform random index in `0..n` without modulo bias.
fn random_below(n: usize) -> Result<usize> {
    debug_assert!(n > 0 && n <= u32::MAX as usize);
    let n = n as u32;
    let zone = u32::MAX - (u32::MAX % n);
    loop {
        let mut b = [0u8; 4];
        fill_random(&mut b)?;
        let v = u32::from_le_bytes(b);
        if v < zone {
            return Ok((v % n) as usize);
        }
    }
}

pub fn generate_password(opts: &GeneratorOptions) -> Result<Zeroizing<String>> {
    if !(4..=256).contains(&opts.length) {
        return Err(Error::InvalidParams("length must be between 4 and 256".into()));
    }
    let filter = |set: &str| -> Vec<char> {
        set.chars().filter(|c| !opts.avoid_ambiguous || !AMBIGUOUS.contains(*c)).collect()
    };
    let mut classes: Vec<Vec<char>> = Vec::new();
    if opts.lowercase { classes.push(filter(LOWER)); }
    if opts.uppercase { classes.push(filter(UPPER)); }
    if opts.digits { classes.push(filter(DIGITS)); }
    if opts.symbols { classes.push(filter(SYMBOLS)); }
    if classes.is_empty() {
        return Err(Error::InvalidParams("select at least one character class".into()));
    }
    let pool: Vec<char> = classes.iter().flatten().copied().collect();

    // One char from each selected class guarantees every class appears; the rest from the
    // full pool; then a Fisher–Yates shuffle so the guaranteed chars have no fixed position.
    let mut chars: Zeroizing<Vec<char>> = Zeroizing::new(Vec::with_capacity(opts.length));
    for class in &classes {
        chars.push(class[random_below(class.len())?]);
    }
    while chars.len() < opts.length {
        chars.push(pool[random_below(pool.len())?]);
    }
    for i in (1..chars.len()).rev() {
        let j = random_below(i + 1)?;
        chars.swap(i, j);
    }
    Ok(Zeroizing::new(chars.iter().collect()))
}

/// Rough entropy estimate in bits: `length * log2(pool size)`.
pub fn estimate_entropy_bits(password: &str) -> f64 {
    let (mut l, mut u, mut d, mut s) = (false, false, false, false);
    for c in password.chars() {
        if c.is_ascii_lowercase() { l = true }
        else if c.is_ascii_uppercase() { u = true }
        else if c.is_ascii_digit() { d = true }
        else { s = true }
    }
    let pool = (l as u32) * 26 + (u as u32) * 26 + (d as u32) * 10 + (s as u32) * 33;
    if pool == 0 {
        return 0.0;
    }
    password.chars().count() as f64 * (pool as f64).log2()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn respects_length_and_classes() {
        for _ in 0..200 {
            let p = generate_password(&GeneratorOptions::default()).unwrap();
            assert_eq!(p.chars().count(), 20);
            assert!(p.chars().any(|c| c.is_ascii_lowercase()));
            assert!(p.chars().any(|c| c.is_ascii_uppercase()));
            assert!(p.chars().any(|c| c.is_ascii_digit()));
            assert!(p.chars().any(|c| SYMBOLS.contains(c)));
        }
    }

    #[test]
    fn digits_only_and_ambiguous() {
        let o = GeneratorOptions { length: 32, lowercase: false, uppercase: false, digits: true, symbols: false, avoid_ambiguous: true };
        let p = generate_password(&o).unwrap();
        assert!(p.chars().all(|c| c.is_ascii_digit() && c != '0' && c != '1'));
    }

    #[test]
    fn rejects_no_classes() {
        let o = GeneratorOptions { lowercase: false, uppercase: false, digits: false, symbols: false, ..Default::default() };
        assert!(generate_password(&o).is_err());
    }

    #[test]
    fn entropy() {
        assert!(estimate_entropy_bits("abc") < 40.0);
        assert!(estimate_entropy_bits("Tr0ub4dor&3xyzQ!") > 80.0);
    }
}
