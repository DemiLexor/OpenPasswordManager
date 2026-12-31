//! Website icons for login items.
//!
//! Icons are fetched **directly from the website itself** (never through a third-party
//! icon service, so nobody else learns which sites are in the vault), only over HTTPS,
//! only for public host names, and cached encrypted inside the vault so each site is
//! contacted at most once a month. Users can turn this off in Settings.

use std::time::Duration;

use serde::Serialize;
use tauri::State;

use crate::{AppState, CmdResult, err, with_session};

const MAX_HTML: u64 = 512 * 1024;
const MAX_ICON: u64 = 256 * 1024;
/// Re-check sites that had an icon after 30 days, sites without one after 7.
const TTL_FOUND: u64 = 30 * 24 * 3600;
const TTL_MISSING: u64 = 7 * 24 * 3600;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SiteIcon {
    /// `data:` URL, or `None` when the site has no usable icon.
    data_url: Option<String>,
}

/// Cache record: `<unix time>\n<mime>\n<bytes>` (empty mime = "no icon").
fn encode_record(at: u64, mime: &str, bytes: &[u8]) -> Vec<u8> {
    let mut v = format!("{at}\n{mime}\n").into_bytes();
    v.extend_from_slice(bytes);
    v
}

fn decode_record(rec: &[u8]) -> Option<(u64, &str, &[u8])> {
    let a = rec.iter().position(|&b| b == b'\n')?;
    let b = a + 1 + rec[a + 1..].iter().position(|&b| b == b'\n')?;
    let at = std::str::from_utf8(&rec[..a]).ok()?.parse().ok()?;
    let mime = std::str::from_utf8(&rec[a + 1..b]).ok()?;
    Some((at, mime, &rec[b + 1..]))
}

fn data_url(mime: &str, bytes: &[u8]) -> Option<String> {
    (!mime.is_empty() && !bytes.is_empty()).then(|| format!("data:{mime};base64,{}", data_encoding::BASE64.encode(bytes)))
}

/// Accepts a public DNS name only: no IP literals, no `localhost`, no single-label
/// intranet names, so a vault URL can't be used to probe the local network.
pub(crate) fn normalize_host(input: &str) -> Option<String> {
    let s = input.trim();
    let s = s.split_once("://").map_or(s, |(_, rest)| rest);
    let host = s.split(['/', '?', '#']).next()?;
    let host = host.rsplit_once('@').map_or(host, |(_, h)| h);
    let host = host.split(':').next()?.trim_end_matches('.').to_ascii_lowercase();
    if host.len() > 253 || !host.contains('.') {
        return None;
    }
    let labels: Vec<&str> = host.split('.').collect();
    let valid = labels.iter().all(|l| {
        !l.is_empty() && l.len() <= 63 && !l.starts_with('-') && !l.ends_with('-') && l.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
    });
    let tld = labels.last()?;
    if !valid || tld.bytes().all(|b| b.is_ascii_digit()) || matches!(*tld, "local" | "localhost" | "internal" | "lan" | "home" | "arpa") {
        return None;
    }
    Some(host)
}

fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

#[tauri::command]
pub(crate) async fn site_icon(state: State<'_, AppState>, url: String) -> CmdResult<SiteIcon> {
    let Some(host) = normalize_host(&url) else { return Ok(SiteIcon { data_url: None }) };
    let enabled = state.lock().settings.site_icons;
    let cached = with_session(&state, |s| s.icon(&host))?;
    if let Some(rec) = &cached
        && let Some((at, mime, bytes)) = decode_record(rec)
    {
        let ttl = if mime.is_empty() { TTL_MISSING } else { TTL_FOUND };
        if !enabled || now().saturating_sub(at) < ttl {
            return Ok(SiteIcon { data_url: data_url(mime, bytes) });
        }
    }
    if !enabled {
        return Ok(SiteIcon { data_url: None });
    }

    let st = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let fetched = fetch_icon(&host);
        let (mime, bytes) = fetched.clone().unwrap_or_default();
        // Network failure with an older icon in cache: keep showing the old one.
        if fetched.is_none()
            && let Some(rec) = &cached
            && let Some((_, m, b)) = decode_record(rec)
            && !m.is_empty()
        {
            return Ok(SiteIcon { data_url: data_url(m, b) });
        }
        with_session(&st, |s| s.set_icon(&host, &encode_record(now(), &mime, &bytes)))?;
        Ok(SiteIcon { data_url: data_url(&mime, &bytes) })
    })
    .await
    .map_err(|e| err("internal", e.to_string()))?
}

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .https_only(true)
        .max_redirects(4)
        .http_status_as_error(false)
        .timeout_connect(Some(Duration::from_secs(6)))
        .timeout_global(Some(Duration::from_secs(12)))
        .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0 Safari/537.36")
        .build()
        .into()
}

