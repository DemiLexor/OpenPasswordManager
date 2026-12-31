//! Breached-password check with **k-anonymity** (Have I Been Pwned "Pwned Passwords"
//! range API, the same scheme Bitwarden, 1Password and Firefox use).
//!
//! Only the first 5 hex characters of each password's SHA-1 leave the device; the
//! service answers with every known suffix in that bucket (hundreds, plus random
//! padding entries) and the match is done locally. The service never learns the
//! password, its full hash, or whether any of the returned entries matched.
//!
//! This module is pure (no network) so it can be tested; the app does the HTTP calls.

use std::collections::BTreeMap;

use sha1::{Digest, Sha1};
use uuid::Uuid;
use zeroize::Zeroizing;

use crate::model::{FieldKind, Item};

/// One range request and the items whose password hash falls into it.
pub struct RangeQuery {
    /// 5 uppercase hex characters, the only thing sent over the network.
    pub prefix: String,
    /// (item, remaining 35 hex characters of its password's SHA-1).
    entries: Vec<(Uuid, Zeroizing<String>)>,
}

fn sha1_hex(password: &str) -> Zeroizing<String> {
    let digest = Sha1::digest(password.as_bytes());
    Zeroizing::new(data_encoding::HEXUPPER.encode(&digest))
}

/// Groups the live items that have a password by hash prefix. Identical passwords
/// share a request, and the prefixes are returned in sorted (not item) order.
pub fn range_queries(items: &[Item]) -> Vec<RangeQuery> {
    let mut by_prefix: BTreeMap<String, Vec<(Uuid, Zeroizing<String>)>> = BTreeMap::new();
    for item in items.iter().filter(|i| !i.data.archived) {
        // The main password and every custom field marked as a password.
        let secrets = item.data.password.iter().map(String::as_str).chain(
            item.data.fields.iter().filter(|f| f.kind == FieldKind::Password).map(|f| f.value.as_str()),
        );
        let mut seen: Vec<Zeroizing<String>> = Vec::new();
        for pw in secrets.filter(|p| !p.is_empty()) {
            let hex = sha1_hex(pw);
            if !seen.contains(&hex) {
                seen.push(hex.clone());
                by_prefix.entry(hex[..5].to_string()).or_default().push((item.id, Zeroizing::new(hex[5..].to_string())));
            }
        }
    }
    by_prefix.into_iter().map(|(prefix, entries)| RangeQuery { prefix, entries }).collect()
}

impl RangeQuery {
    /// Matches the service's response (`SUFFIX:COUNT` lines) locally. Padding entries
    /// have a count of 0 and are ignored. Returns `(item, times seen in breaches)`.
    pub fn matches(&self, body: &str) -> Vec<(Uuid, u64)> {
        let mut out = Vec::new();
        for line in body.lines() {
            let Some((suffix, count)) = line.trim().split_once(':') else { continue };
            let Ok(count) = count.trim().parse::<u64>() else { continue };
            if count == 0 || suffix.len() != 35 {
                continue;
            }
            for (id, mine) in &self.entries {
                if suffix.eq_ignore_ascii_case(mine) {
                    out.push((*id, count));
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::ItemData;

    fn item(pw: &str) -> Item {
        let mut d = ItemData::default();
        d.password = Some(pw.into());
        Item { id: Uuid::new_v4(), vault_id: Uuid::nil(), created_at: 0, updated_at: 0, revision: 1, data: d }
    }

    #[test]
    fn only_a_prefix_is_exposed_and_matching_is_local() {
        // SHA-1("password") = 5BAA61E4C9B93F3F0682250B6CF8331B7EE68FD8
        let items = vec![item("password"), item("password"), item("x7#Lq-unique-Zp")];
        let qs = range_queries(&items);
        assert_eq!(qs.len(), 2);
        let q = qs.iter().find(|q| q.prefix == "5BAA6").unwrap();
        assert_eq!(q.prefix.len(), 5);

        let body = "0018A45C4D1DEF81644B54AB7F969B88D65:1\r\n\
                    1E4C9B93F3F0682250B6CF8331B7EE68FD8:9659365\r\n\
                    FFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFFF:0\r\n";
        let m = q.matches(body);
        assert_eq!(m.len(), 2, "both items with that password are reported");
        assert!(m.iter().all(|(_, c)| *c == 9_659_365));

        // A padding line (count 0) never matches, even with the right suffix.
        assert!(q.matches("1E4C9B93F3F0682250B6CF8331B7EE68FD8:0").is_empty());
        assert!(q.matches("garbage\nABC:12\n").is_empty());
    }

    #[test]
    fn archived_and_empty_passwords_are_skipped() {
        let mut a = item("password");
        a.data.archived = true;
        assert!(range_queries(&[a, item("")]).is_empty());
    }
}
