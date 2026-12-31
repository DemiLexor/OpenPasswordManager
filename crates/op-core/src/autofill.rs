//! Which saved logins may be offered on a web page (browser extension).
//!
//! Matching is by **registrable domain** (eTLD+1, from the Public Suffix List), so
//! `login.example.co.uk` matches a login saved for `example.co.uk`, but `evil.co.uk` or
//! `example.co.uk.evil.com` never do. Extra rules:
//!
//! * Only `http`/`https` pages. A login saved for an `https` site is never offered on
//!   plain `http` (the password would travel unencrypted).
//! * IP addresses, `localhost` and single-label hosts need the exact host **and port**.
//! * An explicit port in the saved URL must match.

use crate::model::{Field, FieldKind, Item, ItemData};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Origin {
    pub scheme: String,
    pub host: String,
    pub port: Option<u16>,
}

/// Parses a URL into scheme/host/port. Saved URLs without a scheme are taken as https.
pub fn parse_origin(url: &str) -> Option<Origin> {
    let url = url.trim();
    let (scheme, rest) = match url.split_once("://") {
        Some((s, r)) => (s.to_ascii_lowercase(), r),
        None => ("https".to_string(), url),
    };
    if scheme != "http" && scheme != "https" {
        return None;
    }
    let authority = rest.split(['/', '?', '#']).next()?;
    let hostport = authority.rsplit('@').next()?;
    let (host, port) = if let Some(v6) = hostport.strip_prefix('[') {
        let (h, after) = v6.split_once(']')?;
        (h.to_string(), after.strip_prefix(':').and_then(|p| p.parse().ok()))
    } else {
        match hostport.rsplit_once(':') {
            Some((h, p)) if !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()) => (h.to_string(), Some(p.parse().ok()?)),
            _ => (hostport.to_string(), None),
        }
    };
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    if host.is_empty() || host.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return None;
    }
    let default = if scheme == "https" { 443 } else { 80 };
    Some(Origin { port: port.filter(|p| *p != default), scheme, host })
}

fn needs_exact(host: &str) -> bool {
    host == "localhost" || !host.contains('.') || host.parse::<std::net::IpAddr>().is_ok() || host.contains(':')
}

/// Registrable domain (eTLD+1) of a host, if it has one.
pub fn site_of(host: &str) -> Option<&str> {
    if needs_exact(host) {
        return None;
    }
    psl::domain_str(host)
}

/// 2 = same host, 1 = same registrable domain, `None` = must not be offered.
pub fn match_quality(page_url: &str, saved_url: &str) -> Option<u8> {
    let page = parse_origin(page_url)?;
    if !page_url.trim().to_ascii_lowercase().starts_with("http") {
        return None;
    }
    let saved = parse_origin(saved_url)?;
    if saved.scheme == "https" && page.scheme == "http" {
        return None;
    }
    if saved.port.is_some() && saved.port != page.port {
        return None;
    }
    if page.host == saved.host {
        return (!needs_exact(&page.host) || saved.port == page.port).then_some(2);
    }
    let (a, b) = (site_of(&page.host)?, site_of(&saved.host)?);
    (a == b).then_some(1)
}

/// Logins (with a password) that may be offered on `page_url`, best matches first.
pub fn logins_for<'a>(items: &'a [Item], page_url: &str) -> Vec<(&'a Item, u8)> {
    let mut out: Vec<(&Item, u8)> = items
        .iter()
        .filter(|i| !i.data.archived && i.data.password.as_deref().is_some_and(|p| !p.is_empty()))
        .filter_map(|i| i.data.urls.iter().filter_map(|u| match_quality(page_url, u)).max().map(|q| (i, q)))
        .collect();
    out.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.data.title.to_lowercase().cmp(&b.0.data.title.to_lowercase())));
    out
}

/// Label of the custom field that marks a login done with an identity provider
/// ("Sign in with Google"). Such logins have no password.
pub const SIGN_IN_WITH: &str = "Sign in with";

/// Identity providers the browser extension recognises, as shown to the user.
pub const PROVIDERS: &[&str] = &[
    "Google", "Facebook", "Apple", "Microsoft", "GitHub", "X", "Discord", "LinkedIn", "Amazon", "Steam", "Twitch",
    "Epic Games", "PlayStation", "Xbox", "Yahoo", "GitLab", "Slack",
];

/// The provider of a "sign in with …" login, if the item is one.
pub fn sign_in_with(data: &ItemData) -> Option<&str> {
    data.fields.iter().find(|f| f.label == SIGN_IN_WITH && !f.value.trim().is_empty()).map(|f| f.value.trim())
}

