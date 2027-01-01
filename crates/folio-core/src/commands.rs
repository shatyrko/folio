//! Everything the window can ask for, as a name and JSON. The Tauri shell and the test server (`examples/serve.rs`) use the
//! same function, so the window can be worked on in a browser with the real engine behind it.

use crate::csv;
use crate::fields::FIELDS;
use crate::model::*;
use crate::quick;
use crate::search::fold;
use crate::settings::{Settings, SmartList};
use crate::store::{lacks_country_code, merge_into, summarize, with_country_code, Count, Query, Store};
use crate::{samples, vcard};
use serde::de::DeserializeOwned;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};

type Answer = Result<Value, String>;

fn err<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

fn arg<T: DeserializeOwned>(args: &Value, name: &str) -> Result<T, String> {
    serde_json::from_value(args.get(name).cloned().unwrap_or(Value::Null)).map_err(|e| format!("{name}: {e}"))
}

fn give<T: serde::Serialize>(v: T) -> Answer {
    serde_json::to_value(v).map_err(err)
}

/// "Delete Jane Doe" or "Delete 3 Contacts": what a step is called in the menu.
fn about(store: &Store, verb: &str, ids: &[String]) -> String {
    match ids {
        [id] => format!("{verb} “{}”", store.get(id).or(store.deleted(id).as_ref()).map(|c| c.display_name(false)).unwrap_or_default()),
        _ => format!("{verb} {} Contacts", ids.len()),
    }
}

/// What is in a file: a table when it looks like one, otherwise vCards.
pub fn read_contacts(text: &str) -> Vec<Contact> {
    if text.to_uppercase().contains("BEGIN:VCARD") { vcard::parse(text) } else { csv::parse(text) }
}

pub fn read_file(path: &str) -> Result<String, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("Could not read {path}: {e}"))?;
    // Outlook writes UTF-16 and old phones write Latin-1
    Ok(match bytes.as_slice() {
        [0xff, 0xfe, rest @ ..] => String::from_utf16_lossy(&rest.chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect::<Vec<_>>()),
        [0xfe, 0xff, rest @ ..] => String::from_utf16_lossy(&rest.chunks_exact(2).map(|b| u16::from_be_bytes([b[0], b[1]])).collect::<Vec<_>>()),
        _ => String::from_utf8(bytes).unwrap_or_else(|e| e.into_bytes().iter().map(|b| *b as char).collect()),
    })
}

/// The contact here that is the same as one from a file: (how, its id).
fn known(store: &Store, c: &Contact) -> (&'static str, String) {
    if let Some(old) = store.get(&c.id) {
        let plain = |c: &Contact| Contact { created: 0, updated: 0, ..c.clone() };
        return (if plain(old) == plain(c) { "same" } else { "changed" }, c.id.clone());
    }
    let name = fold(&c.display_name(false));
    let twin = store.all().find(|o| {
        fold(&o.display_name(false)) == name || c.emails.iter().any(|e| !e.value.is_empty() && o.emails.iter().any(|x| x.value.eq_ignore_ascii_case(&e.value)))
    });
    match twin {
        Some(o) => {
            // is there anything in it that is not here already?
            let mut both = o.clone();
            merge_into(&mut both, c);
            both.sample = o.sample;
            (if both == *o { "same" } else { "twin" }, o.id.clone())
        }
        None => ("new", String::new()),
    }
}

/// Labels in your order, then the others by name; also those no contact has.
fn labels(store: &Store, settings: &Settings) -> Vec<Count> {
    let used: BTreeMap<String, usize> = store.labels().into_iter().collect();
    let mut out: Vec<Count> = settings.labels.iter().map(|n| Count { name: n.clone(), count: used.get(n).copied().unwrap_or(0) }).collect();
    out.extend(store.labels().into_iter().filter(|(n, _)| !settings.labels.contains(n)).map(|(name, count)| Count { name, count }));
    out
}

fn keep(settings: &mut Settings, f: impl FnOnce(&mut Settings)) -> Result<(), String> {
    let mut s = settings.clone();
    f(&mut s);
    s.save().map_err(err)?;
    *settings = s;
    Ok(())
}

