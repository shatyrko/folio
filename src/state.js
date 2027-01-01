// What the window knows, and everything that can be done with it.
import { computed, reactive, watch } from 'vue';
import { call, copyText, openFile, openUrl, saveFile, shell } from './api.js';
import { dialogs, guard, later, openDialog, toast } from './ui.js';
import { ACCENTS, asText, cap, clone, EVERY, everyText, LOGS, plural, title } from './words.js';
import Ask from './dialogs/Ask.vue';

export const s = reactive({
  ready: false, broken: '',
  settings: {}, catalog: { fields: [], templates: [] }, over: { labels: [], orgs: [], smart: [] }, google: {},
  view: 'all', query: '', rows: [],
  cur: null, sel: [], page: null, form: null,
  sync: '', // '', 'running', 'done' or 'failed'
  glass: false, // can this desktop blur what is behind a window?
  system: matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light',
  full: false, photos: {},
});
/** What the components can do by name; they set it themselves. */
export const hooks = { search: null, list: null, top: null };

export const look = computed(() => (s.settings.look === 'glass' && s.glass ? 'glass' : 'simple'));
export const theme = computed(() => (['light', 'dark'].includes(s.settings.theme) ? s.settings.theme : s.system));
export const ids = computed(() => (s.sel.length ? s.sel : s.cur ? [s.cur] : []));
export const viewName = computed(() => nameOf(s.view));
const NAMES = { all: 'All Contacts', favorites: 'Favorites', upcoming: 'Upcoming', touch: 'Keep in Touch', recent: 'Recently Added', people: 'People', companies: 'Companies', nolabel: 'Without a Label', duplicates: 'Duplicates', noreach: 'No Phone or Email', nocode: 'No Country Code', trash: 'Trash' };
export function nameOf(view) {
  if (NAMES[view]) return NAMES[view];
  const [kind, rest] = [view.slice(0, view.indexOf(':')), view.slice(view.indexOf(':') + 1)];
  return kind === 'smart' ? s.over.smart.find((l) => l.id === rest)?.name ?? '' : rest;
}
const groupOf = (view) => (view.startsWith('smart:') ? 'search:' + (s.over.smart.find((l) => l.id === view.slice(6))?.query ?? '') : view);

// ───── how it looks ─────
export async function patch(p) {
  Object.assign(s.settings, p);
  const now = await guard(() => call('settings_patch', { patch: p }));
  if (now) s.settings = now;
}
watch(() => [look.value, theme.value, s.settings.accent, s.settings.compact, s.settings.striped, s.settings.one_line, s.settings.text_step], () => {
  const r = document.documentElement, on = (name, v) => (v ? r.setAttribute(name, '') : r.removeAttribute(name));
  r.dataset.look = look.value;
  r.dataset.theme = theme.value;
  r.dataset.accent = ACCENTS.includes(s.settings.accent) ? s.settings.accent : ACCENTS[0];
  on('data-compact', s.settings.compact);
  on('data-striped', s.settings.striped);
  on('data-oneline', s.settings.one_line);
  r.style.setProperty('--step', (s.settings.text_step || 0) + 'pt');
}, { immediate: true });
matchMedia('(prefers-color-scheme: dark)').addEventListener('change', (e) => (s.system = e.matches ? 'dark' : 'light'));

// ───── reading ─────
export async function start() {
  try {
    [s.settings, s.catalog] = [await call('settings'), await call('catalog')];
    if (s.settings.scale !== 100) await shell.zoom(s.settings.scale);
    await refresh(true);
    s.ready = true;
  } catch (e) {
    s.broken = e.message;
  }
  call('google_status').then((g) => (s.google = g), () => {});
}
const offset = () => -new Date().getTimezoneOffset() * 60;
export async function readOverview() {
  s.over = await call('overview', { utc_offset: offset() });
}

