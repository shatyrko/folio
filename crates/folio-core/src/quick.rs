//! Makes a contact out of any text: a line typed in a hurry ("Jane Doe, Northwind, +1 555 0100, jane@x.org") or the
//! signature of an e-mail. Nothing is lost: what is not understood goes into the notes.

use crate::model::*;
use crate::search::{digits, fold};

const PREFIXES: &[&str] = &["dr", "prof", "mr", "mrs", "ms", "mx", "sir", "ing"];
const SUFFIXES: &[&str] = &["phd", "md", "jr", "sr", "ii", "iii", "mba", "esq"];
const COMPANY_WORDS: &[&str] = &["inc", "gmbh", "ltd", "llc", "ag", "co", "corp", "labs", "studio", "bank", "university", "group", "company", "kg", "sa", "bv", "oy", "ab", "srl", "clinic", "school", "hotel", "café", "cafe", "restaurant", "agency"];
const TITLE_WORDS: &[&str] = &["engineer", "manager", "director", "designer", "developer", "head", "lead", "chief", "ceo", "cto", "cfo", "coo", "founder", "consultant", "architect", "analyst", "assistant", "officer", "president", "partner", "teacher", "professor", "doctor", "nurse", "lawyer", "attorney", "accountant", "editor", "writer", "photographer", "sales", "researcher", "scientist", "specialist", "coordinator", "producer", "owner"];
const STREET_WORDS: &[&str] = &["street", "st", "road", "rd", "avenue", "ave", "lane", "ln", "drive", "blvd", "square", "way", "platz", "straße", "strasse", "str", "allee", "rue", "via", "calle"];

fn words(s: &str) -> Vec<String> {
    fold(s).split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(|w| w.to_string()).collect()
}
fn has_word(s: &str, list: &[&str]) -> bool {
    words(s).iter().any(|w| list.contains(&w.as_str()))
}

/// "Mobile: +49 …" → ("mobile", "+49 …")
fn split_label(s: &str) -> (String, &str) {
    let known = |w: &str| match w {
        "m" | "mobile" | "cell" | "mob" | "handy" => Some("mobile"),
        "t" | "tel" | "phone" | "p" | "o" | "office" | "w" | "work" | "d" | "direct" => Some("work"),
        "h" | "home" | "private" => Some("home"),
        "f" | "fax" => Some("work fax"),
        "e" | "email" | "mail" | "web" | "www" | "url" => Some(""),
        _ => None,
    };
    if let Some((l, v)) = s.split_once(':').filter(|(l, v)| l.len() <= 12 && !v.starts_with("//")) {
        if let Some(k) = known(fold(l.trim()).trim_end_matches('.')) {
            return (k.into(), v.trim());
        }
    }
    (String::new(), s)
}

fn is_phone(s: &str) -> bool {
    let d = digits(s).len();
    (6..=15).contains(&d) && s.chars().all(|c| c.is_ascii_digit() || " +-()./\u{a0}".contains(c))
}
fn is_url(s: &str) -> bool {
    let l = s.to_lowercase();
    !s.contains(char::is_whitespace) && !s.contains('@') && (l.starts_with("http://") || l.starts_with("https://") || l.starts_with("www.") || {
        let host = l.split('/').next().unwrap_or("");
        host.contains('.') && host.rsplit('.').next().map(|t| (2..=8).contains(&t.len()) && t.chars().all(|c| c.is_ascii_alphabetic())).unwrap_or(false) && !host.ends_with('.')
    })
}
fn is_mail(s: &str) -> bool {
    match s.split_once('@') {
        Some((a, b)) => !a.is_empty() && b.contains('.') && !b.contains('@') && !s.contains(char::is_whitespace),
        None => false,
    }
}

pub fn name_from(s: &str) -> Name {
    let mut n = Name::default();
    let (main, back) = match s.split_once(',') {
        // "Doe, Jane"; but "Jane Doe, PhD" is a suffix
        Some((a, b)) if !has_word(b, SUFFIXES) => (b.trim().to_string(), Some(a.trim().to_string())),
        Some((a, b)) => {
            n.suffix = b.trim().to_string();
            (a.trim().to_string(), None)
        }
        None => (s.trim().to_string(), None),
    };
    let mut w: Vec<&str> = main.split_whitespace().collect();
    let plain = |x: &str| fold(x).trim_end_matches('.').to_string();
    while w.len() > 1 && PREFIXES.contains(&plain(w[0]).as_str()) {
        n.prefix = [n.prefix.as_str(), w.remove(0)].join(" ").trim().to_string();
    }
    while w.len() > 2 && SUFFIXES.contains(&plain(w[w.len() - 1]).as_str()) {
        n.suffix = [w.pop().unwrap_or(""), n.suffix.as_str()].join(" ").trim().to_string();
    }
    if let Some(f) = back {
        n.family = f;
        n.given = w.join(" ");
        return n;
    }
    // small words belong to the last name: "Ludwig van Beethoven"
    let particle = |x: &&str| ["van", "von", "de", "da", "di", "der", "den", "la", "le", "al", "bin", "ter", "zu", "del"].contains(&x.to_lowercase().as_str());
    let from = w.iter().skip(1).position(|x| particle(&x)).map(|i| i + 1).unwrap_or(w.len().saturating_sub(1)).max(1);
    n.given = w.first().unwrap_or(&"").to_string();
    if w.len() > 1 {
        n.middle = w[1..from].join(" ");
        n.family = w[from..].join(" ");
    }
    n
}

