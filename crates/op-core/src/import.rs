//! Importers for other password managers and the legacy OpenPassword server.
//!
//! Supported inputs (auto-detected):
//! * CSV: Chrome / Edge / Brave / Opera, Firefox, Safari, Bitwarden, 1Password,
//!   KeePass / KeePassXC, LastPass, OpenPassword's own CSV export, and any CSV
//!   whose headers resemble `title,url,username,password,notes,...`.
//!   Comma, semicolon and tab delimiters are accepted (Excel in Spanish uses `;`).
//! * 1Password 8 `.1pux` archives (see [`onepux`]).
//! * JSON: Bitwarden (unencrypted export) and the legacy OpenPassword server
//!   (`GET /api/items` output or the `tools/export-legacy.mjs` bundle).
//!
//! Parsing is pure: nothing is written to the vault here. The caller previews the
//! [`ImportReport`] and then stores the items.

use std::collections::HashMap;

use serde_json::Value;
use uuid::Uuid;

use crate::error::{Error, Result};
use crate::model::{Category, Field, FieldKind, ItemData};

pub mod onepux;
pub use onepux::{OnlineItem, OnlineVault, parse_1pux, report_from_online};
pub use crate::model::Passkey;

/// One parsed entry plus the folder/vault/group it came from in the source app.
#[derive(Debug, Clone)]
pub struct ImportedItem {
    pub data: ItemData,
    pub folder: Option<String>,
    /// Attached files to store with the item.
    pub files: Vec<ImportedFile>,
}

/// An attachment read from the import source.
#[derive(Debug, Clone)]
pub struct ImportedFile {
    pub name: String,
    pub bytes: zeroize::Zeroizing<Vec<u8>>,
}

#[derive(Debug, Clone)]
pub struct ImportReport {
    /// Human-readable name of the detected source format.
    pub format: String,
    pub items: Vec<ImportedItem>,
    /// Rows that were empty or unusable.
    pub skipped: usize,
    pub warnings: Vec<String>,
}

/// Largest accepted text import (a 50 MB CSV is ~200k entries). `.1pux` archives
/// are read straight from disk with [`parse_1pux`] and may be larger because they
/// carry attachments; only their `export.data` is bounded.
pub const MAX_IMPORT_BYTES: usize = 50 * 1024 * 1024;

/// Detects the format from the file contents and parses it.
pub fn parse(bytes: &[u8]) -> Result<ImportReport> {
    if bytes.len() > MAX_IMPORT_BYTES {
        return Err(Error::InvalidParams("file is too large".into()));
    }
    if onepux::is_zip(bytes) {
        return parse_1pux(std::io::Cursor::new(bytes));
    }
    let text = std::str::from_utf8(bytes)
        .map_err(|_| Error::InvalidParams("file is not UTF-8 text".into()))?;
    let text = text.trim_start_matches('\u{feff}');
    let trimmed = text.trim_start();
    if trimmed.starts_with('{') || trimmed.starts_with('[') {
        parse_json(trimmed)
    } else {
        parse_csv(text)
    }
}

// ------------------------------------------------------------------------ helpers

fn norm_header(h: &str) -> String {
    h.trim().to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect()
}

fn non_empty(s: &str) -> Option<String> {
    let t = s.trim();
    (!t.is_empty()).then(|| t.to_string())
}

fn truthy(s: &str) -> bool {
    matches!(s.trim().to_lowercase().as_str(), "1" | "true" | "yes" | "y" | "x" | "*" | "si" | "sí")
}

fn split_list(s: &str) -> Vec<String> {
    s.split([',', ';', '\n']).filter_map(non_empty).collect()
}

