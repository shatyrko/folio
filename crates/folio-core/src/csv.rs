//! Contacts as a table: reads what Google Contacts, Outlook and most other programs write, and writes Google's own format.

use crate::model::*;
use crate::quick::{date_from, name_from};

/// RFC 4180: quotes, line breaks and doubled quotes inside of quotes. The separator is found out (comma, semicolon, tab).
pub fn rows(text: &str) -> Vec<Vec<String>> {
    let text = text.trim_start_matches('\u{feff}');
    let head = text.lines().next().unwrap_or("");
    let sep = [',', ';', '\t'].into_iter().max_by_key(|s| head.matches(*s).count()).unwrap_or(',');
    let (mut out, mut row, mut cell, mut quoted) = (vec![], vec![], String::new(), false);
    let mut it = text.chars().peekable();
    while let Some(c) = it.next() {
        if quoted {
            if c == '"' {
                if it.peek() == Some(&'"') {
                    cell.push('"');
                    it.next();
                } else {
                    quoted = false;
                }
            } else {
                cell.push(c);
            }
        } else if c == '"' && cell.is_empty() {
            quoted = true;
        } else if c == sep {
            row.push(std::mem::take(&mut cell));
        } else if c == '\n' {
            row.push(std::mem::take(&mut cell));
            out.push(std::mem::take(&mut row));
        } else if c != '\r' {
            cell.push(c);
        }
    }
    if !cell.is_empty() || !row.is_empty() {
        row.push(cell);
        out.push(row);
    }
    out.retain(|r: &Vec<String>| r.iter().any(|c| !c.trim().is_empty()));
    out
}

/// Google writes several values of one kind as "a ::: b".
fn many(v: &str) -> impl Iterator<Item = &str> {
    v.split(":::").map(|x| x.trim()).filter(|x| !x.is_empty())
}

