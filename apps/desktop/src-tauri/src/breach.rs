//! Watchtower online checks. Three sources, all compared **locally**:
//!
//! * **Breached passwords**: Have I Been Pwned range API (k-anonymity, `op_core::breach`):
//!   only 5-character SHA-1 prefixes are sent, with response padding on.
//! * **Compromised websites**: the public HIBP breach catalogue is downloaded whole
//!   and matched against the logins' domains on this device (`op_core::sites`).
//! * **Exposed e-mail addresses** (opt-in): each address is looked up on XposedOrNot.
//!   This one does send the address, so it only runs when the user enables it.
//!
//! Results are cached encrypted in the vault (`Session::set_cache_blob`). Nothing
//! runs in the background unless the user turned on the automatic check.

use std::collections::{BTreeMap, HashMap};
use std::sync::Mutex;
use std::time::Duration;

use op_core::breach::{self, RangeQuery};
use op_core::model::{FieldKind, Item};
use op_core::sites::{self, CompromisedLogin, SiteBreach};
use serde::{Deserialize, Serialize};
use tauri::State;
use uuid::Uuid;

use crate::{AppState, CmdResult, err, with_visible};

const RANGE_API: &str = "https://api.pwnedpasswords.com/range/";
const CATALOG_API: &str = "https://haveibeenpwned.com/api/v3/breaches";
const EMAIL_API: &str = "https://api.xposedornot.com/v1/check-email/";
const PARALLEL: usize = 6;
const MAX_BODY: u64 = 2 * 1024 * 1024;
const MAX_EMAILS: usize = 40;
const CACHE: &str = "watchtower";

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Breached {
    id: Uuid,
    count: u64,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EmailBreach {
    name: String,
    title: String,
    breach_date: String,
    passwords: bool,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ExposedEmail {
    email: String,
    breaches: Vec<EmailBreach>,
    items: Vec<Uuid>,
}

#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Compromised {
    id: Uuid,
    title: String,
    domain: String,
    breach_date: String,
    pwn_count: u64,
}

impl From<CompromisedLogin> for Compromised {
    fn from(c: CompromisedLogin) -> Self {
        Compromised { id: c.id, title: c.title, domain: c.domain, breach_date: c.breach_date, pwn_count: c.pwn_count }
    }
}

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct ScanReport {
    /// Unix seconds of the check.
    checked_at: i64,
    breached: Vec<Breached>,
    /// Passwords checked (unique hashes groups).
    checked: usize,
    /// Buckets that couldn't be fetched (network error); the result is partial.
    failed: usize,
    compromised: Vec<Compromised>,
    /// False when the breach catalogue couldn't be downloaded.
    sites_checked: bool,
    emails: Vec<ExposedEmail>,
    emails_checked: usize,
    emails_failed: usize,
}

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .https_only(true)
        .max_redirects(0)
        .timeout_connect(Some(Duration::from_secs(8)))
        .timeout_global(Some(Duration::from_secs(30)))
        .user_agent("OpenPassword-Watchtower")
        .build()
        .into()
}

fn fetch_range(agent: &ureq::Agent, prefix: &str) -> Option<String> {
    let mut r = agent.get(format!("{RANGE_API}{prefix}")).header("Add-Padding", "true").call().ok()?;
    r.body_mut().with_config().limit(MAX_BODY).read_to_string().ok()
}

fn fetch_catalog(agent: &ureq::Agent) -> Option<Vec<SiteBreach>> {
    let mut r = agent.get(CATALOG_API).call().ok()?;
    let body = r.body_mut().with_config().limit(sites::MAX_CATALOG_BYTES as u64).read_to_vec().ok()?;
    sites::parse_catalog(&body).ok()
}

/// `Some(names)` (possibly empty) or `None` on a network/service error.
fn fetch_email(agent: &ureq::Agent, email: &str) -> Option<Vec<String>> {
    let url = format!("{EMAIL_API}{}", percent_encode(email));
    match agent.get(&url).config().http_status_as_error(false).build().call() {
        Ok(r) if r.status() == 404 => Some(Vec::new()),
        Ok(mut r) if r.status() == 200 => {
            let v: serde_json::Value = serde_json::from_str(&r.body_mut().with_config().limit(MAX_BODY).read_to_string().ok()?).ok()?;
            let names = v.get("breaches")?.as_array()?.iter().flat_map(|g| g.as_array().into_iter().flatten()).filter_map(|n| n.as_str());
            Some(names.map(str::to_string).collect())
        }
        _ => None,
    }
}