/// Host part of a URL, lowercased and without `www.` (used for titles and dedupe).
pub fn url_host(url: &str) -> Option<String> {
    let u = url.trim();
    let rest = u.split_once("://").map(|(_, r)| r).unwrap_or(u);
    let authority = rest.split(['/', '?', '#']).next()?;
    let host = authority.rsplit('@').next()?;
    let host = if host.starts_with('[') { host } else { host.split(':').next()? };
    let host = host.trim().to_lowercase();
    let host = host.strip_prefix("www.").unwrap_or(&host).to_string();
    (!host.is_empty()).then_some(host)
}

fn ensure_title(d: &mut ItemData) {
    if d.title.trim().is_empty() {
        d.title = d
            .urls
            .first()
            .and_then(|u| url_host(u))
            .or_else(|| d.username.clone())
            .unwrap_or_else(|| "Imported item".into());
    }
}

fn is_empty_item(d: &ItemData) -> bool {
    d.title.trim().is_empty()
        && d.username.is_none()
        && d.password.is_none()
        && d.urls.is_empty()
        && d.notes.is_none()
        && d.otp.is_none()
        && d.fields.is_empty()
}

fn field(label: &str, kind: FieldKind, value: &str) -> Option<Field> {
    non_empty(value).map(|value| Field { id: Uuid::new_v4(), label: label.trim().to_string(), kind, value })
}

/// Maps category names from OpenPassword (current and legacy) and other apps.
pub fn category_from_str(s: &str) -> Category {
    match norm_header(s).as_str() {
        "securenote" | "note" | "notes" => Category::SecureNote,
        "creditcard" | "card" => Category::CreditCard,
        "identity" => Category::Identity,
        "passport" => Category::Passport,
        "driverlicense" | "driverslicense" => Category::DriverLicense,
        "sshkey" => Category::SshKey,
        "apicredential" | "apicredentials" => Category::ApiCredential,
        "cryptowallet" => Category::CryptoWallet,
        "emailaccount" | "email" => Category::EmailAccount,
        "softwarelicense" => Category::SoftwareLicense,
        "membership" => Category::Membership,
        "wifi" | "wirelessrouter" | "router" => Category::Wifi,
        "server" => Category::Server,
        "database" => Category::Database,
        "medicalrecord" => Category::MedicalRecord,
        "insurance" => Category::Insurance,
        "investmentaccount" => Category::InvestmentAccount,
        "rewardprogram" | "rewards" => Category::RewardProgram,
        "socialsecurity" => Category::SocialSecurity,
        "outdoorlicense" => Category::OutdoorLicense,
        "document" => Category::Document,
        "bankaccount" => Category::BankAccount,
        _ => Category::Login,
    }
}

/// Bitwarden/our CSV "fields" column: one `label: value` per line.
fn parse_field_lines(s: &str) -> Vec<Field> {
    s.lines()
        .filter_map(|line| {
            let (label, value) = line.split_once(':').unwrap_or(("", line));
            field(label, FieldKind::Text, value)
        })
        .collect()
}

/// Key used to detect duplicates (same login on the same site).
pub fn dedupe_key(d: &ItemData) -> String {
    let site = d.urls.first().and_then(|u| url_host(u)).unwrap_or_else(|| d.title.trim().to_lowercase());
    format!(
        "{site}\u{1f}{}\u{1f}{}\u{1f}{}",
        d.username.as_deref().unwrap_or("").trim().to_lowercase(),
        d.password.as_deref().unwrap_or(""),
        d.notes.as_deref().map(str::trim).unwrap_or(""),
    )
}

// ---------------------------------------------------------------------------- CSV

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Col {
    Title,
    Url,
    Username,
    Password,
    Notes,
    Otp,
    Tags,
    Folder,
    Favorite,
    Archived,
    Category,
    Type,
    Fields,
    PasswordChangedMs,
}

