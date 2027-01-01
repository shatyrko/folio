//! Test contacts: people and companies that do not exist, to see how Folio looks and works with an address book in it.
//! Every mail address ends in `.example`. The numbers come from ranges kept free for films and books, or cannot exist. They carry
//! `sample`, so they never go to Google and can all be removed at once. Days are counted from today, so that there is
//! always a birthday today and somebody you have not called for too long.

use crate::model::*;
use crate::settings::SmartList;
use base64::Engine;

const PICTURES: &[(&str, &[u8])] = &[
    ("amelia", include_bytes!("samples/amelia.jpg")),
    ("jonas", include_bytes!("samples/jonas.jpg")),
    ("lily", include_bytes!("samples/lily.jpg")),
    ("priya", include_bytes!("samples/priya.jpg")),
    ("kenji", include_bytes!("samples/kenji.jpg")),
    ("sofia", include_bytes!("samples/sofia.jpg")),
    ("omar", include_bytes!("samples/omar.jpg")),
    ("layla", include_bytes!("samples/layla.jpg")),
    ("amara", include_bytes!("samples/amara.jpg")),
    ("kwame", include_bytes!("samples/kwame.jpg")),
    ("greta", include_bytes!("samples/greta.jpg")),
    ("henrik", include_bytes!("samples/henrik.jpg")),
    ("ines", include_bytes!("samples/ines.jpg")),
    ("marco", include_bytes!("samples/marco.jpg")),
    ("aiko", include_bytes!("samples/aiko.jpg")),
    ("dmitri", include_bytes!("samples/dmitri.jpg")),
    ("northwind", include_bytes!("samples/northwind.jpg")),
    ("bluebird", include_bytes!("samples/bluebird.jpg")),
    ("clinic", include_bytes!("samples/clinic.jpg")),
    ("helio", include_bytes!("samples/helio.jpg")),
];

/// Short words for the table below. Each takes the contact and gives it back with one thing more.
trait With: Sized {
    fn with(self, f: impl FnOnce(&mut Contact)) -> Contact;
}

impl With for Contact {
    fn with(mut self, f: impl FnOnce(&mut Contact)) -> Contact {
        f(&mut self);
        self
    }
}