fn percent_encode(s: &str) -> String {
    s.bytes()
        .map(|b| if b.is_ascii_alphanumeric() || b"@._-+".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") })
        .collect()
}

fn looks_like_email(s: &str) -> bool {
    let s = s.trim();
    let Some((user, domain)) = s.split_once('@') else { return false };
    !user.is_empty() && domain.contains('.') && !domain.starts_with('.') && !domain.ends_with('.') && s.len() <= 254
        && !s.chars().any(|c| c.is_whitespace() || c.is_control())
}

/// E-mail addresses used in the logins (usernames and e-mail fields) → items.
fn emails_of(items: &[Item]) -> BTreeMap<String, Vec<Uuid>> {
    let mut out: BTreeMap<String, Vec<Uuid>> = BTreeMap::new();
    for i in items.iter().filter(|i| !i.data.archived) {
        let fields = i.data.fields.iter().filter(|f| f.kind == FieldKind::Email).map(|f| f.value.as_str());
        for e in i.data.username.iter().map(String::as_str).chain(fields).filter(|e| looks_like_email(e)) {
            let ids = out.entry(e.trim().to_lowercase()).or_default();
            if !ids.contains(&i.id) {
                ids.push(i.id);
            }
        }
    }
    out
}

fn now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64)
}

#[tauri::command]
pub(crate) fn watchtower_cached(state: State<'_, AppState>) -> CmdResult<Option<ScanReport>> {
    with_visible(&state, |s, _| Ok(s.cache_blob(CACHE)?.and_then(|b| serde_json::from_slice(&b).ok())))
}

#[tauri::command]
pub(crate) async fn watchtower_scan(state: State<'_, AppState>, include_emails: bool) -> CmdResult<ScanReport> {
    let (queries, items) = with_visible(&state, |s, vis| {
        let items: Vec<_> = s.list_items(None)?.into_iter().filter(|i| vis.contains(&i.vault_id)).collect();
        Ok((breach::range_queries(&items), items))
    })?;
    let emails = if include_emails { emails_of(&items) } else { BTreeMap::new() };
    let report = tauri::async_runtime::spawn_blocking(move || {
        let a = agent();
        let mut r = run(queries, |p| fetch_range(&a, p));
        let catalog = fetch_catalog(&a);
        r.sites_checked = catalog.is_some();
        let catalog = catalog.unwrap_or_default();
        r.compromised = sites::compromised(&items, &catalog).into_iter().map(Compromised::from).collect();
        check_emails(&mut r, emails, &catalog, |e| {
            // XposedOrNot allows about one request per second.
            std::thread::sleep(Duration::from_millis(1100));
            fetch_email(&a, e)
        });
        r.checked_at = now();
        r
    })
    .await
    .map_err(|e| err("internal", e.to_string()))?;
    let json = serde_json::to_vec(&report).map_err(|e| err("internal", e.to_string()))?;
    with_visible(&state, |s, _| s.set_cache_blob(CACHE, &json))?;
    Ok(report)
}

fn check_emails(r: &mut ScanReport, emails: BTreeMap<String, Vec<Uuid>>, catalog: &[SiteBreach], get: impl Fn(&str) -> Option<Vec<String>>) {
    let by_name: HashMap<String, &SiteBreach> = catalog.iter().map(|b| (b.name.to_lowercase(), b)).collect();
    for (email, ids) in emails.into_iter().take(MAX_EMAILS) {
        r.emails_checked += 1;
        let Some(names) = get(&email) else {
            r.emails_failed += 1;
            continue;
        };
        if names.is_empty() {
            continue;
        }
        let mut breaches: Vec<EmailBreach> = names
            .into_iter()
            .map(|n| match by_name.get(&n.to_lowercase()) {
                Some(b) => EmailBreach { name: n, title: b.title.clone(), breach_date: b.breach_date.clone(), passwords: b.exposed_passwords() },
                None => EmailBreach { title: n.clone(), name: n, breach_date: String::new(), passwords: false },
            })
            .collect();
        breaches.sort_by(|a, b| b.breach_date.cmp(&a.breach_date));
        r.emails.push(ExposedEmail { email, breaches, items: ids });
    }
}

