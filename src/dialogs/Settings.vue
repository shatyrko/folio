<script setup>
// The settings. What is chosen here counts with OK; buttons that do something (a backup, a sync) do it at once.
import { computed, reactive, ref, watch } from 'vue';
import { call, inApp, openFile, openUrl, saveFile, shell } from '../api.js';
import { dialog, refresh, s, sync } from '../state.js';
import { guard, openDialog, toast } from '../ui.js';
import { ago, cap, clone, daysSince, iso, MAP_NAMES, plural, stamp } from '../words.js';
import Accents from '../components/Accents.vue';
import Dialog from '../components/Dialog.vue';
import Icon from '../components/Icon.vue';
import Num from '../components/Num.vue';
import Pick from '../components/Pick.vue';
import Scroll from '../components/Scroll.vue';
import Set from '../components/Set.vue';
import Suggest from '../components/Suggest.vue';
import Ask from './Ask.vue';
const p = defineProps({ page: String });
const emit = defineEmits(['done']);
const PAGES = [['general', 'General', 'settings'], ['look', 'Appearance', 'palette'], ['google', 'Google Contacts', 'cloud'], ['backups', 'Backups', 'shield']];
const page = ref(p.page ?? 'general'), box = ref(null);
watch(page, () => (box.value.el.scrollTop = 0));
const d = reactive(clone(s.settings)); // what is being chosen
const busy = ref(''), report = ref(null);
const g = computed(() => s.google);

const people = ref([]);
guard(async () => (people.value = (await call('list', { query: { text: '', group: 'people', sort: 'given', family_first: false } })).map((r) => [r.id, r.display])));
const me = computed({ get: () => people.value.find(([id]) => id === d.me)?.[1] ?? '', set: (v) => (d.me = people.value.find(([, n]) => n === v)?.[0] ?? '') });
const KEYS = ['sort_by', 'display_order', 'theme', 'look', 'accent', 'compact', 'striped', 'one_line', 'letters', 'scale', 'text_step', 'narrow', 'me', 'map', 'country_code', 'keep_backups', 'active_template'];

async function ok() {
  if (busy.value) return;
  const was = s.settings, patch = Object.fromEntries(KEYS.filter((k) => d[k] !== was[k]).map((k) => [k, d[k]]));
  const google = Object.fromEntries(['client_id', 'client_secret', 'two_way', 'allow_deletes', 'auto_sync_minutes'].filter((k) => d.google[k] !== was.google[k]).map((k) => [k, d.google[k]]));
  if (Object.keys(google).length) patch.google = google;
  const now = await guard(() => call('settings_patch', { patch }));
  if (!now) return;
  s.settings = now;
  emit('done');
  if ('scale' in patch) shell.zoom(now.scale);
  await guard(() => refresh());
  s.google = (await call('google_status').catch(() => null)) ?? s.google;
  // sending was just switched on: say what would be sent, before anything is
  if (google.two_way && s.google.signed_in) {
    const r = await sync(true);
    if (!r) return;
    const go = await openDialog(Ask, { title: 'Send your changes to Google?', text: `The next sync sends ${r.pushed_new} new, ${r.pushed_updated} changed and ${r.pushed_deleted} deleted contacts to Google. Nothing has been sent yet.`, kind: 'question', buttons: [[undefined, 'Not Now'], [true, 'Sync Now', 'main']] });
    if (go) sync();
  }
}

// ───── Google ─────
const GUIDE = 'https://github.com/shatyrko/folio/blob/main/docs/google-setup.md';
async function connect() {
  busy.value = 'login';
  await guard(async () => {
    const { client_id, client_secret } = d.google;
    s.settings = await call('settings_patch', { patch: { google: { client_id: client_id.trim(), client_secret: client_secret.trim() } } });
    s.google = await call('google_login');
    s.settings = await call('settings');
  });
  busy.value = '';
}
const pending = computed(() => ['two_way', 'allow_deletes'].some((k) => d.google[k] !== s.settings.google[k]));
async function run(dry) {
  busy.value = dry ? 'dry' : 'sync';
  const r = await sync(dry);
  report.value = r ? { ...r, dry } : null;
  busy.value = '';
}
async function disconnect() {
  const yes = await openDialog(Ask, { title: 'Disconnect from Google?', text: 'The contacts stay here and at Google. They are no longer kept the same.', kind: 'question', buttons: [[undefined, 'Cancel', '', 1], [true, 'Disconnect', 'danger']] });
  if (!yes) return;
  await guard(async () => { await call('google_logout'); s.google = await call('google_status'); });
  report.value = null;
}
const AUTO = [[0, 'Never', 'cloud-off'], [15, 'Every 15 Minutes', 'clock'], [30, 'Every 30 Minutes', 'clock'], [60, 'Every Hour', 'clock']];