fn column_for(h: &str) -> Option<Col> {
    Some(match h {
        "title" | "name" | "accountname" | "entry" | "entryname" | "itemname" | "displayname" => Col::Title,
        "url" | "uri" | "urls" | "loginuri" | "website" | "web" | "site" | "address" | "hostname" | "origin"
        | "weburl" | "loginurl" | "extraurl" => Col::Url,
        "username" | "user" | "login" | "loginusername" | "loginname" | "emailaddress" | "userid" | "email" => {
            Col::Username
        }
        "password" | "pass" | "loginpassword" | "pwd" => Col::Password,
        "notes" | "note" | "comments" | "comment" | "extra" | "description" => Col::Notes,
        "totp" | "otp" | "otpauth" | "logintotp" | "onetimepassword" | "2fa" | "authenticator" | "otpsecret" => Col::Otp,
        "tags" | "tag" | "labels" => Col::Tags,
        "folder" | "group" | "grouping" | "vault" | "collection" | "collections" => Col::Folder,
        "favorite" | "favourite" | "fav" | "starred" => Col::Favorite,
        "archived" => Col::Archived,
        "category" => Col::Category,
        "type" => Col::Type,
        "fields" | "customfields" => Col::Fields,
        "timepasswordchanged" => Col::PasswordChangedMs,
        _ => return None,
    })
}

fn detect_delimiter(text: &str) -> u8 {
    let header = text.lines().next().unwrap_or("");
    let count = |c: char| header.matches(c).count();
    match (count(','), count(';'), count('\t')) {
        (c, s, t) if t > c && t > s => b'\t',
        (c, s, _) if s > c => b';',
        _ => b',',
    }
}

fn detect_csv_format(headers: &[String]) -> &'static str {
    let has = |h: &str| headers.iter().any(|x| x == h);
    if has("loginuri") && has("loginpassword") {
        "Bitwarden (CSV)"
    } else if has("httprealm") || has("formactionorigin") {
        "Firefox"
    } else if has("otpauth") && has("archived") {
        "1Password (CSV)"
    } else if has("otpauth") {
        "Safari / iCloud"
    } else if has("grouping") && has("extra") {
        "LastPass"
    } else if has("group") && has("title") {
        "KeePass / KeePassXC"
    } else if has("category") && has("otp") && has("folder") {
        "OpenPassword (CSV)"
    } else if headers.len() <= 5 && has("name") && has("url") && has("username") && has("password") {
        "Chrome / Edge / Brave"
    } else {
        "CSV"
    }
}

