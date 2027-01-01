<script setup>
import { computed, nextTick, onMounted, ref, watch } from 'vue';
import { dragContacts } from '../drag.js';
import { useGlide } from '../glide.js';
import { choose, contactItems, create, dialog, editSmart, hooks, ids, leave, look, newLabel, patch, s, search, viewName } from '../state.js';
import { create2, SORTS } from '../mainmenu.js';
import { contextMenu, openMenu } from '../ui.js';
import Face from './Face.vue';
import Help from './Help.vue';
import Ib from './Ib.vue';
import Icon from './Icon.vue';
import Scroll from './Scroll.vue';
import { markRaw } from 'vue';

const box = ref(null), blob = ref(null), input = ref(null), helpAt = ref(null);
const limit = ref(80);
const many = computed(() => s.sel.length > 1);
const own = computed(() => ['upcoming', 'touch', 'recent', 'duplicates', 'trash'].includes(s.view)); // these have an order of their own
// rows and headings in one list; the long ones come in parts
const lines = computed(() => {
  const out = [];
  let last = null, odd = false;
  for (const r of s.rows.slice(0, limit.value)) {
    if (r.section !== last && r.section && (s.settings.letters || own.value || !['given', 'family'].includes(s.settings.sort_by))) out.push({ head: r.section });
    last = r.section;
    out.push({ r, odd });
    odd = !odd;
  }
  return out;
});
const hint = computed(() => (s.view === 'all' ? 'Search all contacts…' : `Search ${s.view.startsWith('label:') ? '#' : ''}${viewName.value}…`));
const searchable = computed(() => s.query.trim() && s.view === 'all');

const follow = useGlide(blob);
let held = false;
function place(jump = false) {
  const row = many.value ? null : box.value?.el.querySelector('.row.on');
  follow(row && { top: row.offsetTop, height: row.offsetHeight }, { jump, held });
}
watch(() => [s.cur, many.value, lines.value, look.value, s.settings.compact, s.settings.one_line, s.settings.text_step], (a, b) => nextTick(() => place(a[2] !== b[2] || a[3] !== b[3])), { flush: 'post' });
onMounted(() => place(true));

hooks.top = () => { limit.value = 80; box.value && (box.value.el.scrollTop = 0); nextTick(() => place(true)); };
hooks.list = async (id) => {
  const at = s.rows.findIndex((r) => r.id === id);
  if (at >= limit.value) limit.value = at + 60;
  await nextTick();
  const row = box.value?.el.querySelector('.row.on'), e = box.value?.el;
  if (!row) return;
  // the row, and the heading above it
  const above = row.previousElementSibling?.classList.contains('head') ? row.previousElementSibling.offsetTop : row.offsetTop;
  if (above < e.scrollTop) e.scrollTop = above;
  else if (row.offsetTop + row.offsetHeight > e.scrollTop + e.clientHeight - 8) e.scrollTop = row.offsetTop + row.offsetHeight - e.clientHeight + 8;
};
hooks.held = (v) => (held = v);
hooks.search = () => { input.value.focus(); input.value.select(); };
hooks.help = () => help();
hooks.rowMenu = () => {
  const r = box.value.el.querySelector('.row.on')?.getBoundingClientRect();
  if (r) openMenu({ x: r.left + 60, y: r.bottom - 8 }, () => contactItems(), { kbd: true });
};
const more = (e) => e.scrollTop + e.clientHeight > e.scrollHeight - 600 && limit.value < s.rows.length && (limit.value += 120);

let late = null;
async function down(e, r) {
  if (e.button === 2) { if (!ids.value.includes(r.id)) await choose(r.id); return; }
  if (e.button) return;
  late = null;
  document.activeElement?.blur?.();
  if (e.ctrlKey || e.shiftKey || e.pointerType === 'touch' || (many.value && s.sel.includes(r.id))) late = e.shiftKey ? 'to' : e.ctrlKey ? 'add' : 'one';
  else await choose(r.id);
  if (!e.ctrlKey && !e.shiftKey && !s.form && s.view !== 'duplicates') {
    dragContacts(e, () => { late = null; const list = s.sel.includes(r.id) ? [...s.sel] : [r.id]; return { ids: list, row: null, line: list.length > 1 ? null : r }; });
  }
}
const up = (r) => { if (late) choose(r.id, late); late = null; };
const sortMenu = (e) => openMenu(e.currentTarget, SORTS.map(([v, text, icon]) => ({ text, icon, chosen: s.settings.sort_by === v, run: async () => { await patch({ sort_by: v }); search.now(); } })));
const addMenu = (e) => openMenu(e.currentTarget, [
  { text: 'New Person', icon: 'user-plus', keys: 'Ctrl+N', run: () => create() }, { text: 'New Company', icon: 'building-2', run: () => create({ kind: 'org' }) }, { text: 'New from Text…', icon: 'from-text', run: async () => (await leave()) && create2(await dialog('Quick')) },
  '-', { text: 'New Label…', icon: 'tag', color: 'teal', run: newLabel }, { text: 'New Smart List…', icon: 'filter', color: 'indigo', run: () => editSmart() }]);
