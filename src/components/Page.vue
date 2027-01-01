<script setup>
import { computed, markRaw, ref, watch } from 'vue';
import { call } from '../api.js';
import { change, chooseAll, contactItems, copy, create, dialog, edit, favorite, go, ids, importFrom, labelItems, largeView, logItems, open, purge, readLabels, remove, restore, s, setLabel, show, touchItems } from '../state.js';
import { contextMenu, guard, openMenu, toast } from '../ui.js';
import { aboutDate, addressText, ago, cap, CHATS, daysSince, everyText, formatDate, inDays, localTime, LOGS, MAP_NAMES, mapUrl, onDay, plural, socialUrl, stamp, title, webUrl } from '../words.js';
import Face from './Face.vue';
import Ib from './Ib.vue';
import Icon from './Icon.vue';
import Merge from './Merge.vue';
import Scroll from './Scroll.vue';

const p = computed(() => s.page);
const c = computed(() => p.value?.contact);
const many = computed(() => s.sel.length > 1);
const row = computed(() => s.rows.find((r) => r.id === s.cur));
const box = ref(null), copied = ref('');
watch(() => c.value?.id, () => box.value && (box.value.el.scrollTop = 0));
let timer;
function take(key, text) {
  copy(text);
  copied.value = key;
  clearTimeout(timer);
  timer = setTimeout(() => (copied.value = ''), 1000);
}
const bare = (v) => v.replace(/[^\d+]/g, '');

