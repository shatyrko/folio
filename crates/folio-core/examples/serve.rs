//! The engine behind a small web server, so that the window can be worked on in a browser:
//! `cargo run -p folio-core --example serve` and `npm run dev`, then open http://127.0.0.1:1431
//!
//! It starts with the test contacts in a folder of its own that is thrown away at the end, and never touches your address
//! book or your settings. `-- --empty` starts without contacts, `-- <folder>` keeps them there.

use folio_core::commands;
use folio_core::settings::Settings;
use folio_core::store::Store;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};

/// Google is not there in the browser: nobody is signed in.
fn google(name: &str, settings: &Settings) -> Option<Result<Value, String>> {
    match name {
        "google_status" => Some(Ok(json!({"configured": !settings.google.client_id.is_empty(), "signed_in": false, "account": "", "last_sync": 0}))),
        n if n.starts_with("google_") => Some(Err("Google works only in the app, not in the browser.".into())),
        _ => None,
    }
}

fn answer(mut stream: TcpStream, store: &mut Store, settings: &mut Settings) -> std::io::Result<()> {
    let mut reader = BufReader::new(stream.try_clone()?);
    let (mut line, mut length, mut foreign) = (String::new(), 0usize, false);
    loop {
        line.clear();
        if reader.read_line(&mut line)? == 0 || line.trim().is_empty() {
            break;
        }
        if let Some((k, v)) = line.split_once(':').filter(|(k, _)| k.eq_ignore_ascii_case("content-length")) {
            length = v.trim().parse().unwrap_or_else(|_| panic!("{k}"));
        }
        // a page from somewhere else that is open in the same browser gets nothing
        if let Some((_, v)) = line.split_once(':').filter(|(k, _)| k.eq_ignore_ascii_case("origin")) {
            foreign = !v.trim().starts_with("http://127.0.0.1:") && !v.trim().starts_with("http://localhost:");
        }
    }
    if foreign {
        return write!(stream, "HTTP/1.1 403 Forbidden\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body)?;
    let ask: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
    let name = ask["name"].as_str().unwrap_or("");
    let reply = match google(name, settings).unwrap_or_else(|| commands::run(store, settings, name, &ask["args"])) {
        Ok(v) => json!({ "ok": v }),
        Err(e) => json!({ "error": e }),
    };
    let text = reply.to_string();
    write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{text}", text.len())
}

fn main() {
    let arg = std::env::args().nth(1);
    let empty = arg.as_deref() == Some("--empty");
    let own = tempfile::tempdir().expect("a temporary folder");
    let root = arg.filter(|_| !empty).map(std::path::PathBuf::from).unwrap_or_else(|| own.path().to_path_buf());
    let mut store = Store::open(root.join("data")).expect("open the address book");
    let mut settings = Settings::load_from(root.join("settings.json"));
    if !empty && store.is_empty() {
        commands::run(&mut store, &mut settings, "samples_add", &json!({})).expect("test contacts");
    }
    // only this computer can reach it
    let port: u16 = std::env::var("FOLIO_PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(1432);
    let listener = TcpListener::bind(("127.0.0.1", port)).expect("the port");
    println!("{} contacts in {}, listening on 127.0.0.1:{port}", store.len(), root.display());
    for stream in listener.incoming().flatten() {
        if let Err(e) = answer(stream, &mut store, &mut settings) {
            eprintln!("{e}");
        }
    }
}