impl Contact {
    fn tel(self, label: &str, v: &str) -> Contact {
        self.with(|c| c.phones.push(Labeled { pref: c.phones.is_empty(), ..Labeled::new(label, v) }))
    }
    fn mail(self, label: &str, v: &str) -> Contact {
        self.with(|c| c.emails.push(Labeled { pref: c.emails.is_empty(), ..Labeled::new(label, v) }))
    }
    fn web(self, label: &str, v: &str) -> Contact {
        self.with(|c| c.urls.push(Labeled::new(label, v)))
    }
    fn im(self, service: &str, v: &str) -> Contact {
        self.with(|c| c.ims.push(Labeled::new(service, v)))
    }
    fn net(self, network: &str, v: &str) -> Contact {
        self.with(|c| c.social.push(Labeled::new(network, v)))
    }
    fn job(self, company: &str, department: &str, title: &str) -> Contact {
        self.with(|c| c.orgs.push(Org { company: company.into(), department: department.into(), title: title.into(), ..Default::default() }))
    }
    /// street, city, region, postcode, country
    fn at(self, label: &str, [street, city, region, postcode, country]: [&str; 5]) -> Contact {
        self.with(|c| {
            c.addresses.push(Address {
                label: label.into(),
                street: street.into(),
                city: city.into(),
                region: region.into(),
                postcode: postcode.into(),
                country: country.into(),
                pref: c.addresses.is_empty(),
                ..Default::default()
            })
        })
    }
    fn date(self, label: &str, year: u16, month: u8, day: u8) -> Contact {
        self.with(|c| c.dates.push(LabeledDate { label: label.into(), year: (year > 0).then_some(year), month, day }))
    }
    /// A date that comes round in so many days, and how many years it will be then (0 = no year)
    fn soon(self, label: &str, days: i64, years: i64) -> Contact {
        let (y, m, d) = crate::vcard::civil_from_days(today() + days);
        self.date(label, if years > 0 { (y - years) as u16 } else { 0 }, m as u8, d as u8)
    }
    fn rel(self, label: &str, name: &str) -> Contact {
        self.with(|c| c.relations.push(Labeled::new(label, name)))
    }
    fn tags(self, labels: &[&str]) -> Contact {
        self.with(|c| c.categories = labels.iter().map(|l| l.to_string()).collect())
    }
    fn star(self) -> Contact {
        self.with(|c| c.favorite = true)
    }
    fn nick(self, n: &str) -> Contact {
        self.with(|c| c.nicknames.push(n.into()))
    }
    fn says(self, pronouns: &str, languages: &[&str], zone: &str) -> Contact {
        self.with(|c| {
            c.pronouns = pronouns.into();
            c.languages = languages.iter().map(|l| l.to_string()).collect();
            c.timezone = zone.into();
        })
    }
    fn likes(self, things: &[&str]) -> Contact {
        self.with(|c| c.interests = things.iter().map(|l| l.to_string()).collect())
    }
    fn note(self, text: &str) -> Contact {
        self.with(|c| c.notes = text.into())
    }
    fn more(self, name: &str, v: &str) -> Contact {
        self.with(|c| c.custom.push(Labeled::new(name, v)))
    }
    fn every(self, days: u32) -> Contact {
        self.with(|c| c.every_days = days)
    }
    /// In touch so many days ago (newest first)
    fn log(self, days: i64, kind: &str, text: &str) -> Contact {
        self.with(|c| c.log.push(LogEntry { date: iso_from_day(today() - days), kind: kind.into(), text: text.into() }))
    }
    fn face(self, name: &str) -> Contact {
        self.with(|c| {
            let jpg = PICTURES.iter().find(|(n, _)| *n == name).expect("a picture of that name").1;
            c.photo = Some(format!("data:image/jpeg;base64,{}", base64::engine::general_purpose::STANDARD.encode(jpg)));
        })
    }
    fn added(self, days: u64) -> Contact {
        self.with(|c| {
            c.created = now() - days * 86400;
            c.updated = c.created;
        })
    }
}

fn person(id: &str, given: &str, family: &str) -> Contact {
    let c = Contact { id: format!("demo-{id}"), sample: true, name: Name { given: given.into(), family: family.into(), ..Default::default() }, ..Default::default() };
    // spread over the last two years, so that "Recently Added" and "added:" have something to sort
    c.added(40 + id.bytes().fold(0u64, |a, b| (a * 31 + b as u64) % 700))
}

fn place(id: &str, company: &str) -> Contact {
    person(id, "", "").with(|c| c.kind = "org".into()).job(company, "", "")
}