/// GET `url`; pages are truncated at `limit` (the icons are in `<head>`), images
/// larger than `limit` are rejected.
fn get(agent: &ureq::Agent, url: &str, limit: u64, truncate: bool) -> Option<(String, Vec<u8>)> {
    use std::io::Read;
    let mut r = agent.get(url).header("Accept-Language", "en").call().ok()?;
    if !r.status().is_success() {
        return None;
    }
    let ctype = r.headers().get("content-type").and_then(|v| v.to_str().ok()).unwrap_or("").to_ascii_lowercase();
    let mut body = Vec::new();
    r.body_mut().with_config().limit(u64::MAX).reader().take(limit + 1).read_to_end(&mut body).ok()?;
    if body.len() as u64 > limit {
        if !truncate {
            return None;
        }
        body.truncate(limit as usize);
    }
    Some((ctype, body))
}

/// Tries the icons declared in the home page (largest first), then `/favicon.ico`.
fn fetch_icon(host: &str) -> Option<(String, Vec<u8>)> {
    let agent = agent();
    let base = format!("https://{host}/");
    let mut candidates = Vec::new();
    if let Some((ctype, html)) = get(&agent, &base, MAX_HTML, true)
        && ctype.contains("html")
    {
        candidates = icon_links(&String::from_utf8_lossy(&html), host);
    }
    candidates.push(format!("https://{host}/favicon.ico"));
    for url in candidates.into_iter().take(4) {
        if let Some((_, bytes)) = get(&agent, &url, MAX_ICON, false)
            && let Some(mime) = sniff(&bytes)
        {
            return Some((mime.to_string(), bytes));
        }
    }
    None
}

/// Image type from the bytes themselves (never trust the server's content-type).
fn sniff(b: &[u8]) -> Option<&'static str> {
    if b.len() < 16 {
        return None;
    }
    if b.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("image/png")
    } else if b.starts_with(&[0, 0, 1, 0]) {
        Some("image/x-icon")
    } else if b.starts_with(b"\xff\xd8\xff") {
        Some("image/jpeg")
    } else if b.starts_with(b"GIF8") {
        Some("image/gif")
    } else if b.starts_with(b"RIFF") && &b[8..12] == b"WEBP" {
        Some("image/webp")
    } else {
        // SVG shown through <img> can't run scripts, but only accept real SVG.
        let head = String::from_utf8_lossy(&b[..b.len().min(512)]).to_ascii_lowercase();
        let head = head.trim_start_matches('\u{feff}').trim_start();
        (head.starts_with("<svg") || (head.starts_with("<?xml") && head.contains("<svg"))).then_some("image/svg+xml")
    }
}

/// `<link rel="…icon…" href sizes>` entries of a page, best (largest) first, as
/// absolute HTTPS URLs.
fn icon_links(html: &str, host: &str) -> Vec<String> {
    let lower = html.to_ascii_lowercase();
    let mut found: Vec<(u32, String)> = Vec::new();
    let mut pos = 0;
    while let Some(i) = lower[pos..].find("<link") {
        let start = pos + i;
        let Some(len) = lower[start..].find('>') else { break };
        let tag = &html[start..start + len];
        pos = start + len;
        let rel = attr(tag, "rel").unwrap_or_default().to_ascii_lowercase();
        if !rel.split_whitespace().any(|r| r == "icon" || r == "apple-touch-icon" || r == "apple-touch-icon-precomposed") {
            continue;
        }
        let Some(href) = attr(tag, "href") else { continue };
        let Some(url) = resolve(&href, host) else { continue };
        let size = attr(tag, "sizes")
            .and_then(|s| s.split(['x', 'X']).next().and_then(|n| n.trim().parse().ok()))
            .unwrap_or(if rel.contains("apple-touch-icon") { 180 } else { 16 });
        // Prefer a crisp icon around 64-192 px; huge images just waste bandwidth.
        let score = if size > 256 { 64 } else { size };
        found.push((score, url));
    }
    found.sort_by_key(|(s, _)| std::cmp::Reverse(*s));
    found.dedup_by(|a, b| a.1 == b.1);
    found.into_iter().map(|(_, u)| u).collect()
}

