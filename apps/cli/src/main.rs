//! `opw` — OpenPassword from the terminal.
//!
//! It holds no keys and opens no vault file: every request goes to the running
//! OpenPassword app over this user's named pipe, and the app asks you to approve the
//! terminal (once per terminal, for the minutes set in Settings) and to unlock if
//! needed. Secret references look like `opw://Vault/Item/field`; 1Password's
//! `op://Vault/Item/[section/]field` references also work.

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Command, ExitCode};

use serde_json::{Value, json};
use zeroize::Zeroizing;

const HELP: &str = "\
opw — OpenPassword command-line tool

USAGE:
  opw status                                   App and vault state
  opw read <reference> [-n]                    Print one secret (-n: no trailing newline)
  opw item list [--vault <v>] [--json]         List items (no secrets)
  opw item get <item> [--vault <v>] [--field <f>] [--json]
  opw totp <item> [--vault <v>]                Current one-time code
  opw run [--env-file <file>] [--no-masking] -- <command> [args…]
                                               Run a command with secrets injected into
                                               environment variables whose value is a reference
  opw inject [-i <in>] [-o <out>]              Replace {{ reference }} in a template (stdin/stdout)
  opw generate [--length <n>] [--no-symbols]   Generate a password

REFERENCES:
  opw://<vault>/<item>/<field>     e.g. opw://Personal/GitHub/password
  op://<vault>/<item>/[section/]<field>        (1Password syntax, also accepted)
  Fields: password, username, otp, notes, url, title or any custom field label.
  Use %20 (or quotes) for spaces.

The OpenPassword app must be running with “Command-line tool” enabled in
Settings › Developer. Each new terminal is approved in the app.";

fn pipe_name() -> String {
    let user: String = std::env::var("USERNAME").unwrap_or_default().chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_').collect();
    format!(r"\\.\pipe\openpassword-cli-{user}")
}

struct Conn {
    reader: BufReader<std::fs::File>,
    writer: std::fs::File,
}

impl Conn {
    fn open() -> Result<Conn, String> {
        let f = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(pipe_name())
            .map_err(|_| "OpenPassword is not running, or the command-line tool is off (Settings › Developer).".to_string())?;
        let writer = f.try_clone().map_err(|e| e.to_string())?;
        Ok(Conn { reader: BufReader::new(f), writer })
    }

    fn call(&mut self, req: Value) -> Result<Value, String> {
        writeln!(self.writer, "{req}").map_err(|e| e.to_string())?;
        self.writer.flush().map_err(|e| e.to_string())?;
        let mut line = Zeroizing::new(String::new());
        self.reader.read_line(&mut line).map_err(|e| e.to_string())?;
        let resp: Value = serde_json::from_str(&line).map_err(|_| "unexpected answer from OpenPassword".to_string())?;
        if resp["ok"].as_bool() == Some(true) {
            Ok(resp["data"].clone())
        } else {
            Err(explain(resp["code"].as_str().unwrap_or("error")))
        }
    }
}

fn explain(code: &str) -> String {
    let (kind, arg) = code.split_once(':').unwrap_or((code, ""));
    match kind {
        "denied" => "Access denied in OpenPassword.".into(),
        "locked" => "OpenPassword is locked (unlock it and try again).".into(),
        "vault_not_found" => format!("No vault named “{arg}”."),
        "vault_ambiguous" => format!("More than one vault matches “{arg}”: use its id."),
        "item_not_found" => format!("No item named “{arg}”."),
        "item_ambiguous" => format!("More than one item matches “{arg}”: add --vault or use its id."),
        "field_not_found" => format!("The item has no field “{arg}”."),
        "bad_reference" => format!("Not a secret reference: {arg} (expected opw://vault/item/field)."),
        other => format!("OpenPassword error: {other}"),
    }
}

/// `--name value` options and positional arguments.
struct Args {
    pos: Vec<String>,
    opts: BTreeMap<String, String>,
    flags: Vec<String>,
}

fn parse(args: &[String], with_value: &[&str]) -> Args {
    let mut a = Args { pos: Vec::new(), opts: BTreeMap::new(), flags: Vec::new() };
    let mut i = 0;
    while i < args.len() {
        let s = &args[i];
        if let Some(name) = s.strip_prefix("--").or_else(|| s.strip_prefix('-').filter(|n| n.len() == 1)) {
            if let Some((k, v)) = name.split_once('=') {
                a.opts.insert(k.into(), v.into());
            } else if with_value.contains(&name) && i + 1 < args.len() {
                a.opts.insert(name.into(), args[i + 1].clone());
                i += 1;
            } else {
                a.flags.push(name.into());
            }
        } else {
            a.pos.push(s.clone());
        }
        i += 1;
    }
    a
}