// ───── backups ─────
const backups = ref([]);
guard(async () => (backups.value = await call('backups')));
const backup = () => guard(async () => (backups.value = await call('backup_now')));
async function back(b) {
  const yes = await openDialog(Ask, { title: `Go back to ${stamp(b.at, true)}?`, text: `The address book becomes what it was then, with ${plural(b.count, 'contact')}. Contacts that are newer go to the Trash. A backup of now is made first.`, kind: 'warning', buttons: [[undefined, 'Cancel', '', 1], [true, 'Restore Backup', 'danger']] });
  if (!yes) return;
  if (await guard(async () => { await call('backup_restore', { at: b.at }); await refresh(true); backups.value = await call('backups'); return true; })) toast('The backup is back. Ctrl+Z takes that back.');
}
const samples = () => guard(async () => {
  if (s.over.samples) {
    const yes = await openDialog(Ask, { title: `Remove ${plural(s.over.samples, 'test contact')}?`, text: 'Your own contacts stay. The test contacts are gone for good, with what you changed in them.', kind: 'question', buttons: [[undefined, 'Cancel', '', 1], [true, 'Remove', 'danger']] });
    if (!yes) return;
    await call('samples_remove');
  } else await call('samples_add');
  s.settings = await call('settings');
  await refresh(true);
});