pub fn contacts() -> Vec<Contact> {
    const BRISTOL: [&str; 5] = ["12 Brook Lane", "Bristol", "", "BS1 4DJ", "United Kingdom"];
    const NORTHWIND: [&str; 5] = ["3 Harbour Way", "Bristol", "", "BS1 5TY", "United Kingdom"];
    const FISCHER: [&str; 5] = ["Lindenweg 8", "Hamburg", "", "20095", "Germany"];
    vec![
        // ───── the Harts, and Northwind Labs ─────
        person("amelia", "Amelia", "Hart").face("amelia").star().nick("Mel")
            .with(|c| {
                c.name.prefix = "Dr.".into();
                c.name.middle = "Rose".into();
                c.name.suffix = "PhD".into();
                c.name.maiden = "Whitfield".into();
                c.geo = "51.4545,-2.5879".into();
                c.keys.push(Labeled::new("PGP", "3F2A 91C4 77B0 5E1D 88A2  04C6 EE19 B7D3 2A5F 6C01"));
            })
            .job("Northwind Labs", "Research", "Head of Design")
            .tel("mobile", "+44 7700 900123").tel("work", "+44 117 496 0158")
            .mail("work", "amelia.hart@northwind.example").mail("home", "mel@hart.example")
            .at("home", BRISTOL).at("work", NORTHWIND)
            .web("homepage", "https://amelia.example").im("Signal", "@mel.42").net("mastodon", "@mel@social.example")
            .soon("birthday", 0, 39).date("anniversary", 2015, 6, 20)
            .rel("spouse", "Jonas Hart").rel("child", "Lily Hart").rel("assistant", "Priya Nair")
            .tags(&["Friends", "Work"]).says("she/her", &["English", "French"], "Europe/London").likes(&["Climbing", "Letterpress"])
            .note("We met at the design conference in Lisbon.\nPrefers calls before noon.").more("Allergies", "Peanuts")
            .every(14).log(9, "call", "Planned the trip to the Lake District").log(33, "meeting", "Lunch at Bluebird Café").log(71, "gift", "Sent the letterpress book").log(120, "email", "Draft of the talk"),
        person("jonas", "Jonas", "Hart").face("jonas").tel("mobile", "+44 7700 900124").mail("home", "jonas@hart.example").at("home", BRISTOL)
            .job("Harbour School", "", "Music Teacher").date("birthday", 1985, 3, 14).date("anniversary", 2015, 6, 20)
            .rel("spouse", "Amelia Hart").rel("child", "Lily Hart").tags(&["Friends"]).likes(&["Cello", "Sourdough"]).says("he/him", &["English", "German"], "Europe/London"),
        person("lily", "Lily", "Hart").face("lily").soon("birthday", 12, 9).rel("mother", "Amelia Hart").rel("father", "Jonas Hart").tags(&["Friends"])
            .note("Loves dinosaurs. No more puzzles, please."),
        person("priya", "Priya", "Nair").face("priya").star().job("Northwind Labs", "Research", "Design Assistant").tel("work", "+44 117 496 0161").tel("mobile", "+44 7700 900188")
            .mail("work", "priya.nair@northwind.example").at("work", NORTHWIND).rel("manager", "Amelia Hart").tags(&["Work"]).soon("birthday", 5, 31)
            .im("Telegram", "@priyanair").says("she/her", &["English", "Hindi", "Malayalam"], "Europe/London"),
        person("kenji", "Kenji", "Tanaka").face("kenji").with(|c| { c.name.phonetic_given = "ケンジ".into(); c.name.phonetic_family = "タナカ".into(); })
            .job("Northwind Labs", "Engineering", "Principal Engineer").tel("mobile", "+44 7700 900151").mail("work", "kenji.tanaka@northwind.example")
            .at("work", NORTHWIND).date("birthday", 1979, 8, 2).tags(&["Work"]).net("github", "kenji-t").every(30).log(48, "meeting", "Went through the new sensor board")
            .says("he/him", &["Japanese", "English"], "Asia/Tokyo"),
        person("oskar", "Oskar", "Lindqvist").job("Northwind Labs", "Engineering", "Firmware Engineer").tel("mobile", "+46 70 174 06 05").mail("work", "oskar.lindqvist@northwind.example")
            .tags(&["Work"]).says("he/him", &["Swedish", "English"], "Europe/Stockholm").likes(&["Sailing", "Synthesizers"]),
        person("chloe", "Chloé", "Moreau").job("Northwind Labs", "People", "Head of People").tel("work", "+44 117 496 0170").mail("work", "chloe.moreau@northwind.example")
            .tags(&["Work"]).date("birthday", 0, 10, 9).says("she/her", &["French", "English"], "Europe/Paris"),
        place("northwind", "Northwind Labs").face("northwind").tel("main", "+44 117 496 0100").mail("work", "hello@northwind.example").web("homepage", "https://northwind.example")
            .at("work", NORTHWIND).tags(&["Work"]).note("The reception closes at 17:30."),
        // ───── a family in Hamburg ─────
        person("greta", "Greta", "Fischer").face("greta").star().nick("Oma Greta").tel("home", "+49 40 66969 112").at("home", FISCHER).soon("birthday", 21, 78)
            .rel("spouse", "Henrik Fischer").rel("child", "Felix Fischer").tags(&["Family"]).every(7).log(11, "call", "The apple tree, and the new neighbours").log(20, "call", "").log(25, "meeting", "Sunday coffee")
            .says("she/her", &["German"], "Europe/Berlin").note("Best on the landline, after the evening news."),
        person("henrik", "Henrik", "Fischer").face("henrik").tel("home", "+49 40 66969 112").at("home", FISCHER).date("birthday", 1946, 5, 30).rel("spouse", "Greta Fischer").rel("child", "Felix Fischer")
            .tags(&["Family"]).says("he/him", &["German", "Danish"], "Europe/Berlin").likes(&["Chess", "Model ships"]),
        person("felix", "Felix", "Fischer").tel("mobile", "+49 176 04069012").mail("home", "felix@fischer.example").job("Elbe Tischlerei", "", "Cabinet Maker")
            .at("home", ["Hafenstraße 21", "Hamburg", "", "20457", "Germany"]).date("birthday", 1974, 11, 23).rel("mother", "Greta Fischer").rel("father", "Henrik Fischer").rel("partner", "Inés Ibarra")
            .tags(&["Family"]).every(30).log(4, "message", "Photos of the finished table"),
        person("ines", "Inés", "Ibarra").face("ines").tel("mobile", "+34 000 600 417").mail("home", "ines@ibarra.example").job("Atlas Arquitectura", "", "Architect").date("birthday", 1977, 2, 8)
            .rel("partner", "Felix Fischer").tags(&["Family"]).says("she/her", &["Spanish", "German", "English"], "Europe/Berlin").likes(&["Ceramics", "Swimming"]),
        // ───── friends ─────
        person("sofia", "Sofia", "Rossi").face("sofia").star().tel("mobile", "+39 06 0000 4471").mail("home", "sofia.rossi@posta.example").at("home", ["Via dei Glicini 14", "Roma", "", "00184", "Italy"])
            .date("birthday", 1990, 4, 17).tags(&["Friends", "Travel"]).im("WhatsApp", "+39 06 0000 4471").net("instagram", "sofia.cooks.example").every(60).log(52, "message", "Her recipe for cacio e pepe")
            .says("she/her", &["Italian", "English"], "Europe/Rome").likes(&["Cooking", "Cinema"]),
        person("marco", "Marco", "Bianchi").face("marco").tel("mobile", "+39 02 0000 1832").mail("home", "marco@bianchi.example").job("Studio Bianchi", "", "Photographer").web("portfolio", "https://bianchi.example")
            .at("work", ["Via Tortona 30", "Milano", "", "20144", "Italy"]).date("birthday", 1983, 9, 27).tags(&["Friends"]).net("instagram", "marco.frames.example"),
        person("omar", "Omar", "Haddad").face("omar").tel("mobile", "+1 555 0142").mail("home", "omar.haddad@mail.example").job("Orbit Logistics", "Operations", "Operations Manager")
            .at("home", ["418 Alder St", "Portland", "OR", "97205", "USA"]).date("birthday", 1986, 12, 2).rel("spouse", "Layla Haddad").tags(&["Friends", "Climbing"]).likes(&["Climbing", "Chess"]).says("he/him", &["Arabic", "English"], "America/Los_Angeles"),
        person("layla", "Layla", "Haddad").face("layla").tel("mobile", "+1 555 0143").mail("home", "layla.haddad@mail.example").job("Lakeside Clinic", "Pediatrics", "Physician")
            .at("home", ["418 Alder St", "Portland", "OR", "97205", "USA"]).soon("birthday", 27, 38).rel("spouse", "Omar Haddad").tags(&["Friends"]).says("she/her", &["Arabic", "English", "French"], "America/Los_Angeles"),
        person("amara", "Amara", "Okafor").face("amara").star().nick("Ama").tel("mobile", "+1 555 0117").tel("home", "+1 555 0118").mail("home", "amara@okafor.example").job("Helio Studio", "", "Founder")
            .at("work", ["77 Mercer St", "New York", "NY", "10012", "USA"]).date("birthday", 1991, 7, 5).tags(&["Friends", "Work"]).net("linkedin", "amara-okafor-example").every(30).log(29, "call", "The studio has moved")
            .says("she/her", &["English", "Igbo"], "America/New_York").likes(&["Running", "Jazz"]),
        person("kwame", "Kwame", "Mensah").face("kwame").tel("mobile", "+1 555 0119").mail("work", "kwame@helio.example").job("Helio Studio", "Motion", "Animator").tags(&["Work"]).date("birthday", 1994, 1, 19)
            .says("he/him", &["English", "Twi"], "America/New_York").net("vimeo", "kwame-moves-example"),
        person("aiko", "愛子", "佐藤").face("aiko").with(|c| { c.name.phonetic_given = "Aiko".into(); c.name.phonetic_family = "Satō".into(); }).tel("mobile", "+81 90 0000 1234").mail("home", "aiko@sato.example")
            .at("home", ["3-5-2 Yanaka", "Tokyo", "", "110-0001", "Japan"]).date("birthday", 1992, 3, 3).tags(&["Friends", "Travel"]).im("LINE", "aiko.sato").says("she/her", &["Japanese", "English"], "Asia/Tokyo")
            .note("Write the name as 佐藤 愛子 on parcels."),
        person("dmitri", "Дмитрий", "Волков").face("dmitri").with(|c| { c.name.phonetic_given = "Dmitri".into(); c.name.phonetic_family = "Volkov".into(); }).tel("mobile", "+49 176 04069027").mail("home", "dmitri@volkov.example")
            .at("home", ["Kastanienallee 50", "Berlin", "", "10119", "Germany"]).date("birthday", 1981, 6, 11).tags(&["Friends"]).im("Telegram", "@dvolkov_example").says("he/him", &["Russian", "German"], "Europe/Berlin").likes(&["Chess", "Mushrooms"]),
        person("olena", "Олена", "Коваль").tel("mobile", "+380 44 000 1177").mail("home", "olena@koval.example").at("home", ["вул. Садова 9", "Львів", "", "79000", "Ukraine"]).soon("birthday", 2, 34).tags(&["Friends", "Travel"]).every(21).log(6, "message", "")
            .says("she/her", &["Ukrainian", "Polish", "English"], "Europe/Kyiv"),
        person("minjun", "민준", "박").with(|c| { c.name.phonetic_given = "Min-jun".into(); c.name.phonetic_family = "Park".into(); }).mail("home", "minjun@park.example").tel("mobile", "+82 10 0000 5521").tags(&["Climbing"]).says("he/him", &["Korean", "English"], "Asia/Seoul"),
        person("nour", "نور", "الحسن").with(|c| { c.name.phonetic_given = "Nour".into(); c.name.phonetic_family = "Al-Hassan".into(); }).mail("home", "nour@alhassan.example").tel("mobile", "+971 50 000 3319").tags(&["Travel"]).says("", &["Arabic", "English"], "Asia/Dubai"),
        person("soren", "Søren", "Ærø").tel("mobile", "+45 00 00 34 56").mail("home", "soren@aeroe.example").tags(&["Climbing", "Friends"]).date("birthday", 1988, 10, 31).likes(&["Climbing", "Baking"]).says("he/him", &["Danish"], "Europe/Copenhagen"),
        person("zoe", "Zoë", "van den Berg").tel("mobile", "+31 6 0000 2210").mail("home", "zoe@vandenberg.example").job("Tulp & Co.", "", "Florist").at("work", ["Prinsengracht 220", "Amsterdam", "", "1016 HD", "Netherlands"])
            .tags(&["Friends"]).date("birthday", 1995, 5, 12).says("they/them", &["Dutch", "English"], "Europe/Amsterdam"),
        person("longname", "Maximiliana Theodora", "von Hohenberg-Lichtenfels-Waldburg").nick("Maxi").tel("mobile", "+49 176 04069044").mail("home", "maximiliana.theodora.von.hohenberg@lichtenfels-waldburg.example")
            .job("Society for the Preservation of Historic Sailing Ships", "Archive and Library", "Deputy Head of the Map Collection").tags(&["Friends"]).date("birthday", 1968, 1, 30)
            .note("A very long name, to see what happens to it in the list."),
        person("nickname", "", "").nick("Climbing Bob").tel("mobile", "+44 7700 900277").tags(&["Climbing"]).note("Nobody knows the last name. Belays well."),
        // ───── work elsewhere ─────
        person("leo", "Leo", "Novak").job("Helio Studio", "Sales", "Account Manager").tel("work", "+1 555 0120").mail("work", "leo@helio.example").tags(&["Work"]).log(95, "email", "Sent the offer"),
        person("elena", "Elena", "Ibarra").job("Orbit Logistics", "Customs", "Customs Agent").tel("work", "+1 555 0171").mail("work", "elena.ibarra@orbit.example").tags(&["Work"]),
        person("arjun", "Arjun", "Mehta").with(|c| c.name.prefix = "Prof.".into()).job("Ridgeway University", "Physics", "Professor").tel("work", "+44 117 496 0344").mail("work", "a.mehta@ridgeway.example")
            .web("profile", "https://ridgeway.example/people/mehta").tags(&["Work"]).date("birthday", 0, 8, 25).says("he/him", &["English", "Gujarati"], "Europe/London"),
        person("mira", "Mira", "Kowalska").job("Quill & Co.", "", "Translator").tel("mobile", "+48 000 600 228").mail("work", "mira@quill.example").tags(&["Work"]).says("she/her", &["Polish", "English", "German"], "Europe/Warsaw")
            .every(90).log(101, "email", "The contract for spring"),
        person("ethan", "Ethan", "Brandt").with(|c| c.name.suffix = "Jr.".into()).job("Pinecone Bank", "Private Clients", "Adviser").tel("work", "+1 555 0164").mail("work", "ethan.brandt@pinecone.example").tags(&["Services"])
            .note("Ask for him by name, the switchboard is slow."),
        person("noah", "Noah", "Silva").job("Self-employed", "", "Bicycle Mechanic").tel("mobile", "+351 000 900 614").tags(&["Services"]).at("work", ["Rua das Flores 5", "Porto", "", "4050-262", "Portugal"]),
        // ───── places ─────
        place("bluebird", "Bluebird Café").face("bluebird").star().tel("main", "+44 117 496 0142").web("homepage", "https://bluebird.example").at("work", ["88 Market Street", "Bristol", "", "BS1 2AN", "United Kingdom"]).tags(&["Places"])
            .more("Opening hours", "Tue–Sun 8:00–17:00").more("Wi-Fi", "Ask at the counter"),
        place("clinic", "Lakeside Clinic").face("clinic").tel("main", "+1 555 0190").tel("emergency", "+1 555 0191").at("work", ["900 Lake Ave", "Portland", "OR", "97201", "USA"]).tags(&["Places", "Services"]).web("homepage", "https://lakeside.example"),
        place("helio", "Helio Studio").face("helio").tel("main", "+1 555 0116").mail("work", "studio@helio.example").web("homepage", "https://helio.example").at("work", ["77 Mercer St", "New York", "NY", "10012", "USA"]).tags(&["Work"]),
        place("plumber", "Brookside Plumbing").tel("main", "0117 496 0155").tel("mobile", "07700 900455").tags(&["Services"]).note("Came within an hour when the boiler failed."),
        place("garage", "Garage Reimann").tel("main", "040 66969 430").at("work", ["Industriestraße 3", "Hamburg", "", "21107", "Germany"]).tags(&["Services"]),
        place("pizza", "Pizzeria Da Nino").tel("main", "+49 40 66969 221").at("work", ["Marktplatz 2", "Hamburg", "", "20095", "Germany"]).tags(&["Places"]).more("Usual order", "Two Margheritas, one Diavola"),
        // ───── something to clean up ─────
        person("nora", "Nora", "Dubois").tel("mobile", "+33 6 39 98 12 34").mail("home", "nora.dubois@courriel.example").date("birthday", 1989, 2, 21).tags(&["Travel"]).says("she/her", &["French"], "Europe/Paris"),
        person("nora2", "Nora", "Dubois").tel("work", "+33 1 99 00 45 67").mail("work", "n.dubois@musee.example").job("Musée du Quai", "", "Curator").at("work", ["4 quai des Brumes", "Paris", "", "75007", "France"]).tags(&["Work"]).added(3),
        person("yusuf", "Yusuf", "Demir").tel("mobile", "+49 176 04069058").mail("home", "yusuf@demir.example").job("Elbe Tischlerei", "", "Apprentice").date("birthday", 2003, 9, 9),
        person("yusuf2", "Y.", "Demir").tel("mobile", "+49 (176) 040 690 58").im("Signal", "@ydemir.07").note("From the phone.").added(8),
        person("hugo", "Hugo", "Lindgren").job("Harbour School", "", "Headteacher").note("Met at the summer party. Ask Jonas for the number.").added(20),
        person("tomas", "Tomás", "Herrera").date("birthday", 0, 12, 24).tags(&["Climbing"]),
        person("katya", "Katya", "Sokolova").tel("mobile", "0171 3920028").mail("home", "katya@sokolova.example").tags(&["Friends"]).added(15),
        person("daniel", "Daniel", "Park").tel("home", "555-0155-22").tags(&["Friends"]).date("birthday", 1999, 11, 11),
        person("ivy", "Ivy", "Chen").tel("mobile", "+1 555 0133").mail("home", "ivy@chen.example").job("Ridgeway University", "Physics", "PhD Student").says("she/her", &["English", "Mandarin"], "Europe/London").likes(&["Astronomy", "Cycling"]).soon("birthday", 44, 27).added(1),
    ]
}

