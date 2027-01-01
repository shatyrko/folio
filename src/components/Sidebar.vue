<script setup>
import { computed, nextTick, onMounted, ref, watch } from 'vue';
import { call } from '../api.js';
import { drag, dragLine, takers } from '../drag.js';
import { useGlide } from '../glide.js';
import { change, deleteLabel, deleteSmart, editSmart, emptyTrash, go, look, nameOf, newLabel, patch, remove, renameLabel, restore, s, sync } from '../state.js';
import { contextMenu, openMenu } from '../ui.js';
import { mainMenu } from '../mainmenu.js';
import Ib from './Ib.vue';
import Icon from './Icon.vue';
import Scroll from './Scroll.vue';
const emit = defineEmits(['narrow']);
const narrow = computed(() => s.settings.narrow);
const bar = ref(null), box = ref(null), blob = ref(null);
const o = computed(() => s.over);
const fixed = (view, icon, color, count, more) => ({ view, name: nameOf(view), icon, color, count, ...more });

const sections = computed(() => [
  { key: 'top', rows: [
    fixed('all', 'layers', 'blue', o.value.total), fixed('favorites', 'star', 'yellow', o.value.favorites), fixed('upcoming', 'cake', 'pink', o.value.upcoming),
    fixed('touch', 'bell', 'green', o.value.due || o.value.touch, { warn: o.value.due > 0, tip: o.value.due ? `${o.value.due} waiting` : '' }), fixed('recent', 'history', 'slate')] },
  { key: 'Types', rows: [fixed('people', 'user', 'violet', o.value.people), fixed('companies', 'building-2', 'orange', o.value.companies)].filter((r) => r.count || r.view === s.view) },
  { key: 'Smart Lists', sort: 'smart', rows: o.value.smart.map((l) => ({ view: 'smart:' + l.id, name: l.name, icon: 'filter', color: 'indigo', count: l.count, list: l })), add: ['New Smart List…', () => editSmart()] },
  { key: 'Labels', sort: 'label', many: 'tags', rows: o.value.labels.map((l) => ({ view: 'label:' + l.name, name: l.name, icon: 'tag', color: 'teal', count: l.count, label: l })), add: ['New Label…', newLabel] },
  { key: 'Companies', many: 'building', rows: o.value.orgs.map((l) => ({ view: 'company:' + l.name, name: l.name, icon: 'building', color: 'orange', count: l.count })) },
  { key: 'To Fix', rows: [fixed('duplicates', 'merge', 'red', o.value.duplicates, { warn: true }), fixed('noreach', 'phone-off', 'red', o.value.noreach, { warn: true }), fixed('nocode', 'hash', 'red', o.value.nocode, { warn: true })].filter((r) => r.count || r.view === s.view) },
  { key: 'end', rows: [fixed('trash', 'trash', 'slate', o.value.trash)] },
].filter((x) => x.rows.length || x.add));
const titled = (x) => !['top', 'end'].includes(x.key);
const shut = (x) => s.settings.folded?.includes(x.key);
const shown = (x) => (narrow.value && x.many ? x.rows.filter((r) => r.view === s.view) : x.rows);
const fold = (x) => { patch({ folded: shut(x) ? s.settings.folded.filter((k) => k !== x.key) : [...(s.settings.folded ?? []), x.key] }); setTimeout(() => place(true), 230); };

// what is dropped on a line
watch(sections, () => {
  takers.clear();
  const bin = s.view === 'trash';
  if (bin) return void takers.set('all', (ids) => restore(ids));
  takers.set('favorites', (ids) => change('favorite', { ids, on: true }));
  takers.set('people', (ids) => change('kind', { ids, org: false }));
  takers.set('companies', (ids) => change('kind', { ids, org: true }));
  takers.set('trash', (ids) => remove(ids));
  for (const l of o.value.labels) takers.set('label:' + l.name, (ids) => change('label', { ids, label: l.name, on: true }));
}, { immediate: true });

function down(e, r, x) {
  if (e.button) return;
  go(r.view);
  if (!x.sort || narrow.value) return;
  const names = x.rows.map((q) => q.view);
  dragLine(e, { view: r.view, line: r, names, done(from, to) {
    const order = x.rows.map((q) => (x.sort === 'label' ? q.name : q.list.id));
    order.splice(to, 0, ...order.splice(from, 1));
    change(x.sort === 'label' ? 'label_order' : 'smart_order', x.sort === 'label' ? { labels: order } : { ids: order }, null);
  } });
}
function right(e, r, x) {
  const items = r.label ? [{ text: 'Rename…', icon: 'pencil', run: () => renameLabel(r.name) }, { text: 'New Label…', icon: 'plus', run: newLabel }, '-', { text: 'Delete…', icon: 'trash', bad: true, run: () => deleteLabel(r.label) }]
    : r.list ? [{ text: 'Edit…', icon: 'pencil', run: () => editSmart({ ...r.list }) }, { text: 'New Smart List…', icon: 'plus', run: () => editSmart() }, '-', { text: 'Delete…', icon: 'trash', bad: true, run: () => deleteSmart(r.list) }]
    : r.view === 'trash' ? [{ text: 'Empty Trash…', icon: 'trash', bad: true, disabled: !o.value.trash, run: emptyTrash }] : null;
  items ? contextMenu(e, items) : e.preventDefault();
  x && e.stopPropagation();
}
const main = (e) => openMenu(e.currentTarget, mainMenu, narrow.value ? { place: 'right' } : { place: 'bar', anchor: bar.value });
const manyMenu = (e, x) => openMenu(e.currentTarget, x.rows.map((r) => ({ text: r.name, icon: r.icon, color: r.color, checked: r.view === s.view, keys: String(r.count), run: () => go(r.view) })), { place: 'right' });