fn parse_csv(text: &str) -> Result<ImportReport> {
    let mut rdr = csv::ReaderBuilder::new()
        .delimiter(detect_delimiter(text))
        .flexible(true)
        .trim(csv::Trim::None)
        .from_reader(text.as_bytes());

    let headers: Vec<String> = rdr
        .headers()
        .map_err(|e| Error::InvalidParams(format!("invalid CSV: {e}")))?
        .iter()
        .map(norm_header)
        .collect();
    let format = detect_csv_format(&headers);
    let ours = format == "OpenPassword (CSV)";
    // Undo the formula-injection escaping applied by our own exporter.
    let unesc = |v: &str| -> String {
        match v.strip_prefix('\'') {
            Some(rest) if ours && rest.starts_with(crate::export::FORMULA_PREFIXES) => rest.to_string(),
            _ => v.to_string(),
        }
    };

    // First matching column wins (e.g. "email" only maps to username if no "username").
    let mut map: HashMap<Col, usize> = HashMap::new();
    for (i, h) in headers.iter().enumerate() {
        if let Some(c) = column_for(h) {
            map.entry(c).or_insert(i);
        }
    }
    if !map.contains_key(&Col::Password) && !map.contains_key(&Col::Notes) {
        return Err(Error::InvalidParams("CSV has no password or notes column".into()));
    }
    let mapped: Vec<usize> = map.values().copied().collect();

    let mut report = ImportReport { format: format.into(), items: Vec::new(), skipped: 0, warnings: Vec::new() };
    for (row_no, rec) in rdr.records().enumerate() {
        let rec = match rec {
            Ok(r) => r,
            Err(e) => {
                report.skipped += 1;
                report.warnings.push(format!("row {}: {e}", row_no + 2));
                continue;
            }
        };
        let get_raw = |c: Col| map.get(&c).and_then(|&i| rec.get(i)).unwrap_or("");
        let get = |c: Col| match c {
            Col::Username | Col::Password | Col::Otp => get_raw(c).to_string(),
            _ => unesc(get_raw(c)),
        };

        let mut d = ItemData::default();
        d.title = get(Col::Title).trim().to_string();
        d.username = non_empty(&get(Col::Username));
        d.password = non_empty(&get(Col::Password));
        d.urls = split_list(&get(Col::Url)).into_iter().filter(|u| !u.eq_ignore_ascii_case("http://sn")).collect();
        d.notes = non_empty(&get(Col::Notes));
        d.otp = non_empty(&get(Col::Otp));
        d.tags = split_list(&get(Col::Tags));
        d.favorite = truthy(&get(Col::Favorite));
        d.archived = truthy(&get(Col::Archived));
        d.fields = parse_field_lines(&get(Col::Fields));
        d.category = if map.contains_key(&Col::Category) {
            category_from_str(&get(Col::Category))
        } else if get(Col::Type).trim().eq_ignore_ascii_case("note")
            || (d.password.is_none() && d.username.is_none() && d.notes.is_some())
        {
            Category::SecureNote
        } else {
            Category::Login
        };
        if let Ok(ms) = get(Col::PasswordChangedMs).trim().parse::<i64>() {
            d.password_changed_at = Some(ms / 1000);
        }

        // Keep unrecognised non-empty columns as custom fields so nothing is lost.
        for (i, h) in headers.iter().enumerate() {
            if mapped.contains(&i) || is_ignored_extra(h) {
                continue;
            }
            if let Some(f) = rec.get(i).and_then(|v| field(&h.to_string(), FieldKind::Text, v)) {
                d.fields.push(f);
            }
        }

        if is_empty_item(&d) {
            report.skipped += 1;
            continue;
        }
        ensure_title(&mut d);
        let folder = non_empty(&get(Col::Folder)).and_then(clean_folder);
        report.items.push(ImportedItem { data: d, folder, files: Vec::new() });
    }
    Ok(report)
}

/// Metadata columns from other apps that carry no user secret.
fn is_ignored_extra(h: &str) -> bool {
    matches!(
        h,
        "httprealm" | "formactionorigin" | "guid" | "timecreated" | "timelastused" | "reprompt" | "icon"
            | "lastmodified" | "created" | "id" | "uuid" | "fav" | "expirytime" | "attachments"
    )
}

/// KeePass groups look like `Root/Work/Mail`; drop the synthetic root.
fn clean_folder(f: String) -> Option<String> {
    let f = f.trim().trim_matches('/');
    let f = f.strip_prefix("Root/").or_else(|| f.strip_prefix("Root\\")).unwrap_or(f);
    (!f.is_empty() && f != "Root").then(|| f.to_string())
}

// --------------------------------------------------------------------------- JSON

fn s(v: &Value, key: &str) -> Option<String> {
    v.get(key).and_then(Value::as_str).and_then(non_empty)
}

fn b(v: &Value, key: &str) -> bool {
    v.get(key).and_then(Value::as_bool).unwrap_or(false)
}

fn parse_json(text: &str) -> Result<ImportReport> {
    let v: Value = serde_json::from_str(text).map_err(|e| Error::InvalidParams(format!("invalid JSON: {e}")))?;

    if v.get("encrypted").and_then(Value::as_bool) == Some(true) {
        return Err(Error::InvalidParams(
            "this Bitwarden export is encrypted; export again choosing \"JSON\" (not \"JSON (Encrypted)\")".into(),
        ));
    }
    if v.get("items").is_some() && (v.get("folders").is_some() || v.get("encrypted").is_some()) {
        return Ok(parse_bitwarden_json(&v));
    }

    let items = v
        .as_array()
        .or_else(|| v.get("data").and_then(Value::as_array))
        .or_else(|| v.get("items").and_then(Value::as_array))
        .ok_or_else(|| Error::InvalidParams("unrecognised JSON format".into()))?;
    Ok(parse_legacy_json(items, v.get("vaults").and_then(Value::as_array)))
}

