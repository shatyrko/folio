//! The address book on disk: one `.vcf` file per contact in `<root>/contacts`, deleted ones in `<root>/trash`
//! (kept 30 days), whole-book backups in `<root>/backups`. Everything is loaded into memory at start.

use crate::model::*;
use crate::search::{digits, fold, Search};
use crate::vcard;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{0}")]
    Io(#[from] std::io::Error),
    #[error("{0}")]
    Msg(String),
}
pub type Result<T> = std::result::Result<T, Error>;

/// Deleted contacts stay in the trash for so long.
pub const TRASH_DAYS: u64 = 30;
/// So many earlier versions of a contact are kept.
const VERSIONS: usize = 20;
/// Upcoming dates: how far to look ahead.
const AHEAD: i64 = 60;

const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];

pub fn default_root() -> PathBuf {
    data_home().join("folio")
}

fn data_home() -> PathBuf {
    std::env::var("XDG_DATA_HOME").ok().filter(|x| !x.is_empty()).map(PathBuf::from).unwrap_or_else(|| PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into())).join(".local/share"))
}

/// Folio was called Kith until January 2027. At its start the app takes over the folders of that time, with all that is in them.
pub fn take_over_old_folders() {
    for base in [Some(data_home()), crate::settings::Settings::path().ancestors().nth(2).map(Path::to_path_buf)].into_iter().flatten() {
        if let Err(e) = take_over(&base) {
            eprintln!("The folder {} could not be renamed to folio: {e}", base.join("kith").display());
        }
    }
}

/// A folder that is there already is never touched.
fn take_over(base: &Path) -> std::io::Result<()> {
    let (new, old) = (base.join("folio"), base.join("kith"));
    if new.exists() || !old.is_dir() {
        return Ok(());
    }
    fs::rename(old, new)
}