let asked = 0, kept = null;
/** Reads the list again. What was just changed stays in it until the view changes, even if it no longer fits. */
export async function readList() {
  const mine = ++asked;
  const q = { text: s.query, group: groupOf(s.view), sort: s.settings.sort_by, family_first: s.settings.display_order === 'family' };
  const rows = await call('list', { query: q });
  if (mine !== asked) return;
  if (kept && !rows.some((r) => r.id === kept)) {
    const at = s.rows.findIndex((r) => r.id === kept);
    const now = at < 0 ? null : (await call('list', { query: { ...q, text: '', group: 'all' } })).find((r) => r.id === kept);
    if (mine !== asked) return;
    if (now) rows.splice(Math.min(at, rows.length), 0, { ...now, section: s.rows[at].section });
  }
  s.rows = rows;
  const there = new Set(rows.map((r) => r.id));
  s.sel = s.sel.filter((id) => there.has(id));
  if (!there.has(s.cur)) {
    s.cur = rows[0]?.id ?? null;
    s.sel = s.cur ? [s.cur] : [];
  }
}
let paged = 0;
export async function readPage() {
  const mine = ++paged, id = s.cur;
  const page = id ? await call('get', { id }).catch(() => null) : null;
  if (mine === paged) s.page = page;
}
/** After a change: everything that may show it. */
export async function refresh(first = false) {
  await readOverview();
  await readList();
  await readPage();
  if (first) hooks.top?.();
}
/** Changes something and shows what it became. `stay`: this contact stays in the list. */
export async function change(name, args, stay = s.cur) {
  return guard(async () => {
    const r = await call(name, args);
    kept = stay;
    await refresh();
    return r;
  });
}

export async function photo(id, updated) {
  const key = id + ':' + updated;
  if (!(key in s.photos)) {
    s.photos[key] = '';
    s.photos[key] = (await call('photo', { id }).catch(() => '')) || '';
  }
}

// ───── where you are ─────
/** May the form be left? Asks one question when something in it would be lost. */
export async function leave() {
  if (!s.form) return true;
  if (s.form.changed()) {
    const a = await openDialog(Ask, { title: `Save the changes to “${title(s.form.c) || 'New Contact'}”?`, text: 'They are lost when you leave without saving.', kind: 'question', buttons: [['discard', 'Discard', 'danger'], [undefined, 'Cancel'], ['save', 'Save', 'main']] });
    if (a === 'save') return saveForm();
    if (a !== 'discard') return false;
  }
  s.form = null;
  return true;
}

export async function go(view) {
  if (!(await leave())) return;
  kept = null;
  if (view === s.view) s.query = ''; // a click on the chosen line: back to all of it
  s.view = view;
  s.cur = null;
  await guard(async () => (await readList(), await readPage()));
  hooks.top?.();
}
export const search = later(() => guard(async () => {
  kept = null;
  await readList();
  await readPage();
  hooks.top?.();
}), 60);

const slowPage = later(readPage, 90);
/** Chooses a row. `how`: 'one', 'add' (Ctrl) or 'to' (Shift). `fast`: a key is held, the page comes where it stops. */
export async function choose(id, how = 'one', fast = false) {
  if (s.form && !(await leave())) return;
  if (how === 'add') {
    s.sel = s.sel.includes(id) ? s.sel.filter((x) => x !== id) : [...s.sel, id];
    s.cur = s.sel.includes(id) ? id : s.sel.at(-1) ?? null;
  } else if (how === 'to') {
    const [a, b] = [s.rows.findIndex((r) => r.id === (s.from ?? s.cur)), s.rows.findIndex((r) => r.id === id)];
    s.sel = s.rows.slice(Math.min(a, b), Math.max(a, b) + 1).map((r) => r.id);
    s.cur = id;
  } else {
    s.sel = [id];
    s.cur = id;
  }
  if (how !== 'to') s.from = s.cur;
  if (fast) slowPage();
  else slowPage.now();
}
export function move(step, how = 'one', fast = false) {
  const i = s.rows.findIndex((r) => r.id === s.cur);
  const to = Math.max(0, Math.min(s.rows.length - 1, i + step));
  if (s.rows[to]) choose(s.rows[to].id, how, fast);
  hooks.list?.(s.rows[to]?.id);
}
export function chooseAll() {
  s.sel = s.rows.map((r) => r.id);
}
/** Shows a contact, wherever it is. */
export async function show(id) {
  if (!(await leave())) return;
  if (!s.rows.some((r) => r.id === id)) {
    [s.view, s.query, kept] = ['all', '', null];
  }
  s.cur = id;
  s.sel = [id];
  await guard(async () => (await readList(), await readPage()));
  hooks.list?.(id);
}