pub fn parse(text: &str) -> Contact {
    let mut c = Contact { created: 0, updated: 0, id: String::new(), ..Default::default() };
    let mut rest: Vec<String> = vec![];
    let lines: Vec<&str> = text.lines().map(|l| l.trim()).filter(|l| !l.is_empty() && *l != "--").collect();
    let one_line = lines.len() == 1;
    for line in &lines {
        let mut pieces: Vec<&str> = line.split(['|', '•', '·', '\t', ';']).collect();
        // a comma separates in a line typed in a hurry; in a signature it may be part of an address or a name
        if one_line {
            pieces = pieces.into_iter().flat_map(|p| p.split(',')).collect();
        }
        for p in pieces.into_iter().map(|p| p.trim()).filter(|p| !p.is_empty()) {
            let (label, v) = split_label(p);
            let v = v.trim_matches(|ch| ch == '<' || ch == '>');
            if is_phone(v) {
                c.phones.push(Labeled::new(if label.is_empty() { "mobile" } else { &label }, v));
            } else if is_mail(v.trim_start_matches("mailto:")) {
                let v = v.trim_start_matches("mailto:");
                let free = ["gmail.", "icloud.", "outlook.", "hotmail.", "yahoo.", "proton", "gmx.", "web.de", "me.com"].iter().any(|d| v.contains(&format!("@{d}")));
                c.emails.push(Labeled::new(if free || lines.len() < 3 { "home" } else { "work" }, v));
            } else if is_url(v) {
                c.urls.push(Labeled::new("homepage", &if v.contains("://") { v.to_string() } else { format!("https://{v}") }));
            } else if let Some(h) = v.strip_prefix('@').filter(|h| !h.contains(' ')) {
                c.social.push(Labeled::new("", &format!("@{h}")));
            } else if let Some(l) = v.strip_prefix('#').filter(|l| !l.is_empty()) {
                c.categories.push(l.to_string());
            } else {
                // e-mails and numbers inside of words: "call me at +49 …"
                let mut left = vec![];
                for w in v.split_whitespace() {
                    let bare = w.trim_matches(|ch: char| "<>(),".contains(ch));
                    if is_mail(bare) { c.emails.push(Labeled::new("home", bare)) } else { left.push(w) }
                }
                let v = left.join(" ");
                if !v.is_empty() {
                    rest.push(v);
                }
            }
        }
    }
    let mut it = rest.into_iter().peekable();
    if let Some(first) = it.next_if(|f| !f.chars().any(|c| c.is_ascii_digit())) {
        if has_word(&first, COMPANY_WORDS) && !has_word(&first, PREFIXES) {
            c.kind = "org".into();
            c.orgs.push(Org { company: first, ..Default::default() });
        } else {
            c.name = name_from(&first);
        }
    }
    let mut notes = vec![];
    for r in it {
        let org = |c: &mut Contact| {
            if c.orgs.is_empty() {
                c.orgs.push(Org::default());
            }
        };
        let born = fold(&r);
        let at = r.split_once(" at ").or_else(|| r.split_once(" @ "));
        if let Some(d) = born.strip_prefix("born ").or_else(|| born.strip_prefix("birthday ")).or_else(|| born.strip_prefix("birthday:")).and_then(date_from) {
            c.dates.push(LabeledDate { label: "birthday".into(), ..d });
        } else if let Some((t, co)) = at.filter(|(t, _)| t.len() < 60) {
            org(&mut c);
            c.orgs[0].title = t.trim().into();
            c.orgs[0].company = co.trim().into();
        } else if r.chars().any(|x| x.is_ascii_digit()) && (has_word(&r, STREET_WORDS) || words(&r).iter().any(|w| w.ends_with("strasse") || w.ends_with("straße") || w.ends_with("str")) || r.matches(',').count() >= 1) && c.addresses.is_empty() {
            c.addresses.push(address_from(&r));
        } else if has_word(&r, TITLE_WORDS) && c.orgs.first().map(|o| o.title.is_empty()).unwrap_or(true) {
            org(&mut c);
            match r.split_once(',') {
                Some((t, co)) => {
                    c.orgs[0].title = t.trim().into();
                    if c.orgs[0].company.is_empty() {
                        c.orgs[0].company = co.trim().into();
                    }
                }
                None => c.orgs[0].title = r,
            }
        } else if c.orgs.first().map(|o| o.company.is_empty()).unwrap_or(true) && r.len() < 60 && !r.ends_with('.') && !r.chars().any(|x| x.is_ascii_digit()) {
            org(&mut c);
            c.orgs[0].company = r;
        } else {
            notes.push(r);
        }
    }
    c.notes = notes.join("\n");
    c
}

