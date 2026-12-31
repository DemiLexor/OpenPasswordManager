//! Security report over the vault, computed in Rust so the UI never needs to
//! receive every password at once.

use std::collections::HashMap;

use serde::Serialize;
use uuid::Uuid;

use crate::generator::estimate_entropy_bits;
use crate::model::{FieldKind, Item};
use crate::sites::host_of;

const SIX_MONTHS: i64 = 182 * 24 * 3600;
pub const WEAK_BITS: f64 = 40.0;

#[derive(Debug, Clone, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    pub score: u32,
    pub weak: Vec<Uuid>,
    pub reused: Vec<Uuid>,
    pub insecure: Vec<Uuid>,
    pub old: Vec<Uuid>,
    pub two_factor: Vec<Uuid>,
    pub passkeys: Vec<Uuid>,
}

/// zxcvbn only looks at this many characters (longer inputs are slow and strong anyway).
const ZXCVBN_MAX: usize = 64;

/// Weak = low character entropy, or guessable by zxcvbn (common passwords, words,
/// keyboard patterns, dates, l33t substitutions, or built from the item's own title,
/// username or website).
pub fn is_weak(password: &str, context: &[&str]) -> bool {
    if estimate_entropy_bits(password) < WEAK_BITS {
        return true;
    }
    let head: String = password.chars().take(ZXCVBN_MAX).collect();
    if u8::from(zxcvbn::zxcvbn(&head, context).score()) < 3 {
        return true;
    }
    // "Netflix2024!!" for netflix.com: what's left without the site's name is weak.
    let lower = head.to_lowercase();
    context.iter().filter(|w| w.chars().count() >= 4).any(|w| {
        lower.contains(&w.to_lowercase()) && {
            let rest = lower.replace(&w.to_lowercase(), "");
            rest.is_empty() || u8::from(zxcvbn::zxcvbn(&rest, &[]).score()) < 3 || estimate_entropy_bits(&rest) < WEAK_BITS
        }
    })
}

fn context(item: &Item) -> Vec<String> {
    let mut words = vec![item.data.title.to_lowercase()];
    if let Some(u) = &item.data.username {
        words.extend(u.to_lowercase().split(['@', '.', '_', '-']).filter(|w| w.len() >= 3).map(str::to_string));
    }
    for host in item.data.urls.iter().filter_map(|u| host_of(u)) {
        words.extend(host.split('.').filter(|w| w.len() >= 3).map(str::to_string));
    }
    words
}

pub fn analyze(items: &[Item], now: i64) -> Report {
    let live: Vec<&Item> = items.iter().filter(|i| !i.data.archived).collect();
    let with_pw: Vec<&Item> = live.iter().copied().filter(|i| i.data.password.as_deref().is_some_and(|p| !p.is_empty())).collect();

    // Borrowed &str keys: no extra copies of the passwords are made.
    let mut groups: HashMap<&str, Vec<Uuid>> = HashMap::new();
    for i in &with_pw {
        groups.entry(i.data.password.as_deref().unwrap_or("")).or_default().push(i.id);
    }

    let mut r = Report {
        weak: with_pw
            .iter()
            .filter(|i| {
                let ctx = context(i);
                let ctx: Vec<&str> = ctx.iter().map(String::as_str).collect();
                is_weak(i.data.password.as_deref().unwrap_or(""), &ctx)
            })
            .map(|i| i.id)
            .collect(),
        reused: groups.into_values().filter(|g| g.len() > 1).flatten().collect(),
        insecure: live
            .iter()
            .filter(|i| i.data.urls.iter().any(|u| u.trim().to_ascii_lowercase().starts_with("http://")))
            .map(|i| i.id)
            .collect(),
        old: with_pw.iter().filter(|i| now - i.data.password_changed_at.unwrap_or(i.created_at) > SIX_MONTHS).map(|i| i.id).collect(),
        two_factor: live
            .iter()
            .filter(|i| i.data.otp.is_some() || i.data.fields.iter().any(|f| f.kind == FieldKind::Otp))
            .map(|i| i.id)
            .collect(),
        passkeys: live.iter().filter(|i| i.data.passkey.is_some()).map(|i| i.id).collect(),
        score: 1000,
    };

    if !with_pw.is_empty() {
        let total = with_pw.len() as f64;
        let mut score = 1000.0;
        score -= r.weak.len() as f64 / total * 400.0;
        score -= r.reused.len() as f64 / total * 300.0;
        score -= r.insecure.len() as f64 / live.len().max(1) as f64 * 100.0;
        score -= r.old.len() as f64 / total * 50.0;
        r.score = score.clamp(0.0, 1000.0).round() as u32;
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::ItemData;

    fn item(pw: &str, url: &str, changed: i64) -> Item {
        let mut d = ItemData::default();
        d.password = Some(pw.into());
        d.urls = vec![url.into()];
        d.password_changed_at = Some(changed);
        Item { id: Uuid::new_v4(), vault_id: Uuid::nil(), created_at: changed, updated_at: changed, revision: 1, data: d }
    }

    #[test]
    fn report() {
        let now = 1_800_000_000;
        let items = vec![
            item("abc", "https://a.com", now),
            item("Str0ng&Unique!Pass#2026", "http://b.com", now),
            item("same-Long-Passw0rd!", "https://c.com", now - SIX_MONTHS - 1),
            item("same-Long-Passw0rd!", "https://d.com", now),
        ];
        let r = analyze(&items, now);
        assert_eq!(r.weak, vec![items[0].id]);
        assert_eq!(r.reused.len(), 2);
        assert_eq!(r.insecure, vec![items[1].id]);
        assert_eq!(r.old, vec![items[2].id]);
        assert!(r.score < 1000);
        assert_eq!(analyze(&[], now).score, 1000);
    }

    #[test]
    fn zxcvbn_catches_guessable_passwords_with_high_entropy() {
        // Long and mixed, but a dictionary word + year + symbol, or built from the site.
        for pw in ["Password2024!", "Qwerty123456!", "Iloveyou1990$"] {
            assert!(estimate_entropy_bits(pw) >= WEAK_BITS, "{pw}");
            assert!(is_weak(pw, &[]), "{pw} should be weak");
        }
        assert!(is_weak("Netflix2024!!", &["netflix"]));
        assert!(!is_weak("x7#Kp9!vQ2m@Lr4$Zt8w", &[]));
        assert!(!is_weak("correct-horse-battery-staple-orbit", &[]));
    }
}
