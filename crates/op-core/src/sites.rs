//! Compromised websites: matches the logins' domains against the public catalogue
//! of known data breaches (Have I Been Pwned `/api/v3/breaches`). The catalogue is
//! downloaded whole and compared locally, so no domain or account leaves the device.
//!
//! A login is flagged when the site suffered a breach that exposed passwords **after**
//! the login's password was last changed: that password must be considered known.
//!
//! Also resolves the breach names returned by an e-mail exposure lookup.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::import::onepux::parse_rfc3339;
use crate::model::Item;

/// Catalogues bigger than this are rejected (the real one is ~1-2 MB).
pub const MAX_CATALOG_BYTES: usize = 16 * 1024 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SiteBreach {
    pub name: String,
    pub title: String,
    pub domain: String,
    /// `YYYY-MM-DD` as published.
    pub breach_date: String,
    /// When the breach became public in the catalogue (unix seconds).
    pub added_at: i64,
    pub pwn_count: u64,
    pub data_classes: Vec<String>,
}

impl SiteBreach {
    pub fn exposed_passwords(&self) -> bool {
        self.data_classes.iter().any(|c| c == "Passwords")
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Raw {
    name: String,
    #[serde(default)]
    title: String,
    #[serde(default)]
    domain: String,
    #[serde(default)]
    breach_date: String,
    #[serde(default)]
    added_date: String,
    #[serde(default)]
    pwn_count: u64,
    #[serde(default)]
    data_classes: Vec<String>,
    #[serde(default)]
    is_fabricated: bool,
    #[serde(default)]
    is_spam_list: bool,
    #[serde(default)]
    is_retired: bool,
}

/// Parses the catalogue, dropping fabricated, spam-list and retired entries.
pub fn parse_catalog(json: &[u8]) -> crate::Result<Vec<SiteBreach>> {
    if json.len() > MAX_CATALOG_BYTES {
        return Err(crate::Error::InvalidParams("breach catalogue too large".into()));
    }
    let raw: Vec<Raw> = serde_json::from_slice(json)?;
    Ok(raw
        .into_iter()
        .filter(|r| !r.is_fabricated && !r.is_spam_list && !r.is_retired)
        .map(|r| SiteBreach {
            title: if r.title.is_empty() { r.name.clone() } else { r.title },
            name: r.name,
            domain: r.domain.trim().trim_start_matches("www.").to_ascii_lowercase(),
            added_at: parse_rfc3339(&r.added_date).unwrap_or(0),
            breach_date: r.breach_date,
            pwn_count: r.pwn_count,
            data_classes: r.data_classes,
        })
        .collect())
}

/// Lower-cased host of a URL (`https://user@www.Site.com:443/x` → `site.com`).
pub fn host_of(url: &str) -> Option<String> {
    let rest = url.trim().split_once("://").map_or(url.trim(), |(_, r)| r);
    let authority = rest.split(['/', '?', '#']).next()?;
    let host = authority.rsplit('@').next()?.split(':').next()?.trim_end_matches('.').to_ascii_lowercase();
    let host = host.strip_prefix("www.").unwrap_or(&host).to_string();
    (host.contains('.') && !host.is_empty()).then_some(host)
}

fn domain_matches(host: &str, domain: &str) -> bool {
    !domain.is_empty() && (host == domain || host.strip_suffix(domain).is_some_and(|p| p.ends_with('.')))
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct CompromisedLogin {
    pub id: Uuid,
    pub title: String,
    pub domain: String,
    pub breach_date: String,
    pub pwn_count: u64,
}

/// Logins whose site leaked passwords after the login's password was last set.
pub fn compromised(items: &[Item], catalog: &[SiteBreach]) -> Vec<CompromisedLogin> {
    let pw_breaches: Vec<&SiteBreach> = catalog.iter().filter(|b| b.exposed_passwords() && !b.domain.is_empty()).collect();
    let mut out = Vec::new();
    for item in items.iter().filter(|i| !i.data.archived && i.data.password.as_deref().is_some_and(|p| !p.is_empty())) {
        let set_at = item.data.password_changed_at.unwrap_or(item.created_at);
        let hosts: Vec<String> = item.data.urls.iter().filter_map(|u| host_of(u)).collect();
        let hit = pw_breaches
            .iter()
            .filter(|b| b.added_at > set_at && hosts.iter().any(|h| domain_matches(h, &b.domain)))
            .max_by_key(|b| b.added_at);
        if let Some(b) = hit {
            out.push(CompromisedLogin {
                id: item.id,
                title: b.title.clone(),
                domain: b.domain.clone(),
                breach_date: b.breach_date.clone(),
                pwn_count: b.pwn_count,
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::ItemData;

    const CATALOG: &str = r#"[
      {"Name":"Adobe","Title":"Adobe","Domain":"adobe.com","BreachDate":"2013-10-04","AddedDate":"2013-12-04T00:00:00Z","PwnCount":152445165,"DataClasses":["Email addresses","Password hints","Passwords","Usernames"],"IsFabricated":false,"IsSpamList":false,"IsRetired":false},
      {"Name":"Scraped","Title":"Scraped Site","Domain":"scraped.com","BreachDate":"2021-01-01","AddedDate":"2021-02-01T00:00:00Z","PwnCount":10,"DataClasses":["Email addresses"]},
      {"Name":"Fake","Title":"Fake","Domain":"fake.com","AddedDate":"2021-02-01T00:00:00Z","DataClasses":["Passwords"],"IsFabricated":true}
    ]"#;

    fn login(url: &str, changed: i64) -> Item {
        let mut d = ItemData::default();
        d.password = Some("x".into());
        d.urls = vec![url.into()];
        d.password_changed_at = Some(changed);
        Item { id: Uuid::new_v4(), vault_id: Uuid::nil(), created_at: changed, updated_at: changed, revision: 1, data: d }
    }

    #[test]
    fn hosts() {
        assert_eq!(host_of("https://user@www.Adobe.com:443/x?y").as_deref(), Some("adobe.com"));
        assert_eq!(host_of("account.adobe.com/login").as_deref(), Some("account.adobe.com"));
        assert_eq!(host_of("localhost"), None);
        assert!(domain_matches("account.adobe.com", "adobe.com"));
        assert!(!domain_matches("notadobe.com", "adobe.com"));
    }

    #[test]
    fn flags_logins_older_than_a_password_breach() {
        let cat = parse_catalog(CATALOG.as_bytes()).unwrap();
        assert_eq!(cat.len(), 2, "fabricated entries are dropped");
        let before = login("https://accounts.adobe.com", 1_300_000_000);
        let after = login("https://adobe.com", 1_700_000_000);
        let scraped = login("https://scraped.com", 1_000_000_000);
        let other = login("https://example.com", 1_000_000_000);
        let r = compromised(&[before.clone(), after, scraped, other], &cat);
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].id, before.id);
        assert_eq!(r[0].title, "Adobe");
    }
}