fn is_reference(v: &str) -> bool {
    let v = v.trim();
    v.starts_with("opw://") || v.starts_with("op://")
}

/// Every `{{ reference }}` in `text`.
fn template_refs(text: &str) -> Vec<(usize, usize, String)> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(s) = text[from..].find("{{") {
        let start = from + s;
        let Some(e) = text[start + 2..].find("}}") else { break };
        let end = start + 2 + e + 2;
        let inner = text[start + 2..end - 2].trim();
        if is_reference(inner) {
            out.push((start, end, inner.to_string()));
        }
        from = end;
    }
    out
}

fn resolve_all(conn: &mut Conn, refs: Vec<String>) -> Result<BTreeMap<String, Zeroizing<String>>, String> {
    if refs.is_empty() {
        return Ok(BTreeMap::new());
    }
    let data = conn.call(json!({ "cmd": "resolve", "refs": refs }))?;
    Ok(data.as_object().map(|m| m.iter().map(|(k, v)| (k.clone(), Zeroizing::new(v.as_str().unwrap_or("").to_string()))).collect()).unwrap_or_default())
}

fn read_env_file(path: &str) -> Result<Vec<(String, String)>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    Ok(text
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .filter_map(|l| {
            let l = l.strip_prefix("export ").unwrap_or(l);
            let (k, v) = l.split_once('=')?;
            let v = v.trim();
            let v = v.strip_prefix('"').and_then(|x| x.strip_suffix('"')).or_else(|| v.strip_prefix('\'').and_then(|x| x.strip_suffix('\''))).unwrap_or(v);
            Some((k.trim().to_string(), v.to_string()))
        })
        .collect())
}

/// Copies `src` to `dst`, replacing every secret with `<concealed by OpenPassword>`.
fn mask_stream(mut src: impl Read, mut dst: impl Write, secrets: Vec<String>) {
    let longest = secrets.iter().map(String::len).max().unwrap_or(0);
    let mut pending: Vec<u8> = Vec::new();
    let mut buf = [0u8; 8192];
    loop {
        let n = match src.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => n,
        };
        pending.extend_from_slice(&buf[..n]);
        let mut text = pending.clone();
        for s in &secrets {
            text = replace_bytes(&text, s.as_bytes(), b"<concealed by OpenPassword>");
        }
        // Keep a tail that could be the start of a secret split across reads.
        let keep = longest.saturating_sub(1).min(text.len());
        let (out, tail) = text.split_at(text.len() - keep);
        let _ = dst.write_all(out);
        let _ = dst.flush();
        pending = tail.to_vec();
    }
    let _ = dst.write_all(&pending);
    let _ = dst.flush();
}

fn replace_bytes(hay: &[u8], needle: &[u8], with: &[u8]) -> Vec<u8> {
    if needle.is_empty() {
        return hay.to_vec();
    }
    let mut out = Vec::with_capacity(hay.len());
    let mut i = 0;
    while i < hay.len() {
        if hay[i..].starts_with(needle) {
            out.extend_from_slice(with);
            i += needle.len();
        } else {
            out.push(hay[i]);
            i += 1;
        }
    }
    out
}

