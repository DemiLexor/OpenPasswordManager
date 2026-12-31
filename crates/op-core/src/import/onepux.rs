//! 1Password 8 `.1pux` export (File → Export → 1PUX).
//!
//! A 1PUX file is a ZIP archive holding `export.attributes`, `export.data` (JSON
//! with every account, vault and item, **unencrypted**) and a `files/` folder with
//! attachments. Only `export.data` is read; nothing is ever extracted to disk, so
//! archive path tricks (`../`) are irrelevant. Decompression is capped to defeat
//! zip bombs.

use std::io::{Read, Seek};

use serde_json::Value;
use zeroize::Zeroizing;

use super::{ImportReport, ImportedFile, ImportedItem, ensure_title, field, is_empty_item, non_empty, s};
use crate::error::{Error, Result};
use crate::attachments::MAX_ATTACHMENT_BYTES;
use crate::model::{Category, FieldKind, ItemData, Passkey, PasswordHistoryEntry};

/// Total attachment bytes read from one archive.
const MAX_TOTAL_ATTACHMENT_BYTES: u64 = 2 * 1024 * 1024 * 1024;

/// Largest accepted decompressed `export.data` (≈ hundreds of thousands of items).
pub const MAX_EXPORT_DATA_BYTES: u64 = 256 * 1024 * 1024;
const MAX_HISTORY: usize = 20;

pub(super) fn is_zip(bytes: &[u8]) -> bool {
    bytes.starts_with(b"PK\x03\x04")
}

/// Parses a `.1pux` archive from any seekable reader (a file or an in-memory buffer).
pub fn parse_1pux<R: Read + Seek>(reader: R) -> Result<ImportReport> {
    let bad = |m: &str| Error::InvalidParams(m.to_string());
    let mut zip = zip::ZipArchive::new(reader).map_err(|_| bad("not a valid ZIP / 1PUX file"))?;
    let mut entry = zip
        .by_name("export.data")
        .map_err(|_| bad("this ZIP is not a 1Password export (export.data is missing)"))?;
    if entry.encrypted() {
        return Err(bad("encrypted ZIP archives are not supported"));
    }
    if entry.size() > MAX_EXPORT_DATA_BYTES {
        return Err(bad("export.data is too large"));
    }
    // The declared size can lie: also bound what is actually inflated.
    let mut raw = Zeroizing::new(Vec::with_capacity(entry.size().min(16 * 1024 * 1024) as usize));
    (&mut entry)
        .take(MAX_EXPORT_DATA_BYTES + 1)
        .read_to_end(&mut raw)
        .map_err(|_| bad("export.data could not be decompressed"))?;
    if raw.len() as u64 > MAX_EXPORT_DATA_BYTES {
        return Err(bad("export.data is too large"));
    }
    let v: Value = serde_json::from_slice(&raw).map_err(|e| Error::InvalidParams(format!("invalid export.data: {e}")))?;
    drop(raw);
    drop(entry);
    let (mut report, docs) = parse_export_data(&v);

    // Attachments are stored as `files/<documentId>__<file name>`.
    let names: Vec<String> = zip.file_names().filter_map(|n| n.ok().map(|c| c.into_owned())).filter(|n| n.starts_with("files/")).collect();
    let by_id: std::collections::HashMap<&str, &str> =
        names.iter().filter_map(|n| Some((n.strip_prefix("files/")?.split_once("__")?.0, n.as_str()))).collect();
    let (mut missing, mut too_large, mut total) = (0usize, 0usize, 0u64);
    for (item, item_docs) in report.items.iter_mut().zip(docs) {
        for (doc_id, file_name) in item_docs {
            let Some(entry_name) = by_id.get(doc_id.as_str()) else {
                missing += 1;
                continue;
            };
            let Ok(mut f) = zip.by_name(entry_name) else {
                missing += 1;
                continue;
            };
            if f.encrypted() || f.size() > MAX_ATTACHMENT_BYTES as u64 || total + f.size() > MAX_TOTAL_ATTACHMENT_BYTES {
                too_large += 1;
                continue;
            }
            let mut bytes = Zeroizing::new(Vec::with_capacity(f.size() as usize));
            // Bound what is inflated, whatever the header claims.
            if (&mut f).take(MAX_ATTACHMENT_BYTES as u64 + 1).read_to_end(&mut bytes).is_err() || bytes.len() > MAX_ATTACHMENT_BYTES {
                too_large += 1;
                continue;
            }
            total += bytes.len() as u64;
            item.files.push(ImportedFile { name: file_name, bytes });
        }
    }
    if missing > 0 {
        report.warnings.push(format!("{missing} attachment(s) were not found in the export and were not imported"));
    }
    if too_large > 0 {
        report.warnings.push(format!("{too_large} attachment(s) larger than 25 MB were not imported"));
    }
    Ok(report)
}

/// (document id, file name) of each attachment, per imported item.
type Docs = Vec<Vec<(String, String)>>;

