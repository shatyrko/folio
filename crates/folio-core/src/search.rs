//! Search: what can be typed into the search box, and what a smart list is made of (a smart list is a saved search).
//!
//! Words are looked for everywhere, without accents and without upper case. `word word` means both, `a or b` means one of
//! them, `-word` means not. `"two words"` belong together. `#label` and `field:value` look in one place only.

use crate::fields::has_data;
use crate::model::{day_of, Contact};

pub fn fold(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars().flat_map(|c| c.to_lowercase()) {
        out.push(match c {
            'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' | 'ă' | 'ą' => 'a',
            'ç' | 'ć' | 'č' => 'c',
            'ď' | 'đ' => 'd',
            'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ė' | 'ę' | 'ě' => 'e',
            'ğ' => 'g',
            'ì' | 'í' | 'î' | 'ï' | 'ī' | 'ı' => 'i',
            'ł' => 'l',
            'ñ' | 'ń' | 'ň' => 'n',
            'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'ō' | 'ő' => 'o',
            'ř' => 'r',
            'ś' | 'š' | 'ş' => 's',
            'ť' | 'ţ' => 't',
            'ù' | 'ú' | 'û' | 'ü' | 'ū' | 'ů' | 'ű' => 'u',
            'ý' | 'ÿ' => 'y',
            'ź' | 'ż' | 'ž' => 'z',
            'ё' => 'е',
            'ґ' => 'г',
            c => c,
        });
    }
    out
}

/// Digits only: "+1 (555) 010-0" matches "5550100".
pub fn digits(s: &str) -> String {
    s.chars().filter(|c| c.is_ascii_digit()).collect()
}


/// A field name people may type, and the place it stands for.
const FIELD_NAMES: &[(&str, &str)] = &[
    ("name", "name"), ("company", "company"), ("at", "company"), ("org", "company"), ("title", "title"), ("job", "title"), ("department", "department"),
    ("label", "label"), ("tag", "label"), ("city", "city"), ("country", "country"), ("address", "address"), ("phone", "phone"), ("email", "email"), ("mail", "email"),
    ("web", "web"), ("site", "web"), ("note", "note"), ("notes", "note"), ("log", "log"), ("person", "relation"), ("related", "relation"), ("interest", "interest"), ("language", "language"),
];

/// What `has:` and `no:` understand, as keys of the field catalog.
const PARTS: &[(&str, &str)] = &[
    ("phone", "phones"), ("email", "emails"), ("mail", "emails"), ("address", "addresses"), ("birthday", "birthday"), ("anniversary", "anniversary"), ("note", "notes"), ("notes", "notes"),
    ("label", "categories"), ("company", "org.company"), ("title", "org.title"), ("website", "urls"), ("web", "urls"), ("messenger", "ims"), ("social", "social"), ("relation", "relations"),
    ("nickname", "nicknames"), ("key", "keys"), ("language", "languages"), ("interest", "interests"),
];

const MONTHS: [&str; 12] = ["january", "february", "march", "april", "may", "june", "july", "august", "september", "october", "november", "december"];