/// The custom field recording that a site is used through `provider`.
pub fn sign_in_with_field(provider: &str) -> Field {
    Field { id: uuid::Uuid::new_v4(), label: SIGN_IN_WITH.to_string(), kind: FieldKind::Text, value: provider.to_string() }
}

/// "Sign in with …" logins (no password needed) that may be offered on `page_url`.
pub fn social_logins_for<'a>(items: &'a [Item], page_url: &str) -> Vec<(&'a Item, u8, &'a str)> {
    let mut out: Vec<(&Item, u8, &str)> = items
        .iter()
        .filter(|i| !i.data.archived)
        .filter_map(|i| {
            let provider = sign_in_with(&i.data)?;
            let q = i.data.urls.iter().filter_map(|u| match_quality(page_url, u)).max()?;
            Some((i, q, provider))
        })
        .collect();
    out.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.2.cmp(b.2)));
    out
}

/// Item ids allowed on `page_url` (used to authorise a credential request).
pub fn allowed(item: &Item, page_url: &str) -> bool {
    !item.data.archived && item.data.urls.iter().any(|u| match_quality(page_url, u).is_some())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registrable_domain_matching() {
        assert_eq!(match_quality("https://accounts.google.com/signin", "https://accounts.google.com"), Some(2));
        assert_eq!(match_quality("https://mail.google.com/", "google.com"), Some(1));
        assert_eq!(match_quality("https://login.example.co.uk/", "https://example.co.uk"), Some(1));
        assert_eq!(match_quality("https://evil.co.uk/", "https://example.co.uk"), None);
        assert_eq!(match_quality("https://example.co.uk.evil.com/", "https://example.co.uk"), None);
        assert_eq!(match_quality("https://notgoogle.com/", "https://google.com"), None);
        // github.io is a public suffix: different users' pages are different sites.
        assert_eq!(match_quality("https://alice.github.io/", "https://bob.github.io"), None);
    }

    #[test]
    fn scheme_port_and_local_rules() {
        assert_eq!(match_quality("http://example.com/", "https://example.com"), None, "https login never on http");
        assert_eq!(match_quality("https://example.com/", "http://example.com"), Some(2));
        assert_eq!(match_quality("https://example.com:8443/", "https://example.com:8443"), Some(2));
        assert_eq!(match_quality("https://example.com/", "https://example.com:8443"), None);
        assert_eq!(match_quality("http://192.168.1.1/", "http://192.168.1.1"), Some(2));
        assert_eq!(match_quality("http://192.168.1.2/", "http://192.168.1.1"), None);
        assert_eq!(match_quality("http://localhost:3000/", "http://localhost:8080"), None);
        assert_eq!(match_quality("http://localhost:3000/", "http://localhost:3000"), Some(2));
        assert_eq!(match_quality("file:///C:/x.html", "https://example.com"), None);
        assert_eq!(match_quality("javascript:alert(1)", "https://example.com"), None);
        assert_eq!(match_quality("https://user:pw@example.com/", "example.com"), Some(2));
    }

    fn item(title: &str, url: &str, password: Option<&str>, provider: Option<&str>) -> Item {
        let mut data = ItemData::default();
        data.title = title.into();
        data.urls = vec![url.into()];
        data.password = password.map(Into::into);
        if let Some(p) = provider {
            data.fields.push(sign_in_with_field(p));
        }
        Item { id: uuid::Uuid::new_v4(), vault_id: uuid::Uuid::nil(), created_at: 0, updated_at: 0, revision: 0, data }
    }

    #[test]
    fn social_logins_are_matched_by_site() {
        let items = vec![
            item("Rockstar", "https://rockstargames.com", None, Some("Google")),
            item("Rockstar pw", "https://rockstargames.com", Some("pw"), None),
            item("Other", "https://example.com", None, Some("Facebook")),
            item("Empty", "https://rockstargames.com", None, Some("  ")),
        ];
        let s = social_logins_for(&items, "https://signin.rockstargames.com/login");
        assert_eq!(s.len(), 1);
        assert_eq!((s[0].0.data.title.as_str(), s[0].2), ("Rockstar", "Google"));
        // Password logins and social logins stay separate.
        assert_eq!(logins_for(&items, "https://rockstargames.com/").len(), 1);
        assert!(social_logins_for(&items, "https://evil.com/").is_empty());
        assert_eq!(sign_in_with(&items[1].data), None);
    }
}