pub fn parse(text: &str) -> Vec<Contact> {
    let mut rows = rows(text).into_iter();
    let Some(head) = rows.next() else { return vec![] };
    let head: Vec<String> = head.iter().map(|h| h.trim().to_lowercase()).collect();
    rows.map(|r| {
        let get = |names: &[&str]| -> String {
            names.iter().find_map(|n| head.iter().position(|h| h == n).and_then(|i| r.get(i)).map(|v| v.trim().to_string()).filter(|v| !v.is_empty())).unwrap_or_default()
        };
        let mut c = Contact::new();
        c.name = Name {
            prefix: get(&["name prefix"]),
            given: get(&["first name", "given name", "firstname", "vorname"]),
            middle: get(&["middle name", "additional name"]),
            family: get(&["last name", "family name", "surname", "lastname", "nachname"]),
            suffix: get(&["name suffix", "suffix"]),
            maiden: get(&["maiden name"]),
            phonetic_given: get(&["phonetic first name", "given name yomi"]),
            phonetic_middle: get(&["phonetic middle name"]),
            phonetic_family: get(&["phonetic last name", "family name yomi"]),
        };
        if c.name == Name::default() {
            let full = get(&["name", "full name", "display name"]);
            if !full.is_empty() {
                c.name = name_from(&full);
            }
        }
        c.nicknames = get(&["nickname"]).split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
        let org = Org {
            company: get(&["organization name", "organization 1 - name", "company", "organisation", "organization"]),
            department: get(&["organization department", "organization 1 - department", "department"]),
            title: get(&["organization title", "organization 1 - title", "job title", "title"]),
            phonetic: String::new(),
        };
        if org != Org::default() {
            c.orgs.push(org);
        }
        // numbered columns: "phone 1 - value" with "phone 1 - label" (or "- type")
        let numbered = |kind: &str| -> Vec<(String, String)> {
            (1..=12)
                .flat_map(|i| {
                    let l = get(&[&format!("{kind} {i} - label"), &format!("{kind} {i} - type")]);
                    let l = l.trim_start_matches('*').trim().to_lowercase();
                    many(&get(&[&format!("{kind} {i} - value")])).map(|v| (l.clone(), v.to_string())).collect::<Vec<_>>()
                })
                .collect()
        };
        let labeled = |v: Vec<(String, String)>, empty: &str| v.into_iter().map(|(l, v)| Labeled::new(if l.is_empty() { empty } else { &l }, &v)).collect::<Vec<_>>();
        c.phones = labeled(numbered("phone"), "mobile");
        c.emails = labeled(numbered("e-mail"), "home");
        c.urls = labeled(numbered("website"), "homepage");
        c.relations = labeled(numbered("relation"), "relative");
        c.custom = labeled(numbered("custom field"), "");
        for (l, v) in numbered("event") {
            if let Some(d) = date_from(&v) {
                c.dates.push(LabeledDate { label: l, ..d });
            }
        }
        // Outlook and plain tables: one column for each
        for (names, label) in [
            (&["mobile phone", "mobile", "cell phone"][..], "mobile"), (&["home phone"], "home"), (&["home phone 2"], "home"), (&["business phone", "work phone"], "work"), (&["business phone 2"], "work"),
            (&["phone", "telephone", "phone number"], "mobile"), (&["company main phone", "primary phone"], "main"), (&["business fax"], "work fax"), (&["home fax"], "home fax"), (&["other phone"], "other"), (&["pager"], "pager"),
        ] {
            let v = get(names);
            if !v.is_empty() {
                c.phones.push(Labeled::new(label, &v));
            }
        }
        for (names, label) in [(&["e-mail address", "email", "e-mail", "email address", "mail"][..], "home"), (&["e-mail 2 address", "email 2"], "work"), (&["e-mail 3 address", "email 3"], "other")] {
            let v = get(names);
            if !v.is_empty() {
                c.emails.push(Labeled::new(label, &v));
            }
        }
        let web = get(&["web page", "website", "url", "homepage"]);
        if !web.is_empty() {
            c.urls.push(Labeled::new("homepage", &web));
        }
        for i in 1..=6 {
            let g = |f: &str| get(&[&format!("address {i} - {f}")]);
            let mut a = Address { label: g("label").trim_start_matches('*').trim().to_lowercase(), po_box: g("po box"), extended: g("extended address"), street: g("street"), city: g("city"), region: g("region"), postcode: g("postal code"), country: g("country"), pref: false };
            if a.label.is_empty() {
                a.label = get(&[&format!("address {i} - type")]).to_lowercase();
            }
            if a.is_empty() {
                a.street = g("formatted");
            }
            if !a.is_empty() {
                c.addresses.push(a);
            }
        }
        for (kind, label) in [("home", "home"), ("business", "work"), ("other", "other"), ("", "home")] {
            let g = |f: &str| get(&[format!("{kind} {f}").trim()]);
            let a = Address { label: label.into(), street: if kind.is_empty() { get(&["street", "address", "street address"]) } else { g("street") }, city: g("city"), region: g("state"), postcode: { let p = g("postal code"); if p.is_empty() { g("zip") } else { p } }, country: { let p = g("country/region"); if p.is_empty() { g("country") } else { p } }, ..Default::default() };
            if !a.is_empty() {
                c.addresses.push(a);
            }
        }
        for (names, label) in [(&["birthday", "date of birth"][..], "birthday"), (&["anniversary"], "anniversary")] {
            if let Some(d) = date_from(&get(names)) {
                c.dates.push(LabeledDate { label: label.into(), ..d });
            }
        }
        for (names, label) in [(&["spouse"][..], "spouse"), (&["manager's name"], "manager"), (&["assistant's name"], "assistant")] {
            let v = get(names);
            if !v.is_empty() {
                c.relations.push(Labeled::new(label, &v));
            }
        }
        c.notes = get(&["notes", "note", "comment"]);
        for l in get(&["labels", "group membership", "categories", "tags"]).split([';', ',']).flat_map(many) {
            match l.trim_start_matches('*').trim() {
                "myContacts" | "My Contacts" => {}
                "starred" | "Starred" => c.favorite = true,
                l if !c.categories.iter().any(|x| x == l) => c.categories.push(l.to_string()),
                _ => {}
            }
        }
        if c.name == Name::default() && c.orgs.first().map(|o| !o.company.is_empty()).unwrap_or(false) {
            c.kind = "org".into();
        }
        c
    })
    .filter(|c| !c.is_blank())
    .collect()
}

fn cell(v: &str) -> String {
    // a cell that starts like a formula is not run by a table program when it has a quote before it; phone numbers keep their +
    let risky = v.starts_with(['=', '@']) || (v.starts_with(['+', '-']) && v.chars().any(|c| c.is_alphabetic()));
    let v = if risky { format!("'{v}") } else { v.to_string() };
    if v.contains(['"', ',', '\n', '\r', ';']) { format!("\"{}\"", v.replace('"', "\"\"")) } else { v }
}