// every row of the page: { key, name, text, sub, url, to (a contact), view, face, acts: [icon, words, what it does, or a menu], copy }
const sections = computed(() => {
  const x = c.value;
  if (!x) return [];
  const reach = [], work = [], dates = [], people = [], about = [], own = [];
  const label = (l, other) => cap(l.label) || other;
  x.phones.forEach((l, i) => l.value && reach.push({ key: 'p' + i, name: label(l, 'Phone'), text: l.value, acts: [
    ['message-circle', 'Send a message', null, [{ text: 'Text Message (SMS)', icon: 'message-square', run: () => open('sms:' + bare(l.value)) }, { text: 'Signal', icon: 'message-circle', run: () => open(CHATS.Signal(l.value)) }, { text: 'WhatsApp', icon: 'message-circle', run: () => open(CHATS.WhatsApp(l.value)) }, { text: 'Telegram', icon: 'send', run: () => open(CHATS.Telegram(bare(l.value))) }]],
    ['phone', 'Call', () => open('tel:' + bare(l.value))], ['large', 'Large view', () => largeView({ text: l.value, name: title(x), hint: label(l, 'Phone') })]] }));
  x.emails.forEach((l, i) => l.value && reach.push({ key: 'e' + i, name: label(l, 'Email'), text: l.value, url: 'mailto:' + l.value, acts: [['mail', 'Write an email', () => open('mailto:' + l.value)]] }));
  x.ims.forEach((l, i) => { const u = l.value && (CHATS[l.label]?.(l.value) ?? ''); l.value && reach.push({ key: 'i' + i, name: l.label || 'Messenger', text: l.value, url: u, acts: u ? [['message-circle', `Open in ${l.label}`, () => open(u)]] : [] }); });
  x.addresses.forEach((a, i) => { const t = addressText(a); t && reach.push({ key: 'a' + i, name: label(a, 'Address'), text: t, acts: [['map', `Show in ${MAP_NAMES[s.settings.map] ?? 'a map'}`, () => open(mapUrl(t, s.settings.map))]] }); });
  x.urls.forEach((l, i) => { const u = l.value && webUrl(l.value); l.value && reach.push({ key: 'u' + i, name: label(l, 'Website'), text: l.value.replace(/^https?:\/\//, ''), url: u, copy: l.value, acts: u ? [['external', 'Open', () => open(u)]] : [] }); });
  x.social.forEach((l, i) => { const u = l.value && socialUrl(l.label, l.value); l.value && reach.push({ key: 's' + i, name: label(l, 'Profile'), text: l.value, url: u, acts: u ? [['external', 'Open', () => open(u)]] : [] }); });
  x.orgs.forEach((o, i) => {
    const t = [o.title, o.department].filter(Boolean).join(' · ');
    if (x.kind === 'org' && o.company === title(x) && !t) return;
    const known = s.over.orgs.some((k) => k.name === o.company);
    (t || o.company) && work.push({ key: 'o' + i, name: o.company ? 'Company' : 'Job', text: o.company || t, sub: o.company && t, view: known ? 'company:' + o.company : '', acts: [] });
  });
  for (const [i, d] of x.dates.entries()) d.month && dates.push({ key: 'd' + i, name: cap(d.label) || 'Date', text: formatDate(d), sub: aboutDate(d), acts: [] });
  x.relations.forEach((l, i) => l.value && people.push({ key: 'r' + i, name: label(l, 'Related'), text: l.value, to: p.value.related[i], face: true, acts: [] }));
  // what somebody else says about this one, when it is not said here already
  p.value.named_by.filter((n) => !p.value.related.includes(n.id)).forEach((n) => people.push({ key: 'n' + n.id, name: `${cap(n.label) || 'Related'} of`, text: n.display, to: n.id, face: true, acts: [] }));
  const nm = x.name, say = [nm.phonetic_given, nm.phonetic_middle, nm.phonetic_family].filter(Boolean).join(' ');
  const add = (key, name, text, sub, more) => text && about.push({ key, name, text, sub, acts: [], ...more });
  add('nick', 'Nickname', x.nicknames.filter(Boolean).join(', '));
  add('say', 'Pronounced', say);
  add('maiden', 'Maiden name', nm.maiden);
  add('pron', 'Pronouns', x.pronouns);
  add('gender', 'Gender', x.gender);
  add('lang', 'Languages', x.languages.join(', '));
  add('zone', 'Local time', x.timezone && (localTime(x.timezone) || x.timezone), x.timezone && x.timezone.replace(/_/g, ' '));
  add('geo', 'Location', x.geo, '', { acts: [['map', 'Show on a map', () => open(mapUrl(x.geo, s.settings.map))]] });
  add('likes', 'Interests', x.interests.join(', '));
  x.keys.forEach((l, i) => l.value && about.push({ key: 'k' + i, name: l.label || 'Key', text: l.value, acts: [] }));
  x.custom.forEach((l, i) => l.value && own.push({ key: 'c' + i, name: l.label || 'Other', text: l.value, acts: [] }));
  return [['', [...reach, ...work]], ['Dates', dates], ['People', people], ['About', about], ['Notes', []], ['Custom fields', own]].map(([name, rows]) => ({ name, rows })).filter((g) => g.rows.length || (g.name === 'Notes' && x.notes));
});
const nothing = computed(() => c.value && !sections.value.length && !c.value.log.length);
const rowMenu = (r) => [
  ...(r.to ? [{ text: `Show ${r.text}`, icon: 'user', run: () => show(r.to) }] : []), ...(r.view ? [{ text: 'Show Everybody There', icon: 'building', run: () => go(r.view) }] : []),
  ...r.acts.flatMap(([icon, text, run, menu]) => menu ?? [{ text, icon, run }]), '-', { text: 'Copy', icon: 'copy', run: () => take(r.key, r.copy ?? r.text) }];
const follow = (r) => (r.to ? show(r.to) : r.view ? go(r.view) : open(r.url));

const pale = computed(() => {
  const x = c.value;
  if (p.value.deleted) return { tone: 'var(--c-warn)', icon: 'trash', text: `In the Trash. It will be deleted for good ${p.value.days_left != null ? inDays(p.value.days_left) : 'soon'}.` };
  if (s.view === 'nocode') return { tone: 'var(--c-warn)', icon: 'hash', text: 'Without a country code a number cannot be called from another country, and messengers do not find it.', act: ['Add Country Codes…', () => dialog('Codes').then((ok) => ok && change('overview', {}, null))] };
  if (s.view === 'noreach') return { tone: 'var(--c-warn)', icon: 'phone-off', text: 'There is no phone number and no email address here.', act: ['Add One', edit] };
  if (p.value.due != null && p.value.due <= 0) return { tone: 'var(--c-good)', icon: 'bell-ring', text: `Time to get in touch: ${x.log.some((l) => l.kind !== 'note') ? `the last contact was ${ago(p.value.last_contact)}` : 'there was no contact yet'}.`, act: ['Log a Contact', null, () => logItems([x.id])] };
  return null;
});
const shownLog = ref(5);
watch(() => c.value?.id, () => (shownLog.value = 5));
const typeMenu = () => [{ text: 'Person', icon: 'user', color: 'violet', chosen: c.value.kind !== 'org', run: () => change('kind', { ids: [c.value.id], org: false }) }, { text: 'Company', icon: 'building-2', color: 'orange', chosen: c.value.kind === 'org', run: () => change('kind', { ids: [c.value.id], org: true }) }];
const labels = (e, list) => (readLabels(list), openMenu(e.currentTarget, labelItems(list)));
const samples = () => guard(async () => { await call('samples_add'); await go('all'); const { refresh } = await import('../state.js'); await refresh(true); toast('48 invented people and companies are here now. Settings → Backups removes them again.'); });
</script>
<template>
  <section class="page" aria-label="Contact">
    <!-- several chosen -->
    <template v-if="many">
      <div class="pagetop topline" data-drag><span class="ptitle cut" style="margin: 0">{{ plural(s.sel.length, 'contact') }} selected</span><span class="grow"></span><button class="btn" @click="s.sel = [s.cur]">Clear Selection</button></div>
      <Scroll><div class="inner">
        <div class="people"><button v-for="id in s.sel.slice(0, 4)" :key="id" class="chip" @click="show(id)"><Face :row="s.rows.find((r) => r.id === id)" /><span class="cut">{{ s.rows.find((r) => r.id === id)?.display }}</span></button><span v-if="s.sel.length > 4" class="line small">… and {{ s.sel.length - 4 }} more</span></div>
        <div class="col" style="gap: 8px; align-items: flex-start">
          <template v-if="s.view === 'trash'"><button class="btn" @click="restore()"><Icon name="undo" />Restore</button><button class="btn danger" @click="purge(ids)"><Icon name="trash" />Delete for Good…</button></template>
          <template v-else>
            <button class="btn hasmenu" @click="labels($event, ids)"><Icon name="tag" color="teal" />Labels<Icon name="down" /></button>
            <button class="btn" @click="favorite()"><Icon name="star" color="yellow" />Favorite</button>
            <button class="btn hasmenu" @click="openMenu($event.currentTarget, touchItems(ids))"><Icon name="bell" color="green" />Keep in Touch<Icon name="down" /></button>
            <button class="btn hasmenu" @click="openMenu($event.currentTarget, contactItems())"><Icon name="more" />More<Icon name="down" /></button>
            <button class="btn danger" @click="remove()"><Icon name="trash" />Move to Trash…</button>
          </template>
          <button v-if="s.sel.length < s.rows.length" class="textb" style="margin-top: 6px" @click="chooseAll">Select all {{ s.rows.length }}</button>
        </div>
      </div></Scroll>
    </template>

    <Merge v-else-if="s.view === 'duplicates' && row?.ids.length" :key="row.ids.join()" :list="row.ids" :why="row.subtitle" />

    <!-- one contact -->
    <template v-else-if="c">
      <div class="pagetop topline" data-drag>
        <button class="picon" :data-tip="c.photo ? 'Large view' : 'Edit'" @click="c.photo ? largeView({ photo: c.photo, name: title(c) }) : edit()"><Face :src="c.photo" :name="row?.display ?? title(c)" :org="c.kind === 'org'" /></button>
        <h1 class="ptitle cut may" style="margin-block: 0" data-cut>{{ title(c) }}</h1>
        <Ib icon="more" tip="More" kind="round little" @click="openMenu($event.currentTarget, () => contactItems())" /><span class="grow"></span>
        <template v-if="p.deleted"><button class="btn danger" @click="purge([c.id])">Delete for Good…</button><button class="btn main" @click="restore()">Restore</button></template>
        <template v-else><Ib icon="star" :fill="c.favorite" :tip="c.favorite ? 'Remove from favorites' : 'Add to favorites'" keys="Ctrl+Shift+F" kind="round little" :class="{ starred: c.favorite }" @click="favorite()" /><button class="btn" data-tip="Edit" data-keys="Ctrl+E" @click="edit">Edit</button></template>
      </div>
      <Scroll ref="box"><div class="inner">
        <div v-if="pale" class="note" :style="{ '--tone': pale.tone }"><Icon :name="pale.icon" /><span class="grow">{{ pale.text }}</span><button v-if="pale.act" class="btn" :class="{ hasmenu: pale.act[2] }" @click="pale.act[2] ? openMenu($event.currentTarget, pale.act[2]()) : pale.act[1]()">{{ pale.act[0] }}<Icon v-if="pale.act[2]" name="down" /></button></div>
        <div v-if="c.categories.length || c.sample || c.id === s.settings.me" class="tags">
          <button v-for="l in c.categories" :key="l" class="tag" :data-tip="`Show #${l}`" @click="go('label:' + l)" @contextmenu="contextMenu($event, [{ text: `Show #${l}`, icon: 'tag', run: () => go('label:' + l) }, { text: 'Remove Label', icon: 'x', run: () => setLabel([c.id], l, false) }])">{{ l }}</button>
          <span v-if="c.id === s.settings.me" class="tag">Me</span><span v-if="c.sample" class="tag test" data-tip="Invented, and never sent to Google">Test contact</span>
        </div>
        <div v-if="nothing" class="small">No fields filled in yet.</div>
        <div v-for="g in sections" :key="g.name">
          <div v-if="g.name" class="sect">{{ g.name }}</div>
          <div v-if="g.name === 'Notes'" class="val may" style="line-height: 1.45" @contextmenu="contextMenu($event, [{ text: 'Copy', icon: 'copy', run: () => copy(c.notes) }, { text: 'Edit', icon: 'pencil', run: edit }])">{{ c.notes }}</div>
          <div v-for="r in g.rows" :key="r.key" class="frow" @contextmenu="contextMenu($event, rowMenu(r))">
            <span class="fname">{{ r.name }}</span>
            <div class="val"><span v-if="r.url || r.to || r.view" class="link" role="link" tabindex="0" @click="follow(r)" @keydown.enter.stop.prevent="follow(r)">{{ r.text }}</span><span v-else class="may">{{ r.text }}</span><div v-if="r.sub" class="small">{{ r.sub }}</div></div>
            <div v-if="!r.face" class="acts"><Ib v-for="[icon, words, run, menu] in r.acts" :key="icon" :icon="icon" :tip="words" @click="menu ? openMenu($event.currentTarget, menu) : run()" /><Ib :icon="copied === r.key ? 'check' : 'copy'" tip="Copy" :style="copied === r.key && { color: 'var(--c-good)' }" @click="take(r.key, r.copy ?? r.text)" /></div>
          </div>
        </div>
        <div v-if="p.colleagues.length">
          <div class="sect">{{ c.kind === 'org' ? 'People there' : 'Colleagues' }}</div>
          <div class="people"><button v-for="o in p.colleagues" :key="o.id" class="chip" data-cut @click="show(o.id)"><Face :row="o" /><span class="cut">{{ o.display }}</span></button></div>
        </div>
        <div v-if="c.log.length || c.every_days">
          <div class="sect">Contact Log<Ib v-if="!p.deleted" icon="plus" tip="Log a contact" style="--b: 24px" @click="openMenu($event.currentTarget, logItems([c.id]))" /></div>
          <div v-if="!c.log.length" class="small">Nothing yet. What you write down here stays on this computer.</div>
          <div v-for="(l, i) in c.log.slice(0, shownLog)" :key="i" class="frow logrow" @contextmenu="contextMenu($event, [{ text: 'Copy', icon: 'copy', run: () => copy(l.text || LOGS[l.kind]?.[1]) }, { text: 'Remove', icon: 'x', bad: true, run: () => change('log_remove', { ids: [c.id], entry: l }) }])">
            <span class="fname" :data-tip="ago(daysSince(l.date))">{{ onDay(l.date) }}</span><Icon :name="LOGS[l.kind]?.[0] ?? 'info'" style="--s: 15px; color: var(--c-info); margin-right: 9px" /><div class="val may">{{ l.text || LOGS[l.kind]?.[1] }}</div>
            <div class="acts"><Ib icon="x" tip="Remove" @click="change('log_remove', { ids: [c.id], entry: l })" /></div>
          </div>
          <button v-if="c.log.length > shownLog" class="textb small" style="margin-top: 8px" @click="shownLog = 999">Show {{ c.log.length - shownLog }} more</button>
        </div>
        <div class="quiet"><button v-if="p.versions" @click="dialog('Versions', { id: c.id })">Earlier versions ({{ p.versions }})<Icon name="down" /></button><span v-if="c.updated > c.created + 60">Changed {{ stamp(c.updated) }}</span><span v-if="c.created">Added {{ stamp(c.created) }}</span></div>
        <div v-if="!p.deleted" class="pills">
          <button class="btn pillm hasmenu" @click="labels($event, [c.id])"><Icon name="tag" color="teal" />{{ c.categories.length ? c.categories.length > 2 ? plural(c.categories.length, 'label') : c.categories.join(', ') : 'No label' }}<Icon name="down" /></button>
          <button class="btn pillm hasmenu" @click="openMenu($event.currentTarget, typeMenu())"><Icon :name="c.kind === 'org' ? 'building-2' : 'user'" :color="c.kind === 'org' ? 'orange' : 'violet'" />{{ c.kind === 'org' ? 'Company' : 'Person' }}<Icon name="down" /></button>
          <button class="btn pillm hasmenu" @click="openMenu($event.currentTarget, touchItems([c.id], c.every_days))"><Icon :name="c.every_days ? 'bell' : 'bell-off'" :color="c.every_days ? 'green' : ''" />{{ c.every_days ? everyText(c.every_days) : 'No reminder' }}<Icon name="down" /></button>
        </div>
      </div></Scroll>
    </template>

    <!-- nothing -->
    <template v-else>
      <div class="pagetop topline" data-drag></div>
      <div v-if="!s.over.total && s.view === 'all'" class="empty" style="margin: auto; padding-bottom: 120px; max-width: 420px">
        <b style="font-size: var(--text-title)">Your address book is empty</b><span>Make the first contact, bring them from a file or from Google, or look around with invented ones.</span>
        <div class="line" style="flex-wrap: wrap; justify-content: center"><button class="btn main" @click="create()"><Icon name="user-plus" />New Contact</button><button class="btn" @click="importFrom()"><Icon name="download" />Import…</button><button class="btn" @click="samples"><Icon name="test" />Add Test Contacts</button></div>
      </div>
      <div v-else-if="s.rows.length" class="empty" style="margin: auto; padding-bottom: 120px"><b>Select a contact</b><span>Or make a new one.</span><button class="btn" @click="create()">New Contact</button></div>
    </template>
  </section>
</template>
<style>
.logrow .acts { opacity: 0; } .logrow:hover .acts, .logrow .acts:focus-within { opacity: 1; }
</style>