const help = () => openMenu(helpAt.value, [{ slot: markRaw(Help) }]);
function keys(e) {
  if (e.key === 'Escape') { e.preventDefault(); e.stopPropagation(); if (s.query) { s.query = ''; search.now(); } else input.value.blur(); }
  if (e.key === 'Enter' || e.key === 'ArrowDown') { e.preventDefault(); e.stopPropagation(); input.value.blur(); }
}
const nothing = computed(() => ({
  favorites: ['No favorites yet', 'The star on a contact puts it here.'], upcoming: ['Nothing in the next months', 'Birthdays and other dates show up here.'], touch: ['No reminders', 'Choose “Keep in Touch” on a contact, and it shows up here when it is time.'],
  duplicates: ['No duplicates', 'Every contact is here once.'], noreach: ['All can be reached', 'Every contact has a phone number or an email address.'], nocode: ['All numbers are complete', 'Every phone number has a country code.'], trash: ['The Trash is empty', 'Deleted contacts stay here for 30 days.'],
}[s.view] ?? ['No contacts here', s.view.startsWith('label:') ? 'Drag contacts onto the label in the sidebar.' : 'Nothing fits at the moment.']));
defineExpose({ box });
</script>
<template>
  <section class="list" aria-label="Contacts">
    <div class="listtop topline" data-drag>
      <div class="search"><Icon name="search" /><input ref="input" v-model="s.query" :placeholder="hint" aria-label="Search" spellcheck="false" :disabled="!!s.form" @input="search()" @keydown="keys" />
        <Ib v-if="s.query" icon="x" tip="Clear" keys="Esc" :disabled="!!s.form" @click="s.query = ''; search.now(); input.focus()" />
        <span ref="helpAt" class="helpat"><Ib icon="help" tip="What can be typed here" keys="F1" :disabled="!!s.form" @click="help" /></span></div>
      <Ib icon="arrow-up-down" tip="Sort" kind="round" :disabled="!!s.form || own" @click="sortMenu" /><Ib icon="plus" tip="New" keys="Ctrl+N" kind="round main" @click="addMenu" />
    </div>
    <Scroll ref="box" @scroll="more" @contextmenu.prevent>
      <div ref="blob" class="blob"></div>
      <div v-if="s.rows.length" class="rows" role="listbox" aria-label="Contacts" :aria-multiselectable="true">
        <template v-for="l in lines" :key="l.r ? l.r.id : '#' + l.head">
          <div v-if="l.head" class="head">{{ l.head }}</div>
          <div v-else class="row" :class="{ on: many ? s.sel.includes(l.r.id) : s.cur === l.r.id, many, odd: l.odd }" :data-id="l.r.id" role="option" :aria-selected="s.cur === l.r.id" data-cut @pointerdown="down($event, l.r)" @pointerup="up(l.r)" @dblclick="s.view !== 'trash' && s.view !== 'duplicates' && hooks.edit()" @contextmenu="contextMenu($event, () => contactItems())">
            <Face :row="l.r" />
            <div class="grow names"><div class="cut lname">{{ l.r.display }}</div><div class="cut sub">{{ l.r.subtitle || (l.r.is_org ? 'Company' : 'No phone or email') }}</div></div>
            <span class="marks">
              <span v-if="l.r.days_left != null" class="small">{{ l.r.days_left }} d</span>
              <Icon v-if="l.r.due" name="bell-ring" class="warn" /><Icon v-if="l.r.birthday_in != null && s.view !== 'upcoming'" name="cake" class="pink" /><Icon v-if="l.r.id === s.settings.me" name="user-check" /><Icon v-if="l.r.favorite" name="star" fill class="star" />
            </span>
          </div>
        </template>
      </div>
      <div v-else-if="s.query" class="empty"><b>No matching contacts</b><span>{{ searchable ? 'Clear the search box to see them all.' : `Only “${viewName}” is searched.` }}</span><button v-if="!searchable" class="btn" @click="s.view = 'all'; search.now()">Search All Contacts</button></div>
      <div v-else-if="s.view !== 'all'" class="empty"><b>{{ nothing[0] }}</b><span>{{ nothing[1] }}</span></div>
    </Scroll>
    <slot />
  </section>
</template>
<style>
.helpat { display: flex; } .search .ib { color: var(--c-icon); }
.search:has([data-down]) { border-color: var(--accent); } .helpat[data-down] .ib { background: var(--c-plate, rgb(255 255 255 / .2)); }
</style>