fn address_from(s: &str) -> Address {
    let mut a = Address { label: "home".into(), ..Default::default() };
    let parts: Vec<&str> = s.split(',').map(|p| p.trim()).filter(|p| !p.is_empty()).collect();
    a.street = parts.first().unwrap_or(&"").to_string();
    for (i, p) in parts.iter().enumerate().skip(1) {
        let (code, name): (Vec<&str>, Vec<&str>) = p.split_whitespace().partition(|w| w.chars().any(|c| c.is_ascii_digit()));
        if !code.is_empty() && a.postcode.is_empty() {
            a.postcode = code.join(" ");
            if a.city.is_empty() { a.city = name.join(" ") } else { a.region = name.join(" ") }
        } else if a.city.is_empty() {
            a.city = p.to_string();
        } else if i == parts.len() - 1 {
            a.country = p.to_string();
        } else {
            a.region = p.to_string();
        }
    }
    a
}

/// "3 nov 1988", "nov 3", "1988-11-03", "03.11.1988" (day first)
pub fn date_from(s: &str) -> Option<LabeledDate> {
    if let Some((year, month, day)) = crate::vcard::parse_date(s) {
        if s.trim().len() == 10 && s.trim().as_bytes()[4] == b'-' || s.trim().starts_with("--") {
            return Some(LabeledDate { label: String::new(), year, month, day });
        }
    }
    const M: [&str; 12] = ["jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec"];
    let w = words(s);
    let month = w.iter().find_map(|x| M.iter().position(|m| x.len() >= 3 && x.chars().all(|c| c.is_alphabetic()) && x.starts_with(m))).map(|i| i as u8 + 1);
    let nums: Vec<u16> = w.iter().filter_map(|x| x.trim_end_matches(|c: char| c.is_alphabetic()).parse().ok()).collect();
    let (day, month, year) = match (month, nums.as_slice()) {
        (Some(m), [d]) => (*d, m as u16, None),
        (Some(m), [d, y]) => (*d, m as u16, Some(*y)),
        (None, [d, m]) => (*d, *m, None),
        (None, [d, m, y]) => (*d, *m, Some(*y)),
        _ => return None,
    };
    // 12/31/1988: that can only be month first
    let (day, month) = if month > 12 && day <= 12 { (month, day) } else { (day, month) };
    if !(1..=31).contains(&day) || !(1..=12).contains(&month) || year.map(|y| !(1000..=2200).contains(&y)).unwrap_or(false) {
        return None;
    }
    Some(LabeledDate { label: String::new(), year, month: month as u8, day: day as u8 })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_line() {
        let c = parse("Jane Doe, Northwind Labs, +1 555 010 0200, jane@example.org, #work");
        assert_eq!((c.name.given.as_str(), c.name.family.as_str()), ("Jane", "Doe"));
        assert_eq!(c.orgs[0].company, "Northwind Labs");
        assert_eq!(c.phones[0].value, "+1 555 010 0200");
        assert_eq!(c.emails[0].value, "jane@example.org");
        assert_eq!(c.categories, vec!["work"]);
        assert!(c.notes.is_empty());
    }

    #[test]
    fn a_signature() {
        let c = parse("Dr. Ludwig van Beethoven, PhD\nHead of Music at Bonn Studio\nT: +49 30 23125 001 | M: +49 171 3920001\nludwig@bonn.example\nwww.bonn.example\nBonngasse 20, 53111 Bonn, Germany\nborn 16 Dec 1970");
        assert_eq!((c.name.prefix.as_str(), c.name.given.as_str(), c.name.family.as_str(), c.name.suffix.as_str()), ("Dr.", "Ludwig", "van Beethoven", "PhD"));
        assert_eq!((c.orgs[0].title.as_str(), c.orgs[0].company.as_str()), ("Head of Music", "Bonn Studio"));
        assert_eq!(c.phones.iter().map(|p| p.label.as_str()).collect::<Vec<_>>(), ["work", "mobile"]);
        assert_eq!(c.urls[0].value, "https://www.bonn.example");
        let a = &c.addresses[0];
        assert_eq!((a.street.as_str(), a.postcode.as_str(), a.city.as_str(), a.country.as_str()), ("Bonngasse 20", "53111", "Bonn", "Germany"));
        assert_eq!(c.birthday(), Some(&LabeledDate { label: "birthday".into(), year: Some(1970), month: 12, day: 16 }));
        assert_eq!(c.notes, "");
    }

    #[test]
    fn names_companies_and_dates() {
        assert_eq!(name_from("Doe, Jane"), Name { given: "Jane".into(), family: "Doe".into(), ..Default::default() });
        assert_eq!(name_from("Cher").given, "Cher");
        assert!(parse("Bluebird Café, +1 415 555 0142").is_org());
        assert_eq!(date_from("03.11.1988").map(|d| (d.day, d.month, d.year)), Some((3, 11, Some(1988))));
        assert_eq!(date_from("nov 3").map(|d| (d.day, d.month, d.year)), Some((3, 11, None)));
        assert_eq!(date_from("1988-11-03").map(|d| (d.day, d.month, d.year)), Some((3, 11, Some(1988))));
        assert_eq!(date_from("soon"), None);
        assert!(parse("").is_blank());
    }
}