fn parse_export_data(v: &Value) -> (ImportReport, Docs) {
    let mut report = ImportReport { format: "1Password (1PUX)".into(), items: Vec::new(), skipped: 0, warnings: Vec::new() };
    let mut docs: Docs = Vec::new();
    let mut passkeys = 0usize;

    let accounts = v.get("accounts").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
    let multi_account = accounts.len() > 1;
    for account in accounts {
        let account_name = account.get("attrs").and_then(|a| s(a, "accountName").or_else(|| s(a, "name")));
        for vault in account.get("vaults").and_then(Value::as_array).into_iter().flatten() {
            let vault_name = vault.get("attrs").and_then(|a| s(a, "name"));
            let folder = match (multi_account, &account_name, vault_name) {
                (true, Some(acc), Some(name)) => Some(format!("{acc} / {name}")),
                (_, _, name) => name,
            };
            for raw in vault.get("items").and_then(Value::as_array).into_iter().flatten() {
                // Early 1PUX versions wrapped every item as `{"item": {...}}`.
                let it = raw.get("item").filter(|i| i.is_object()).unwrap_or(raw);
                if s(it, "state").as_deref() == Some("deleted") || s(it, "trashed").is_some() {
                    report.skipped += 1;
                    continue;
                }
                let mut ctx = Ctx::default();
                let d = convert_item(it, &mut ctx);
                passkeys += ctx.passkeys;
                match d {
                    Some(d) => {
                        report.items.push(ImportedItem { data: d, folder: folder.clone(), files: Vec::new() });
                        docs.push(ctx.docs);
                    }
                    None => report.skipped += 1,
                }
            }
        }
    }
    if passkeys > 0 {
        report.warnings.push(format!("{passkeys} passkey(s) were exported without their private key and were not imported"));
    }
    (report, docs)
}

#[derive(Default)]
struct Ctx {
    /// (document id, file name) of the item's attachments.
    docs: Vec<(String, String)>,
    /// Passkeys that came without their private key.
    passkeys: usize,
}

fn push_doc(ctx: &mut Ctx, v: &Value) {
    if let (Some(id), Some(name)) = (s(v, "documentId"), s(v, "fileName")) {
        ctx.docs.push((id, name));
    }
}

fn category_from_uuid(uuid: &str) -> Category {
    match uuid {
        "002" => Category::CreditCard,
        "003" => Category::SecureNote,
        "004" => Category::Identity,
        "006" => Category::Document,
        "100" => Category::SoftwareLicense,
        "101" => Category::BankAccount,
        "102" => Category::Database,
        "103" => Category::DriverLicense,
        "104" => Category::OutdoorLicense,
        "105" => Category::Membership,
        "106" => Category::Passport,
        "107" => Category::RewardProgram,
        "108" => Category::SocialSecurity,
        "109" => Category::Wifi,
        "110" => Category::Server,
        "111" => Category::EmailAccount,
        "112" => Category::ApiCredential,
        "113" => Category::MedicalRecord,
        "114" => Category::SshKey,
        "115" => Category::CryptoWallet,
        // 001 Login, 005 Password and anything unknown.
        _ => Category::Login,
    }
}