// ───── the form ─────
export const EMPTY = {
  id: '', name: { prefix: '', given: '', middle: '', family: '', suffix: '', maiden: '', phonetic_given: '', phonetic_middle: '', phonetic_family: '' }, nicknames: [], orgs: [], phones: [], emails: [], urls: [], ims: [], social: [], addresses: [], dates: [],
  relations: [], keys: [], notes: '', photo: null, gender: '', pronouns: '', languages: [], timezone: '', geo: '', interests: [], categories: [], favorite: false, kind: '', custom: [], log: [], every_days: 0, sample: false, extra: [], created: 0, updated: 0,
};
/** A contact without empty lines, as it is saved. */
export function tidy(c) {
  c = clone(c);
  for (const k of ['phones', 'emails', 'urls', 'ims', 'social', 'relations', 'keys', 'custom']) {
    c[k] = c[k].map((x) => ({ ...x, value: x.value.trim(), label: x.label.trim() })).filter((x) => x.value);
  }
  for (const k of ['nicknames', 'languages', 'interests', 'categories']) c[k] = [...new Set(c[k].map((x) => x.trim()).filter(Boolean))];
  for (const k of Object.keys(c.name)) c.name[k] = c.name[k].trim();
  c.orgs = c.orgs.filter((o) => o.company || o.department || o.title);
  c.addresses = c.addresses.filter((a) => a.po_box || a.extended || a.street || a.city || a.region || a.postcode || a.country);
  c.dates = c.dates.filter((d) => d.month && d.day);
  return c;
}
function openForm(c, isNew) {
  const was = JSON.stringify(tidy(c));
  const form = { c: clone(c), isNew, bad: null, changed: () => JSON.stringify(tidy(form.c)) !== was };
  s.form = form;
  form.c = s.form.c; // the one that the fields change
}
export async function edit() {
  if (s.form || !s.page || s.page.deleted || ids.value.length > 1 || s.view === 'duplicates') return;
  openForm(s.page.contact, false);
}
export async function create(preset = {}) {
  if (!(await leave())) return;
  const c = { ...clone(EMPTY), ...preset };
  // it gets what the view says: made in “Work”, it is labelled Work
  if (s.view.startsWith('label:')) c.categories = [...c.categories, s.view.slice(6)];
  if (s.view.startsWith('company:') && !c.orgs.length) c.orgs = [{ company: s.view.slice(8), department: '', title: '', phonetic: '' }];
  if (s.view === 'favorites') c.favorite = true;
  if (s.view === 'companies') c.kind = 'org';
  openForm(c, true);
  if (Object.keys(preset).length) s.form.changed = () => true; // it was made from something: do not lose it
}
export async function duplicate() {
  if (!s.page || s.page.deleted) return;
  const c = clone(s.page.contact);
  Object.assign(c, { id: '', log: [], created: 0, updated: 0, extra: [], sample: false });
  if (!(await leave())) return;
  openForm(c, true);
  s.form.changed = () => true;
}
export async function saveForm() {
  const f = s.form;
  const c = tidy(f.c);
  if (!title(c) || title(c) === 'Unnamed') {
    f.bad = { field: 'name.given', text: 'Give it a name, a company, a phone number or an email address.' };
    return false;
  }
  const mail = c.emails.find((e) => !/^\S+@\S+$/.test(e.value));
  if (mail) {
    f.bad = { field: 'emails', text: `“${mail.value}” is not an email address.` };
    return false;
  }
  const saved = await guard(() => call('save', { contact: c }));
  if (!saved) return false;
  s.form = null;
  kept = saved.id;
  const fresh = f.isNew;
  s.cur = saved.id;
  s.sel = [saved.id];
  await guard(async () => {
    await readOverview();
    await readList();
    // a new one is always in sight: if it does not fit here, All Contacts is shown
    if (s.cur !== saved.id) {
      [s.view, s.query] = ['all', ''];
      s.cur = saved.id;
      s.sel = [saved.id];
      await readList();
    }
    await readPage();
  });
  if (fresh) hooks.list?.(saved.id);
  return true;
}
export async function cancelForm() {
  if (s.form?.changed() && !(await leave())) return;
  s.form = null;
}