fn run(queries: Vec<RangeQuery>, get: impl Fn(&str) -> Option<String> + Sync) -> ScanReport {
    let checked = queries.len();
    let queue = Mutex::new(queries.into_iter());
    let out = Mutex::new((Vec::new(), 0usize));
    std::thread::scope(|sc| {
        for _ in 0..PARALLEL {
            sc.spawn(|| {
                loop {
                    let Some(q) = queue.lock().unwrap().next() else { break };
                    let found = get(&q.prefix).map(|body| q.matches(&body));
                    let mut o = out.lock().unwrap();
                    match found {
                        Some(m) => o.0.extend(m.into_iter().map(|(id, count)| Breached { id, count })),
                        None => o.1 += 1,
                    }
                }
            });
        }
    });
    let (mut breached, failed) = std::mem::take(&mut *out.lock().unwrap());
    // One entry per item (the worst of its passwords).
    breached.sort_by_key(|b: &Breached| std::cmp::Reverse(b.count));
    let mut seen = std::collections::HashSet::new();
    breached.retain(|b| seen.insert(b.id));
    ScanReport { breached, checked, failed, ..Default::default() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use op_core::model::{Field, ItemData};

    fn item(pw: &str) -> Item {
        let mut d = ItemData::default();
        d.password = Some(pw.into());
        Item { id: Uuid::new_v4(), vault_id: Uuid::nil(), created_at: 0, updated_at: 0, revision: 1, data: d }
    }

    #[test]
    fn only_prefixes_reach_the_network() {
        let mut with_field = item("Unique-and-long-9#xQ");
        with_field.data.fields.push(Field { id: Uuid::new_v4(), label: "PIN admin".into(), kind: FieldKind::Password, value: "password".into() });
        let items = vec![item("password"), with_field, item("letmein")];
        let sent = Mutex::new(Vec::new());
        let r = run(breach::range_queries(&items), |p| {
            sent.lock().unwrap().push(p.to_string());
            (p == "5BAA6").then(|| "1E4C9B93F3F0682250B6CF8331B7EE68FD8:42\r\n".to_string())
        });
        assert!(sent.lock().unwrap().iter().all(|p| p.len() == 5));
        assert_eq!(r.checked, 3);
        assert_eq!(r.failed, 2);
        // The main password of item 0 and a password field of item 1 are both found.
        assert_eq!(r.breached.len(), 2);
        assert!(r.breached.iter().all(|b| b.count == 42));
    }

    #[test]
    fn emails_are_collected_and_resolved() {
        let mut a = item("x");
        a.data.username = Some("Ana@Example.com".into());
        let mut b = item("y");
        b.data.username = Some("not an email".into());
        b.data.fields.push(Field { id: Uuid::new_v4(), label: "mail".into(), kind: FieldKind::Email, value: "ana@example.com".into() });
        let emails = emails_of(&[a.clone(), b.clone()]);
        assert_eq!(emails.len(), 1);
        assert_eq!(emails["ana@example.com"], vec![a.id, b.id]);

        let catalog = vec![SiteBreach {
            name: "Adobe".into(), title: "Adobe".into(), domain: "adobe.com".into(), breach_date: "2013-10-04".into(),
            added_at: 0, pwn_count: 1, data_classes: vec!["Passwords".into()],
        }];
        let mut r = ScanReport::default();
        check_emails(&mut r, emails, &catalog, |e| { assert_eq!(e, "ana@example.com"); Some(vec!["adobe".into(), "Unknown".into()]) });
        assert_eq!(r.emails_checked, 1);
        assert_eq!(r.emails[0].breaches[0].title, "Adobe");
        assert!(r.emails[0].breaches[0].passwords);
        assert_eq!(percent_encode("a b@x.com"), "a%20b@x.com");
    }

    #[test]
    #[ignore = "network"]
    fn live_sources() {
        let a = agent();
        let r = run(breach::range_queries(&[item("password")]), |p| fetch_range(&a, p));
        assert_eq!(r.failed, 0);
        assert!(r.breached[0].count > 1000);
        let cat = fetch_catalog(&a).expect("catalogue");
        assert!(cat.len() > 500);
        assert!(!fetch_email(&a, "test@example.com").expect("email api").is_empty());
    }
}