fn convert_item(it: &Value, ctx: &mut Ctx) -> Option<ItemData> {
    let details = it.get("details").unwrap_or(&Value::Null);
    let overview = it.get("overview").unwrap_or(&Value::Null);
    let mut d = ItemData::default();

    d.category = category_from_uuid(s(it, "categoryUuid").as_deref().unwrap_or("001"));
    d.title = s(overview, "title").unwrap_or_default();
    d.favorite = it.get("favIndex").and_then(Value::as_i64).is_some_and(|i| i > 0);
    d.archived = s(it, "state").as_deref() == Some("archived");
    d.notes = s(details, "notesPlain");
    d.tags = overview
        .get("tags")
        .and_then(Value::as_array)
        .map(|ts| ts.iter().filter_map(|t| t.as_str().and_then(non_empty)).collect())
        .unwrap_or_default();

    // URLs: `urls[]` is authoritative; `url` is the primary one (older exports only).
    for u in overview.get("urls").and_then(Value::as_array).into_iter().flatten() {
        if let Some(url) = s(u, "url").or_else(|| u.as_str().and_then(non_empty))
            && !d.urls.contains(&url)
        {
            d.urls.push(url);
        }
    }
    if let Some(url) = s(overview, "url")
        && !d.urls.contains(&url)
    {
        d.urls.insert(0, url);
    }

    // Login form fields.
    for lf in details.get("loginFields").and_then(Value::as_array).into_iter().flatten() {
        let Some(value) = s(lf, "value") else { continue };
        match s(lf, "designation").as_deref() {
            Some("username") if d.username.is_none() => d.username = Some(value),
            Some("password") if d.password.is_none() => d.password = Some(value),
            _ => {
                let kind = match s(lf, "fieldType").as_deref() {
                    Some("P") => FieldKind::Password,
                    Some("E") => FieldKind::Email,
                    Some("U") => FieldKind::Url,
                    // Checkboxes / buttons / radio state are form noise.
                    Some("C") | Some("B") | Some("R") | Some("I") => continue,
                    _ => FieldKind::Text,
                };
                let label = s(lf, "name").or_else(|| s(lf, "id")).unwrap_or_else(|| "Field".into());
                d.fields.extend(field(&label, kind, &value));
            }
        }
    }
    // "Password" category (005) keeps it at the top level.
    if d.password.is_none() {
        d.password = s(details, "password");
    }

    if let Some(pk) = details.get("passkey").filter(|p| !p.is_null()) {
        let meta = overview.get("passkey").unwrap_or(&Value::Null);
        match (s(meta, "rpId"), s(meta, "credentialId"), s(pk, "privateKey")) {
            (Some(rp_id), Some(credential_id), Some(private_key)) => {
                let key_format = if private_key.trim_start().starts_with('{') { "jwk" } else { "1password" };
                d.passkey = Some(Passkey {
                    rp_id,
                    credential_id,
                    user_handle: s(pk, "userHandle").or_else(|| s(meta, "userHandle")).unwrap_or_default(),
                    user_name: d.username.clone(),
                    private_key,
                    key_format: key_format.into(),
                    created_at: pk.get("createdAt").and_then(Value::as_i64),
                    counter: None,
                });
            }
            _ => ctx.passkeys += 1,
        }
    }
    if let Some(doc) = details.get("documentAttributes").filter(|p| !p.is_null()) {
        push_doc(ctx, doc);
    }

    for section in details.get("sections").and_then(Value::as_array).into_iter().flatten() {
        let section_title = s(section, "title");
        for f in section.get("fields").and_then(Value::as_array).into_iter().flatten() {
            convert_section_field(f, section_title.as_deref(), &mut d, ctx);
        }
    }

    let mut history: Vec<(i64, String)> = details
        .get("passwordHistory")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|h| Some((h.get("time").and_then(Value::as_i64).unwrap_or(0), s(h, "value")?)))
        .collect();
    history.sort_by_key(|h| std::cmp::Reverse(h.0));
    d.password_changed_at = history
        .first()
        .map(|h| h.0)
        .filter(|t| *t > 0)
        .or_else(|| it.get("updatedAt").and_then(Value::as_i64))
        .filter(|_| d.password.is_some());
    d.password_history = history
        .into_iter()
        .filter(|(_, p)| Some(p) != d.password.as_ref())
        .take(MAX_HISTORY)
        .map(|(changed_at, password)| PasswordHistoryEntry { password, changed_at })
        .collect();

    if is_empty_item(&d) {
        return None;
    }
    ensure_title(&mut d);
    Some(d)
}