// the button at the right of the bar: Google, in the state it is in
const google = computed(() => {
  if (!s.google.signed_in) return null; // the menu has it
  if (s.sync === 'failed') return { icon: 'cloud-alert', tip: 'The sync did not work. Try again', tone: 'var(--c-danger)', run: () => sync() };
  if (s.sync === 'done') return { icon: 'check', tip: 'Up to date', tone: 'var(--c-good)', run: () => sync() };
  return { icon: 'sync', tip: s.sync ? 'Syncing with Google' : 'Sync with Google', keys: 'F5', tone: s.sync ? 'var(--c-good)' : '', run: () => sync() };
});

const follow = useGlide(blob);
function place(jump = false) {
  const el = box.value?.el;
  const row = el?.querySelector('.siderow.on');
  const hidden = row?.closest('.fold.shut') && !narrow.value;
  if (!row || hidden) return follow(null);
  const r = row.getBoundingClientRect(), b = el.getBoundingClientRect();
  follow({ top: r.top - b.top + el.scrollTop, height: r.height }, { jump, inset: 1 });
}
onMounted(() => place(true));
watch(() => [s.view, sections.value, look.value, s.settings.compact, s.settings.text_step], (a, b) => nextTick(() => place(a[0] === b[0])), { flush: 'post' });
watch(narrow, () => nextTick(() => place(true)), { flush: 'post' });
defineExpose({ box });

// arrow keys go from line to line, over the titles
function keys(e) {
  if (!['ArrowDown', 'ArrowUp', 'Enter', ' '].includes(e.key)) return;
  const all = [...box.value.el.querySelectorAll('.siderow')].filter((x) => x.offsetParent && !x.closest('.fold.shut'));
  const i = all.indexOf(document.activeElement);
  if (i < 0) return;
  e.preventDefault();
  if (e.key === 'Enter' || e.key === ' ') return all[i].dataset.view && go(all[i].dataset.view);
  const to = all[i + (e.key === 'ArrowDown' ? 1 : -1)];
  if (!to) return;
  document.documentElement.setAttribute('data-ring', '');
  to.focus();
  if (to.dataset.view) go(to.dataset.view);
}
</script>
<template>
  <nav class="side" aria-label="Lists">
    <div ref="bar" class="bar topline" data-drag>
      <Ib icon="menu" tip="Menu" keys="F10" data-main @click="main" /><span class="letter" data-tip="Folio">F</span><span class="name" data-drag>Folio</span>
      <Ib v-if="google" :icon="google.icon" :tip="google.tip" :keys="google.keys" :class="{ toned: google.tone, turning: s.sync === 'running' }" :style="google.tone && { '--tone': google.tone }" tabindex="-1" @click="google.run" />
    </div>
    <Scroll ref="box" @keydown="keys">
      <div ref="blob" class="blob"></div>
      <template v-for="x in sections" :key="x.key">
        <button v-if="titled(x)" class="sidetitle" :class="{ shut: shut(x) }" @click="fold(x)" @contextmenu="x.add ? contextMenu($event, [{ text: x.add[0], icon: 'plus', run: x.add[1] }]) : $event.preventDefault()"><span>{{ x.key }}</span><Icon name="down" /></button>
        <div class="fold" :class="{ shut: titled(x) && shut(x) }"><div style="position: relative">
          <div v-if="narrow && x.many && x.rows.length" class="siderow" :data-tip="x.key" @click="manyMenu($event, x)"><Icon :name="x.many" :color="x.rows[0].color" /></div>
          <div v-for="r in shown(x)" :key="r.view" class="siderow" :class="{ on: r.view === s.view, into: drag.over === r.view, lifted: drag.row === r.view }" :data-view="r.view" :tabindex="r.view === s.view ? 0 : -1" :data-tip="narrow ? [r.name, r.count].filter(Boolean).join(' · ') : null" :data-cut="narrow ? null : ''" role="link" :aria-current="r.view === s.view" @pointerdown="down($event, r, x)" @contextmenu="right($event, r, x)">
            <Icon :name="r.icon" :color="r.color" /><span class="cut">{{ r.name }}</span><span v-if="r.count" class="count" :class="{ warn: r.warn }">{{ r.count }}</span>
          </div>
          <button v-if="x.add && !x.rows.length && !narrow" class="siderow small" style="width: 100%" @click="x.add[1]()"><Icon name="plus" /><span class="cut">{{ x.add[0] }}</span></button>
          <div v-if="drag.slot && x.rows[0]?.view === drag.slot.view" class="slot" :style="{ top: drag.slot.top + 'px' }"></div>
        </div></div>
      </template>
    </Scroll>
    <div class="sideend"><button class="siderow" style="width: 100%" data-tip="Wide sidebar" data-keys="F9" aria-label="Wide sidebar" @click="$emit('narrow')"><Icon name="side-open" /></button></div>
  </nav>
</template>
<style>
.turning .i { animation: round var(--m-round) linear infinite; }
.bar [data-main] .i svg { stroke-width: 2; }
</style>