/// One row of the list.
#[derive(Serialize, Clone, Debug, Default, PartialEq)]
pub struct Summary {
    pub id: String,
    pub display: String,
    /// The heading this row stands under ("A", "Overdue", "March"…); empty for none.
    pub section: String,
    pub subtitle: String,
    pub favorite: bool,
    pub has_photo: bool,
    pub is_org: bool,
    pub updated: u64,
    /// Keep in touch: it is time.
    pub due: bool,
    /// Days until the birthday, when it is in the next week.
    pub birthday_in: Option<i64>,
    /// In the trash: days until it is deleted for good.
    pub days_left: Option<u64>,
    /// Duplicates: the contacts of this group.
    pub ids: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Query {
    /// See `search.rs` for what can be written here.
    pub text: String,
    /// "all" (default), "favorites", "upcoming", "touch", "recent", "people", "companies", "nolabel", "label:<name>", "company:<name>",
    /// "search:<text>" (a smart list), "duplicates", "noreach", "nocode" or "trash".
    pub group: String,
    /// "given" (default), "family", "company", "added", "changed" or "contact"
    pub sort: String,
    pub family_first: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct ImportReport {
    pub added: usize,
    pub updated: usize,
    pub skipped: usize,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Count {
    pub name: String,
    pub count: usize,
}

/// Contacts that are probably the same.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Duplicate {
    pub ids: Vec<String>,
    pub reason: String,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Version {
    /// Unix seconds: when this version was replaced.
    pub at: u64,
    /// What was different from the version after it.
    pub changed: Vec<&'static str>,
}

#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Backup {
    pub at: u64,
    pub count: usize,
    pub size: u64,
}

/// One step that can be taken back: how the touched contacts were before it (None = there was none).
#[derive(Clone, Debug)]
struct Step {
    name: String,
    before: BTreeMap<String, Option<Contact>>,
}

pub struct Store {
    root: PathBuf,
    contacts: BTreeMap<String, Contact>,
    pub keep_backups: usize,
    recording: Option<Step>,
    undo: Vec<Step>,
    redo: Vec<Step>,
}

fn work_line(c: &Contact) -> Option<String> {
    c.orgs
        .iter()
        .find(|o| !o.company.is_empty() || !o.title.is_empty())
        .map(|o| [o.title.as_str(), o.company.as_str()].iter().filter(|s| !s.is_empty()).cloned().collect::<Vec<_>>().join(" · "))
        .filter(|s| !c.is_org() || s != &c.display_name(false))
}

/// The list row of a contact. The second line is never empty: it takes the most useful thing there is.
pub fn summarize(c: &Contact, family_first: bool) -> Summary {
    let first = |l: &[Labeled]| l.iter().find(|e| !e.value.is_empty()).map(|e| e.value.clone());
    let subtitle = work_line(c)
        .or_else(|| first(&c.emails))
        .or_else(|| first(&c.phones))
        .or_else(|| c.addresses.iter().map(|a| [a.city.as_str(), a.country.as_str()].iter().filter(|s| !s.is_empty()).cloned().collect::<Vec<_>>().join(", ")).find(|s| !s.is_empty()))
        .or_else(|| first(&c.ims).or_else(|| first(&c.social)).or_else(|| first(&c.urls)))
        .or_else(|| c.categories.first().cloned())
        .unwrap_or_else(|| if c.is_org() { "Company".into() } else { "No details yet".into() });
    let today = today();
    Summary {
        id: c.id.clone(),
        display: c.display_name(family_first),
        subtitle,
        favorite: c.favorite,
        has_photo: c.photo.is_some(),
        is_org: c.is_org(),
        updated: c.updated,
        due: c.touch_in(today).map(|d| d <= 0).unwrap_or(false),
        birthday_in: c.next_birthday(today).map(|(d, _)| d).filter(|d| *d <= 7),
        ..Default::default()
    }
}

fn letter(key: &str) -> String {
    key.chars().next().filter(|ch| ch.is_alphabetic()).map(|ch| ch.to_uppercase().collect::<String>()).unwrap_or_else(|| "#".into())
}

pub fn in_days(n: i64) -> String {
    match n {
        0 => "today".into(),
        1 => "tomorrow".into(),
        n => format!("in {n} days"),
    }
}

pub fn days_ago(n: i64) -> String {
    match n {
        i64::MIN..=0 => "today".into(),
        1 => "yesterday".into(),
        2..=13 => format!("{n} days ago"),
        14..=59 => format!("{} weeks ago", n / 7),
        60..=729 => format!("{} months ago", n / 30),
        n => format!("{} years ago", n / 365),
    }
}

/// A number that cannot be called from abroad. Short ones (112) are numbers of a service.
pub fn lacks_country_code(phone: &str) -> bool {
    let p = phone.trim();
    !p.starts_with('+') && !p.starts_with("00") && digits(p).len() >= 7
}

/// "0171 39 20" with "49" becomes "+49 171 39 20".
pub fn with_country_code(phone: &str, code: &str) -> String {
    let (p, d) = (phone.trim(), digits(phone));
    if code == "1" {
        return if d.len() == 11 && d.starts_with('1') { format!("+{p}") } else { format!("+1 {p}") };
    }
    // Italy keeps its zero
    if code == "39" || !d.starts_with('0') {
        return format!("+{code} {p}");
    }
    let cut = p.find('0').unwrap_or(0);
    format!("+{code} {}{}", &p[..cut], p[cut + 1..].trim_start_matches(['-', '/', ' ']))
}

fn atomic_write(path: &Path, text: &str) -> Result<()> {
    let tmp = path.with_extension("vcf.tmp");
    fs::write(&tmp, text)?;
    fs::rename(&tmp, path)?;
    Ok(())
}

fn same_content(a: &Contact, b: &Contact) -> bool {
    let mut x = a.clone();
    let mut y = b.clone();
    x.updated = 0;
    y.updated = 0;
    x.created = 0;
    y.created = 0;
    x == y
}

impl Store {
    pub fn open(root: impl Into<PathBuf>) -> Result<Store> {
        let root = root.into();
        for d in ["contacts", "trash", "backups", "versions"] {
            fs::create_dir_all(root.join(d))?;
        }
        let mut contacts = BTreeMap::new();
        for e in fs::read_dir(root.join("contacts"))? {
            let p = e?.path();
            if p.extension().and_then(|x| x.to_str()) != Some("vcf") {
                continue;
            }
            if let Ok(text) = fs::read_to_string(&p) {
                for c in vcard::parse(&text) {
                    contacts.insert(c.id.clone(), c);
                }
            }
        }
        let mut s = Store { root, contacts, keep_backups: 10, recording: None, undo: vec![], redo: vec![] };
        s.purge_trash(TRASH_DAYS);
        Ok(s)
    }

    pub fn root(&self) -> &Path {
        &self.root
    }
    pub fn len(&self) -> usize {
        self.contacts.len()
    }
    pub fn is_empty(&self) -> bool {
        self.contacts.is_empty()
    }
    pub fn get(&self, id: &str) -> Option<&Contact> {
        self.contacts.get(id)
    }
    pub fn all(&self) -> impl Iterator<Item = &Contact> {
        self.contacts.values()
    }

    fn path_of(&self, id: &str) -> PathBuf {
        self.root.join("contacts").join(format!("{}.vcf", id))
    }

    /// Saves (creating or replacing). Stamps `updated`; makes an id for a new contact.
    pub fn save(&mut self, mut c: Contact) -> Result<Contact> {
        if c.id.is_empty() || !c.id.chars().all(|ch| ch.is_ascii_alphanumeric() || "-_.".contains(ch)) {
            c.id = new_id();
        }
        if c.is_blank() {
            return Err(Error::Msg("Nothing to save: the contact is empty.".into()));
        }
        let t = now();
        if let Some(old) = self.contacts.get(&c.id) {
            if c.created == 0 {
                c.created = old.created;
            }
        }
        if c.created == 0 {
            c.created = t;
        }
        c.updated = t;
        self.put(c.clone())?;
        Ok(c)
    }

    /// Every change goes through here or `delete`: it notes the state before, keeps the earlier version and writes the file.
    fn put(&mut self, c: Contact) -> Result<()> {
        self.note(&c.id);
        self.keep_version(&c)?;
        atomic_write(&self.path_of(&c.id), &vcard::write(&c))?;
        self.contacts.insert(c.id.clone(), c);
        Ok(())
    }

    /// Saves without touching `updated` (a sync stores what the server says).
    pub fn put_unchanged(&mut self, c: Contact) -> Result<()> {
        self.put(c)
    }

    // ── undo ──

    fn note(&mut self, id: &str) {
        if let Some(step) = &mut self.recording {
            if !step.before.contains_key(id) {
                step.before.insert(id.to_string(), self.contacts.get(id).cloned());
            }
        }
    }

    /// Runs a change as one step that can be taken back. `name` completes "Undo …".
    pub fn step<T>(&mut self, name: &str, f: impl FnOnce(&mut Store) -> Result<T>) -> Result<T> {
        self.recording = Some(Step { name: name.into(), before: BTreeMap::new() });
        let r = f(self);
        // also after an error: what was done until then can be taken back
        if let Some(step) = self.recording.take().filter(|s| !s.before.is_empty()) {
            self.undo.push(step);
            if self.undo.len() > 50 {
                self.undo.remove(0);
            }
            self.redo.clear();
        }
        r
    }

    pub fn can_undo(&self) -> Option<&str> {
        self.undo.last().map(|s| s.name.as_str())
    }
    pub fn can_redo(&self) -> Option<&str> {
        self.redo.last().map(|s| s.name.as_str())
    }

    /// Takes the last step back and gives its name and the contacts it was about.
    pub fn undo(&mut self) -> Result<Option<(String, Vec<String>)>> {
        let Some(step) = self.undo.pop() else { return Ok(None) };
        let back = self.go_back(step)?;
        let r = (back.name.clone(), back.before.keys().cloned().collect());
        self.redo.push(back);
        Ok(Some(r))
    }

    pub fn redo(&mut self) -> Result<Option<(String, Vec<String>)>> {
        let Some(step) = self.redo.pop() else { return Ok(None) };
        let back = self.go_back(step)?;
        let r = (back.name.clone(), back.before.keys().cloned().collect());
        self.undo.push(back);
        Ok(Some(r))
    }

    /// Nothing before this can be taken back.
    pub fn forget_steps(&mut self) {
        self.undo.clear();
        self.redo.clear();
    }

    fn go_back(&mut self, step: Step) -> Result<Step> {
        self.recording = Some(Step { name: step.name, before: BTreeMap::new() });
        let mut done = Ok(());
        for (id, before) in step.before {
            done = match before {
                Some(c) => self.put(c).map(|_| {
                    let _ = fs::remove_file(self.root.join("trash").join(format!("{}.vcf", id)));
                }),
                None => self.delete(&id),
            };
            if done.is_err() {
                break;
            }
        }
        let back = self.recording.take();
        done?;
        back.ok_or_else(|| Error::Msg("Nothing to undo.".into()))
    }

    // ── earlier versions ──

    fn versions_dir(&self, id: &str) -> PathBuf {
        self.root.join("versions").join(id)
    }

    /// Before a contact changes, its old version is put aside. A star, a label, a log entry or a reminder is not worth one.
    fn keep_version(&self, new: &Contact) -> Result<()> {
        let Some(old) = self.contacts.get(&new.id) else { return Ok(()) };
        if changes(old, new).is_empty() {
            return Ok(());
        }
        let dir = self.versions_dir(&new.id);
        fs::create_dir_all(&dir)?;
        let mut at = now();
        while dir.join(format!("{at}.vcf")).exists() {
            at += 1;
        }
        atomic_write(&dir.join(format!("{at}.vcf")), &vcard::write(old))?;
        let mut all = self.version_times(&new.id);
        while all.len() > VERSIONS {
            let _ = fs::remove_file(dir.join(format!("{}.vcf", all.remove(0))));
        }
        Ok(())
    }

    fn version_times(&self, id: &str) -> Vec<u64> {
        if !safe_name(id) {
            return vec![];
        }
        let Ok(rd) = fs::read_dir(self.versions_dir(id)) else { return vec![] };
        let mut v: Vec<u64> = rd.flatten().filter_map(|e| e.path().file_stem()?.to_str()?.parse().ok()).collect();
        v.sort_unstable();
        v
    }

    pub fn version(&self, id: &str, at: u64) -> Option<Contact> {
        if !safe_name(id) {
            return None;
        }
        let text = fs::read_to_string(self.versions_dir(id).join(format!("{at}.vcf"))).ok()?;
        vcard::parse(&text).into_iter().next()
    }

    /// Newest first.
    pub fn versions(&self, id: &str) -> Vec<Version> {
        let mut next = self.contacts.get(id).cloned();
        let mut out = vec![];
        for at in self.version_times(id).into_iter().rev() {
            let Some(c) = self.version(id, at) else { continue };
            out.push(Version { at, changed: next.as_ref().map(|n| changes(&c, n)).unwrap_or_default() });
            next = Some(c);
        }
        out
    }

    /// Brings an earlier version back. Star, labels, log and reminder stay as they are now; the version of now is kept too.
    pub fn restore_version(&mut self, id: &str, at: u64) -> Result<Contact> {
        let old = self.version(id, at).ok_or_else(|| Error::Msg("That version is no longer there.".into()))?;
        let now = self.contacts.get(id).cloned().ok_or_else(|| Error::Msg("That contact no longer exists.".into()))?;
        self.save(Contact { favorite: now.favorite, categories: now.categories, log: now.log, every_days: now.every_days, sample: now.sample, created: now.created, ..old })
    }

    // ── trash ──

    pub fn delete(&mut self, id: &str) -> Result<()> {
        self.note(id);
        if let Some(c) = self.contacts.remove(id) {
            atomic_write(&self.root.join("trash").join(format!("{}.vcf", id)), &vcard::write(&c))?;
            let _ = fs::remove_file(self.path_of(id));
        }
        Ok(())
    }

    /// Deleted contacts, by name, with the days they have left.
    pub fn trash_days(&self) -> Vec<(Contact, u64)> {
        let mut out = vec![];
        if let Ok(rd) = fs::read_dir(self.root.join("trash")) {
            for e in rd.flatten() {
                let age = e.metadata().and_then(|m| m.modified()).ok().and_then(|m| m.elapsed().ok()).map(|a| a.as_secs() / 86400).unwrap_or(0);
                if let Ok(t) = fs::read_to_string(e.path()) {
                    out.extend(vcard::parse(&t).into_iter().map(|c| (c, TRASH_DAYS.saturating_sub(age))));
                }
            }
        }
        out.sort_by_cached_key(|(c, _)| fold(&c.display_name(false)));
        out
    }

    pub fn trash(&self) -> Vec<Contact> {
        self.trash_days().into_iter().map(|(c, _)| c).collect()
    }

    pub fn trash_len(&self) -> usize {
        fs::read_dir(self.root.join("trash")).map(|rd| rd.flatten().filter(|e| e.path().extension().and_then(|x| x.to_str()) == Some("vcf")).count()).unwrap_or(0)
    }

    /// A contact in the trash.
    pub fn deleted(&self, id: &str) -> Option<Contact> {
        if !safe_name(id) {
            return None;
        }
        vcard::parse(&fs::read_to_string(self.root.join("trash").join(format!("{id}.vcf"))).ok()?).into_iter().next()
    }

    /// Deletes for good. Only what is in the trash.
    pub fn purge(&mut self, ids: &[String]) {
        for id in ids.iter().filter(|id| safe_name(id)) {
            if fs::remove_file(self.root.join("trash").join(format!("{id}.vcf"))).is_ok() && !self.contacts.contains_key(id) {
                let _ = fs::remove_dir_all(self.versions_dir(id));
            }
        }
    }

    pub fn restore(&mut self, id: &str) -> Result<()> {
        if !safe_name(id) {
            return Err(Error::Msg("That contact is not in the trash.".into()));
        }
        let p = self.root.join("trash").join(format!("{}.vcf", id));
        let text = fs::read_to_string(&p)?;
        for c in vcard::parse(&text) {
            self.put_unchanged(c)?;
        }
        let _ = fs::remove_file(p);
        Ok(())
    }

    pub fn empty_trash(&mut self) {
        let ids: Vec<String> = self.trash().into_iter().map(|c| c.id).collect();
        self.purge(&ids);
    }

    fn purge_trash(&mut self, days: u64) {
        let limit = std::time::Duration::from_secs(days * 86400);
        let mut old = vec![];
        if let Ok(rd) = fs::read_dir(self.root.join("trash")) {
            for e in rd.flatten() {
                let gone = e.metadata().and_then(|m| m.modified()).ok().and_then(|m| m.elapsed().ok()).map(|a| a > limit).unwrap_or(false);
                if let (true, Some(id)) = (gone, e.path().file_stem().and_then(|x| x.to_str())) {
                    old.push(id.to_string());
                }
            }
        }
        self.purge(&old);
    }

    // ── lists and search ──

    fn in_group(c: &Contact, group: &str, today: i64) -> bool {
        match group {
            "" | "all" | "recent" => true,
            "favorites" => c.favorite,
            "people" => !c.is_org(),
            "companies" => c.is_org(),
            "nolabel" => c.categories.is_empty(),
            "touch" => c.every_days > 0,
            "upcoming" => c.next_date(today).map(|(d, _, _)| d <= AHEAD).unwrap_or(false),
            "noreach" => !can_reach(c),
            "nocode" => c.phones.iter().any(|p| lacks_country_code(&p.value)),
            g => match g.split_once(':') {
                Some(("label", l)) => c.categories.iter().any(|x| x == l),
                Some(("company", n)) => c.orgs.iter().any(|o| o.company == n),
                Some(("search", q)) => Search::parse(q).matches(c, today),
                _ => false,
            },
        }
    }

    pub fn list(&self, q: &Query) -> Vec<Summary> {
        let today = today();
        let search = Search::parse(&q.text);
        if q.group == "trash" {
            return self.trash_days().into_iter().filter(|(c, _)| search.matches(c, today)).map(|(c, left)| Summary { days_left: Some(left), due: false, birthday_in: None, ..summarize(&c, q.family_first) }).collect();
        }
        if q.group == "duplicates" {
            return self.duplicates().into_iter().filter(|d| d.ids.iter().filter_map(|id| self.get(id)).any(|c| search.matches(c, today))).filter_map(|d| {
                let c = self.get(&d.ids[0])?;
                Some(Summary { subtitle: format!("{} contacts · {}", d.ids.len(), d.reason), ids: d.ids, ..summarize(c, q.family_first) })
            }).collect();
        }
        let sort = if matches!(q.sort.as_str(), "family" | "company" | "added" | "changed" | "contact") { q.sort.as_str() } else { "given" };
        let mut rows: Vec<(String, &Contact)> = self
            .contacts
            .values()
            .filter(|c| Self::in_group(c, &q.group, today) && search.matches(c, today))
            .map(|c| {
                let n = &c.name;
                let key = if c.is_org() || (n.given.is_empty() && n.family.is_empty()) {
                    c.display_name(false)
                } else if sort == "family" {
                    format!("{} {}", n.family, n.given)
                } else {
                    format!("{} {}", n.given, n.family)
                };
                (fold(key.trim()), c)
            })
            .collect();
        rows.sort_by(|a, b| a.0.cmp(&b.0));
        let row = |c: &Contact| summarize(c, q.family_first);
        match q.group.as_str() {
            "upcoming" => {
                let mut soon: Vec<_> = rows.iter().filter_map(|(_, c)| c.next_date(today).map(|d| (d, *c))).collect();
                soon.sort_by_key(|((days, _, _), _)| *days);
                return soon
                    .into_iter()
                    .map(|((days, years, d), c)| {
                        let what = match (d.label.as_str(), years) {
                            ("birthday", Some(y)) => format!("turns {y}"),
                            ("birthday", None) => "birthday".into(),
                            (l, Some(y)) if y > 0 => format!("{l}, {y} years"),
                            (l, _) => l.to_string(),
                        };
                        let section = match days { 0 => "Today", 1..=7 => "Next 7 days", 8..=30 => "Next 30 days", _ => "Later" };
                        Summary { section: section.into(), subtitle: format!("{} {} · {} {}", d.day, MONTHS[d.month as usize - 1], what, in_days(days)), ..row(c) }
                    })
                    .collect();
            }
            "touch" => {
                rows.sort_by_key(|(_, c)| c.touch_in(today));
                return rows
                    .into_iter()
                    .map(|(_, c)| {
                        let left = c.touch_in(today).unwrap_or(0);
                        let last = c.last_contact().map(|d| format!("last contact {}", days_ago(today - d))).unwrap_or_else(|| "no contact yet".into());
                        let when = if left < 0 { format!("{} overdue", span(-left)) } else { format!("due {}", in_days(left)) };
                        Summary { section: if left <= 0 { "Time to get in touch" } else if left <= 14 { "Next 2 weeks" } else { "Later" }.into(), subtitle: format!("{when} · {last}"), ..row(c) }
                    })
                    .collect();
            }
            "recent" => {
                rows.sort_by_key(|(_, c)| std::cmp::Reverse(c.created));
                rows.truncate(50);
                return rows.into_iter().map(|(_, c)| Summary { section: age(today - day_of(c.created)), ..row(c) }).collect();
            }
            _ => {}
        }
        match sort {
            "added" | "changed" => {
                let t = |c: &Contact| if sort == "added" { c.created } else { c.updated };
                rows.sort_by_key(|(_, c)| std::cmp::Reverse(t(c)));
                rows.into_iter().map(|(_, c)| Summary { section: age(today - day_of(t(c))), ..row(c) }).collect()
            }
            "contact" => {
                // who was here last comes first, people without an entry come last
                rows.sort_by_key(|(_, c)| std::cmp::Reverse(c.last_contact().unwrap_or(i64::MIN)));
                rows.into_iter()
                    .map(|(_, c)| match c.last_contact() {
                        Some(d) => Summary { section: age(today - d), subtitle: format!("Last contact {}", days_ago(today - d)), ..row(c) },
                        None => Summary { section: "No contact yet".into(), ..row(c) },
                    })
                    .collect()
            }
            "company" => {
                let company = |c: &Contact| c.orgs.iter().find(|o| !o.company.is_empty()).map(|o| o.company.clone()).unwrap_or_default();
                rows.sort_by_cached_key(|(k, c)| (company(c).is_empty(), fold(&company(c)), !c.is_org(), k.clone()));
                rows.into_iter().map(|(_, c)| Summary { section: Some(company(c)).filter(|x| !x.is_empty()).unwrap_or_else(|| "No company".into()), ..row(c) }).collect()
            }
            _ => rows.into_iter().map(|(k, c)| Summary { section: letter(&k), ..row(c) }).collect(),
        }
    }

    pub fn count(&self, group: &str) -> usize {
        let today = today();
        self.contacts.values().filter(|c| Self::in_group(c, group, today)).count()
    }

    /// How many a search would find.
    pub fn count_search(&self, text: &str) -> usize {
        let (s, today) = (Search::parse(text), today());
        self.contacts.values().filter(|c| s.matches(c, today)).count()
    }

    /// Companies with at least two contacts.
    pub fn companies(&self) -> Vec<Count> {
        let mut m: BTreeMap<&str, usize> = BTreeMap::new();
        for c in self.contacts.values() {
            for n in c.orgs.iter().map(|o| o.company.as_str()).filter(|n| !n.is_empty()).collect::<BTreeSet<_>>() {
                *m.entry(n).or_default() += 1;
            }
        }
        let mut v: Vec<Count> = m.into_iter().filter(|(_, n)| *n > 1).map(|(n, count)| Count { name: n.into(), count }).collect();
        v.sort_by_cached_key(|c| fold(&c.name));
        v
    }

    /// The contact a name in "Related people" means.
    pub fn named(&self, name: &str) -> Option<&Contact> {
        let n = fold(name.trim());
        if n.is_empty() {
            return None;
        }
        self.contacts.values().find(|c| fold(&c.display_name(false)) == n || fold(format!("{} {}", c.name.given, c.name.family).trim()) == n)
    }

    /// Contacts that name this one in "Related people": (contact, as what).
    pub fn named_by(&self, c: &Contact) -> Vec<(&Contact, String)> {
        let mine: HashSet<String> = [c.display_name(false), format!("{} {}", c.name.given, c.name.family)].iter().map(|n| fold(n.trim())).collect();
        self.contacts.values().filter(|o| o.id != c.id).filter_map(|o| o.relations.iter().find(|r| !r.value.is_empty() && mine.contains(&fold(r.value.trim()))).map(|r| (o, r.label.clone()))).collect()
    }

    /// Others with the same company, by name.
    pub fn colleagues(&self, c: &Contact) -> Vec<&Contact> {
        let mine: HashSet<String> = c.orgs.iter().map(|o| fold(&o.company)).filter(|n| !n.is_empty()).collect();
        let mut v: Vec<&Contact> = self.contacts.values().filter(|o| o.id != c.id && o.orgs.iter().any(|x| mine.contains(&fold(&x.company)))).collect();
        v.sort_by_cached_key(|c| (!c.is_org(), fold(&c.display_name(false))));
        v
    }

    /// Labels in use with their contact counts.
    pub fn labels(&self) -> Vec<(String, usize)> {
        let mut m: BTreeMap<String, usize> = BTreeMap::new();
        for c in self.contacts.values() {
            for l in &c.categories {
                *m.entry(l.clone()).or_default() += 1;
            }
        }
        let mut v: Vec<_> = m.into_iter().collect();
        v.sort_by_key(|(l, _)| fold(l));
        v
    }

    pub fn rename_label(&mut self, from: &str, to: &str) -> Result<()> {
        let ids: Vec<String> = self.contacts.values().filter(|c| c.categories.iter().any(|l| l == from)).map(|c| c.id.clone()).collect();
        for id in ids {
            let mut c = self.contacts[&id].clone();
            c.categories.retain(|l| l != from);
            if !to.is_empty() && !c.categories.iter().any(|l| l == to) {
                c.categories.push(to.to_string());
            }
            self.save(c)?;
        }
        Ok(())
    }

    /// Changes some contacts in the same way. Only those that are really different are written.
    pub fn edit(&mut self, ids: &[String], f: impl Fn(&mut Contact)) -> Result<usize> {
        let mut n = 0;
        for id in ids {
            let Some(old) = self.contacts.get(id) else { continue };
            let mut c = old.clone();
            f(&mut c);
            if c != *old {
                self.save(c)?;
                n += 1;
            }
        }
        Ok(n)
    }

    // ── import / export / backup ──

    pub fn import_vcf(&mut self, text: &str) -> Result<ImportReport> {
        let mut r = ImportReport::default();
        for c in vcard::parse(text) {
            if c.is_blank() {
                r.skipped += 1;
                continue;
            }
            match self.contacts.get(&c.id) {
                Some(old) if same_content(old, &c) => r.skipped += 1,
                Some(_) => {
                    self.put_unchanged(c)?;
                    r.updated += 1;
                }
                None => {
                    self.put_unchanged(c)?;
                    r.added += 1;
                }
            }
        }
        Ok(r)
    }

    pub fn export_vcf(&self, ids: Option<&[String]>) -> String {
        match ids {
            None => vcard::write_all(self.contacts.values()),
            Some(ids) => vcard::write_all(ids.iter().filter_map(|i| self.contacts.get(i))),
        }
    }

    /// Writes every contact into one `.vcf` (also what "Export all" gives) and keeps the last ones.
    pub fn backup(&self, keep: usize) -> Result<PathBuf> {
        let dir = self.root.join("backups");
        // two in one second: the second must not take the place of the first
        let at = (now()..).find(|t| !dir.join(format!("{t}.vcf")).exists()).unwrap();
        let p = dir.join(format!("{at}.vcf"));
        atomic_write(&p, &self.export_vcf(None))?;
        let mut files = self.backup_times();
        while files.len() > keep.max(1) {
            let _ = fs::remove_file(dir.join(format!("{}.vcf", files.remove(0))));
        }
        Ok(p)
    }

    fn backup_times(&self) -> Vec<u64> {
        let Ok(rd) = fs::read_dir(self.root.join("backups")) else { return vec![] };
        let mut v: Vec<u64> = rd.flatten().map(|e| e.path()).filter(|p| p.extension().and_then(|x| x.to_str()) == Some("vcf")).filter_map(|p| p.file_stem()?.to_str()?.parse().ok()).collect();
        v.sort_unstable();
        v
    }

    /// Newest first.
    pub fn backups(&self) -> Vec<Backup> {
        self.backup_times().into_iter().rev().filter_map(|at| {
            let text = fs::read_to_string(self.root.join("backups").join(format!("{at}.vcf"))).ok()?;
            Some(Backup { at, count: text.matches("BEGIN:VCARD").count(), size: text.len() as u64 })
        }).collect()
    }

    /// Makes the address book what it was. What is there now and was not in the backup goes to the trash.
    pub fn restore_backup(&mut self, at: u64) -> Result<usize> {
        let then = vcard::parse(&fs::read_to_string(self.root.join("backups").join(format!("{at}.vcf")))?);
        if then.is_empty() {
            return Err(Error::Msg("That backup is empty.".into()));
        }
        let keep: HashSet<String> = then.iter().map(|c| c.id.clone()).collect();
        let gone: Vec<String> = self.contacts.keys().filter(|id| !keep.contains(*id)).cloned().collect();
        for id in gone {
            self.delete(&id)?;
        }
        let n = then.len();
        for c in then {
            if self.contacts.get(&c.id).map(|old| same_content(old, &c)) != Some(true) {
                let _ = fs::remove_file(self.root.join("trash").join(format!("{}.vcf", c.id)));
                self.put(c)?;
            }
        }
        Ok(n)
    }

    // ── duplicates ──

    fn dismissed(&self) -> HashSet<(String, String)> {
        fs::read_to_string(self.root.join("not-duplicates.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
    }

    /// These are different people: do not show them as duplicates again.
    pub fn dismiss(&mut self, ids: &[String]) -> Result<()> {
        let mut all = self.dismissed();
        all.retain(|(a, b)| self.contacts.contains_key(a) && self.contacts.contains_key(b));
        for (i, a) in ids.iter().enumerate() {
            for b in &ids[i + 1..] {
                all.insert(if a < b { (a.clone(), b.clone()) } else { (b.clone(), a.clone()) });
            }
        }
        let mut list: Vec<_> = all.into_iter().collect();
        list.sort();
        atomic_write(&self.root.join("not-duplicates.json"), &serde_json::to_string(&list).unwrap_or_default())
    }

    /// Groups of contacts that look like the same person: the same name, e-mail address or phone number.
    pub fn duplicates(&self) -> Vec<Duplicate> {
        let mut parent: HashMap<String, String> = HashMap::new();
        fn find(p: &HashMap<String, String>, x: &str) -> String {
            let mut r = x.to_string();
            while let Some(n) = p.get(&r).cloned() {
                if n == r {
                    break;
                }
                r = n;
            }
            r
        }
        let no = self.dismissed();
        let mut seen: HashMap<String, Vec<&str>> = HashMap::new();
        let mut why: Vec<(String, u8)> = vec![];
        for c in self.contacts.values() {
            parent.insert(c.id.clone(), c.id.clone());
            let mut keys: BTreeSet<String> = BTreeSet::new();
            let name = if c.is_org() { fold(&c.display_name(false)) } else { fold(&format!("{} {}", c.name.given, c.name.family)) }.split_whitespace().collect::<Vec<_>>().join(" ");
            if name.contains(' ') || (c.is_org() && !name.is_empty()) {
                keys.insert(format!("0{}{}", if c.is_org() { "o" } else { "p" }, name));
            }
            // a company and its people may well share a number, so they are kept apart
            let kind = if c.is_org() { "o" } else { "p" };
            for e in c.emails.iter().filter(|e| !e.value.is_empty()) {
                keys.insert(format!("1{kind}{}", e.value.to_lowercase()));
            }
            for d in c.phones.iter().map(|p| digits(&p.value)).filter(|d| d.len() >= 7) {
                keys.insert(format!("2{kind}{}", &d[d.len() - 7..]));
            }
            for k in keys {
                let reason = k.as_bytes()[0] - b'0';
                let others = seen.entry(k).or_default();
                for other in others.iter() {
                    let pair = if *other < c.id.as_str() { (other.to_string(), c.id.clone()) } else { (c.id.clone(), other.to_string()) };
                    if no.contains(&pair) {
                        continue;
                    }
                    let (a, b) = (find(&parent, other), find(&parent, &c.id));
                    if a != b {
                        parent.insert(b, a);
                    }
                    why.push((c.id.clone(), reason));
                }
                others.push(&c.id);
            }
        }
        let mut groups: BTreeMap<String, (Vec<&Contact>, BTreeSet<u8>)> = BTreeMap::new();
        for c in self.contacts.values() {
            groups.entry(find(&parent, &c.id)).or_default().0.push(c);
        }
        for (id, r) in why {
            groups.entry(find(&parent, &id)).or_default().1.insert(r);
        }
        let mut out: Vec<(String, Duplicate)> = groups
            .into_values()
            .filter(|(g, _)| g.len() > 1)
            .map(|(mut g, r)| {
                // the fullest one first: the others are merged into it
                g.sort_by_key(|c| (std::cmp::Reverse(vcard::write(&Contact { photo: None, ..(*c).clone() }).len() + if c.photo.is_some() { 500 } else { 0 }), c.created));
                let what = r.iter().map(|r| ["name", "email address", "phone number"][*r as usize]).collect::<Vec<_>>();
                (fold(&g[0].display_name(false)), Duplicate { ids: g.iter().map(|c| c.id.clone()).collect(), reason: format!("same {}", what.join(" and ")) })
            })
            .collect();
        out.sort_by(|a, b| a.0.cmp(&b.0));
        out.into_iter().map(|(_, d)| d).collect()
    }

    /// What `merge` would make of them, without doing it.
    pub fn merged(&self, ids: &[String]) -> Result<Contact> {
        let mut it = ids.iter().filter_map(|i| self.contacts.get(i));
        let mut base = it.next().cloned().ok_or_else(|| Error::Msg("Nothing to merge.".into()))?;
        it.for_each(|o| merge_into(&mut base, o));
        Ok(base)
    }

    /// Merges the contacts into the first one (union of everything, no value twice); the others go to the trash.
    pub fn merge(&mut self, ids: &[String]) -> Result<Contact> {
        let base = self.merged(ids)?;
        let saved = self.save(base)?;
        for id in ids.iter().filter(|id| **id != saved.id) {
            self.delete(id)?;
        }
        Ok(saved)
    }
}

/// Only names we make ourselves become a path.
fn safe_name(id: &str) -> bool {
    !id.is_empty() && !id.starts_with('.') && id.chars().all(|ch| ch.is_ascii_alphanumeric() || "-_.".contains(ch))
}

fn can_reach(c: &Contact) -> bool {
    let any = |l: &[Labeled]| l.iter().any(|x| !x.value.is_empty());
    any(&c.phones) || any(&c.emails) || any(&c.ims) || any(&c.social) || c.addresses.iter().any(|a| !a.is_empty())
}

fn span(days: i64) -> String {
    match days {
        1 => "1 day".into(),
        2..=13 => format!("{days} days"),
        14..=59 => format!("{} weeks", days / 7),
        _ => format!("{} months", days / 30),
    }
}

/// The heading for a day so long ago.
fn age(days: i64) -> String {
    match days {
        i64::MIN..=0 => "Today",
        1..=7 => "Last 7 days",
        8..=30 => "Last 30 days",
        31..=365 => "Last 12 months",
        _ => "Longer ago",
    }
    .into()
}

/// The parts of a card in which two versions differ, in the words of the form.
pub fn changes(a: &Contact, b: &Contact) -> Vec<&'static str> {
    let mut v = vec![];
    let mut add = |differs: bool, what| {
        if differs {
            v.push(what);
        }
    };
    add(a.name != b.name || a.nicknames != b.nicknames, "Name");
    add(a.photo != b.photo, "Picture");
    add(a.orgs != b.orgs || a.kind != b.kind, "Work");
    add(a.phones != b.phones, "Phone");
    add(a.emails != b.emails, "Email");
    add(a.addresses != b.addresses, "Address");
    add(a.urls != b.urls || a.ims != b.ims || a.social != b.social, "Online");
    add(a.dates != b.dates, "Dates");
    add(a.relations != b.relations, "Related people");
    add(a.notes != b.notes, "Notes");
    add(a.gender != b.gender || a.pronouns != b.pronouns || a.languages != b.languages || a.timezone != b.timezone || a.geo != b.geo || a.interests != b.interests, "About");
    add(a.custom != b.custom || a.keys != b.keys, "Other fields");
    v
}

fn merge_labeled(into: &mut Vec<Labeled>, from: &[Labeled], digits_only: bool) {
    for x in from {
        // phones: the same number written with or without the country code is the same number
        let key = |v: &str| {
            if digits_only {
                let d = digits(v);
                d[d.len().saturating_sub(9)..].to_string()
            } else {
                v.trim().to_lowercase()
            }
        };
        if x.value.is_empty() || into.iter().any(|y| key(&y.value) == key(&x.value)) {
            continue;
        }
        into.push(x.clone());
    }
}

pub fn merge_into(a: &mut Contact, b: &Contact) {
    macro_rules! fill {
        ($($f:ident).+) => { if a.$($f).+.is_empty() { a.$($f).+ = b.$($f).+.clone(); } };
    }
    fill!(name.prefix);
    fill!(name.given);
    fill!(name.middle);
    fill!(name.family);
    fill!(name.suffix);
    fill!(name.maiden);
    fill!(name.phonetic_given);
    fill!(name.phonetic_middle);
    fill!(name.phonetic_family);
    fill!(gender);
    fill!(pronouns);
    fill!(timezone);
    fill!(geo);
    if a.photo.is_none() {
        a.photo = b.photo.clone();
    }
    if a.kind.is_empty() {
        a.kind = b.kind.clone();
    }
    for n in &b.nicknames {
        if !a.nicknames.contains(n) {
            a.nicknames.push(n.clone());
        }
    }
    for o in &b.orgs {
        if !a.orgs.contains(o) {
            a.orgs.push(o.clone());
        }
    }
    merge_labeled(&mut a.phones, &b.phones, true);
    merge_labeled(&mut a.emails, &b.emails, false);
    merge_labeled(&mut a.urls, &b.urls, false);
    merge_labeled(&mut a.ims, &b.ims, false);
    merge_labeled(&mut a.social, &b.social, false);
    merge_labeled(&mut a.relations, &b.relations, false);
    merge_labeled(&mut a.keys, &b.keys, false);
    merge_labeled(&mut a.custom, &b.custom, false);
    for ad in &b.addresses {
        // the same place is not another one because only one of them is the preferred one
        if !a.addresses.iter().any(|x| Address { pref: ad.pref, ..x.clone() } == *ad) {
            a.addresses.push(Address { pref: ad.pref && a.addresses.is_empty(), ..ad.clone() });
        }
    }
    for d in &b.dates {
        if let Some(x) = a.dates.iter_mut().find(|x| x.label == d.label && x.month == d.month && x.day == d.day) {
            x.year = x.year.or(d.year);
        } else if d.label == "birthday" && a.birthday().is_some() {
            // nobody has two birthdays: the other one stays readable under another name
            a.dates.push(LabeledDate { label: "other birthday".into(), ..d.clone() });
        } else {
            a.dates.push(d.clone());
        }
    }
    for l in &b.log {
        if !a.log.contains(l) {
            a.log.push(l.clone());
        }
    }
    a.log.sort_by(|x, y| y.date.cmp(&x.date));
    a.every_days = match (a.every_days, b.every_days) {
        (0, n) | (n, 0) => n,
        (x, y) => x.min(y),
    };
    a.sample &= b.sample;
    for l in b.languages.iter() {
        if !a.languages.contains(l) {
            a.languages.push(l.clone());
        }
    }
    for l in b.interests.iter() {
        if !a.interests.contains(l) {
            a.interests.push(l.clone());
        }
    }
    for l in b.categories.iter() {
        if !a.categories.contains(l) {
            a.categories.push(l.clone());
        }
    }
    if !b.notes.is_empty() && !a.notes.contains(&b.notes) {
        a.notes = if a.notes.is_empty() { b.notes.clone() } else { format!("{}\n\n{}", a.notes, b.notes) };
    }
    a.favorite |= b.favorite;
    for x in &b.extra {
        if !a.extra.contains(x) {
            a.extra.push(x.clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn person(given: &str, family: &str, phone: &str, email: &str) -> Contact {
        let mut c = Contact::new();
        c.name.given = given.into();
        c.name.family = family.into();
        if !phone.is_empty() {
            c.phones.push(Labeled::new("mobile", phone));
        }
        if !email.is_empty() {
            c.emails.push(Labeled::new("home", email));
        }
        c
    }

    #[test]
    fn the_folder_of_the_old_name_is_taken_over() {
        let dir = tempfile::tempdir().unwrap();
        let (new, old) = (dir.path().join("folio"), dir.path().join("kith"));
        take_over(dir.path()).unwrap();
        assert!(!new.exists(), "nothing is made here");
        fs::create_dir_all(old.join("contacts")).unwrap();
        fs::write(old.join("contacts/a.vcf"), "x").unwrap();
        take_over(dir.path()).unwrap();
        assert!(new.join("contacts/a.vcf").exists() && !old.exists());
        // both are there: the new one counts and the old one stays as it is
        fs::create_dir_all(&old).unwrap();
        take_over(dir.path()).unwrap();
        assert!(old.exists() && new.join("contacts/a.vcf").exists());
    }

    #[test]
    fn save_list_search_delete_restore() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = Store::open(dir.path()).unwrap();
        let a = s.save(person("José", "Álvarez", "+1 (555) 010-0200", "jose@example.com")).unwrap();
        s.save(person("Anna", "Zed", "", "anna@example.com")).unwrap();
        assert_eq!(s.len(), 2);
        let q = Query { text: "jose".into(), ..Default::default() };
        assert_eq!(s.list(&q).len(), 1);
        let q = Query { text: "5550100".into(), ..Default::default() };
        assert_eq!(s.list(&q).len(), 1);
        let q = Query { text: "555 010 0200".into(), ..Default::default() };
        assert_eq!(s.list(&q).len(), 1);
        let q = Query { text: "nobody".into(), ..Default::default() };
        assert_eq!(s.list(&q).len(), 0);
        let q = Query { text: "0200".into(), ..Default::default() };
        assert_eq!(s.list(&q).len(), 1);
        let all = s.list(&Query::default());
        assert_eq!(all[0].display, "Anna Zed");
        assert_eq!(all[1].section, "J");
        // reopen from disk
        let mut s2 = Store::open(dir.path()).unwrap();
        assert_eq!(s2.len(), 2);
        s2.delete(&a.id).unwrap();
        assert_eq!(s2.len(), 1);
        assert_eq!(s2.trash().len(), 1);
        s2.restore(&a.id).unwrap();
        assert_eq!(s2.len(), 2);
        assert!(s2.save(Contact::new()).is_err());
    }

    #[test]
    fn upcoming_birthdays() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = Store::open(dir.path()).unwrap();
        let today = today();
        let (y, m, d) = crate::vcard::civil_from_days(today + 5);
        let mut soon = person("Soon", "Birthday", "", "");
        soon.dates.push(LabeledDate { label: "birthday".into(), year: Some((y - 30) as u16), month: m as u8, day: d as u8 });
        let (y2, m2, d2) = crate::vcard::civil_from_days(today + 200);
        let mut later = person("Later", "Birthday", "", "");
        later.dates.push(LabeledDate { label: "birthday".into(), year: None, month: m2 as u8, day: d2 as u8 });
        let _ = y2;
        s.save(soon).unwrap();
        s.save(later).unwrap();
        s.save(person("None", "Day", "", "")).unwrap();
        let q = Query { group: "upcoming".into(), ..Default::default() };
        let rows = s.list(&q);
        assert_eq!(rows.len(), 1);
        assert!(rows[0].subtitle.contains("turns 30") && rows[0].subtitle.contains("in 5 days"), "{}", rows[0].subtitle);
    }

    #[test]
    fn import_export_and_backup() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = Store::open(dir.path()).unwrap();
        s.save(person("A", "One", "", "a@x.org")).unwrap();
        s.save(person("B", "Two", "", "b@x.org")).unwrap();
        let text = s.export_vcf(None);
        let dir2 = tempfile::tempdir().unwrap();
        let mut t = Store::open(dir2.path()).unwrap();
        assert_eq!(t.import_vcf(&text).unwrap(), ImportReport { added: 2, updated: 0, skipped: 0 });
        assert_eq!(t.import_vcf(&text).unwrap(), ImportReport { added: 0, updated: 0, skipped: 2 });
        let b = t.backup(10).unwrap();
        assert!(b.exists());
    }

    #[test]
    fn duplicates_and_merge() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = Store::open(dir.path()).unwrap();
        let a = s.save(person("Ann", "Lee", "+44 20 7946 0001", "")).unwrap();
        let b = s.save(person("Ann", "Lee", "", "ann@x.org")).unwrap();
        let c = s.save(person("Bob", "Ray", "020 7946 0001", "")).unwrap(); // same phone tail as Ann
        s.save(person("Zed", "Zed", "", "z@x.org")).unwrap();
        let d = s.duplicates();
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].ids.len(), 3);
        assert_eq!(d[0].reason, "same name and phone number");
        let m = s.merge(&[a.id.clone(), b.id.clone(), c.id.clone()]).unwrap();
        assert_eq!(m.phones.len(), 1);
        assert_eq!(m.emails.len(), 1);
        assert_eq!(s.len(), 2);
    }