/// Unix seconds → `YYYY-MM-DD` (proleptic Gregorian, UTC).
fn format_date(ts: i64) -> String {
    let days = ts.div_euclid(86_400);
    // Howard Hinnant's civil_from_days.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

fn scalar(v: &Value) -> Option<String> {
    match v {
        Value::String(x) => non_empty(x),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}

fn convert_section_field(f: &Value, section: Option<&str>, d: &mut ItemData, ctx: &mut Ctx) {
    let id = s(f, "id").unwrap_or_default().to_lowercase();
    let title = s(f, "title").unwrap_or_else(|| {
        if id.is_empty() { section.unwrap_or("Field").to_string() } else { id.replace('_', " ") }
    });
    let Some(obj) = f.get("value").and_then(Value::as_object) else { return };
    let Some((ty, val)) = obj.iter().next() else { return };
    let multiline = f.get("multiline").and_then(Value::as_bool).unwrap_or(false);
    let title_l = title.to_lowercase();
    let looks_password = id.ends_with("password") || title_l.contains("password") || title_l.contains("contraseña");

    let (kind, value) = match ty.as_str() {
        "totp" => {
            let Some(v) = scalar(val) else { return };
            if d.otp.is_none() {
                d.otp = Some(v);
                return;
            }
            (FieldKind::Otp, v)
        }
        "concealed" | "creditCardNumber" => {
            let Some(v) = scalar(val) else { return };
            if looks_password && d.password.is_none() && d.category != Category::Login {
                d.password = Some(v);
                return;
            }
            (if looks_password { FieldKind::Password } else { FieldKind::Concealed }, v)
        }
        "email" => {
            // Newer exports: {"email_address": "...", "provider": ...}
            let v = val.get("email_address").and_then(scalar).or_else(|| scalar(val));
            let Some(v) = v else { return };
            (FieldKind::Email, v)
        }
        "url" => {
            let Some(v) = scalar(val) else { return };
            (FieldKind::Url, v)
        }
        "phone" => {
            let Some(v) = scalar(val) else { return };
            (FieldKind::Phone, v)
        }
        "date" => {
            let Some(ts) = val.as_i64() else { return };
            (FieldKind::Date, format_date(ts))
        }
        "monthYear" => {
            let Some(n) = val.as_i64().filter(|n| *n > 0) else { return };
            (FieldKind::Text, format!("{:02}/{}", n % 100, n / 100))
        }
        "address" => {
            let parts: Vec<String> = ["street", "city", "state", "zip", "country"]
                .iter()
                .filter_map(|k| val.get(*k).and_then(scalar))
                .collect();
            if parts.is_empty() {
                return;
            }
            (FieldKind::MultilineText, parts.join(", "))
        }
        "sshKey" => {
            let meta = val.get("metadata").unwrap_or(&Value::Null);
            let private = val.get("privateKey").and_then(scalar).or_else(|| meta.get("privateKey").and_then(scalar));
            d.fields.extend(
                [
                    private.and_then(|p| field("Private key", FieldKind::Concealed, &p)),
                    meta.get("publicKey").and_then(scalar).and_then(|p| field("Public key", FieldKind::MultilineText, &p)),
                    meta.get("fingerprint").and_then(scalar).and_then(|p| field("Fingerprint", FieldKind::Text, &p)),
                    meta.get("keyType").and_then(scalar).and_then(|p| field("Key type", FieldKind::Text, &p)),
                ]
                .into_iter()
                .flatten(),
            );
            return;
        }
        "file" => {
            push_doc(ctx, val);
            return;
        }
        // Links to other items: the target UUID means nothing outside 1Password.
        "reference" => return,
        // string, menu, creditCardType, gender and unknown future types.
        _ => {
            let Some(v) = scalar(val) else { return };
            if d.category != Category::Login && id == "username" && d.username.is_none() {
                d.username = Some(v);
                return;
            }
            (if multiline || v.contains('\n') { FieldKind::MultilineText } else { FieldKind::Text }, v)
        }
    };
    if let Some(fl) = field(&title, kind, &value) {
        d.fields.push(fl);
    }
}

// ------------------------------------------------------------ direct (online) import

/// One item as downloaded from 1Password.com (already decrypted on this device).
pub struct OnlineItem {
    pub template_uuid: String,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    pub overview: Value,
    pub details: Value,
}

pub struct OnlineVault {
    pub name: String,
    pub items: Vec<OnlineItem>,
    pub undecryptable: usize,
}

/// `2026-08-31T13:07:52Z` → unix seconds (UTC only; anything else → `None`).
pub(crate) fn parse_rfc3339(s: &str) -> Option<i64> {
    let b = s.as_bytes();
    if b.len() < 19 || b[4] != b'-' || b[7] != b'-' || b[10] != b'T' {
        return None;
    }
    let n = |r: std::ops::Range<usize>| s.get(r)?.parse::<i64>().ok();
    let (y, m, d, hh, mm, ss) = (n(0..4)?, n(5..7)?, n(8..10)?, n(11..13)?, n(14..16)?, n(17..19)?);
    // days_from_civil (inverse of format_date).
    let y2 = if m <= 2 { y - 1 } else { y };
    let era = y2.div_euclid(400);
    let yoe = y2 - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some((era * 146_097 + doe - 719_468) * 86_400 + hh * 3600 + mm * 60 + ss)
}

/// Re-shapes the server's item JSON into the `.1pux` item layout, so the same
/// (tested) mapping is used for both import paths.
fn online_to_1pux(item: &OnlineItem) -> Value {
    let o = &item.overview;
    let d = &item.details;
    let urls: Vec<Value> = o
        .get("URLs")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|u| Some(serde_json::json!({ "label": u.get("l").cloned().unwrap_or(Value::Null), "url": u.get("u")? })))
        .collect();
    let login_fields: Vec<Value> = d
        .get("fields")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|f| {
            serde_json::json!({
                "value": f.get("value"), "designation": f.get("designation"),
                "fieldType": f.get("type"), "name": f.get("name"), "id": f.get("id"),
            })
        })
        .collect();
    let sections: Vec<Value> = d
        .get("sections")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .map(|s| {
            let fields: Vec<Value> = s
                .get("fields")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .map(|f| {
                    let id = f.get("n").and_then(Value::as_str).unwrap_or_default();
                    let v = f.get("v").cloned().unwrap_or(Value::Null);
                    let value = match f.get("k").and_then(Value::as_str).unwrap_or("string") {
                        "concealed" if id.starts_with("TOTP_") => serde_json::json!({ "totp": v }),
                        "string" if id == "ccnum" => serde_json::json!({ "creditCardNumber": v }),
                        "URL" => serde_json::json!({ "url": v }),
                        "cctype" => serde_json::json!({ "creditCardType": v }),
                        "sshKey" => {
                            let attrs = f.get("a").and_then(|a| a.get("sshKeyAttributes")).cloned().unwrap_or(Value::Null);
                            let key_type = attrs.get("keyType").and_then(|k| k.get("t").or(Some(k))).cloned();
                            serde_json::json!({ "sshKey": {
                                "privateKey": attrs.get("privateKey").cloned().unwrap_or(v),
                                "metadata": { "publicKey": attrs.get("publicKey"), "fingerprint": attrs.get("fingerprint"), "keyType": key_type },
                            }})
                        }
                        other => serde_json::json!({ other: v }),
                    };
                    serde_json::json!({ "title": f.get("t"), "id": id, "value": value })
                })
                .collect();
            serde_json::json!({ "title": s.get("title"), "fields": fields })
        })
        .collect();
    serde_json::json!({
        "categoryUuid": item.template_uuid,
        "createdAt": item.created_at.as_deref().and_then(parse_rfc3339),
        "updatedAt": item.updated_at.as_deref().and_then(parse_rfc3339),
        "state": "active",
        "overview": { "title": o.get("title"), "url": o.get("url"), "urls": urls, "tags": o.get("tags"), "passkey": o.get("passkey") },
        "details": {
            "loginFields": login_fields, "password": d.get("password"), "notesPlain": d.get("notesPlain"),
            "passwordHistory": d.get("passwordHistory"), "sections": sections,
            "documentAttributes": d.get("documentAttributes"), "passkey": d.get("passkey"),
        },
    })
}

