//! Folio's engine: the contact model, vCard, the on-disk store, search and Google sync.
pub mod commands;
pub mod csv;
pub mod fields;
pub mod model;
pub mod quick;
pub mod samples;
pub mod search;
pub mod settings;
pub mod store;
pub mod vcard;
pub use model::*;
pub mod google;
