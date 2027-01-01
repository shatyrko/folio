//! App settings (`~/.config/folio/settings.json`): look, sorting, smart lists, field templates, Google account.

use crate::fields::{builtin_templates, Template};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Settings {
    /// "family", "given", "company", "added", "changed" or "contact"
    pub sort_by: String,
    /// "given" (Jane Doe) or "family" (Doe, Jane)
    pub display_order: String,
    /// "system", "light" or "dark"
    pub theme: String,
    /// "simple" or "glass"
    pub look: String,
    /// A name of the ten accents
    pub accent: String,
    pub compact: bool,
    pub striped: bool,
    pub one_line: bool,
    /// Headings with letters in the list
    pub letters: bool,
    /// Size of the whole window in percent
    pub scale: u32,
    /// Normal text: -1 to +2 pt
    pub text_step: i32,
    pub narrow: bool,
    pub side_width: u32,
    pub list_width: u32,
    /// Sections of the sidebar that are folded
    pub folded: Vec<String>,
    /// Labels in the order you gave them, also those without a contact
    pub labels: Vec<String>,
    pub smart: Vec<SmartList>,
    /// The contact that is you
    pub me: String,
    /// Where an address opens: "osm", "google" or "apple"
    pub map: String,
    /// Country code for numbers without one ("49")
    pub country_code: String,
    pub keep_backups: usize,
    pub active_template: String,
    /// Your own templates (the built-in ones are added by `templates()`).
    pub custom_templates: Vec<Template>,
    /// Fields shown on top of the template for this person; kept per template name.
    pub google: GoogleSettings,
    /// Where these settings are kept, when it is not the usual place (tests, test data)
    #[serde(skip)]
    pub file: Option<PathBuf>,
}

/// A search with a name.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct SmartList {
    pub id: String,
    pub name: String,
    pub query: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct GoogleSettings {
    /// OAuth client of your own Google Cloud project (see docs/google-setup.md).
    pub client_id: String,
    pub client_secret: String,
    /// The account's e-mail address once signed in.
    pub account: String,
    /// Changes made in Folio are sent to Google. Off until you have checked a first read-only sync.
    pub two_way: bool,
    /// With `two_way`: contacts deleted in Folio are deleted on Google too (Google keeps them 30 days in its trash).
    pub allow_deletes: bool,
    /// A manual two-way sync has been run: only then may the automatic sync write to Google.
    pub two_way_confirmed: bool,
    pub auto_sync_minutes: u32,
    pub last_sync: u64,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            sort_by: "family".into(),
            display_order: "given".into(),
            theme: "system".into(),
            look: "simple".into(),
            accent: "lavender".into(),
            compact: false,
            striped: true,
            one_line: false,
            letters: true,
            scale: 100,
            text_step: 0,
            narrow: false,
            side_width: 220,
            list_width: 310,
            folded: vec!["Companies".into()],
            labels: vec![],
            smart: vec![],
            me: String::new(),
            map: "osm".into(),
            country_code: String::new(),
            keep_backups: 10,
            active_template: "Personal".into(),
            custom_templates: vec![],
            google: GoogleSettings::default(),
            file: None,
        }
    }
}

impl Settings {
    pub fn path() -> PathBuf {
        let base = std::env::var("XDG_CONFIG_HOME").ok().filter(|x| !x.is_empty()).map(PathBuf::from).unwrap_or_else(|| {
            PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into())).join(".config")
        });
        base.join("folio").join("settings.json")
    }

    pub fn load() -> Settings {
        Self::read(&Self::path())
    }

    /// Settings in another file, which is also where they are saved.
    pub fn load_from(file: PathBuf) -> Settings {
        Settings { file: Some(file.clone()), ..Self::read(&file) }
    }

    fn read(file: &std::path::Path) -> Settings {
        let mut s: Settings = std::fs::read_to_string(file).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        s.repair();
        s
    }

    pub fn save(&self) -> std::io::Result<()> {
        let p = self.file.clone().unwrap_or_else(Self::path);
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d)?;
        }
        let tmp = p.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_string_pretty(self).unwrap_or_default())?;
        // the file holds the OAuth client secret: owner only
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600));
        }
        std::fs::rename(tmp, p)
    }

    /// Takes over some values. What the program itself keeps here (account, last sync) cannot be overwritten by a window
    /// that still shows older values.
    pub fn patch(&self, patch: &serde_json::Value) -> Result<Settings, String> {
        fn merge(into: &mut serde_json::Value, from: &serde_json::Value) {
            match (into, from) {
                (serde_json::Value::Object(a), serde_json::Value::Object(b)) => {
                    for (k, v) in b {
                        merge(a.entry(k.clone()).or_insert(serde_json::Value::Null), v);
                    }
                }
                (a, b) => *a = b.clone(),
            }
        }
        let mut v = serde_json::to_value(self).map_err(|e| e.to_string())?;
        merge(&mut v, patch);
        let mut s: Settings = serde_json::from_value(v).map_err(|e| e.to_string())?;
        s.file = self.file.clone();
        s.google.account = self.google.account.clone();
        s.google.last_sync = self.google.last_sync;
        // switching writing back off forgets the confirmation
        s.google.two_way_confirmed = self.google.two_way_confirmed && s.google.two_way;
        s.repair();
        Ok(s)
    }

    /// Values that make no sense would leave an empty window at the next start.
    fn repair(&mut self) {
        self.scale = if self.scale == 0 { 100 } else { self.scale.clamp(50, 300) };
        self.text_step = self.text_step.clamp(-1, 2);
        self.side_width = self.side_width.clamp(190, 500);
        self.list_width = self.list_width.clamp(240, 700);
        self.keep_backups = self.keep_backups.clamp(1, 100);
        self.country_code.retain(|c| c.is_ascii_digit());
    }

    pub fn templates(&self) -> Vec<Template> {
        let mut v = builtin_templates();
        v.extend(self.custom_templates.iter().cloned());
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_patch_changes_only_what_it_names() {
        let mut s = Settings::default();
        s.google.account = "me@example.org".into();
        s.google.client_id = "id".into();
        let t = s.patch(&json!({"look": "glass", "scale": 999, "google": {"two_way": true, "account": "", "last_sync": 5}})).unwrap();
        assert_eq!((t.look.as_str(), t.scale, t.google.two_way), ("glass", 300, true));
        assert_eq!((t.google.account.as_str(), t.google.last_sync, t.google.client_id.as_str()), ("me@example.org", 0, "id"));
        assert!(s.patch(&json!({"scale": "big"})).is_err());
        // settings of an older version are read, and lists are replaced as a whole
        let old: Settings = serde_json::from_str(r#"{"sort_by":"given","theme":"dark"}"#).unwrap();
        assert_eq!((old.sort_by.as_str(), old.scale, old.look.as_str()), ("given", 100, "simple"));
        assert!(t.patch(&json!({"folded": []})).unwrap().folded.is_empty());
    }
}