/// Builds the import report for a direct 1Password.com import.
pub fn report_from_online(vaults: &[OnlineVault]) -> ImportReport {
    let mut report = ImportReport { format: "1Password (direct)".into(), items: Vec::new(), skipped: 0, warnings: Vec::new() };
    let (mut files, mut passkeys) = (0usize, 0usize);
    let mut undecryptable = 0;
    for v in vaults {
        undecryptable += v.undecryptable;
        for it in &v.items {
            let shaped = online_to_1pux(it);
            let mut ctx = Ctx::default();
            let d = convert_item(&shaped, &mut ctx);
            files += ctx.docs.len();
            passkeys += ctx.passkeys;
            match d {
                Some(d) => report.items.push(ImportedItem { data: d, folder: Some(v.name.clone()), files: Vec::new() }),
                None => report.skipped += 1,
            }
        }
    }
    if files > 0 {
        report.warnings.push(format!(
            "{files} attachment(s) can't be downloaded by the direct import: export a .1pux from the 1Password app and import it to add them to these same items"
        ));
    }
    if passkeys > 0 {
        report.warnings.push(format!("{passkeys} passkey(s) were exported without their private key and were not imported"));
    }
    if undecryptable > 0 {
        report.warnings.push(format!("{undecryptable} item(s) could not be decrypted and were skipped"));
    }
    report
}

#[cfg(test)]
mod tests {
    use std::io::{Cursor, Write};

    use super::*;
    use crate::import::parse;