/// Google's format, so that it can be imported there and nearly everywhere else.
pub fn write<'a>(contacts: impl IntoIterator<Item = &'a Contact>) -> String {
    let all: Vec<&Contact> = contacts.into_iter().collect();
    let most = |f: &dyn Fn(&Contact) -> usize| all.iter().map(|c| f(c)).max().unwrap_or(0);
    let filled = |l: &[Labeled]| l.iter().filter(|x| !x.value.is_empty()).cloned().collect::<Vec<_>>();
    let others = |c: &Contact| c.dates.iter().filter(|d| d.label != "birthday").cloned().collect::<Vec<_>>();
    let (ne, np, na, nw, nr, nd, nc) = (most(&|c| filled(&c.emails).len()), most(&|c| filled(&c.phones).len()), most(&|c| c.addresses.len()), most(&|c| filled(&c.urls).len()), most(&|c| filled(&c.relations).len()), most(&|c| others(c).len()), most(&|c| filled(&c.custom).len()));
    let mut head: Vec<String> = ["First Name", "Middle Name", "Last Name", "Phonetic First Name", "Phonetic Middle Name", "Phonetic Last Name", "Name Prefix", "Name Suffix", "Nickname", "Organization Name", "Organization Title", "Organization Department", "Birthday", "Notes", "Labels"].iter().map(|s| s.to_string()).collect();
    for (kind, n) in [("E-mail", ne), ("Phone", np)] {
        for i in 1..=n {
            head.extend([format!("{kind} {i} - Label"), format!("{kind} {i} - Value")]);
        }
    }
    for i in 1..=na {
        head.extend(["Label", "Street", "Extended Address", "City", "PO Box", "Region", "Postal Code", "Country"].map(|f| format!("Address {i} - {f}")));
    }
    for (kind, n) in [("Website", nw), ("Relation", nr), ("Event", nd), ("Custom Field", nc)] {
        for i in 1..=n {
            head.extend([format!("{kind} {i} - Label"), format!("{kind} {i} - Value")]);
        }
    }
    let date = |d: &LabeledDate| match d.year {
        Some(y) => format!("{:04}-{:02}-{:02}", y, d.month, d.day),
        None => format!("--{:02}-{:02}", d.month, d.day),
    };
    let mut out = head.iter().map(|h| cell(h)).collect::<Vec<_>>().join(",") + "\r\n";
    for c in all {
        let (n, o) = (&c.name, c.orgs.first().cloned().unwrap_or_default());
        let mut labels = c.categories.clone();
        if c.favorite {
            labels.push("* starred".into());
        }
        labels.push("* myContacts".into());
        let mut r: Vec<String> = vec![n.given.clone(), n.middle.clone(), n.family.clone(), n.phonetic_given.clone(), n.phonetic_middle.clone(), n.phonetic_family.clone(), n.prefix.clone(), n.suffix.clone(), c.nicknames.join(", "), o.company, o.title, o.department, c.birthday().map(&date).unwrap_or_default(), c.notes.clone(), labels.join(" ::: ")];
        let pairs = |r: &mut Vec<String>, items: Vec<(String, String)>, n: usize| {
            for i in 0..n {
                let (l, v) = items.get(i).cloned().unwrap_or_default();
                r.extend([l, v]);
            }
        };
        let plain = |l: &[Labeled]| filled(l).into_iter().map(|x| (x.label, x.value)).collect::<Vec<_>>();
        pairs(&mut r, plain(&c.emails), ne);
        pairs(&mut r, plain(&c.phones), np);
        for i in 0..na {
            let a = c.addresses.get(i).cloned().unwrap_or_default();
            r.extend([a.label, a.street, a.extended, a.city, a.po_box, a.region, a.postcode, a.country]);
        }
        pairs(&mut r, plain(&c.urls), nw);
        pairs(&mut r, plain(&c.relations), nr);
        pairs(&mut r, others(c).iter().map(|d| (d.label.clone(), date(d))).collect(), nd);
        pairs(&mut r, plain(&c.custom), nc);
        out += &(r.iter().map(|v| cell(v)).collect::<Vec<_>>().join(",") + "\r\n");
    }
    out
}