    #[test]
    fn undo_and_redo() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = Store::open(dir.path()).unwrap();
        let a = s.step("New Contact", |s| s.save(person("Ann", "Lee", "", "a@x.org"))).unwrap();
        let b = s.step("New Contact", |s| s.save(person("Bob", "Ray", "", "b@x.org"))).unwrap();
        let ids = [a.id.clone(), b.id.clone()];
        s.step("Delete", |s| ids.iter().try_for_each(|i| s.delete(i))).unwrap();
        assert_eq!((s.len(), s.trash_len(), s.can_undo()), (0, 2, Some("Delete")));
        assert_eq!(s.undo().unwrap().unwrap().1.len(), 2);
        assert_eq!((s.len(), s.trash_len()), (2, 0));
        assert_eq!(s.redo().unwrap().unwrap().0, "Delete");
        assert_eq!((s.len(), s.trash_len()), (0, 2));
        s.undo().unwrap();
        let m = s.step("Merge", |s| s.merge(&ids)).unwrap();
        assert_eq!((s.len(), m.emails.len()), (1, 2));
        s.undo().unwrap();
        assert_eq!((s.len(), s.get(&a.id).unwrap().emails.len()), (2, 1));
        // and everything is so on the disk, too
        assert_eq!(Store::open(dir.path()).unwrap().len(), 2);
        // a new contact that is taken back is in the trash, not gone
        s.undo().unwrap();
        assert_eq!((s.len(), s.trash_len(), s.can_redo()), (1, 1, Some("New Contact")));
        s.redo().unwrap();
        assert_eq!((s.len(), s.trash_len()), (2, 0));
    }

    #[test]
    fn earlier_versions() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = Store::open(dir.path()).unwrap();
        let mut a = s.save(person("Ann", "Lee", "1234567", "")).unwrap();
        a.favorite = true;
        a.categories = vec!["Work".into()];
        s.save(a.clone()).unwrap();
        assert!(s.versions(&a.id).is_empty(), "a star and a label make no version");
        a.phones[0].value = "7654321".into();
        s.save(a.clone()).unwrap();
        a.notes = "hello".into();
        s.save(a.clone()).unwrap();
        let v = s.versions(&a.id);
        assert_eq!(v.iter().map(|v| v.changed.clone()).collect::<Vec<_>>(), vec![vec!["Notes"], vec!["Phone"]]);
        let back = s.restore_version(&a.id, v[1].at).unwrap();
        assert_eq!((back.phones[0].value.as_str(), back.notes.as_str(), back.favorite), ("1234567", "", true));
        assert_eq!(s.versions(&a.id).len(), 3);
        for i in 0..30 {
            a.notes = format!("{i}");
            s.save(a.clone()).unwrap();
        }
        assert_eq!(s.versions(&a.id).len(), VERSIONS);
        s.delete(&a.id).unwrap();
        s.empty_trash();
        assert!(s.versions(&a.id).is_empty() && s.trash().is_empty());
    }

    #[test]
    fn keeping_in_touch() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = Store::open(dir.path()).unwrap();
        let mut a = person("Ann", "Lee", "1234567", "");
        a.every_days = 30;
        a.log = vec![LogEntry { date: iso_from_day(today() - 50), kind: "call".into(), text: "".into() }, LogEntry { date: iso_from_day(today()), kind: "note".into(), text: "".into() }];
        let mut b = person("Bob", "Ray", "", "b@x.org");
        b.every_days = 7;
        s.save(a).unwrap();
        s.save(b).unwrap();
        s.save(person("Cy", "No", "", "c@x.org")).unwrap();
        let rows = s.list(&Query { group: "touch".into(), ..Default::default() });
        assert_eq!(rows.iter().map(|r| (r.display.as_str(), r.due)).collect::<Vec<_>>(), [("Ann Lee", true), ("Bob Ray", false)]);
        assert!(rows[0].subtitle.contains("2 weeks overdue") && rows[0].subtitle.contains("7 weeks ago"), "{}", rows[0].subtitle);
    }

    #[test]
    fn backups_come_back() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = Store::open(dir.path()).unwrap();
        let mut a = s.save(person("Ann", "Lee", "1234567", "")).unwrap();
        let b = s.save(person("Bob", "Ray", "", "b@x.org")).unwrap();
        s.backup(10).unwrap();
        let at = s.backups()[0].at;
        assert_eq!(s.backups()[0].count, 2);
        a.notes = "new".into();
        s.save(a.clone()).unwrap();
        s.delete(&b.id).unwrap();
        s.save(person("Cy", "No", "", "c@x.org")).unwrap();
        s.step("Restore Backup", |s| s.restore_backup(at)).unwrap();
        assert_eq!((s.len(), s.trash_len()), (2, 1));
        assert!(s.get(&a.id).unwrap().notes.is_empty() && s.get(&b.id).is_some());
        s.undo().unwrap();
        assert_eq!(s.get(&a.id).unwrap().notes, "new");
        assert!(s.get(&b.id).is_none());
    }

    #[test]
    fn dismissed_duplicates_and_numbers() {
        let dir = tempfile::tempdir().unwrap();
        let mut s = Store::open(dir.path()).unwrap();
        let a = s.save(person("Ann", "Lee", "030 1234567", "")).unwrap();
        let b = s.save(person("Ben", "Lee", "+49 30 1234567", "")).unwrap();
        assert_eq!(s.duplicates().len(), 1);
        s.dismiss(&[b.id, a.id]).unwrap();
        assert!(s.duplicates().is_empty());
        assert_eq!(s.count("nocode"), 1);
        assert!(!lacks_country_code("112") && !lacks_country_code("0049 30 1234567"));
        assert_eq!(with_country_code("030 1234567", "49"), "+49 30 1234567");
        assert_eq!(with_country_code("(030) 123-4567", "49"), "+49 (30) 123-4567");
        assert_eq!(with_country_code("415 555 0100", "1"), "+1 415 555 0100");
        assert_eq!(with_country_code("06 1234 5678", "39"), "+39 06 1234 5678");
    }

    #[test]
    fn two_birthdays_become_one() {
        let d = |y, day| LabeledDate { label: "birthday".into(), year: y, month: 5, day };
        let mut a = person("A", "B", "", "");
        a.dates = vec![d(None, 1)];
        merge_into(&mut a, &Contact { dates: vec![d(Some(1990), 1)], ..Default::default() });
        merge_into(&mut a, &Contact { dates: vec![d(Some(1991), 2)], ..Default::default() });
        assert_eq!((a.dates.len(), a.dates[0].year, a.dates[1].label.as_str()), (2, Some(1990), "other birthday"));
    }

    #[test]
    fn paths_stay_inside() {
        assert!(!safe_name("../x") && !safe_name("") && !safe_name("..") && !safe_name("a/b") && safe_name("demo-1_2.x"));
    }
}
