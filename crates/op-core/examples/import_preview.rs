//! Dry run of the importer on a real export, printing ONLY counts — never titles,
//! usernames, passwords or any other content. Nothing is written anywhere.
//!
//!     cargo run -p op-core --release --example import_preview -- C:\path\export.1pux

use std::collections::BTreeMap;

fn main() {
    let Some(path) = std::env::args_os().nth(1) else {
        eprintln!("usage: import_preview <file.1pux|.csv|.json>");
        std::process::exit(2);
    };
    let file = std::fs::File::open(&path).expect("cannot open file");
    let report = {
        use std::io::Read;
        let mut magic = [0u8; 4];
        let is_zip = (&file).read(&mut magic).map(|n| n == 4 && &magic == b"PK\x03\x04").unwrap_or(false);
        if is_zip {
            op_core::import::parse_1pux(std::io::BufReader::new(std::fs::File::open(&path).unwrap()))
        } else {
            op_core::import::parse(&zeroize::Zeroizing::new(std::fs::read(&path).unwrap()))
        }
    };
    let r = match report {
        Ok(r) => r,
        Err(e) => {
            eprintln!("error: {e}");
            std::process::exit(1);
        }
    };
    let mut categories: BTreeMap<String, usize> = BTreeMap::new();
    let mut folders: BTreeMap<usize, usize> = BTreeMap::new();
    let mut folder_ids: Vec<&str> = Vec::new();
    let (mut pw, mut otp, mut fields, mut hist, mut fav, mut arch) = (0, 0, 0, 0, 0, 0);
    for it in &r.items {
        *categories.entry(format!("{:?}", it.data.category)).or_default() += 1;
        let f = it.folder.as_deref().unwrap_or("");
        let idx = folder_ids.iter().position(|x| *x == f).unwrap_or_else(|| {
            folder_ids.push(f);
            folder_ids.len() - 1
        });
        *folders.entry(idx).or_default() += 1;
        pw += usize::from(it.data.password.is_some());
        otp += usize::from(it.data.otp.is_some());
        fields += it.data.fields.len();
        hist += it.data.password_history.len();
        fav += usize::from(it.data.favorite);
        arch += usize::from(it.data.archived);
    }
    println!("format:            {}", r.format);
    println!("items:             {}", r.items.len());
    println!("skipped (empty):   {}", r.skipped);
    println!("with password:     {pw}");
    println!("with 2FA (TOTP):   {otp}");
    println!("custom fields:     {fields}");
    println!("history entries:   {hist}");
    println!("favorites/archived {fav}/{arch}");
    println!("vaults/folders:    {} (sizes: {:?})", folders.len(), folders.values().collect::<Vec<_>>());
    println!("categories:");
    for (c, n) in categories {
        println!("  {c:<18} {n}");
    }
    println!("warnings:          {}", r.warnings.len());
}