/// Birthdays and other dates as a calendar file: every date comes back each year.
pub fn calendar<'a>(contacts: impl IntoIterator<Item = &'a Contact>) -> String {
    let esc = |s: &str| s.replace('\\', "\\\\").replace(';', "\\;").replace(',', "\\,").replace('\n', "\\n");
    let mut out = String::from("BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//Folio//EN\r\nCALSCALE:GREGORIAN\r\nX-WR-CALNAME:Birthdays and dates\r\n");
    for c in contacts {
        for (i, d) in c.dates.iter().enumerate().filter(|(_, d)| d.month > 0 && d.day > 0) {
            let name = c.display_name(false);
            // without a year it starts in a leap year, so that 29 February exists
            let first = d.year.map(|y| y as i64).unwrap_or(2024).max(1900);
            let start = crate::vcard::days_from_civil(first, d.month as i64, d.day as i64);
            let day = |n: i64| iso_from_day(n).replace('-', "");
            let what = match d.label.as_str() {
                "birthday" => match d.year { Some(y) => format!("{name}: birthday ({y})"), None => format!("{name}: birthday") },
                l => format!("{name}: {l}"),
            };
            out += &format!(
                "BEGIN:VEVENT\r\nUID:{}-{i}@folio\r\nDTSTAMP:{}T000000Z\r\nDTSTART;VALUE=DATE:{}\r\nDTEND;VALUE=DATE:{}\r\nRRULE:FREQ=YEARLY\r\nTRANSP:TRANSPARENT\r\nSUMMARY:{}\r\nEND:VEVENT\r\n",
                c.id, day(today()), day(start), day(start + 1), esc(&what)
            );
        }
    }
    out + "END:VCALENDAR\r\n"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn google_round_trip() {
        let mut c = Contact::new();
        c.name = Name { given: "Zoë".into(), family: "O\"Neil, Jr".into(), ..Default::default() };
        c.phones = vec![Labeled::new("mobile", "+1 555 0100"), Labeled::new("work", "+1 555 0101")];
        c.emails = vec![Labeled::new("home", "zoe@example.org")];
        c.addresses = vec![Address { label: "home".into(), street: "1 Main St".into(), city: "Oslo".into(), ..Default::default() }];
        c.dates = vec![LabeledDate { label: "birthday".into(), year: None, month: 2, day: 29 }, LabeledDate { label: "anniversary".into(), year: Some(2010), month: 5, day: 1 }];
        c.categories = vec!["Friends".into()];
        c.notes = "two\nlines".into();
        c.custom = vec![Labeled::new("Size", "=42")];
        c.favorite = true;
        let back = &parse(&write([&c]))[0];
        assert_eq!((&back.name, &back.phones, &back.emails, &back.addresses, &back.notes), (&c.name, &c.phones, &c.emails, &c.addresses, &c.notes));
        assert_eq!((&back.categories, back.favorite), (&c.categories, true));
        assert_eq!(back.dates.len(), 2);
        assert!(write([&c]).contains("'=42"), "no cell may start like a formula");
        assert!(!write([&c]).contains("'+1"), "numbers stay as they are");
    }

    #[test]
    fn outlook_and_old_google() {
        let o = parse("First Name,Last Name,Company,Job Title,E-mail Address,Mobile Phone,Business Phone,Home Street,Home City,Birthday,Categories\r\nJan,Kowalski,Acme,Buyer,jan@acme.example,+48 600,+48 22,Long 1,Warsaw,3/11/1980,Work;Poland\r\n");
        assert_eq!(o[0].orgs[0].title, "Buyer");
        assert_eq!(o[0].phones.len(), 2);
        assert_eq!(o[0].addresses[0].city, "Warsaw");
        assert_eq!(o[0].categories, vec!["Work", "Poland"]);
        let g = parse("Name,Given Name,Family Name,Group Membership,Phone 1 - Type,Phone 1 - Value\nA B,A,B,* myContacts ::: Climbing,Mobile,111 ::: 222\n");
        assert_eq!(g[0].phones.len(), 2);
        assert_eq!(g[0].categories, vec!["Climbing"]);
        let s = parse("Name;Telefon;Phone\nMax Muster;x;0301234567\n");
        assert_eq!((s[0].name.family.as_str(), s[0].phones[0].value.as_str()), ("Muster", "0301234567"));
    }

    #[test]
    fn a_calendar() {
        let mut c = Contact::new();
        c.name.given = "Ann".into();
        c.dates = vec![LabeledDate { label: "birthday".into(), year: None, month: 2, day: 29 }];
        let t = calendar([&c]);
        assert!(t.contains("DTSTART;VALUE=DATE:20240229") && t.contains("RRULE:FREQ=YEARLY") && t.contains("Ann: birthday"));
    }
}