// ───── all settings ─────
const JSON_ = [{ name: 'Settings', extensions: ['json'] }];
const exportAll = () => guard(async () => { const path = await saveFile('folio-settings.json', 'Settings', 'json'); if (path) { await call('settings_export', { path }); toast(`Written to ${path.split('/').pop()}, without your Google account`); } });
const taken = async (now) => { s.settings = now; Object.assign(d, clone(now)); await shell.zoom(now.scale); await refresh(); };
const importAll = () => guard(async () => { const path = await openFile(JSON_); if (path) await taken(await call('settings_import', { path })); });
const reset = async () => {
  const yes = await openDialog(Ask, { title: 'Start over with the settings?', text: 'Look, sizes and choices become what they were at first. Contacts, labels, smart lists and the Google account stay.', kind: 'question', buttons: [[undefined, 'Cancel', '', 1], [true, 'Start Over', 'danger']] });
  if (yes) await guard(async () => taken(await call('settings_reset')));
};
const fields = async () => { if (await dialog('Fields')) d.active_template = s.settings.active_template; };
const step = (n) => (n > 0 ? `+${n}` : n) + ' pt';
</script>
<template>
  <Dialog title="Settings" css="settings" @done="emit('done')" @enter="ok">
    <div class="set">
      <nav><button v-for="[k, name, icon] in PAGES" :key="k" class="siderow" :class="{ on: page === k }" style="width: 100%" @click="page = k"><Icon :name="icon" /><span class="cut">{{ name }}</span></button></nav>
      <Scroll ref="box"><div class="cards">
        <template v-if="page === 'general'">
          <h3>General</h3>
          <h4>Names</h4>
          <div class="card">
            <Set name="Sort by"><Pick v-model="d.sort_by" :options="[['given', 'First Name', 'user'], ['family', 'Last Name', 'users'], ['company', 'Company', 'building-2'], ['added', 'Date Added', 'calendar'], ['changed', 'Last Changed', 'history'], ['contact', 'Last Contact', 'bell']]" label="Sort by" /></Set>
            <Set name="Show names as"><div class="seg"><button :class="{ on: d.display_order === 'given' }" @click="d.display_order = 'given'">Jane Doe</button><button :class="{ on: d.display_order === 'family' }" @click="d.display_order = 'family'">Doe, Jane</button></div></Set>
            <Set name="This is me" text="Your own card, for the QR code that others scan. It has a small sign in the list."><div style="width: 190px"><Suggest v-model="me" :from="people.map((x) => x[1])" placeholder="Nobody" label="Your own contact" /></div></Set>
          </div>
          <h4>New and changed contacts</h4>
          <div class="card">
            <Set name="Fields of the form" text="A field that is filled in is always shown."><Pick v-model="d.active_template" :options="s.catalog.templates.map((t) => [t.name, t.name, 'sliders'])" label="Fields" /><button class="btn" @click="fields">Choose…</button></Set>
            <Set name="Country code" text="For phone numbers without one, such as 49 for Germany."><div class="field" style="width: 90px; gap: 2px"><span class="small">+</span><input v-model="d.country_code" inputmode="numeric" maxlength="4" aria-label="Country code" /></div></Set>
            <Set name="Show addresses in"><Pick v-model="d.map" :options="Object.entries(MAP_NAMES).map(([k, n]) => [k, n, 'map'])" label="Map" /></Set>
          </div>
          <h4>All settings</h4>
          <div class="card"><Set name="Take them to another computer" text="Without your contacts and your Google account."><button class="btn" @click="importAll">Import…</button><button class="btn" @click="exportAll">Export…</button></Set><Set name="Start over"><button class="btn danger" @click="reset">Start Over…</button></Set></div>
        </template>

        <template v-else-if="page === 'look'">
          <h3>Appearance</h3>
          <h4>Look</h4>
          <div class="card">
            <Set name="Look" :text="s.glass ? '' : 'Glass needs a desktop that can blur what is behind a window.'"><div class="seg"><button :class="{ on: d.look !== 'glass' || !s.glass }" @click="d.look = 'simple'"><Icon name="contrast" />Simple</button><button :class="{ on: d.look === 'glass' && s.glass }" :disabled="!s.glass" @click="d.look = 'glass'"><Icon name="sparkles" />Glass</button></div></Set>
            <Set name="Color theme"><div class="seg"><button v-for="[v, t, i] in [['system', 'Automatic', 'monitor'], ['light', 'Light', 'sun'], ['dark', 'Dark', 'moon']]" :key="v" :class="{ on: d.theme === v }" @click="d.theme = v"><Icon :name="i" />{{ t }}</button></div></Set>
            <Set name="Accent color"><Accents :now="d.accent" @choose="d.accent = $event" /></Set>
          </div>
          <h4>Size</h4>
          <div class="card">
            <Set name="Scale factor" text="The size of the whole app."><Num v-model="d.scale" :min="50" :max="300" :step="5" unit=" %" label="Scale factor in percent" /></Set>
            <Set name="Text size"><div class="seg"><button v-for="n in [-1, 0, 1, 2]" :key="n" :class="{ on: d.text_step === n }" @click="d.text_step = n">{{ n ? step(n) : 'Normal' }}</button></div></Set>
            <Set v-model="d.compact" sw name="Compact" text="Less space between the lines." />
          </div>
          <h4>List</h4>
          <div class="card">
            <Set v-model="d.letters" sw name="Letters between names" />
            <Set v-model="d.one_line" sw name="One-line entries" text="The name and the line below it side by side." />
            <Set v-model="d.striped" sw name="Striped rows" text="In the look Simple." />
          </div>
        </template>

        <template v-else-if="page === 'google'">
          <h3>Google Contacts</h3>
          <template v-if="!g.signed_in">
            <p>Every phone and computer with your Google account can share this address book. You need an OAuth client of your own, which takes a few minutes, once. <button class="link" @click="openUrl(GUIDE)">How to get one</button></p>
            <div class="card">
              <Set name="Client ID"><input v-model="d.google.client_id" class="field" style="width: 320px; flex: none" placeholder="…apps.googleusercontent.com" spellcheck="false" aria-label="Client ID" /></Set>
              <Set name="Client secret"><input v-model="d.google.client_secret" class="field" type="password" style="width: 320px; flex: none" aria-label="Client secret" /></Set>
            </div>
            <div class="line"><button class="btn main" :disabled="!d.google.client_id.trim() || !d.google.client_secret.trim() || !!busy" @click="connect"><Icon name="cloud" />Connect Account</button><span v-if="busy === 'login'" class="line small"><span class="spin"></span>Waiting for the browser…</span></div>
          </template>
          <template v-else>
            <div class="card">
              <Set :name="g.account || 'Your Google account'" :text="g.last_sync ? `Last sync: ${stamp(g.last_sync, true)}` : 'Never synced yet'"><button class="btn danger" @click="disconnect">Disconnect…</button></Set>
              <Set name="Sync by itself" text="While Folio is open."><Pick v-model="d.google.auto_sync_minutes" :options="AUTO" label="Sync by itself" /></Set>
            </div>
            <h4>Your changes</h4>
            <div class="card">
              <Set v-model="d.google.two_way" sw name="Send my changes to Google" text="Off: Folio only reads from Google and never changes anything there. Switch it on once a first sync looks right. You then see what would be sent, and nothing leaves before you say so." />
              <Set v-if="d.google.two_way" v-model="d.google.allow_deletes" sw name="Delete at Google what I delete here" text="Off: deleted contacts stay at Google and come back with the next sync. Google keeps them for 30 days." />
            </div>
            <div class="line"><button class="btn" :disabled="!!busy || pending" @click="run(true)"><Icon name="eye" />Show What Would Happen</button><button class="btn main" :disabled="!!busy || pending" @click="run(false)"><Icon name="sync" />Sync Now</button><span v-if="busy" class="spin"></span><span v-if="pending" class="small">After OK</span></div>
            <div v-if="report" class="note" :style="{ '--tone': report.warnings?.length ? 'var(--c-warn)' : 'var(--c-good)', alignItems: 'flex-start' }"><Icon :name="report.dry ? 'eye' : 'check'" /><div class="grow may"><b>{{ report.dry ? 'Nothing was changed yet' : 'Synced' }}</b><div>From Google: {{ report.pulled_new }} new, {{ report.pulled_updated }} changed, {{ report.pulled_deleted }} removed.</div><div>To Google: {{ report.pushed_new }} new, {{ report.pushed_updated }} changed, {{ report.pushed_deleted }} removed.</div><div v-if="report.conflicts">{{ plural(report.conflicts, 'contact') }} changed on both sides: the one from Google counts, yours is kept in the folder “conflicts”.</div><div v-for="w in report.warnings" :key="w">{{ w }}</div></div></div>
            <p>A backup is made before every sync. Test contacts, the log and reminders never leave this computer.</p>
          </template>
        </template>

        <template v-else>
          <h3>Backups</h3>
          <div class="card">
            <Set name="Keep the last" text="A backup is made before an import, a merge and a sync."><Num v-model="d.keep_backups" :min="1" :max="100" label="How many backups are kept" /></Set>
            <Set name="Make one now"><button class="btn" @click="backup"><Icon name="shield" />Back Up</button></Set>
          </div>
          <h4>Go back to</h4>
          <p v-if="!backups.length">There is no backup yet.</p>
          <div v-else class="card"><Set v-for="b in backups" :key="b.at" :name="stamp(b.at, true)" :text="`${plural(b.count, 'contact')}, ${ago(daysSince(iso(new Date(b.at * 1000))))}`"><button class="btn" @click="back(b)">Restore…</button></Set></div>
          <h4>Test contacts</h4>
          <div class="card"><Set :name="s.over.samples ? `${plural(s.over.samples, 'test contact')} in the address book` : 'Look around with invented contacts'" text="People and companies that do not exist. They are never sent to Google."><button class="btn" :class="{ danger: s.over.samples }" @click="samples"><Icon name="test" />{{ s.over.samples ? 'Remove…' : 'Add' }}</button></Set></div>
        </template>
      </div></Scroll>
    </div>
    <div class="dacts"><button class="btn" @click="emit('done')">Cancel</button><button class="btn main" :disabled="!!busy" @click="ok">OK</button></div>
  </Dialog>
</template>
