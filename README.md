<p align="center"><img src="src-tauri/icons/icon.svg" width="96" alt="Folio"></p>

# Folio

A fast, modern address book for Linux that syncs with **Google Contacts**. Built with Rust, Tauri 2 and Vue 3.

Folio is for people whose contacts live on many devices (iPhone, iPad, Mac, Android, two Linux laptops…) and who want one
address book they own: plain files on disk, Google as the shared hub, no extra services.

<p align="center"><img src="docs/screenshots/contact-dark.png" width="860" alt="Folio: a contact, dark theme"></p>

*The pictures show invented people only.*

## What it does

**Your data**

- **Plain files.** One `.vcf` file per contact in `~/.local/share/folio/contacts`. Back it up with `cp`, read it with anything.
- **Undo and redo** for everything that changes the address book, a **Trash** for 30 days, **earlier versions** of every contact,
  and **backups** you can go back to. One is made before every import, merge and sync.
- **Import and export**: vCard 2.1, 3.0 and 4.0, tables (CSV, also the ones of Google and Outlook) and the dates as a calendar
  (ICS). An import shows first what is new, what is here already and what would be added to whom. Unknown vCard lines are kept
  as they were.
- **Google Contacts** with your own OAuth client. The first sync only reads; writing back to Google is a switch you turn on once
  the result looks right. See [docs/google-setup.md](docs/google-setup.md).

**Contacts**

- **More than 30 fields**: names with title, middle, maiden and phonetic name, nicknames, companies and jobs, phones, emails,
  addresses, websites, messengers, social profiles, keys, birthday, anniversary and other dates, related people, pronouns,
  languages, time zone (with the time there now), location, interests, notes, and fields of your own. **Templates** choose which
  ones the form shows; a field that holds data is never hidden.
- **New from text**: paste a signature or a message and Folio finds the name, phone, email, address and company.
- **Pictures** from a file, from the clipboard or dropped on the form, with a crop; or an emoji on a color.
- Call, write, open a chat, a map or a website from the page. A phone number in **large letters**, and a contact as a **QR code**.
- **Related people and companies are linked**: a company shows who works there, a person shows family and colleagues.

**Order**

- **Labels**, favorites, people and companies, and **smart lists**: saved searches that fill themselves.
- **Search** that ignores accents, finds phone numbers however they are written, and understands `#Friends`, `at:Northwind`,
  `no:photo`, `birthday:30`, `quiet:90`, `or` and `-word`. F1 in the search shows everything.
- **Upcoming** birthdays and dates, and **Keep in Touch**: a reminder for every contact, with a small log of when you last spoke.
- **Duplicates** with a merge in which you see and choose the result. Lists of contacts without a phone or email, and of numbers
  without a country code, with a tool that adds it.
- Choose several contacts to label, export, merge or delete them together. Drag a contact onto a label.

**Looks**

- Two looks, **Simple** and **Glass**, each light and dark, with ten accent colors, a scale factor, text sizes and a compact view.
  Everything counts at once, without a restart. Glass needs a Wayland desktop that can blur what is behind a window
  (`ext-background-effect-v1`).
- Everything works with the keyboard: main menu > Keyboard Shortcuts.

## Pictures

| | |
|---|---|
| ![The form](docs/screenshots/editor-dark.png) | ![Upcoming](docs/screenshots/upcoming-dark.png) |
| The form shows the fields of the template. “Add Field” brings any other. | Upcoming birthdays and dates. |
| ![Glass, light](docs/screenshots/glass-light.png) | ![Glass, dark](docs/screenshots/glass-dark.png) |
| The look Glass, light. | The look Glass, dark. |
| ![Simple, light](docs/screenshots/contact-light.png) | ![Settings](docs/screenshots/settings-dark.png) |
| The look Simple, light. | Settings. |

## Install

```bash
git clone https://github.com/shatyrko/folio && cd folio
tools/install.sh          # builds and installs ~/.local/bin/folio + a launcher entry
```

Needs Rust, Node.js and the Tauri 2 libraries (on Arch: `webkit2gtk-4.1 gtk3 libsoup3`).

To look around first, click **Add Test Contacts** in the empty address book: 48 people and companies that do not exist. They are
marked, they are never sent to Google, and Settings > Backups removes them again without touching your own contacts.

## Develop

```bash
npm install
cargo test -p folio-core              # the engine: files, search, import, merge, Google mapping and sync
cargo run -p folio-core --example serve &   # the engine for the browser, with the test contacts in a temporary folder
npm run dev                          # the interface in a browser
cargo run -p folio-core --example demo -- /tmp/folio-demo
npm run build && FOLIO_DATA_DIR=/tmp/folio-demo cargo run -p folio --features custom-protocol   # the real app on test contacts
```

Layout: `crates/folio-core` (the engine: everything the app can do is a command in `commands.rs`), `src-tauri` (a thin shell:
window, blur, Google sign-in), `src` (the interface, Vue), `docs`, `tools`.

## Data and privacy

Everything stays on your computer. The only network traffic is to Google when you sign in and sync. The Google refresh
token is kept in the system keyring (Secret Service); the OAuth client secret you create is stored in
`~/.config/folio/settings.json`, readable only by you.

## License

GPL-3.0-or-later.