/// Smart lists that come with the test contacts
pub fn smart_lists() -> Vec<SmartList> {
    [("demo-birthdays", "Birthdays This Month", "birthday:30"), ("demo-quiet", "Not Heard From", "has:log quiet:45"), ("demo-abroad", "Family and Friends Abroad", "#Friends has:address -country:\"United Kingdom\" or #Family has:address"), ("demo-nophoto", "People Without a Picture", "is:person no:photo")]
        .map(|(id, name, query)| SmartList { id: id.into(), name: name.into(), query: query.into() })
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::Store;

    #[test]
    fn they_are_made_up_and_cover_the_cases() {
        let all = contacts();
        assert_eq!(all.len(), 48);
        for c in &all {
            assert!(c.sample && c.id.starts_with("demo-"), "{}", c.id);
            assert!(c.emails.iter().all(|e| e.value.ends_with(".example")), "{}", c.id);
            assert!(c.urls.iter().all(|u| u.value.contains(".example")), "{}", c.id);
            assert_eq!(crate::vcard::parse(&crate::vcard::write(c)), vec![c.clone()], "{}", c.id);
        }
        let dir = tempfile::tempdir().unwrap();
        let mut s = Store::open(dir.path()).unwrap();
        all.into_iter().for_each(|c| s.put_unchanged(c).unwrap());
        assert_eq!(s.len(), 48, "no id twice");
        // two are really the same person; Greta and Henrik only share the phone at home
        assert_eq!(s.duplicates().len(), 3, "{:?}", s.duplicates());
        for g in ["favorites", "upcoming", "touch", "companies", "noreach", "nocode", "nolabel", "recent"] {
            assert!(s.count(g) > 1, "{g}: {}", s.count(g));
        }
        for l in smart_lists() {
            let n = s.count_search(&l.query);
            assert!(n > 1 && n < 48, "{}: {n}", l.name);
        }
        assert!(s.companies().len() >= 5);
        // everybody named as a relative is there too
        for c in s.all() {
            for r in &c.relations {
                assert!(s.named(&r.value).is_some(), "{} names {}", c.id, r.value);
            }
        }
    }
}
