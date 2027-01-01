//! Writes the test contacts into a folder: `cargo run -p folio-core --example demo -- <folder>`
//! (for pictures and for trying the app beside your own address book: `FOLIO_DATA_DIR=<folder> folio`).

use folio_core::{samples, store::Store};

fn main() {
    let dir = std::env::args().nth(1).expect("usage: demo <folder>");
    let mut store = Store::open(&dir).expect("open the address book");
    for c in samples::contacts() {
        store.put_unchanged(c).expect("save");
    }
    println!("{} contacts in {dir}, all of them invented", store.len());
}