fn parse_bitwarden_json(v: &Value) -> ImportReport {
    let folders: HashMap<String, String> = v
        .get("folders")
        .and_then(Value::as_array)
        .map(|fs| fs.iter().filter_map(|f| Some((s(f, "id")?, s(f, "name")?))).collect())
        .unwrap_or_default();
    let mut report = ImportReport { format: "Bitwarden (JSON)".into(), items: Vec::new(), skipped: 0, warnings: Vec::new() };

    for it in v.get("items").and_then(Value::as_array).into_iter().flatten() {
        let mut d = ItemData::default();
        d.title = s(it, "name").unwrap_or_default();
        d.notes = s(it, "notes");
        d.favorite = b(it, "favorite");
        match it.get("type").and_then(Value::as_i64) {
            Some(1) => {
                let login = it.get("login").unwrap_or(&Value::Null);
                d.category = Category::Login;
                d.username = s(login, "username");
                d.password = s(login, "password");
                d.otp = s(login, "totp");
                d.urls = login
                    .get("uris")
                    .and_then(Value::as_array)
                    .map(|us| us.iter().filter_map(|u| s(u, "uri")).collect())
                    .unwrap_or_default();
                // Bitwarden's JSON export includes passkeys with their private key.
                if let Some(c) = login.get("fido2Credentials").and_then(Value::as_array).and_then(|a| a.first()) {
                    match (s(c, "rpId"), s(c, "credentialId"), s(c, "keyValue")) {
                        (Some(rp_id), Some(credential_id), Some(private_key)) => {
                            d.passkey = Some(crate::model::Passkey {
                                rp_id,
                                credential_id,
                                user_handle: s(c, "userHandle").unwrap_or_default(),
                                user_name: s(c, "userName"),
                                private_key,
                                key_format: "pkcs8".into(),
                                created_at: s(c, "creationDate").and_then(|t| onepux::parse_rfc3339(&t)),
                                counter: s(c, "counter").and_then(|n| n.parse().ok()),
                            });
                        }
                        _ => report.warnings.push(format!("{}: a passkey without its key could not be imported", d.title)),
                    }
                }
            }
            Some(2) => d.category = Category::SecureNote,
            Some(3) => {
                let c = it.get("card").unwrap_or(&Value::Null);
                d.category = Category::CreditCard;
                let exp = match (s(c, "expMonth"), s(c, "expYear")) {
                    (Some(m), Some(y)) => format!("{m:0>2}/{y}"),
                    (m, y) => m.or(y).unwrap_or_default(),
                };
                d.fields.extend(
                    [
                        field("Cardholder", FieldKind::Text, &s(c, "cardholderName").unwrap_or_default()),
                        field("Brand", FieldKind::Text, &s(c, "brand").unwrap_or_default()),
                        field("Number", FieldKind::Concealed, &s(c, "number").unwrap_or_default()),
                        field("Expiry", FieldKind::Text, &exp),
                        field("CVV", FieldKind::Concealed, &s(c, "code").unwrap_or_default()),
                    ]
                    .into_iter()
                    .flatten(),
                );
            }
            Some(4) => {
                let idn = it.get("identity").unwrap_or(&Value::Null);
                d.category = Category::Identity;
                if let Some(obj) = idn.as_object() {
                    for (k, val) in obj {
                        if let Some(f) = val.as_str().and_then(|x| field(k, FieldKind::Text, x)) {
                            d.fields.push(f);
                        }
                    }
                }
            }
            Some(5) => {
                let k = it.get("sshKey").unwrap_or(&Value::Null);
                d.category = Category::SshKey;
                d.fields.extend(
                    [
                        field("Private key", FieldKind::Concealed, &s(k, "privateKey").unwrap_or_default()),
                        field("Public key", FieldKind::MultilineText, &s(k, "publicKey").unwrap_or_default()),
                        field("Fingerprint", FieldKind::Text, &s(k, "keyFingerprint").unwrap_or_default()),
                    ]
                    .into_iter()
                    .flatten(),
                );
            }
            _ => {}
        }
        for f in it.get("fields").and_then(Value::as_array).into_iter().flatten() {
            let kind = if f.get("type").and_then(Value::as_i64) == Some(1) { FieldKind::Concealed } else { FieldKind::Text };
            let value = f.get("value").map(|x| x.as_str().map(str::to_string).unwrap_or_else(|| x.to_string())).unwrap_or_default();
            if let Some(fl) = field(&s(f, "name").unwrap_or_default(), kind, value.trim_matches('"')) {
                d.fields.push(fl);
            }
        }
        if is_empty_item(&d) {
            report.skipped += 1;
            continue;
        }
        ensure_title(&mut d);
        let folder = s(it, "folderId").and_then(|id| folders.get(&id).cloned());
        report.items.push(ImportedItem { data: d, folder, files: Vec::new() });
    }
    report
}

