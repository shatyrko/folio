//! One window only: a second start tells the first one what to open and ends.

use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Serialize, Deserialize, Default)]
pub struct Wish {
    /// A file with contacts, to look into and import.
    pub file: Option<String>,
    /// From the desktop, so that the window may come to the front.
    pub token: Option<String>,
}

impl Wish {
    /// What this start was asked for: `folio contacts.vcf`.
    pub fn of_this_start() -> Wish {
        let file = std::env::args_os().skip(1).find(|a| !a.to_string_lossy().starts_with('-'));
        Wish {
            file: file.and_then(|f| std::path::absolute(f).ok()).map(|p| p.to_string_lossy().into_owned()),
            token: std::env::var("XDG_ACTIVATION_TOKEN").or_else(|_| std::env::var("DESKTOP_STARTUP_ID")).ok(),
        }
    }
}

/// In the folder of the desktop session that only you can read. Another address book is another app.
fn place(root: &Path) -> Option<PathBuf> {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut h = DefaultHasher::new();
    root.hash(&mut h);
    Some(PathBuf::from(std::env::var_os("XDG_RUNTIME_DIR")?).join(format!("folio-{:016x}.sock", h.finish())))
}

pub enum Start {
    /// The one that is open has taken over.
    Second,
    First(Option<UnixListener>),
}

pub fn start(root: &Path, wish: &Wish) -> Start {
    let Some(path) = place(root) else { return Start::First(None) };
    if let Ok(mut s) = UnixStream::connect(&path) {
        let _ = s.set_write_timeout(Some(Duration::from_secs(2)));
        let line = serde_json::to_string(wish).unwrap_or_default();
        if writeln!(s, "{line}").is_ok() {
            return Start::Second;
        }
    }
    // nobody answers: left over from a crash
    let _ = std::fs::remove_file(&path);
    Start::First(UnixListener::bind(&path).ok())
}

pub fn listen(listener: UnixListener, on: impl Fn(Wish) + Send + 'static) {
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
            let mut line = String::new();
            if BufReader::new(stream).read_line(&mut line).is_ok() {
                if let Ok(wish) = serde_json::from_str(&line) {
                    on(wish);
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_start_hands_its_file_over() {
        let dir = tempfile::tempdir().unwrap();
        std::env::set_var("XDG_RUNTIME_DIR", dir.path());
        let root = Path::new("/somewhere");
        let Start::First(Some(l)) = start(root, &Wish::default()) else { panic!("the first start is the first") };
        let (tx, rx) = std::sync::mpsc::channel();
        listen(l, move |w| tx.send(w.file).unwrap());
        assert!(matches!(start(root, &Wish { file: Some("/a b.vcf".into()), token: None }), Start::Second));
        assert_eq!(rx.recv_timeout(Duration::from_secs(5)).unwrap().as_deref(), Some("/a b.vcf"));
        // another address book has a window of its own
        assert!(matches!(start(Path::new("/elsewhere"), &Wish::default()), Start::First(Some(_))));
    }
}