// ───── what can be done with contacts ─────
export const about = (list) => (list.length === 1 ? `“${s.rows.find((r) => r.id === list[0])?.display || title(s.page?.contact ?? EMPTY)}”` : plural(list.length, 'contact'));
export const favorite = (list = ids.value) => {
  const on = !list.every((id) => s.rows.find((r) => r.id === id)?.favorite);
  return change('favorite', { ids: list, on });
};
export async function remove(list = ids.value) {
  if (!list.length || s.form) return;
  if (s.view === 'trash') return purge(list);
  const ok = await openDialog(Ask, { title: `Move ${about(list)} to the Trash?`, text: `${list.length === 1 ? 'It stays' : 'They stay'} there for 30 days. Ctrl+Z brings ${list.length === 1 ? 'it' : 'them'} back at once.`, kind: 'question', buttons: [[undefined, 'Cancel', '', 1], [true, 'Move to Trash', 'danger']] });
  if (!ok) return;
  // the next one is chosen, so that you can go on
  const at = s.rows.findIndex((r) => r.id === list[0]);
  const next = s.rows.slice(at).find((r) => !list.includes(r.id)) ?? s.rows.slice(0, at).reverse().find((r) => !list.includes(r.id));
  await guard(() => call('delete', { ids: list }));
  s.cur = next?.id ?? null;
  s.sel = s.cur ? [s.cur] : [];
  await change('overview', { utc_offset: offset() }, null);
}
export async function purge(list) {
  const ok = await openDialog(Ask, { title: `Delete ${about(list)} for good?`, text: 'This cannot be taken back. Earlier versions are deleted too.', kind: 'warning', buttons: [[undefined, 'Cancel', '', 1], [true, 'Delete for Good', 'danger']] });
  if (ok) await change('purge', { ids: list }, null);
}
export async function emptyTrash() {
  const ok = await openDialog(Ask, { title: 'Empty the Trash?', text: `${plural(s.over.trash, 'contact')} will be deleted for good. This cannot be taken back.`, kind: 'warning', buttons: [[undefined, 'Cancel', '', 1], [true, 'Empty Trash', 'danger']] });
  if (ok) await change('empty_trash', {}, null);
}
export const restore = (list = ids.value) => change('restore', { ids: list }, null);
async function step(name) {
  if (s.form || dialogs.length) return;
  const r = await change(name, {}, null);
  if (!r) return;
  toast(`${name === 'undo' ? 'Taken back' : 'Done again'}: ${r.name}`);
  const id = r.ids.find((i) => s.rows.some((x) => x.id === i));
  if (id) (await choose(id), hooks.list?.(id));
}
export const undo = () => step('undo');
export const redo = () => step('redo');

export async function copy(text) {
  await copyText(text);
}
export const copyContacts = async (list = ids.value) => {
  const all = [];
  for (const id of list) all.push(asText((await call('get', { id })).contact));
  await copyText(all.join('\n\n'));
};
export const open = (url) => guard(() => openUrl(url));
export const write = async (list = ids.value) => {
  const to = [];
  for (const id of list) {
    const c = (await call('get', { id })).contact;
    const e = c.emails.find((x) => x.pref) ?? c.emails[0];
    if (e) to.push(e.value);
  }
  if (!to.length) return toast('None of them has an email address', true);
  // several people who may not know each other: nobody sees the others
  open(list.length > 1 ? `mailto:?bcc=${to.map(encodeURIComponent).join(',')}` : `mailto:${to[0]}`);
};

export async function exportTo(format, list = null) {
  const one = list?.length === 1 ? s.rows.find((r) => r.id === list[0])?.display.replace(/[/\\:]/g, '-') : null;
  const [name, ext] = { vcf: ['vCard', 'vcf'], csv: ['Table', 'csv'], ics: ['Calendar', 'ics'] }[format];
  const path = await saveFile(`${one || (format === 'ics' ? 'birthdays' : 'contacts')}.${ext}`, name, ext);
  if (!path) return;
  const n = await guard(() => call('export', { path, format, ids: list }));
  if (n != null) toast(`${plural(n, 'contact')} written to ${path.split('/').pop()}`);
}
export async function importFrom(path) {
  path ??= await openFile();
  if (!path || !(await leave())) return;
  const rows = await guard(() => call('import_look', { path }));
  if (!rows) return;
  if (!rows.length) return toast('No contacts were found in that file', true);
  const Import = (await import('./dialogs/Import.vue')).default;
  const got = await openDialog(Import, { path, rows });
  if (got?.length) {
    [s.view, s.query, kept] = [got.length > 1 ? 'recent' : 'all', '', null];
    s.cur = got[0];
    s.sel = [got[0]];
    await guard(() => refresh());
    hooks.list?.(got[0]);
  }
}

// ───── Google ─────
let back;
export async function sync(dry = false) {
  if (s.sync === 'running') return;
  clearTimeout(back);
  s.sync = 'running';
  const begun = Date.now();
  try {
    const r = await call('google_sync', { dryRun: dry });
    // the round that runs is always finished
    await new Promise((f) => setTimeout(f, Math.max(0, 750 - (Date.now() - begun))));
    s.sync = 'done';
    s.google = await call('google_status');
    if (!dry) await refresh();
    r.warnings?.length && !dry && toast(r.warnings[0], true);
    return r;
  } catch (e) {
    s.sync = 'failed';
    toast(e.message, true);
  } finally {
    back = setTimeout(() => (s.sync = ''), s.sync === 'failed' ? 4000 : 1200);
  }
}