/// Runs a command.
pub fn run(store: &mut Store, settings: &mut Settings, name: &str, args: &Value) -> Answer {
    store.keep_backups = settings.keep_backups;
    let ids = || arg::<Vec<String>>(args, "ids");
    let id = || arg::<String>(args, "id");
    match name {
        // ───── what there is ─────
        "overview" => {
            if let Ok(o) = arg::<i64>(args, "utc_offset") {
                set_utc_offset(o);
            }
            let today = today();
            give(json!({
                "total": store.len(),
                "favorites": store.count("favorites"),
                "upcoming": store.all().filter(|c| c.next_date(today).map(|(d, _, _)| d <= 30).unwrap_or(false)).count(),
                "touch": store.count("touch"),
                "due": store.all().filter(|c| c.touch_in(today).map(|d| d <= 0).unwrap_or(false)).count(),
                "people": store.count("people"),
                "companies": store.count("companies"),
                "nolabel": store.count("nolabel"),
                "labels": labels(store, settings),
                "orgs": store.companies(),
                "smart": settings.smart.iter().map(|s| json!({"id": s.id, "name": s.name, "query": s.query, "count": store.count_search(&s.query)})).collect::<Vec<_>>(),
                "duplicates": store.duplicates().len(),
                "noreach": store.count("noreach"),
                "nocode": store.count("nocode"),
                "trash": store.trash_len(),
                "samples": store.all().filter(|c| c.sample).count(),
                "undo": store.can_undo(),
                "redo": store.can_redo(),
            }))
        }
        "list" => give(store.list(&arg::<Query>(args, "query")?)),
        "count" => give(store.count_search(&arg::<String>(args, "text")?)),
        "get" => {
            let id = id()?;
            let today = today();
            let here = store.get(&id).cloned();
            let deleted = here.is_none();
            let c = here.or_else(|| store.deleted(&id)).ok_or("That contact no longer exists.")?;
            let due = c.touch_in(today);
            give(json!({
                "deleted": deleted,
                "days_left": if deleted { store.list(&Query { group: "trash".into(), ..Default::default() }).into_iter().find(|s| s.id == id).and_then(|s| s.days_left) } else { None },
                "related": c.relations.iter().map(|r| store.named(&r.value).filter(|o| o.id != c.id).map(|o| o.id.clone())).collect::<Vec<_>>(),
                "named_by": store.named_by(&c).into_iter().map(|(o, label)| json!({"id": o.id, "display": o.display_name(false), "label": label})).collect::<Vec<_>>(),
                "colleagues": store.colleagues(&c).into_iter().take(40).map(|o| summarize(o, false)).collect::<Vec<_>>(),
                "versions": store.versions(&id).len(),
                "due": due,
                "last_contact": c.last_contact().map(|d| today - d),
                "contact": c,
            }))
        }
        "photo" => {
            let id = id()?;
            give(store.get(&id).map(|c| c.photo.clone()).unwrap_or_else(|| store.deleted(&id).and_then(|c| c.photo)))
        }
        "suggest" => {
            let mut all: BTreeMap<&str, BTreeSet<String>> = BTreeMap::new();
            for c in store.all() {
                let orgs = c.orgs.iter().flat_map(|o| [("company", &o.company), ("title", &o.title), ("department", &o.department)]);
                let places = c.addresses.iter().flat_map(|a| [("city", &a.city), ("country", &a.country)]);
                let rest = c.languages.iter().map(|l| ("language", l)).chain(c.interests.iter().map(|i| ("interest", i)));
                for (kind, v) in orgs.chain(places).chain(rest).filter(|(_, v)| !v.is_empty()) {
                    all.entry(kind).or_default().insert(v.clone());
                }
            }
            let mut v = serde_json::to_value(&all).map_err(err)?;
            let mut names: Vec<String> = store.all().filter(|c| !c.is_org()).map(|c| c.display_name(false)).collect();
            names.sort_by_cached_key(|n| fold(n));
            v["name"] = json!(names);
            give(v)
        }

        // ───── changing contacts ─────
        "save" => {
            let c: Contact = arg(args, "contact")?;
            let step = match store.get(&c.id) {
                Some(_) => about(store, "Change", &[c.id.clone()]),
                None => "New Contact".into(),
            };
            give(store.step(&step, |s| s.save(c)).map_err(err)?)
        }
        "delete" => {
            let ids = ids()?;
            let step = about(store, "Delete", &ids);
            give(store.step(&step, |s| ids.iter().try_for_each(|i| s.delete(i))).map_err(err)?)
        }
        "restore" => {
            let ids = ids()?;
            let step = about(store, "Restore", &ids);
            give(store.step(&step, |s| ids.iter().try_for_each(|i| s.restore(i))).map_err(err)?)
        }
        "purge" => give(store.purge(&ids()?)),
        "empty_trash" => give(store.empty_trash()),
        "favorite" => {
            let (ids, on): (_, bool) = (ids()?, arg(args, "on")?);
            let step = about(store, if on { "Add to Favorites:" } else { "Remove from Favorites:" }, &ids);
            give(store.step(&step, |s| s.edit(&ids, |c| c.favorite = on)).map_err(err)?)
        }
        "kind" => {
            let (ids, org): (_, bool) = (ids()?, arg(args, "org")?);
            let step = about(store, "Change Type of", &ids);
            give(store.step(&step, |s| s.edit(&ids, |c| c.kind = if org { "org".into() } else { String::new() })).map_err(err)?)
        }
        "touch" => {
            let (ids, days): (_, u32) = (ids()?, arg(args, "days")?);
            let step = about(store, "Change Reminder of", &ids);
            give(store.step(&step, |s| s.edit(&ids, |c| c.every_days = days)).map_err(err)?)
        }
        "log_add" => {
            let (ids, entry): (_, LogEntry) = (ids()?, arg(args, "entry")?);
            if day_from_iso(&entry.date).is_none() {
                return Err("Choose a day first.".into());
            }
            let step = about(store, "Log Contact with", &ids);
            give(store.step(&step, |s| {
                s.edit(&ids, |c| {
                    c.log.push(entry.clone());
                    c.log.sort_by(|a, b| b.date.cmp(&a.date));
                })
            }).map_err(err)?)
        }
        "log_remove" => {
            let (ids, entry): (_, LogEntry) = (ids()?, arg(args, "entry")?);
            let step = about(store, "Remove Log Entry of", &ids);
            give(store.step(&step, |s| {
                s.edit(&ids, |c| {
                    if let Some(i) = c.log.iter().position(|l| *l == entry) {
                        c.log.remove(i);
                    }
                })
            }).map_err(err)?)
        }
        "undo" => give(store.undo().map_err(err)?.map(|(name, ids)| json!({"name": name, "ids": ids}))),
        "redo" => give(store.redo().map_err(err)?.map(|(name, ids)| json!({"name": name, "ids": ids}))),

        // ───── labels and smart lists ─────
        "label" => {
            let (ids, label, on): (_, String, bool) = (ids()?, arg(args, "label")?, arg(args, "on")?);
            let label = label.trim().to_string();
            if label.is_empty() {
                return Err("A label needs a name.".into());
            }
            let step = about(store, &format!("{} Label “{label}”:", if on { "Add" } else { "Remove" }), &ids);
            give(store.step(&step, |s| {
                s.edit(&ids, |c| {
                    c.categories.retain(|l| *l != label);
                    if on {
                        c.categories.push(label.clone());
                    }
                })
            }).map_err(err)?)
        }
        "label_new" => {
            let label: String = arg(args, "label")?;
            let label = label.trim().to_string();
            if label.is_empty() {
                return Err("A label needs a name.".into());
            }
            if labels(store, settings).iter().any(|l| fold(&l.name) == fold(&label)) {
                return Err(format!("There is a label “{label}” already."));
            }
            give(keep(settings, |s| s.labels.push(label))?)
        }
        // an empty new name deletes the label; the contacts stay
        "label_rename" => {
            let (from, to): (String, String) = (arg(args, "from")?, arg(args, "to")?);
            let to = to.trim().to_string();
            let step = if to.is_empty() { format!("Delete Label “{from}”") } else { format!("Rename Label “{from}”") };
            store.step(&step, |s| s.rename_label(&from, &to)).map_err(err)?;
            keep(settings, |s| {
                let known = !to.is_empty() && !s.labels.contains(&to);
                s.labels = std::mem::take(&mut s.labels).into_iter().filter_map(|l| if l != from { Some(l) } else if known { Some(to.clone()) } else { None }).collect();
                if known && !s.labels.contains(&to) {
                    s.labels.push(to.clone());
                }
            })?;
            give(())
        }
        "label_order" => {
            let order: Vec<String> = arg(args, "labels")?;
            give(keep(settings, |s| s.labels = order)?)
        }
        "smart_save" => {
            let mut l: SmartList = arg(args, "list")?;
            l.name = l.name.trim().to_string();
            l.query = l.query.trim().to_string();
            if l.name.is_empty() || crate::search::Search::parse(&l.query).is_empty() {
                return Err("A smart list needs a name and something to look for.".into());
            }
            if l.id.is_empty() {
                l.id = new_id();
            }
            keep(settings, |s| match s.smart.iter_mut().find(|x| x.id == l.id) {
                Some(x) => *x = l.clone(),
                None => s.smart.push(l.clone()),
            })?;
            give(l)
        }
        "smart_delete" => {
            let id = id()?;
            give(keep(settings, |s| s.smart.retain(|l| l.id != id))?)
        }
        "smart_order" => {
            let order: Vec<String> = arg(args, "ids")?;
            give(keep(settings, |s| s.smart.sort_by_key(|l| order.iter().position(|o| *o == l.id).unwrap_or(usize::MAX)))?)
        }

        // ───── earlier versions ─────
        "versions" => give(store.versions(&id()?)),
        "version" => give(store.version(&id()?, arg(args, "at")?)),
        "version_restore" => {
            let (id, at) = (id()?, arg(args, "at")?);
            let step = about(store, "Bring Back an Earlier Version of", &[id.clone()]);
            give(store.step(&step, |s| s.restore_version(&id, at)).map_err(err)?)
        }

        // ───── cleaning up ─────
        "duplicates" => give(store.duplicates()),
        "same" => {
            let ids = ids()?;
            give(json!({ "contacts": ids.iter().filter_map(|i| store.get(i)).collect::<Vec<_>>(), "merged": store.merged(&ids).map_err(err)? }))
        }
        "dismiss" => give(store.dismiss(&ids()?).map_err(err)?),
        "merge" => {
            let ids = ids()?;
            store.backup(settings.keep_backups).map_err(err)?;
            let step = about(store, "Merge", &ids);
            let c = store.step(&step, |s| s.merge(&ids)).map_err(err)?;
            if ids.contains(&settings.me) {
                keep(settings, |s| s.me = c.id.clone())?;
            }
            give(c)
        }
        "codes" => {
            let code: String = arg(args, "code")?;
            let mut out = vec![];
            for row in store.list(&Query { group: "nocode".into(), ..Default::default() }) {
                let c = store.get(&row.id).unwrap();
                for p in c.phones.iter().filter(|p| lacks_country_code(&p.value)) {
                    out.push(json!({"id": c.id, "display": row.display, "from": p.value, "to": with_country_code(&p.value, &code)}));
                }
            }
            give(out)
        }
        "codes_add" => {
            let (code, picks): (String, Vec<(String, String)>) = (arg(args, "code")?, arg(args, "picks")?);
            if code.is_empty() || code.len() > 4 || !code.chars().all(|c| c.is_ascii_digit()) {
                return Err("A country code has one to four digits, such as 49.".into());
            }
            let ids: Vec<String> = picks.iter().map(|(id, _)| id.clone()).collect::<BTreeSet<_>>().into_iter().collect();
            store.backup(settings.keep_backups).map_err(err)?;
            store.step("Add Country Code", |s| {
                s.edit(&ids, |c| {
                    let id = c.id.clone();
                    for p in c.phones.iter_mut().filter(|p| lacks_country_code(&p.value) && picks.iter().any(|(i, n)| *i == id && *n == p.value)) {
                        p.value = with_country_code(&p.value, &code);
                    }
                })
            }).map_err(err)?;
            give(keep(settings, |s| s.country_code = code)?)
        }

        // ───── in and out ─────
        "quick" => give(quick::parse(&arg::<String>(args, "text")?)),
        "import_look" => {
            let found = read_contacts(&read_file(&arg::<String>(args, "path")?)?);
            give(found.iter().enumerate().filter(|(_, c)| !c.is_blank()).map(|(i, c)| {
                let (state, twin) = known(store, c);
                json!({"index": i, "state": state, "twin": twin, "row": summarize(c, false)})
            }).collect::<Vec<_>>())
        }
        "import" => {
            let found = read_contacts(&read_file(&arg::<String>(args, "path")?)?);
            let picks: Vec<usize> = arg(args, "picks")?;
            let label: Option<String> = arg(args, "label")?;
            store.backup(settings.keep_backups).map_err(err)?; // a restore point before a big import
            let mut ids = vec![];
            store.step(&format!("Import {} Contacts", picks.len()), |s| {
                for (_, mut c) in found.into_iter().enumerate().filter(|(i, c)| picks.contains(i) && !c.is_blank()) {
                    let (state, twin) = known(s, &c);
                    if !twin.is_empty() && twin != c.id {
                        // the same person is here already: add what is new, lose nothing, and never make a second one
                        let mut both = s.get(&twin).cloned().unwrap_or_default();
                        let sample = both.sample;
                        merge_into(&mut both, &c);
                        both.sample = if state == "same" { sample } else { both.sample };
                        c = both;
                    }
                    if let Some(l) = label.iter().map(|l| l.trim()).find(|l| !l.is_empty() && !c.categories.iter().any(|x| x == l)) {
                        c.categories.push(l.into());
                    }
                    ids.push(c.id.clone());
                    s.put_unchanged(c)?;
                }
                Ok(())
            }).map_err(err)?;
            give(ids)
        }
        "export" => {
            let (path, format): (String, String) = (arg(args, "path")?, arg(args, "format")?);
            let ids: Option<Vec<String>> = arg(args, "ids")?;
            let some: Vec<&Contact> = match &ids {
                Some(ids) => ids.iter().filter_map(|i| store.get(i)).collect(),
                None => store.all().collect(),
            };
            let text = match format.as_str() {
                "csv" => csv::write(some.iter().copied()),
                "ics" => csv::calendar(some.iter().copied()),
                _ => vcard::write_all(some.iter().copied()),
            };
            std::fs::write(&path, text).map_err(|e| format!("Could not write {path}: {e}"))?;
            give(some.len())
        }
        "vcard" => {
            let id = id()?;
            let c = store.get(&id).ok_or("That contact no longer exists.")?;
            give(vcard::write_short(c))
        }
        "backups" => give(store.backups()),
        "backup_now" => {
            store.backup(settings.keep_backups).map_err(err)?;
            give(store.backups())
        }
        "backup_restore" => {
            let at = arg(args, "at")?;
            store.backup(settings.keep_backups.max(2)).map_err(err)?; // the way back
            give(store.step("Restore Backup", |s| s.restore_backup(at)).map_err(err)?)
        }
        "samples_add" => {
            let all = samples::contacts();
            let n = all.len();
            store.step("Add Test Contacts", |s| all.into_iter().try_for_each(|c| s.put_unchanged(c))).map_err(err)?;
            if settings.smart.is_empty() {
                let lists = samples::smart_lists();
                keep(settings, |s| s.smart = lists)?;
            }
            give(n)
        }
        "samples_remove" => {
            let ids: Vec<String> = store.all().filter(|c| c.sample).map(|c| c.id.clone()).collect();
            ids.iter().try_for_each(|i| store.delete(i)).map_err(err)?;
            // they were never real: they do not fill the trash either
            let gone: Vec<String> = store.trash().into_iter().filter(|c| c.sample).map(|c| c.id).collect();
            store.purge(&gone);
            store.forget_steps();
            let made: Vec<String> = samples::smart_lists().into_iter().map(|l| l.id).collect();
            keep(settings, |s| s.smart.retain(|l| !made.contains(&l.id)))?;
            give(ids.len())
        }

        // ───── settings ─────
        "catalog" => give(json!({"fields": FIELDS, "templates": settings.templates()})),
        "settings" => give(&*settings),
        "settings_patch" => {
            let s = settings.patch(args.get("patch").unwrap_or(&Value::Null))?;
            s.save().map_err(err)?;
            *settings = s;
            give(&*settings)
        }
        "settings_reset" => {
            // the address book belongs to you, not to the settings: lists, labels and the account stay
            let old = settings.clone();
            let s = Settings { labels: old.labels, smart: old.smart, me: old.me, custom_templates: old.custom_templates, google: old.google, file: old.file, ..Settings::default() };
            s.save().map_err(err)?;
            *settings = s;
            give(&*settings)
        }
        "settings_export" => {
            let path: String = arg(args, "path")?;
            let mut v = serde_json::to_value(&*settings).map_err(err)?;
            // the account and its secret do not leave this computer
            v.as_object_mut().unwrap().remove("google");
            give(std::fs::write(&path, serde_json::to_string_pretty(&v).unwrap_or_default()).map_err(|e| format!("Could not write {path}: {e}"))?)
        }
        "settings_import" => {
            let mut v: Value = serde_json::from_str(&read_file(&arg::<String>(args, "path")?)?).map_err(|_| "That is not a file with settings of Folio.".to_string())?;
            v.as_object_mut().filter(|o| o.contains_key("look") || o.contains_key("sort_by")).ok_or("That is not a file with settings of Folio.")?.remove("google");
            let s = settings.patch(&v)?;
            s.save().map_err(err)?;
            *settings = s;
            give(&*settings)
        }
        _ => Err(format!("Folio does not know “{name}”.")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct App {
        store: Store,
        settings: Settings,
        dir: tempfile::TempDir,
    }

    impl App {
        fn new() -> App {
            let dir = tempfile::tempdir().unwrap();
            App { store: Store::open(dir.path().join("data")).unwrap(), settings: Settings::load_from(dir.path().join("settings.json")), dir }
        }
        fn go(&mut self, name: &str, args: Value) -> Value {
            run(&mut self.store, &mut self.settings, name, &args).unwrap_or_else(|e| panic!("{name}: {e}"))
        }
        fn fails(&mut self, name: &str, args: Value) -> String {
            run(&mut self.store, &mut self.settings, name, &args).expect_err(name)
        }
        fn rows(&mut self, group: &str) -> usize {
            self.go("list", json!({"query": {"group": group}})).as_array().unwrap().len()
        }
    }

    #[test]
    fn a_table_written_here_has_nothing_new() {
        for (o, c) in samples::contacts().iter().zip(csv::parse(&csv::write(samples::contacts().iter()))) {
            let mut both = o.clone();
            merge_into(&mut both, &c);
            both.sample = o.sample;
            assert_eq!(&both, o, "{}", o.id);
        }
    }

    #[test]
    fn test_contacts_come_and_go_without_a_trace() {
        let mut a = App::new();
        a.go("save", json!({"contact": {"name": {"given": "Real", "family": "Person"}}}));
        assert_eq!(a.go("samples_add", json!({})), 48);
        // a second time changes nothing
        a.go("samples_add", json!({}));
        let o = a.go("overview", json!({"utc_offset": 0}));
        assert_eq!((o["total"].as_u64(), o["samples"].as_u64(), o["duplicates"].as_u64()), (Some(49), Some(48), Some(3)));
        assert_eq!(o["smart"].as_array().unwrap().len(), 4);
        assert!(o["due"].as_u64().unwrap() >= 1 && o["upcoming"].as_u64().unwrap() >= 4, "{o}");
        a.go("delete", json!({"ids": ["demo-omar"]}));
        a.go("samples_remove", json!({}));
        let o = a.go("overview", json!({}));
        assert_eq!((o["total"].as_u64(), o["samples"].as_u64(), o["trash"].as_u64(), o["smart"].as_array().unwrap().len()), (Some(1), Some(0), Some(0), 0));
        assert!(o["undo"].is_null());
    }

    #[test]
    fn a_page_knows_who_belongs_to_it() {
        let mut a = App::new();
        a.go("samples_add", json!({}));
        let p = a.go("get", json!({"id": "demo-amelia"}));
        assert_eq!(p["related"], json!(["demo-jonas", "demo-lily", "demo-priya"]));
        assert!(p["named_by"].as_array().unwrap().iter().any(|n| n["id"] == "demo-priya" && n["label"] == "manager"), "{}", p["named_by"]);
        assert!(p["colleagues"].as_array().unwrap().len() >= 5);
        assert_eq!((p["due"].as_i64(), p["last_contact"].as_i64(), p["deleted"].as_bool()), (Some(5), Some(9), Some(false)));
        assert!(a.fails("get", json!({"id": "nobody"})).contains("no longer"));
        assert!(a.go("photo", json!({"id": "demo-amelia"})).as_str().unwrap().starts_with("data:image/jpeg"));
        let s = a.go("suggest", json!({}));
        assert!(s["company"].as_array().unwrap().contains(&json!("Northwind Labs")) && s["name"].as_array().unwrap().len() > 30);
    }

    #[test]
    fn changes_can_be_taken_back_by_name() {
        let mut a = App::new();
        a.go("samples_add", json!({}));
        a.go("favorite", json!({"ids": ["demo-omar", "demo-leo"], "on": true}));
        assert_eq!(a.go("overview", json!({}))["undo"], "Add to Favorites: 2 Contacts");
        a.go("undo", json!({}));
        assert_eq!(a.go("get", json!({"id": "demo-omar"}))["contact"]["favorite"], false);
        a.go("redo", json!({}));
        assert_eq!(a.go("get", json!({"id": "demo-omar"}))["contact"]["favorite"], true);
        let day = iso_from_day(today());
        a.go("log_add", json!({"ids": ["demo-greta"], "entry": {"date": day, "kind": "call", "text": "Hello"}}));
        assert_eq!(a.go("get", json!({"id": "demo-greta"}))["due"], 7);
        a.go("log_remove", json!({"ids": ["demo-greta"], "entry": {"date": day, "kind": "call", "text": "Hello"}}));
        assert_eq!(a.go("get", json!({"id": "demo-greta"}))["due"], -4);
        assert!(a.fails("log_add", json!({"ids": ["demo-greta"], "entry": {"date": "soon"}})).contains("day"));
    }

    #[test]
    fn labels_keep_their_order_and_their_contacts() {
        let mut a = App::new();
        a.go("samples_add", json!({}));
        a.go("label_new", json!({"label": " Choir "}));
        assert!(a.fails("label_new", json!({"label": "choir"})).contains("already"));
        a.go("label_order", json!({"labels": ["Work", "Choir"]}));
        a.go("label", json!({"ids": ["demo-jonas"], "label": "Choir", "on": true}));
        a.go("label_rename", json!({"from": "Choir", "to": "Singers"}));
        let l = a.go("overview", json!({}))["labels"].clone();
        assert_eq!((&l[0]["name"], &l[1]["name"], &l[1]["count"]), (&json!("Work"), &json!("Singers"), &json!(1)));
        a.go("label_rename", json!({"from": "Singers", "to": ""}));
        assert!(!a.go("overview", json!({}))["labels"].to_string().contains("Singers"));
        assert_eq!(a.go("get", json!({"id": "demo-jonas"}))["contact"]["categories"], json!(["Friends"]));
        // smart lists
        let made = a.go("smart_save", json!({"list": {"name": "Chess", "query": "interest:chess"}}));
        assert!(a.fails("smart_save", json!({"list": {"name": "Empty", "query": " "}})).contains("needs"));
        a.go("smart_order", json!({"ids": [made["id"]]}));
        assert_eq!(a.go("overview", json!({}))["smart"][0]["name"], "Chess");
        assert_eq!(a.rows("search:interest:chess"), 3);
    }

    #[test]
    fn cleaning_up() {
        let mut a = App::new();
        a.go("samples_add", json!({}));
        let pairs = a.go("duplicates", json!({}));
        let reason = |r: &str| pairs.as_array().unwrap().iter().find(|p| p["reason"] == r).unwrap()["ids"].clone();
        let ids = reason("same name");
        let look = a.go("same", json!({"ids": ids}));
        assert_eq!(look["contacts"].as_array().unwrap().len(), 2);
        a.go("merge", json!({"ids": ids}));
        a.go("dismiss", json!({"ids": ["demo-greta", "demo-henrik"]}));
        assert_eq!(a.go("duplicates", json!({})).as_array().unwrap().len(), 1);
        let codes = a.go("codes", json!({"code": "49"}));
        let katya = codes.as_array().unwrap().iter().find(|c| c["id"] == "demo-katya").unwrap().clone();
        assert_eq!(katya["to"], "+49 171 3920028");
        let before = a.rows("nocode");
        a.go("codes_add", json!({"code": "49", "picks": [[katya["id"], katya["from"]]]}));
        assert_eq!(a.rows("nocode"), before - 1);
        assert_eq!(a.settings.country_code, "49");
        assert!(a.fails("codes_add", json!({"code": "x", "picks": []})).contains("digits"));
    }

    #[test]
    fn files_go_out_and_come_back() {
        let mut a = App::new();
        a.go("samples_add", json!({}));
        let path = |n: &str| a.dir.path().join(n).to_string_lossy().to_string();
        let (vcf, csv, ics) = (path("all.vcf"), path("all.csv"), path("dates.ics"));
        for (f, p) in [("vcf", &vcf), ("csv", &csv), ("ics", &ics)] {
            assert_eq!(a.go("export", json!({"path": p, "format": f, "ids": null})), 48);
        }
        assert!(read_file(&ics).unwrap().contains("BEGIN:VEVENT"));
        // here already: nothing to do
        let look = a.go("import_look", json!({"path": vcf}));
        assert!(look.as_array().unwrap().iter().all(|r| r["state"] == "same"));
        // into an empty address book, with a label
        let mut b = App::new();
        for file in [&vcf, &csv] {
            let look = b.go("import_look", json!({"path": file}));
            assert_eq!(look.as_array().unwrap().len(), 48);
            let picks: Vec<Value> = look.as_array().unwrap().iter().map(|r| r["index"].clone()).collect();
            b.go("import", json!({"path": file, "picks": picks, "label": "From a File"}));
            assert!(b.store.len() >= 46 && b.store.len() <= 48, "{} after {file}", b.store.len());
        }
        assert!(b.store.all().all(|c| c.categories.iter().any(|l| l == "From a File")));
        assert!(b.fails("import_look", json!({"path": "/nowhere/x.vcf"})).contains("Could not read"));
        // what goes into a QR code says nothing private
        let card = a.go("vcard", json!({"id": "demo-amelia"}));
        let card = card.as_str().unwrap();
        assert!(card.contains("Hart") && !card.contains("Lisbon") && !card.contains("Peanuts") && !card.contains("PHOTO") && !card.contains("FOLIO-LOG"), "{card}");
        assert!(card.len() <= 420 && card.contains("TEL;TYPE=CELL:") && card.contains("EMAIL"), "{}: {card}", card.len());
        let back = &crate::vcard::parse(card)[0];
        assert_eq!((back.name.given.as_str(), back.name.family.as_str()), ("Amelia", "Hart"));
    }

    #[test]
    fn versions_backups_and_settings() {
        let mut a = App::new();
        let mut c = a.go("save", json!({"contact": {"name": {"given": "Ann"}}}));
        let id = c["id"].clone();
        c["name"]["given"] = json!("Anna");
        a.go("save", json!({"contact": c}));
        let v = a.go("versions", json!({"id": id}));
        assert_eq!(v.as_array().unwrap().len(), 1, "{v}");
        assert_eq!(a.go("version", json!({"id": id, "at": v[0]["at"]}))["name"]["given"], "Ann");
        a.go("version_restore", json!({"id": id, "at": v[0]["at"]}));
        assert_eq!(a.go("get", json!({"id": id}))["contact"]["name"]["given"], "Ann");
        let b = a.go("backup_now", json!({}));
        a.go("delete", json!({"ids": [id]}));
        a.go("purge", json!({"ids": [id]}));
        assert_eq!(a.store.len(), 0);
        a.go("backup_restore", json!({"at": b[0]["at"]}));
        assert_eq!(a.store.len(), 1);

        a.go("settings_patch", json!({"patch": {"look": "glass", "google": {"client_secret": "hush"}}}));
        let path = a.dir.path().join("out.json").to_string_lossy().to_string();
        a.go("settings_export", json!({"path": path}));
        assert!(!read_file(&path).unwrap().contains("hush"));
        a.go("settings_reset", json!({}));
        assert_eq!((a.settings.look.as_str(), a.settings.google.client_secret.as_str()), ("simple", "hush"));
        a.go("settings_import", json!({"path": path}));
        assert_eq!(Settings::load_from(a.dir.path().join("settings.json")).look, "glass");
        assert!(a.fails("settings_import", json!({"path": "/dev/null"})).contains("settings"));
        assert!(a.fails("fly", json!({})).contains("fly"));
    }
}