fn parse_legacy_json(items: &[Value], vaults: Option<&Vec<Value>>) -> ImportReport {
    let vault_names: HashMap<String, String> = vaults
        .map(|vs| vs.iter().filter_map(|v| Some((s(v, "id")?, s(v, "name")?))).collect())
        .unwrap_or_default();
    let mut report = ImportReport { format: "OpenPassword (legacy server)".into(), items: Vec::new(), skipped: 0, warnings: Vec::new() };
    let mut passkeys = 0usize;

    for it in items {
        let mut d = ItemData::default();
        d.title = s(it, "title").unwrap_or_default();
        d.username = s(it, "username");
        d.password = s(it, "password");
        d.urls = s(it, "url").into_iter().collect();
        d.otp = s(it, "otpSecret");
        d.notes = s(it, "notes");
        d.category = s(it, "category").map(|c| category_from_str(&c)).unwrap_or_default();
        d.favorite = b(it, "isFavorite");
        d.archived = b(it, "isArchived");
        d.tags = it
            .get("tags")
            .and_then(Value::as_array)
            .map(|ts| ts.iter().filter_map(|t| s(t, "name").or_else(|| t.as_str().and_then(non_empty))).collect())
            .unwrap_or_default();
        if s(it, "passkey").is_some() {
            passkeys += 1;
        }

        // customFields is a JSON string: [{id, type, label, value}]
        let custom: Vec<Value> = match it.get("customFields") {
            Some(Value::String(raw)) => serde_json::from_str(raw).unwrap_or_default(),
            Some(Value::Array(a)) => a.clone(),
            _ => Vec::new(),
        };
        for f in custom {
            let label = s(&f, "label").unwrap_or_default();
            let value = s(&f, "value").unwrap_or_default();
            let kind = match s(&f, "type").unwrap_or_default().to_lowercase().as_str() {
                "otp" if d.otp.is_none() => {
                    d.otp = non_empty(&value);
                    continue;
                }
                "otp" => FieldKind::Otp,
                "password" => FieldKind::Password,
                "url" => FieldKind::Url,
                "email" => FieldKind::Email,
                "date" => FieldKind::Date,
                "passkey" => {
                    passkeys += 1;
                    continue;
                }
                _ => FieldKind::Text,
            };
            if let Some(fl) = field(&label, kind, &value) {
                d.fields.push(fl);
            }
        }

        if is_empty_item(&d) {
            report.skipped += 1;
            continue;
        }
        ensure_title(&mut d);
        let folder = s(it, "vaultId")
            .and_then(|id| vault_names.get(&id).cloned())
            .or_else(|| it.get("vault").and_then(|v| s(v, "name")));
        report.items.push(ImportedItem { data: d, folder, files: Vec::new() });
    }
    if passkeys > 0 {
        report.warnings.push(format!("{passkeys} passkey(s) from the legacy server cannot be migrated and were skipped"));
    }
    report
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chrome_csv() {
        let csv = "name,url,username,password,note\n\
                   github.com,https://github.com/login,ana,pa55,\n\
                   ,https://www.example.org/x,bob,secret,mi nota\n";
        let r = parse(csv.as_bytes()).unwrap();
        assert_eq!(r.format, "Chrome / Edge / Brave");
        assert_eq!(r.items.len(), 2);
        assert_eq!(r.items[1].data.title, "example.org");
        assert_eq!(r.items[1].data.notes.as_deref(), Some("mi nota"));
    }

    #[test]
    fn bitwarden_csv_with_bom_and_fields() {
        let csv = "\u{feff}folder,favorite,type,name,notes,fields,reprompt,login_uri,login_username,login_password,login_totp\n\
                   Trabajo,1,login,Mail,,\"PIN: 1234\nRecovery: abc\",0,\"https://a.com,https://b.com\",me@x.com,pw,JBSWY3DPEHPK3PXP\n\
                   ,,note,Nota,texto secreto,,0,,,,\n";
        let r = parse(csv.as_bytes()).unwrap();
        assert_eq!(r.format, "Bitwarden (CSV)");
        let mail = &r.items[0];
        assert_eq!(mail.folder.as_deref(), Some("Trabajo"));
        assert!(mail.data.favorite);
        assert_eq!(mail.data.urls, vec!["https://a.com", "https://b.com"]);
        assert_eq!(mail.data.fields.len(), 2);
        assert_eq!(mail.data.fields[0].label, "PIN");
        assert_eq!(r.items[1].data.category, Category::SecureNote);
    }

    #[test]
    fn firefox_csv() {
        let csv = "\"url\",\"username\",\"password\",\"httpRealm\",\"formActionOrigin\",\"guid\",\"timeCreated\",\"timeLastUsed\",\"timePasswordChanged\"\n\
                   \"https://accounts.google.com\",\"u@gmail.com\",\"pw\",,\"https://accounts.google.com\",\"{abc}\",\"1600000000000\",\"1600000000000\",\"1600000000000\"\n";
        let r = parse(csv.as_bytes()).unwrap();
        assert_eq!(r.format, "Firefox");
        assert_eq!(r.items[0].data.title, "accounts.google.com");
        assert_eq!(r.items[0].data.password_changed_at, Some(1_600_000_000));
        assert!(r.items[0].data.fields.is_empty(), "metadata columns must not become fields");
    }

    #[test]
    fn onepassword_and_keepass_csv() {
        let op = "Title,Url,Username,Password,OTPAuth,Favorite,Archived,Tags,Notes\n\
                  Bank,https://bank.com,me,pw,otpauth://totp/x?secret=JBSWY3DPEHPK3PXP,true,false,\"finance,home\",\n";
        let r = parse(op.as_bytes()).unwrap();
        assert_eq!(r.format, "1Password (CSV)");
        assert_eq!(r.items[0].data.tags, vec!["finance", "home"]);
        assert!(r.items[0].data.otp.as_deref().unwrap().starts_with("otpauth://"));

        let kp = "\"Group\",\"Title\",\"Username\",\"Password\",\"URL\",\"Notes\",\"TOTP\",\"Icon\",\"Last Modified\",\"Created\"\n\
                  \"Root/Email\",\"Gmail\",\"me\",\"pw\",\"https://mail.google.com\",\"\",\"\",\"0\",\"2024\",\"2024\"\n\
                  \"Root\",\"Other\",\"me\",\"pw2\",\"\",\"\",\"\",\"0\",\"2024\",\"2024\"\n";
        let r = parse(kp.as_bytes()).unwrap();
        assert_eq!(r.format, "KeePass / KeePassXC");
        assert_eq!(r.items[0].folder.as_deref(), Some("Email"));
        assert_eq!(r.items[1].folder, None);
    }

    #[test]
    fn semicolon_csv_and_unknown_columns_kept() {
        let csv = "Titulo;Usuario;Password;PIN\nBanco;ana;pw;9876\n";
        let r = parse(csv.as_bytes()).unwrap();
        assert_eq!(r.items[0].data.username, None); // "usuario" is not an alias...
        assert!(r.items[0].data.fields.iter().any(|f| f.label == "usuario" && f.value == "ana")); // ...but is kept
        assert!(r.items[0].data.fields.iter().any(|f| f.label == "pin" && f.value == "9876"));
    }

    #[test]
    fn bitwarden_json() {
        let json = r#"{"encrypted":false,"folders":[{"id":"f1","name":"Personal"}],"items":[
            {"type":1,"name":"Site","folderId":"f1","favorite":true,"login":{"username":"u","password":"p","totp":null,"uris":[{"uri":"https://s.com"}]},
             "fields":[{"name":"API","value":"k","type":1}]},
            {"type":3,"name":"Visa","card":{"cardholderName":"Ana","number":"4111","expMonth":"3","expYear":"2030","code":"123"}},
            {"type":2,"name":"Note","notes":"hi"}]}"#;
        let r = parse(json.as_bytes()).unwrap();
        assert_eq!(r.items.len(), 3);
        assert_eq!(r.items[0].folder.as_deref(), Some("Personal"));
        assert_eq!(r.items[0].data.fields[0].kind, FieldKind::Concealed);
        assert_eq!(r.items[1].data.category, Category::CreditCard);
        assert!(r.items[1].data.fields.iter().any(|f| f.label == "Expiry" && f.value == "03/2030"));
    }

    #[test]
    fn encrypted_bitwarden_rejected() {
        assert!(parse(br#"{"encrypted":true,"items":[]}"#).is_err());
    }

    #[test]
    fn legacy_server_json() {
        let json = r#"{"data":[{"id":"a","title":"Old","username":"u","password":"p","url":"http://x.com",
            "otpSecret":null,"notes":null,"category":"wireless_router","vaultId":"v1","isFavorite":true,"isArchived":false,
            "customFields":"[{\"id\":\"1\",\"type\":\"otp\",\"label\":\"OTP\",\"value\":\"JBSWY3DPEHPK3PXP\"},{\"id\":\"2\",\"type\":\"password\",\"label\":\"PIN\",\"value\":\"1\"}]",
            "passkey":"abc","tags":[{"id":"t","name":"casa","color":null}]}],
            "vaults":[{"id":"v1","name":"Hogar"}]}"#;
        let r = parse(json.as_bytes()).unwrap();
        let it = &r.items[0];
        assert_eq!(it.data.category, Category::Wifi);
        assert_eq!(it.data.otp.as_deref(), Some("JBSWY3DPEHPK3PXP"));
        assert_eq!(it.data.fields.len(), 1);
        assert_eq!(it.data.tags, vec!["casa"]);
        assert_eq!(it.folder.as_deref(), Some("Hogar"));
        assert_eq!(r.warnings.len(), 1);
    }

    #[test]
    fn host_and_dedupe() {
        assert_eq!(url_host("https://user@www.Example.com:8443/a?b").as_deref(), Some("example.com"));
        assert_eq!(url_host("example.com/login").as_deref(), Some("example.com"));
        let mut a = ItemData::default();
        a.urls = vec!["https://www.site.com/login".into()];
        a.username = Some("Ana".into());
        a.password = Some("x".into());
        let mut b2 = a.clone();
        b2.urls = vec!["https://site.com/".into()];
        b2.username = Some("ana".into());
        assert_eq!(dedupe_key(&a), dedupe_key(&b2));
    }
}