#[derive(Clone, Debug, PartialEq)]
enum Test {
    /// Anywhere (and digits in phone numbers).
    Text(String),
    Field(&'static str, String),
    Has(String),
    Is(String),
    /// Month 1 to 12.
    BornIn(u8),
    BirthdayWithin(i64),
    AddedWithin(i64),
    ChangedWithin(i64),
    /// No contact for so many days (or never).
    QuietFor(i64),
}

#[derive(Clone, Debug, PartialEq)]
struct Term {
    not: bool,
    test: Test,
}

/// A parsed search: one of these groups has to fit, and in a group everything.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Search(Vec<Vec<Term>>);

/// Splits at spaces, but not inside of quotes. The quotes stay, so that `"or"` is a word.
fn tokens(text: &str) -> Vec<String> {
    let (mut out, mut cur, mut quoted) = (vec![], String::new(), false);
    for c in text.chars() {
        let c = if matches!(c, '“' | '”' | '„') { '"' } else { c };
        if c == '"' {
            quoted = !quoted;
        }
        if c.is_whitespace() && !quoted {
            if !cur.is_empty() {
                out.push(std::mem::take(&mut cur));
            }
        } else {
            cur.push(c);
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

fn days(v: &str) -> Option<i64> {
    let v = v.trim();
    let (num, unit) = v.split_at(v.find(|c: char| !c.is_ascii_digit()).unwrap_or(v.len()));
    let n: i64 = num.parse().ok()?;
    Some(n.checked_mul(match unit {
        "" | "d" => 1,
        "w" => 7,
        "m" => 30,
        "y" => 365,
        _ => return None,
    })?)
}

fn term(tok: &str) -> Option<Term> {
    let (not, t) = match tok.strip_prefix('-') {
        Some(r) if !r.is_empty() && !r.starts_with(|c: char| c.is_ascii_digit()) => (true, r),
        _ => (false, tok),
    };
    let clean = |s: &str| fold(s.trim_matches('"').trim());
    let some = |test| Some(Term { not, test });
    if let Some(l) = t.strip_prefix('#') {
        let l = clean(l);
        return if l.is_empty() { None } else { some(Test::Field("label", l)) };
    }
    if let Some((k, v)) = t.split_once(':').filter(|(k, _)| !k.contains('"')) {
        let (k, v) = (fold(k), clean(v));
        if v.is_empty() && (k == "has" || k == "no" || k == "is" || FIELD_NAMES.iter().any(|(n, _)| *n == k)) {
            return None; // still being typed
        }
        let special = match k.as_str() {
            "has" | "no" | "without" => {
                let key = PARTS.iter().find(|(n, _)| *n == v || v.strip_suffix('s') == Some(n)).map(|(_, key)| key.to_string());
                let key = key.or_else(|| ["photo", "log", "reminder"].iter().find(|n| **n == v).map(|n| n.to_string()));
                return match key {
                    Some(key) => Some(Term { not: not != (k != "has"), test: Test::Has(key) }),
                    None => some(Test::Text(clean(t))),
                };
            }
            "is" => Some(Test::Is(v.clone())),
            "birthday" | "born" => MONTHS
                .iter()
                .position(|m| v.len() >= 3 && m.starts_with(&v))
                .map(|i| Test::BornIn(i as u8 + 1))
                .or_else(|| if v == "today" { Some(Test::BirthdayWithin(0)) } else { days(&v).map(Test::BirthdayWithin) }),
            "added" | "new" => days(&v).map(Test::AddedWithin),
            "changed" => days(&v).map(Test::ChangedWithin),
            "quiet" => days(&v).map(Test::QuietFor),
            _ => FIELD_NAMES.iter().find(|(n, _)| *n == k).map(|(_, f)| Test::Field(f, v.clone())),
        };
        if let Some(test) = special {
            return some(test);
        }
    }
    let w = clean(t);
    if w.is_empty() { None } else { some(Test::Text(w)) }
}

impl Search {
    pub fn parse(text: &str) -> Search {
        let mut groups = vec![vec![]];
        for t in tokens(text) {
            if t.eq_ignore_ascii_case("or") {
                groups.push(vec![]);
            } else if let Some(t) = term(&t) {
                groups.last_mut().unwrap().push(t);
            }
        }
        groups.retain(|g| !g.is_empty());
        Search(groups)
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn matches(&self, c: &Contact, today: i64) -> bool {
        if self.0.is_empty() {
            return true;
        }
        let hay = haystack(c);
        self.0.iter().any(|g| g.iter().all(|t| t.test.fits(c, &hay, today) != t.not))
    }
}

/// Everything of a contact that words are looked for in.
fn haystack(c: &Contact) -> String {
    let mut s = String::new();
    let mut add = |x: &str| {
        if !x.is_empty() {
            s.push_str(x);
            s.push('\n');
        }
    };
    let n = &c.name;
    // "first last" together, so that a quoted full name is found
    add(&[n.given.as_str(), n.family.as_str()].join(" "));
    for x in [&n.prefix, &n.middle, &n.suffix, &n.maiden, &n.phonetic_given, &n.phonetic_family] {
        add(x);
    }
    c.nicknames.iter().for_each(|x| add(x));
    for o in &c.orgs {
        add(&o.company);
        add(&o.department);
        add(&o.title);
    }
    for l in c.emails.iter().chain(&c.urls).chain(&c.ims).chain(&c.social).chain(&c.relations).chain(&c.custom) {
        add(&l.value);
    }
    for a in &c.addresses {
        for x in [&a.street, &a.extended, &a.city, &a.region, &a.postcode, &a.country] {
            add(x);
        }
    }
    c.categories.iter().for_each(|x| add(x));
    c.interests.iter().for_each(|x| add(x));
    add(&c.notes);
    c.log.iter().for_each(|x| add(&x.text));
    fold(&s)
}

impl Test {
    fn fits(&self, c: &Contact, hay: &str, today: i64) -> bool {
        fn any<'a>(mut items: impl Iterator<Item = &'a String>, v: &str) -> bool {
            items.any(|x| fold(x).contains(v))
        }
        let number = |v: &str| {
            let d = digits(v);
            d.len() >= 3 && v.chars().all(|c| c.is_ascii_digit() || "+()-./ ".contains(c)) && c.phones.iter().any(|p| digits(&p.value).contains(&d))
        };
        match self {
            Test::Text(v) => hay.contains(v.as_str()) || number(v),
            Test::Field(f, v) => match *f {
                "name" => fold(&format!("{} {} {}", c.display_name(false), c.nicknames.join(" "), c.name.maiden)).contains(v),
                "company" => any(c.orgs.iter().map(|o| &o.company), v),
                "title" => any(c.orgs.iter().map(|o| &o.title), v),
                "department" => any(c.orgs.iter().map(|o| &o.department), v),
                // a label is a name of its own: #work does not find "Workshop"
                "label" => c.categories.iter().any(|x| fold(x) == *v),
                "city" => any(c.addresses.iter().map(|a| &a.city), v),
                "country" => any(c.addresses.iter().map(|a| &a.country), v),
                "address" => c.addresses.iter().any(|a| fold(&[a.street.as_str(), &a.extended, &a.postcode, &a.city, &a.region, &a.country].join(" ")).contains(v)),
                "phone" => number(v),
                "email" => any(c.emails.iter().map(|e| &e.value), v),
                "web" => any(c.urls.iter().chain(&c.social).map(|e| &e.value), v),
                "note" => fold(&c.notes).contains(v),
                "log" => any(c.log.iter().map(|l| &l.text), v),
                "relation" => any(c.relations.iter().map(|r| &r.value), v),
                "interest" => any(c.interests.iter(), v),
                "language" => any(c.languages.iter(), v),
                _ => false,
            },
            Test::Has(key) => match key.as_str() {
                "photo" => c.photo.is_some(),
                "log" => !c.log.is_empty(),
                "reminder" => c.every_days > 0,
                k => has_data(k, c),
            },
            Test::Is(v) => match v.as_str() {
                "favorite" | "star" => c.favorite,
                "company" | "place" => c.is_org(),
                "person" => !c.is_org(),
                "test" => c.sample,
                "due" => c.touch_in(today).map(|d| d <= 0).unwrap_or(false),
                _ => false,
            },
            Test::BornIn(m) => c.birthday().map(|b| b.month == *m).unwrap_or(false),
            Test::BirthdayWithin(n) => c.next_birthday(today).map(|(d, _)| d <= *n).unwrap_or(false),
            Test::AddedWithin(n) => today - day_of(c.created) <= *n,
            Test::ChangedWithin(n) => today - day_of(c.updated) <= *n,
            Test::QuietFor(n) => c.last_contact().map(|d| today - d >= *n).unwrap_or(true),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::*;

    #[test]
    fn folds() {
        assert_eq!(fold("José Ünal Łódź Ёж"), "jose unal lodz еж");
        assert_eq!(digits("+1 (555) 010-0"), "15550100");
    }

    fn jane() -> Contact {
        let mut c = Contact::new();
        c.name = Name { given: "Jané".into(), family: "Doe".into(), ..Default::default() };
        c.orgs = vec![Org { company: "Northwind Labs".into(), title: "Engineer".into(), ..Default::default() }];
        c.phones = vec![Labeled::new("mobile", "+1 (555) 010-0200")];
        c.addresses = vec![Address { city: "São Paulo".into(), country: "Brazil".into(), ..Default::default() }];
        c.categories = vec!["Work".into(), "Book Club".into()];
        c.dates = vec![LabeledDate { label: "birthday".into(), year: Some(1990), month: 3, day: 9 }];
        c.log = vec![LogEntry { date: iso_from_day(today() - 40), kind: "call".into(), text: "About the kayak".into() }];
        c.favorite = true;
        c
    }

    #[test]
    fn finds_what_the_help_promises() {
        let c = jane();
        let hit = |q: &str| Search::parse(q).matches(&c, today());
        for q in [
            "", "jane", "JANE doe", "\"jane doe\"", "555 010", "0200", "phone:5550100", "#work", "#\"book club\"", "label:\"Book Club\"", "company:northwind", "at:\"northwind labs\"", "title:engineer",
            "city:\"sao paulo\"", "country:brazil", "has:phone", "has:birthday", "no:email", "-has:email", "is:favorite", "is:person", "birthday:march", "birthday:mar", "added:7", "changed:1w", "quiet:30", "quiet:1m",
            "nobody or jane", "-nobody", "#work -#family", "kayak", "log:kayak", "has:log", "city:berlin or city:paulo", "company:",
        ] {
            assert!(hit(q), "should find: {q}");
        }
        for q in ["nobody", "jane nobody", "-jane", "#wor", "#book", "company:south", "no:phone", "has:email", "is:company", "birthday:april", "quiet:60", "has:photo", "\"doe jane\"", "nobody or noone", "is:due"] {
            assert!(!hit(q), "should not find: {q}");
        }
    }
}