// ───── menus that are needed in more than one place ─────
const logged = (kind) => async (list) => {
  const Log = (await import('./dialogs/Log.vue')).default;
  const entry = await openDialog(Log, { kind, who: about(list) });
  if (entry) await change('log_add', { ids: list, entry });
};
export const labelItems = (list) => () => {
  const has = (l) => list.filter((id) => (id === s.page?.contact.id ? s.page.contact.categories : labelsOf[id] ?? []).includes(l)).length;
  return [
    { input: 'New label…', icon: 'plus', run: (t) => setLabel(list, t, true) },
    ...s.over.labels.map((l) => ({ text: l.name, icon: 'tag', color: 'teal', checked: has(l.name) === list.length, keep: true, run: () => setLabel(list, l.name, has(l.name) !== list.length) })),
  ];
};
// which labels the chosen ones have (the list does not say it)
const labelsOf = reactive({});
export async function readLabels(list) {
  for (const id of list) labelsOf[id] = (await call('get', { id }).catch(() => null))?.contact.categories ?? [];
}
export async function setLabel(list, label, on) {
  if (!label.trim()) return;
  await change('label', { ids: list, label, on });
  await readLabels(list);
}
export const touchItems = (list, now) => [
  { text: 'Off', icon: 'bell-off', checked: !now, run: () => change('touch', { ids: list, days: 0 }) }, '-',
  ...EVERY.map(([d, t]) => ({ text: t, icon: 'bell', checked: now === d, run: () => change('touch', { ids: list, days: d }) })),
  ...(now && !EVERY.some(([d]) => d === now) ? [{ text: everyText(now), icon: 'bell', checked: true }] : []),
];
export const logItems = (list) => Object.entries(LOGS).map(([k, [icon, text]]) => ({ text: text + '…', icon, run: () => logged(k)(list) }));
const exports = (list) => [
  { text: 'vCard…', icon: 'user', run: () => exportTo('vcf', list) }, { text: 'Table for Google or Outlook (CSV)…', icon: 'rows', run: () => exportTo('csv', list) }, { text: 'Birthdays for a Calendar…', icon: 'calendar', run: () => exportTo('ics', list) },
];
export const exportItems = exports;

export async function largeView(props) {
  openDialog((await import('./dialogs/Large.vue')).default, props);
}
export const qr = async (id) => {
  const text = await guard(() => call('vcard', { id }));
  if (text) largeView({ qr: text, text: '', name: s.rows.find((r) => r.id === id)?.display ?? title(s.page.contact), hint: 'Scan it with the camera of a phone to save this contact' });
};