    fn make_1pux(export_data: &str) -> Vec<u8> {
        let mut w = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let opts = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        w.start_file("export.attributes", opts).unwrap();
        w.write_all(br#"{"version":3,"description":"1Password Unencrypted Export","createdAt":1700000000}"#).unwrap();
        w.start_file("export.data", opts).unwrap();
        w.write_all(export_data.as_bytes()).unwrap();
        w.start_file("files/abc__doc.pdf", opts).unwrap();
        w.write_all(b"%PDF-1.4 fake").unwrap();
        w.finish().unwrap().into_inner()
    }

    const FIXTURE: &str = r#"{"accounts":[{"attrs":{"accountName":"Ana","name":"Ana","email":"ana@example.com","uuid":"A1","domain":"https://my.1password.com/"},
      "vaults":[
        {"attrs":{"uuid":"v1","name":"Personal","type":"P"},"items":[
          {"uuid":"i1","favIndex":1,"createdAt":1600000000,"updatedAt":1650000000,"state":"active","categoryUuid":"001",
           "details":{"loginFields":[
               {"value":"ana@example.com","id":"","name":"email","fieldType":"E","designation":"username"},
               {"value":"Sup3r-Secret!","id":"","name":"password","fieldType":"P","designation":"password"},
               {"value":"✓","id":"","name":"remember","fieldType":"C"}],
             "notesPlain":"cuenta principal",
             "sections":[{"title":"","name":"add more","fields":[
               {"title":"one-time password","id":"TOTP_1","value":{"totp":"otpauth://totp/GitHub:ana?secret=JBSWY3DPEHPK3PXP&issuer=GitHub"}},
               {"title":"recovery codes","id":"rc","value":{"concealed":"aaaa-bbbb"}},
               {"title":"linked","id":"ref","value":{"reference":"i9"}}]}],
             "passwordHistory":[{"value":"old-1","time":1610000000},{"value":"old-2","time":1620000000}]},
           "overview":{"subtitle":"ana@example.com","urls":[{"label":"","url":"https://github.com/login"},{"label":"alt","url":"https://gist.github.com"}],
             "title":"GitHub","url":"https://github.com/login","tags":["dev","work"]}},
          {"item":{"uuid":"i2","favIndex":0,"createdAt":1600000000,"updatedAt":1600000000,"state":"archived","categoryUuid":"002",
           "details":{"loginFields":[],"notesPlain":"","sections":[{"title":"","fields":[
               {"title":"cardholder name","id":"cardholder","value":{"string":"Ana López"}},
               {"title":"type","id":"type","value":{"creditCardType":"visa"}},
               {"title":"number","id":"ccnum","value":{"creditCardNumber":"4111111111111111"}},
               {"title":"verification number","id":"cvv","value":{"concealed":"123"}},
               {"title":"expiry date","id":"expiry","value":{"monthYear":203004}}]}]},
           "overview":{"title":"Visa","tags":[]}}},
          {"uuid":"i3","favIndex":0,"createdAt":1,"updatedAt":1,"state":"active","categoryUuid":"109",
           "details":{"sections":[{"title":"","fields":[
               {"title":"network name","id":"network_name","value":{"string":"CasaWiFi"}},
               {"title":"wireless network password","id":"wireless_password","value":{"concealed":"wifi-pass-123"}}]}]},
           "overview":{"title":"Router"}},
          {"uuid":"i4","favIndex":0,"createdAt":1,"updatedAt":1,"state":"active","categoryUuid":"004",
           "details":{"sections":[{"title":"Identification","fields":[
               {"title":"first name","id":"firstname","value":{"string":"Ana"}},
               {"title":"birth date","id":"birthdate","value":{"date":631152000}},
               {"title":"address","id":"address","value":{"address":{"street":"Calle 1","city":"Madrid","country":"es","zip":"28001","state":""}}},
               {"title":"email","id":"email","value":{"email":{"email_address":"ana@home.es","provider":null}}}]}]},
           "overview":{"title":"Ana"}},
          {"uuid":"i5","favIndex":0,"createdAt":1,"updatedAt":1,"state":"active","categoryUuid":"114",
           "details":{"sections":[{"title":"","fields":[
               {"title":"private key","id":"private_key","value":{"sshKey":{"privateKey":"-----BEGIN OPENSSH PRIVATE KEY-----\nxyz","metadata":{"privateKey":"-----BEGIN","publicKey":"ssh-ed25519 AAAA","fingerprint":"SHA256:abc","keyType":"ed25519"}}}}]}]},
           "overview":{"title":"Server key"}},
          {"uuid":"i6","favIndex":0,"createdAt":1,"updatedAt":1,"state":"active","categoryUuid":"005",
           "details":{"password":"only-a-password","sections":[]},"overview":{"title":"Router admin"}},
          {"uuid":"i7","favIndex":0,"createdAt":1,"updatedAt":1,"state":"active","categoryUuid":"006",
           "details":{"documentAttributes":{"fileName":"doc.pdf","documentId":"abc","decryptedSize":13},"notesPlain":"pasaporte escaneado"},
           "overview":{"title":"Scan"}},
          {"uuid":"i8","favIndex":0,"createdAt":1,"updatedAt":1,"state":"active","categoryUuid":"003","details":{},"overview":{}}
        ]},
        {"attrs":{"uuid":"v2","name":"Trabajo","type":"U"},"items":[
          {"uuid":"j1","favIndex":0,"createdAt":1,"updatedAt":1,"state":"active","categoryUuid":"102",
           "details":{"sections":[{"title":"","fields":[
               {"title":"server","id":"hostname","value":{"string":"db.local"}},
               {"title":"username","id":"username","value":{"string":"root"}},
               {"title":"password","id":"password","value":{"concealed":"db-pass"}}]}]},
           "overview":{"title":"Postgres"}}
        ]}]}]}"#;

    fn find<'a>(r: &'a ImportReport, title: &str) -> &'a ImportedItem {
        r.items.iter().find(|i| i.data.title == title).unwrap_or_else(|| panic!("missing {title}"))
    }

    #[test]
    fn full_export() {
        let r = parse(&make_1pux(FIXTURE)).unwrap();
        assert_eq!(r.format, "1Password (1PUX)");
        assert_eq!(r.items.len(), 8, "the empty note is skipped");
        assert_eq!(r.skipped, 1);
        assert!(r.warnings.is_empty(), "{:?}", r.warnings);
        let scan = find(&r, "Scan");
        assert_eq!(scan.files.len(), 1, "the document's file comes from files/abc__doc.pdf");
        assert_eq!(scan.files[0].name, "doc.pdf");
        assert_eq!(&scan.files[0].bytes[..], b"%PDF-1.4 fake");

        let gh = find(&r, "GitHub");
        assert_eq!(gh.folder.as_deref(), Some("Personal"));
        assert_eq!(gh.data.category, Category::Login);
        assert_eq!(gh.data.username.as_deref(), Some("ana@example.com"));
        assert_eq!(gh.data.password.as_deref(), Some("Sup3r-Secret!"));
        assert_eq!(gh.data.urls, vec!["https://github.com/login", "https://gist.github.com"]);
        assert!(gh.data.otp.as_deref().unwrap().starts_with("otpauth://totp/GitHub"));
        assert_eq!(gh.data.notes.as_deref(), Some("cuenta principal"));
        assert_eq!(gh.data.tags, vec!["dev", "work"]);
        assert!(gh.data.favorite && !gh.data.archived);
        assert_eq!(gh.data.fields.len(), 1, "checkbox and reference dropped: {:?}", gh.data.fields);
        assert_eq!(gh.data.fields[0].kind, FieldKind::Concealed);
        assert_eq!(gh.data.password_history.len(), 2);
        assert_eq!(gh.data.password_history[0].password, "old-2", "newest first");
        assert_eq!(gh.data.password_changed_at, Some(1_620_000_000));

        let visa = find(&r, "Visa");
        assert_eq!(visa.data.category, Category::CreditCard);
        assert!(visa.data.archived);
        let f = |l: &str| visa.data.fields.iter().find(|f| f.label == l).map(|f| (f.kind, f.value.clone()));
        assert_eq!(f("number"), Some((FieldKind::Concealed, "4111111111111111".into())));
        assert_eq!(f("expiry date"), Some((FieldKind::Text, "04/2030".into())));
        assert_eq!(f("type"), Some((FieldKind::Text, "visa".into())));

        let wifi = find(&r, "Router");
        assert_eq!(wifi.data.category, Category::Wifi);
        assert_eq!(wifi.data.password.as_deref(), Some("wifi-pass-123"));

        let id = find(&r, "Ana");
        let f = |l: &str| id.data.fields.iter().find(|f| f.label == l).map(|f| f.value.clone());
        assert_eq!(f("birth date").as_deref(), Some("1990-01-01"));
        assert_eq!(f("address").as_deref(), Some("Calle 1, Madrid, 28001, es"));
        assert_eq!(f("email").as_deref(), Some("ana@home.es"));

        let ssh = find(&r, "Server key");
        assert_eq!(ssh.data.category, Category::SshKey);
        assert!(ssh.data.fields.iter().any(|f| f.label == "Private key" && f.value.contains("OPENSSH")));
        assert!(ssh.data.fields.iter().any(|f| f.label == "Public key" && f.value.starts_with("ssh-ed25519")));

        assert_eq!(find(&r, "Router admin").data.password.as_deref(), Some("only-a-password"));
        assert_eq!(find(&r, "Scan").data.category, Category::Document);

        let db = find(&r, "Postgres");
        assert_eq!(db.folder.as_deref(), Some("Trabajo"));
        assert_eq!(db.data.username.as_deref(), Some("root"));
        assert_eq!(db.data.password.as_deref(), Some("db-pass"));
    }

    #[test]
    fn multiple_accounts_prefix_folder() {
        let one = r#"{"attrs":{"accountName":"Casa"},"vaults":[{"attrs":{"name":"Personal"},"items":[
            {"uuid":"x","categoryUuid":"001","details":{"password":"p"},"overview":{"title":"T"}}]}]}"#;
        let two = one.replace("Casa", "Empresa");
        let r = parse(&make_1pux(&format!(r#"{{"accounts":[{one},{two}]}}"#))).unwrap();
        let folders: Vec<_> = r.items.iter().map(|i| i.folder.clone().unwrap()).collect();
        assert_eq!(folders, vec!["Casa / Personal", "Empresa / Personal"]);
    }

    #[test]
    fn rejects_bad_archives() {
        // ZIP without export.data
        let mut w = zip::ZipWriter::new(Cursor::new(Vec::new()));
        w.start_file("hello.txt", zip::write::SimpleFileOptions::default()).unwrap();
        w.write_all(b"hi").unwrap();
        let bytes = w.finish().unwrap().into_inner();
        assert!(parse(&bytes).is_err());
        // truncated archive
        let good = make_1pux(FIXTURE);
        assert!(parse(&good[..good.len() / 2]).is_err());
        // garbage JSON inside
        assert!(parse(&make_1pux("not json")).is_err());
    }

    #[test]
    fn zip_bomb_is_bounded() {
        // 300 MB of zeros compresses to ~300 KB; must be refused without inflating it all.
        let mut w = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let opts = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated)
            .large_file(true);
        w.start_file("export.data", opts).unwrap();
        let chunk = vec![b' '; 1024 * 1024];
        for _ in 0..300 {
            w.write_all(&chunk).unwrap();
        }
        let bytes = w.finish().unwrap().into_inner();
        assert!(bytes.len() < 5 * 1024 * 1024);
        let e = parse(&bytes).unwrap_err().to_string();
        assert!(e.contains("too large"), "{e}");
    }

    #[test]
    fn dates() {
        assert_eq!(format_date(0), "1970-01-01");
        assert_eq!(format_date(951_782_400), "2000-02-29");
        assert_eq!(format_date(-86_400), "1969-12-31");
    }
}