fn run(args: Vec<String>) -> Result<i32, String> {
    let Some(cmd) = args.first().map(String::as_str) else {
        println!("{HELP}");
        return Ok(0);
    };
    let rest = &args[1..];
    match cmd {
        "-h" | "--help" | "help" => {
            println!("{HELP}");
            Ok(0)
        }
        "-v" | "--version" | "version" => {
            println!("opw {}", env!("CARGO_PKG_VERSION"));
            Ok(0)
        }
        "status" => {
            let d = Conn::open()?.call(json!({ "cmd": "status" }))?;
            println!("OpenPassword {} — {}", d["version"].as_str().unwrap_or(""), d["state"].as_str().unwrap_or("?"));
            Ok(0)
        }
        "read" => {
            let a = parse(rest, &[]);
            let r = a.pos.first().ok_or("usage: opw read <reference>")?;
            let v = Conn::open()?.call(json!({ "cmd": "read", "ref": r }))?;
            let s = Zeroizing::new(v.as_str().unwrap_or("").to_string());
            if a.flags.iter().any(|f| f == "n" || f == "no-newline") {
                print!("{}", s.as_str());
            } else {
                println!("{}", s.as_str());
            }
            Ok(0)
        }
        "item" | "items" => {
            let sub = rest.first().map(String::as_str).unwrap_or("list");
            let a = parse(rest.get(1..).unwrap_or(&[]), &["vault", "field"]);
            let vault = a.opts.get("vault").cloned().unwrap_or_default();
            let json_out = a.flags.iter().any(|f| f == "json");
            let mut conn = Conn::open()?;
            match sub {
                "list" | "ls" => {
                    let d = conn.call(json!({ "cmd": "list", "vault": vault }))?;
                    if json_out {
                        println!("{}", serde_json::to_string_pretty(&d).unwrap_or_default());
                    } else {
                        for i in d.as_array().into_iter().flatten() {
                            println!("{:<38} {:<16} {:<32} {}", i["id"].as_str().unwrap_or(""), i["vault"].as_str().unwrap_or(""),
                                i["title"].as_str().unwrap_or(""), i["username"].as_str().unwrap_or(""));
                        }
                    }
                    Ok(0)
                }
                "get" => {
                    let item = a.pos.first().ok_or("usage: opw item get <item>")?;
                    let field = a.opts.get("field").cloned().unwrap_or_default();
                    let d = conn.call(json!({ "cmd": "get", "item": item, "vault": vault, "field": field }))?;
                    if !field.is_empty() {
                        println!("{}", d.as_str().unwrap_or(""));
                    } else if json_out {
                        println!("{}", serde_json::to_string_pretty(&d).unwrap_or_default());
                    } else {
                        for k in ["title", "vault", "username", "password", "totp"] {
                            if let Some(v) = d[k].as_str() {
                                println!("{k:<10} {v}");
                            }
                        }
                        for u in d["urls"].as_array().into_iter().flatten() {
                            println!("{:<10} {}", "url", u.as_str().unwrap_or(""));
                        }
                        for f in d["fields"].as_array().into_iter().flatten() {
                            println!("{:<10} {}", f["label"].as_str().unwrap_or(""), f["value"].as_str().unwrap_or(""));
                        }
                        if let Some(n) = d["notes"].as_str() {
                            println!("notes\n{n}");
                        }
                    }
                    Ok(0)
                }
                _ => Err(format!("unknown subcommand “item {sub}”")),
            }
        }
        "totp" | "otp" => {
            let a = parse(rest, &["vault"]);
            let item = a.pos.first().ok_or("usage: opw totp <item>")?;
            let d = Conn::open()?.call(json!({ "cmd": "get", "item": item, "vault": a.opts.get("vault").cloned().unwrap_or_default(), "field": "otp" }))?;
            println!("{}", d.as_str().unwrap_or(""));
            Ok(0)
        }
        "generate" | "gen" => {
            let a = parse(rest, &["length"]);
            let length = a.opts.get("length").and_then(|l| l.parse::<usize>().ok()).unwrap_or(24);
            let symbols = !a.flags.iter().any(|f| f == "no-symbols");
            let d = Conn::open()?.call(json!({ "cmd": "generate", "length": length, "symbols": symbols }))?;
            println!("{}", d.as_str().unwrap_or(""));
            Ok(0)
        }
        "inject" => {
            let a = parse(rest, &["i", "in-file", "o", "out-file"]);
            let input = match a.opts.get("i").or(a.opts.get("in-file")) {
                Some(p) => std::fs::read_to_string(p).map_err(|e| format!("{p}: {e}"))?,
                None => {
                    let mut s = String::new();
                    std::io::stdin().read_to_string(&mut s).map_err(|e| e.to_string())?;
                    s
                }
            };
            let refs = template_refs(&input);
            let mut conn = Conn::open()?;
            let values = resolve_all(&mut conn, refs.iter().map(|r| r.2.clone()).collect())?;
            let mut out = Zeroizing::new(String::with_capacity(input.len()));
            let mut last = 0;
            for (s, e, r) in &refs {
                out.push_str(&input[last..*s]);
                out.push_str(values.get(r).map(|v| v.as_str()).unwrap_or(""));
                last = *e;
            }
            out.push_str(&input[last..]);
            match a.opts.get("o").or(a.opts.get("out-file")) {
                Some(p) => std::fs::write(p, out.as_bytes()).map_err(|e| format!("{p}: {e}"))?,
                None => print!("{}", out.as_str()),
            }
            Ok(0)
        }
        "run" => {
            let split = rest.iter().position(|a| a == "--").ok_or("usage: opw run [--env-file <file>] -- <command> [args…]")?;
            let a = parse(&rest[..split], &["env-file"]);
            let command = &rest[split + 1..];
            let program = command.first().ok_or("missing command after --")?;
            let mut env: Vec<(String, String)> = std::env::vars().filter(|(_, v)| is_reference(v)).collect();
            if let Some(f) = a.opts.get("env-file") {
                env.extend(read_env_file(f)?);
            }
            let refs: Vec<String> = env.iter().filter(|(_, v)| is_reference(v)).map(|(_, v)| v.trim().to_string()).collect();
            let mut conn = Conn::open()?;
            let values = resolve_all(&mut conn, refs)?;
            drop(conn);
            let mut child = Command::new(program);
            child.args(&command[1..]);
            let mut secrets = Vec::new();
            for (k, v) in &env {
                match values.get(v.trim()) {
                    Some(secret) => {
                        child.env(k, secret.as_str());
                        if secret.len() >= 4 {
                            secrets.push(secret.to_string());
                        }
                    }
                    None => {
                        child.env(k, v);
                    }
                }
            }
            if a.flags.iter().any(|f| f == "no-masking") || secrets.is_empty() {
                let status = child.status().map_err(|e| format!("{program}: {e}"))?;
                return Ok(status.code().unwrap_or(1));
            }
            // Secrets printed by the command are masked, like `op run`.
            child.stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped());
            let mut proc = child.spawn().map_err(|e| format!("{program}: {e}"))?;
            let (out, err) = (proc.stdout.take().unwrap(), proc.stderr.take().unwrap());
            let s2 = secrets.clone();
            let t1 = std::thread::spawn(move || mask_stream(out, std::io::stdout(), secrets));
            let t2 = std::thread::spawn(move || mask_stream(err, std::io::stderr(), s2));
            let status = proc.wait().map_err(|e| e.to_string())?;
            let _ = (t1.join(), t2.join());
            Ok(status.code().unwrap_or(1))
        }
        other => Err(format!("unknown command “{other}” (try opw --help)")),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(args) {
        Ok(code) => ExitCode::from(code.clamp(0, 255) as u8),
        Err(e) => {
            eprintln!("opw: {e}");
            ExitCode::from(1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_template_references() {
        let t = "user={{ opw://P/GitHub/username }}\npw={{op://P/GitHub/password}}\nkeep={{ not a ref }}";
        let r = template_refs(t);
        assert_eq!(r.iter().map(|x| x.2.as_str()).collect::<Vec<_>>(), ["opw://P/GitHub/username", "op://P/GitHub/password"]);
        assert_eq!(&t[r[0].0..r[0].1], "{{ opw://P/GitHub/username }}");
    }

    #[test]
    fn masks_secrets_across_reads() {
        struct Chunks(Vec<&'static [u8]>);
        impl Read for Chunks {
            fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
                if self.0.is_empty() {
                    return Ok(0);
                }
                let c = self.0.remove(0);
                buf[..c.len()].copy_from_slice(c);
                Ok(c.len())
            }
        }
        let mut out = Vec::new();
        mask_stream(Chunks(vec![b"token is hun", b"ter2! ok"]), &mut out, vec!["hunter2!".into()]);
        assert_eq!(String::from_utf8(out).unwrap(), "token is <concealed by OpenPassword> ok");
    }

    #[test]
    fn parses_env_files_and_options() {
        let dir = std::env::temp_dir().join(format!("opw-test-{}", std::process::id()));
        std::fs::write(&dir, "# c\nexport DB=\"opw://P/DB/password\"\nPLAIN=x\n").unwrap();
        let env = read_env_file(dir.to_str().unwrap()).unwrap();
        std::fs::remove_file(&dir).unwrap();
        assert_eq!(env, [("DB".into(), "opw://P/DB/password".into()), ("PLAIN".into(), "x".into())]);
        let a = parse(&["get".into(), "--vault".into(), "Work".into(), "--json".into(), "-n".into()], &["vault"]);
        assert_eq!(a.opts.get("vault").map(String::as_str), Some("Work"));
        assert!(a.flags.contains(&"json".into()) && a.flags.contains(&"n".into()));
    }
}