/** The menu “⋯” of a contact, also with a right click in the list; for several it says what goes for all. */
export function contactItems(list = ids.value) {
  const one = list.length === 1, c = s.page?.contact.id === list[0] ? s.page.contact : null;
  if (s.view === 'trash') return [{ text: 'Restore', icon: 'undo', run: () => restore(list) }, '-', { text: 'Delete for Good…', icon: 'trash', bad: true, keys: 'Del', run: () => purge(list) }];
  const fav = list.every((id) => s.rows.find((r) => r.id === id)?.favorite);
  const org = list.every((id) => s.rows.find((r) => r.id === id)?.is_org);
  return [
    one && { text: 'Edit', icon: 'pencil', keys: 'Ctrl+E', run: edit },
    one && { text: 'Duplicate', icon: 'duplicate', keys: 'Ctrl+D', run: duplicate },
    one && '-',
    { text: fav ? 'Remove from Favorites' : 'Add to Favorites', icon: 'star', color: 'yellow', run: () => favorite(list) },
    { text: 'Labels', icon: 'tag', color: 'teal', sub: labelItems(list), before: () => readLabels(list) },
    { text: 'Keep in Touch', icon: 'bell', color: 'green', sub: touchItems(list, one ? c?.every_days : undefined) },
    { text: 'Log a Contact', icon: 'notebook-pen', sub: logItems(list) },
    { text: org ? 'Turn into a Person' : one ? 'Turn into a Company' : 'Turn into Companies', icon: org ? 'user' : 'building-2', run: () => change('kind', { ids: list, org: !org }) },
    !one && list.length < 10 && { text: 'Merge into One…', icon: 'merge', run: () => mergeChosen(list) },
    '-',
    { text: one ? 'Write an Email' : 'Write an Email to All', icon: 'mail', run: () => write(list) },
    { text: 'Copy as Text', icon: 'copy', keys: 'Ctrl+C', run: () => copyContacts(list) },
    one && { text: 'Show QR Code', icon: 'qr', run: () => qr(list[0]) },
    { text: 'Export', icon: 'upload', sub: exports(list) },
    one && !org && { text: 'This Is Me', icon: 'user-check', checked: s.settings.me === list[0], run: () => patch({ me: s.settings.me === list[0] ? '' : list[0] }) },
    '-',
    { text: 'Move to Trash…', icon: 'trash', bad: true, keys: 'Del', run: () => remove(list) },
  ];
}
export async function mergeChosen(list) {
  const look = await guard(() => call('same', { ids: list }));
  if (!look) return;
  const names = look.contacts.map((c) => `“${title(c)}”`).join(', ');
  const ok = await openDialog(Ask, { title: `Merge ${plural(list.length, 'contact')} into one?`, text: `${names} become “${title(look.merged)}”. Nothing is lost: every number, address and note is kept. Ctrl+Z takes it back.`, kind: 'question', buttons: [[undefined, 'Cancel'], [true, 'Merge', 'main', 1]] });
  if (ok) await merge(list);
}
export async function merge(list) {
  const c = await guard(() => call('merge', { ids: list }));
  if (!c) return;
  s.sel = [];
  if (s.view !== 'duplicates') (s.cur = c.id), (s.sel = [c.id]);
  await change('overview', { utc_offset: offset() }, s.view === 'duplicates' ? null : c.id);
}

export async function newLabel() {
  const Name = (await import('./dialogs/Name.vue')).default;
  const name = await openDialog(Name, { title: 'New Label', label: 'Name', ok: 'Create', work: (label) => call('label_new', { label }) });
  if (name) await guard(readOverview);
}
export async function renameLabel(from) {
  const Name = (await import('./dialogs/Name.vue')).default;
  const to = await openDialog(Name, { title: 'Rename Label', label: 'Name', value: from, ok: 'Rename', work: (to) => call('label_rename', { from, to }) });
  if (!to) return;
  if (s.view === 'label:' + from) s.view = 'label:' + to;
  await guard(() => refresh());
}
export async function deleteLabel(l) {
  const ok = await openDialog(Ask, { title: `Delete the label “${l.name}”?`, text: l.count ? `${plural(l.count, 'contact')} will lose it. The contacts stay.` : 'No contact has it.', kind: 'question', buttons: [[undefined, 'Cancel', '', 1], [true, 'Delete Label', 'danger']] });
  if (!ok) return;
  if (s.view === 'label:' + l.name) s.view = 'all';
  await change('label_rename', { from: l.name, to: '' }, null);
}
export async function editSmart(list = { id: '', name: '', query: s.query }) {
  const Smart = (await import('./dialogs/Smart.vue')).default;
  const made = await openDialog(Smart, { list });
  if (!made) return;
  await guard(readOverview);
  if (s.view === 'smart:' + made.id) await guard(() => refresh());
  else await go('smart:' + made.id);
}
export async function deleteSmart(l) {
  const ok = await openDialog(Ask, { title: `Delete the smart list “${l.name}”?`, text: 'Only the list goes. The contacts stay.', kind: 'question', buttons: [[undefined, 'Cancel', '', 1], [true, 'Delete List', 'danger']] });
  if (!ok) return;
  if (s.view === 'smart:' + l.id) s.view = 'all';
  await change('smart_delete', { id: l.id }, null);
}
export const settings = async (page) => {
  if (!(await leave())) return;
  openDialog((await import('./dialogs/Settings.vue')).default, { page });
};
export const dialog = async (name, props) => openDialog((await DIALOGS[name]()).default, props);
const DIALOGS = {
  Scale: () => import('./dialogs/Scale.vue'), About: () => import('./dialogs/About.vue'), Keys: () => import('./dialogs/Keys.vue'), Quick: () => import('./dialogs/Quick.vue'), Codes: () => import('./dialogs/Codes.vue'), Versions: () => import('./dialogs/Versions.vue'), Fields: () => import('./dialogs/Fields.vue'), Crop: () => import('./dialogs/Crop.vue'),
};
export { cap };