#[cfg(test)]
mod online_tests {
    use super::*;
    use serde_json::json;

    fn item(template: &str, overview: Value, details: Value) -> OnlineItem {
        OnlineItem { template_uuid: template.into(), created_at: Some("2026-08-31T13:07:52Z".into()), updated_at: None, overview, details }
    }

    #[test]
    fn converts_server_items() {
        let vaults = vec![OnlineVault {
            name: "Importer".into(),
            undecryptable: 1,
            items: vec![
                item("001",
                    json!({"URLs":[{"l":"primary","u":"https://primary.example.com"},{"l":"","u":"https://admin.example.com"}],"title":"Login","url":"https://primary.example.com","tags":["work"]}),
                    json!({"fields":[{"designation":"username","name":"username","type":"T","value":"u@example.com"},{"designation":"password","name":"password","type":"P","value":"third"}],
                           "notesPlain":"n","passwordHistory":[{"time":1788176870,"value":"first"},{"time":1788176873,"value":"second"}],
                           "sections":[{"title":"Security","fields":[
                               {"k":"concealed","n":"TOTP_a","t":"one-time password","v":"otpauth://totp/x?secret=JBSWY3DPEHPK3PXP"},
                               {"k":"concealed","n":"TOTP_b","t":"second code","v":"otpauth://totp/y?secret=KRSXG5CTMVRXEZLU"},
                               {"k":"file","n":"f","t":"attached","v":{"documentId":"d","fileName":"a.txt"}},
                               {"k":"date","n":"d","t":"e date","v":1772578800}]}]})),
                item("002", json!({"title":"Card"}),
                    json!({"sections":[{"title":"","fields":[
                        {"k":"string","n":"ccnum","t":"number","v":"4111111111111111"},
                        {"k":"concealed","n":"cvv","t":"verification number","v":"123"},
                        {"k":"monthYear","n":"expiry","t":"expiry date","v":202811}]}]})),
                item("102", json!({"title":"DB"}),
                    json!({"sections":[{"fields":[
                        {"k":"string","n":"username","t":"username","v":"dbuser"},
                        {"k":"concealed","n":"password","t":"password","v":"dbpass123"},
                        {"k":"string","n":"port","t":"port","v":"5432"}]}]})),
                item("114", json!({"title":"SSH"}),
                    json!({"sections":[{"fields":[{"k":"sshKey","n":"private_key","t":"private key","v":"-----BEGIN PRIVATE KEY-----\nMC4\n",
                        "a":{"sshKeyAttributes":{"fingerprint":"SHA256:Fly","keyType":{"c":0,"t":"ed25519"},"privateKey":"-----BEGIN PRIVATE KEY-----\nMC4\n","publicKey":"ssh-ed25519 AAAA"}}}]}]})),
                item("005", json!({"title":"Pw"}), json!({"password":"Sup3rS3cret!","sections":[]})),
                item("006", json!({"title":"Doc"}), json!({"documentAttributes":{"fileName":"a.txt","documentId":"e"},"notesPlain":""})),
                item("001", json!({"title":"Passkey site","passkey":{"credentialId":"Y3JlZA","rpId":"example.com","userHandle":"dWg"}}),
                    json!({"fields":[{"designation":"username","type":"T","value":"pk@example.com"}],
                           "passkey":{"createdAt":1700000000,"privateKey":"{\"kty\":\"EC\",\"crv\":\"P-256\"}","type":"webauthn","userHandle":"dWg"}})),
                item("001", json!({"title":"Keyless passkey"}), json!({"fields":[{"designation":"password","type":"P","value":"x-pass-1"}],"passkey":{"type":"webauthn"}})),
            ],
        }];
        let r = report_from_online(&vaults);
        assert_eq!(r.format, "1Password (direct)");
        assert_eq!(r.items.len(), 8);
        assert!(r.items.iter().all(|i| i.folder.as_deref() == Some("Importer")));
        assert_eq!(r.warnings.len(), 3, "{:?}", r.warnings); // files not downloadable + keyless passkey + undecryptable
        assert!(r.warnings[0].starts_with("2 attachment(s)"));
        let pk = r.items[6].data.passkey.as_ref().expect("passkey imported");
        assert_eq!((pk.rp_id.as_str(), pk.credential_id.as_str(), pk.key_format.as_str()), ("example.com", "Y3JlZA", "jwk"));
        assert_eq!(pk.user_name.as_deref(), Some("pk@example.com"));
        assert!(r.items[7].data.passkey.is_none());

        let login = &r.items[0].data;
        assert_eq!(login.username.as_deref(), Some("u@example.com"));
        assert_eq!(login.password.as_deref(), Some("third"));
        assert_eq!(login.urls, vec!["https://primary.example.com", "https://admin.example.com"]);
        assert!(login.otp.as_deref().unwrap().contains("JBSWY3DPEHPK3PXP"));
        assert!(login.fields.iter().any(|f| f.kind == FieldKind::Otp && f.value.contains("KRSXG5")));
        assert!(login.fields.iter().any(|f| f.label == "e date" && f.value == "2026-03-03"));
        assert_eq!(login.password_history.len(), 2);
        assert_eq!(login.password_history[0].password, "second");
        assert_eq!(login.tags, vec!["work"]);

        let card = &r.items[1].data;
        assert_eq!(card.category, Category::CreditCard);
        assert!(card.fields.iter().any(|f| f.label == "number" && f.kind == FieldKind::Concealed));
        assert!(card.fields.iter().any(|f| f.label == "expiry date" && f.value == "11/2028"));

        let db = &r.items[2].data;
        assert_eq!((db.username.as_deref(), db.password.as_deref()), (Some("dbuser"), Some("dbpass123")));

        let ssh = &r.items[3].data;
        assert!(ssh.fields.iter().any(|f| f.label == "Public key" && f.value == "ssh-ed25519 AAAA"));
        assert!(ssh.fields.iter().any(|f| f.label == "Key type" && f.value == "ed25519"));

        assert_eq!(r.items[4].data.password.as_deref(), Some("Sup3rS3cret!"));
        assert_eq!(r.items[5].data.category, Category::Document);
    }

    #[test]
    fn rfc3339() {
        assert_eq!(parse_rfc3339("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(parse_rfc3339("2026-08-31T13:07:52Z"), Some(1_788_181_672));
        assert_eq!(parse_rfc3339("garbage"), None);
    }
}