fn attr(tag: &str, name: &str) -> Option<String> {
    let lower = tag.to_ascii_lowercase();
    let mut from = 0;
    while let Some(i) = lower[from..].find(name) {
        let at = from + i;
        from = at + name.len();
        let before_ok = at == 0 || lower.as_bytes()[at - 1].is_ascii_whitespace();
        let rest = lower[from..].trim_start();
        if !before_ok || !rest.starts_with('=') {
            continue;
        }
        let value_start = tag.len() - rest.len() + 1;
        let v = tag[value_start..].trim_start();
        let (val, _) = match v.chars().next()? {
            q @ ('"' | '\'') => v[1..].split_once(q)?,
            _ => v.split_once(|c: char| c.is_whitespace() || c == '/').unwrap_or((v, "")),
        };
        return Some(val.replace("&amp;", "&"));
    }
    None
}

fn resolve(href: &str, host: &str) -> Option<String> {
    let href = href.trim();
    let url = if href.starts_with("https://") {
        href.to_string()
    } else if let Some(rest) = href.strip_prefix("//") {
        format!("https://{rest}")
    } else if href.starts_with('/') {
        format!("https://{host}{href}")
    } else if href.contains(':') {
        return None; // http:, data:, javascript: …
    } else {
        format!("https://{host}/{href}")
    };
    // The icon itself must also live on a public host.
    normalize_host(&url)?;
    Some(url)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hosts() {
        assert_eq!(normalize_host("https://www.Amazon.com/ap/signin?x=1").as_deref(), Some("www.amazon.com"));
        assert_eq!(normalize_host("accounts.google.com").as_deref(), Some("accounts.google.com"));
        assert_eq!(normalize_host("https://user:pw@github.com:443/").as_deref(), Some("github.com"));
        for bad in ["http://192.168.1.1", "localhost", "https://router", "nas.local", "10.0.0.1:8080", "[::1]", "a..b", ""] {
            assert_eq!(normalize_host(bad), None, "{bad}");
        }
    }

    #[test]
    fn parses_icon_links() {
        let html = r#"<html><head>
            <link rel="stylesheet" href="/a.css">
            <LINK REL="icon" type="image/png" href="/fav-32.png" sizes="32x32">
            <link href='https://cdn.example.com/touch.png' rel='apple-touch-icon'>
            <link rel="shortcut icon" href="favicon.ico">
            <link rel="icon" href="javascript:alert(1)">
            <link rel="icon" href="http://insecure.example.com/i.png">
        </head></html>"#;
        assert_eq!(
            icon_links(html, "example.com"),
            vec!["https://cdn.example.com/touch.png", "https://example.com/fav-32.png", "https://example.com/favicon.ico"]
        );
    }

    #[test]
    fn sniffs_only_images() {
        assert_eq!(sniff(b"\x89PNG\r\n\x1a\n0000000000"), Some("image/png"));
        assert_eq!(sniff(b"<svg xmlns='http://www.w3.org/2000/svg'></svg>"), Some("image/svg+xml"));
        assert_eq!(sniff(b"<!doctype html><html>hello</html>"), None);
    }

    #[test]
    fn record_roundtrip() {
        let rec = encode_record(42, "image/png", b"\x00\n\x01");
        assert_eq!(decode_record(&rec), Some((42, "image/png", &b"\x00\n\x01"[..])));
        assert_eq!(decode_record(&encode_record(7, "", b"")), Some((7, "", &b""[..])));
    }
}

#[cfg(test)]
mod live {
    /// `cargo test -p openpassword-desktop live_icons -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn live_icons() {
        for h in ["www.amazon.com", "accounts.google.com", "github.com", "www.netflix.com", "www.paypal.com"] {
            let a = super::agent();
            let page = super::get(&a, &format!("https://{h}/"), super::MAX_HTML, true);
            println!("  page: {:?}", page.as_ref().map(|(c, b)| (c.clone(), b.len())));
            if let Some((_, b)) = &page { println!("  links: {:?}", super::icon_links(&String::from_utf8_lossy(b), h)); }
            let r = super::fetch_icon(h);
            println!("{h}: {:?}", r.map(|(m, b)| (m, b.len())));
        }
    }
}
