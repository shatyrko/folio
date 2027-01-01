<script setup>
import { computed, nextTick, onMounted, ref } from 'vue';
import { call, inApp, shell } from './api.js';
import { drag } from './drag.js';
import { ready } from './glass.js';
import { cancelForm, choose, chooseAll, contactItems, copyContacts, create, dialog, duplicate, edit, favorite, hooks, importFrom, leave, look, move, patch, redo, remove, s, saveForm, settings, start, sync, undo } from './state.js';
import { appearance, create2, fullScreen, quit } from './mainmenu.js';
import { dialogs, install, menu, openMenu, typing } from './ui.js';
import Face from './components/Face.vue';
import Floats from './components/Floats.vue';
import Form from './components/Form.vue';
import Icon from './components/Icon.vue';
import List from './components/List.vue';
import Page from './components/Page.vue';
import Sidebar from './components/Sidebar.vue';

const app = ref(null);
const sideW = ref(220), listW = ref(310);

// ───── the narrow sidebar: everything is in its new place at once, only pictures of it move ─────
const SOFT = 'cubic-bezier(.22, 1, .36, 1)';
const still = matchMedia('(prefers-reduced-motion: reduce)');
let running = [];
async function narrow(on = !s.settings.narrow) {
  const side = app.value.querySelector('.side'), rest = app.value.querySelector('.rest'), bar = side.querySelector('.bar');
  const key = (r) => r.dataset.view ?? '';
  const spots = () => new Map([...side.querySelectorAll('.siderow[data-view]')].map((r) => [key(r), r.getBoundingClientRect().top]));
  const before = { x: rest.getBoundingClientRect().left, rows: spots(), bar: bar.getBoundingClientRect() };
  const names = side.cloneNode(true); // a picture of the names, which fade out
  running.forEach((a) => a.cancel());
  s.settings.narrow = on;
  patch({ narrow: on });
  await nextTick();
  if (still.matches) return;
  const go = (el, frames, duration = 240, easing = SOFT) => { const a = el.animate(frames, { duration, easing }); running.push(a); return a; };
  running = [];
  const dx = before.x - rest.getBoundingClientRect().left;
  go(rest, [{ transform: `translateX(${dx}px)` }, { transform: 'none' }]);
  for (const r of side.querySelectorAll('.siderow[data-view]')) {
    const was = before.rows.get(key(r));
    if (was != null) go(r, [{ transform: `translateY(${was - r.getBoundingClientRect().top}px)` }, { transform: 'none' }]);
  }
  const b = bar.getBoundingClientRect(), a = before.bar, size = (w, h) => ({ width: w + 'px', height: h + 'px' });
  // first it gets shorter, only then it grows down; and the other way round
  go(bar, on ? [size(a.width, a.height), { ...size(b.width, a.height), offset: 0.4 }, size(b.width, b.height)] : [size(a.width, a.height), { ...size(a.width, b.height), offset: 0.6 }, size(b.width, b.height)], 240, 'ease-out');
  if (on) {
    Object.assign(names.style, { position: 'absolute', inset: '0 auto 0 0', width: before.x - side.parentElement.getBoundingClientRect().left + 'px', pointerEvents: 'none' });
    names.setAttribute('aria-hidden', 'true');
    names.classList.add('onlynames');
    side.parentElement.prepend(names);
    names.animate([{ opacity: 1 }, { opacity: 0 }], { duration: 80, fill: 'forwards' }).finished.finally(() => names.remove());
  } else {
    for (const r of side.querySelectorAll('.siderow > :not(.i), .sidetitle > *')) go(r, [{ opacity: 0 }, { opacity: 0, offset: 0.35 }, { opacity: 1 }]);
  }
}
Object.assign(hooks, { narrow, edit });

function pull(e, which) {
  if (e.button) return;
  e.preventDefault();
  const el = app.value.querySelector('.' + which), from = el.getBoundingClientRect().left;
  const W = app.value.clientWidth, go = (m) => {
    const w = m.clientX - from;
    if (which === 'side') {
      if (w < 120 !== !!s.settings.narrow) return narrow(w < 120);
      if (!s.settings.narrow) sideW.value = Math.round(Math.max(190, Math.min(W - listW.value - 340, 500, w)));
    } else listW.value = Math.round(Math.max(240, Math.min(W - el.getBoundingClientRect().left - 340, 700, w)));
  };
  const end = () => { removeEventListener('pointermove', go); removeEventListener('pointerup', end); document.body.style.cursor = ''; patch({ side_width: sideW.value, list_width: listW.value }); };
  document.body.style.cursor = 'col-resize';
  addEventListener('pointermove', go);
  addEventListener('pointerup', end);
}

// ───── the window ─────
const EDGES = [['North', 'top:0;left:8px;right:8px;height:4px;cursor:ns-resize'], ['South', 'bottom:0;left:8px;right:8px;height:4px;cursor:ns-resize'], ['West', 'left:0;top:8px;bottom:8px;width:4px;cursor:ew-resize'], ['East', 'right:0;top:8px;bottom:8px;width:4px;cursor:ew-resize'],
  ['NorthWest', 'top:0;left:0;width:8px;height:8px;cursor:nwse-resize'], ['NorthEast', 'top:0;right:0;width:8px;height:8px;cursor:nesw-resize'], ['SouthWest', 'bottom:0;left:0;width:8px;height:8px;cursor:nesw-resize'], ['SouthEast', 'bottom:0;right:0;width:8px;height:8px;cursor:nwse-resize']];
// empty places of the top line move the window; what can be clicked does not, also when the pointer leaves it while it is held
function grab(e) {
  if (e.button || !e.target.closest('[data-drag]') || e.target.closest('button, input, .search, .ptitle.may')) return;
  if (e.detail === 2) shell.toggleMaximize();
  else shell.startDragging();
}

// ───── keys ─────
let word = '', wordTimer;
function jump(ch) {
  clearTimeout(wordTimer);
  word += ch.toLowerCase();
  wordTimer = setTimeout(() => (word = ''), 800);
  const plain = (x) => x.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();
  const starts = (r) => plain(r.display).split(/[\s,]+/).some((w, i) => (s.settings.sort_by === 'family' || !i) && w.startsWith(plain(word)));
  const from = Math.max(0, s.rows.findIndex((r) => r.id === s.cur));
  const hit = [...s.rows.slice(word.length > 1 ? from : from + 1), ...s.rows.slice(0, from + 1)].find(starts);
  if (hit) (choose(hit.id), nextTick(() => hooks.list(hit.id)));
}
function key(e) {
  if (e.defaultPrevented) return;
  const ctrl = e.ctrlKey && !e.altKey, k = e.key.toLowerCase(), name = (ctrl ? 'ctrl+' : '') + (e.shiftKey && (ctrl || k.length > 1) ? 'shift+' : '') + k;
  const stop = (f) => (e.preventDefault(), f());
  if (name === 'f11') return stop(fullScreen);
  if (menu.value || dialogs.length) return ctrl && ['r', 'p', 'f', 'g', 'j', 'u'].includes(k) && e.preventDefault();
  const any = {
    'ctrl+n': () => create(), 'ctrl+shift+n': async () => (await leave()) && create2(await dialog('Quick')), 'ctrl+f': () => !s.form && hooks.search(), f3: () => !s.form && hooks.search(), 'ctrl+s': () => s.form && saveForm(), 'ctrl+,': () => settings(), 'ctrl+o': () => importFrom(), 'ctrl+q': quit, f9: () => narrow(), f1: () => !s.form && hooks.help(),
    f10: () => app.value.querySelector('[data-main]').click(), f5: () => s.google.signed_in && sync(), 'ctrl+r': () => {}, 'ctrl+p': () => {}, 'ctrl+g': () => {}, 'ctrl+j': () => {}, 'ctrl+u': () => {},
  };
  if (any[name]) return stop(any[name]);
  if (s.form) return name === 'escape' ? stop(cancelForm) : undefined;
  if (typing()) return;
  const here = {
    'ctrl+e': edit, f2: edit, 'ctrl+d': duplicate, 'ctrl+a': chooseAll, delete: () => remove(), 'ctrl+z': undo, 'ctrl+shift+z': redo, 'ctrl+y': redo, 'ctrl+shift+f': () => s.cur && favorite(), contextmenu: () => hooks.rowMenu(), 'shift+f10': () => hooks.rowMenu(),
    escape: () => (s.sel.length > 1 ? (s.sel = [s.cur]) : s.query && ((s.query = ''), search())),
  };
  if (name === 'ctrl+c') return String(getSelection()) || !s.cur ? undefined : stop(() => copyContacts());
  if (here[name]) return stop(here[name]);
  if (e.target.closest?.('.side .scroll, .page .scroll') && e.target !== document.body && !e.target.matches('.scroll')) return;
  const page = Math.max(1, Math.floor(app.value.querySelector('.list .scroll').clientHeight / (app.value.querySelector('.row')?.offsetHeight || 52)) - 1);
  const steps = { arrowdown: 1, arrowup: -1, pagedown: page, pageup: -page, home: -1e9, end: 1e9 };
  const step = steps[k];
  if (step && !ctrl) return stop(() => { hooks.held(e.repeat); move(step, e.shiftKey ? 'to' : 'one', e.repeat); });
  if (k === 'enter' && !e.target.closest('button')) return stop(edit);
  if (k.length === 1 && !e.ctrlKey && !e.altKey && !e.metaKey && k !== ' ' && !e.target.closest('button')) stop(() => jump(k));
}
import { search as find } from './state.js';
const search = () => find.now();

// `folio contacts.vcf`, or a double click on such a file
const toOpen = async () => { const f = inApp && (await call('shell_file').catch(() => null)); if (f && !dialogs.length && (await leave())) importFrom(f); };
const toneless = computed(() => drag.ids.length > 1);
onMounted(async () => {
  install();
  addEventListener('keydown', key);
  addEventListener('keyup', () => hooks.held?.(false));
  addEventListener('mousedown', grab);
  if (inApp) await ready(); // before the first picture, so that the look does not change in front of you
  await start();
  sideW.value = s.settings.side_width || 220;
  listW.value = s.settings.list_width || 310;
  await nextTick();
  // shown only now, so that there is never an empty window. A hidden page gets no animation frames, so a timer it is
  setTimeout(() => shell.show());
  shell.onClose(async (e) => { e.preventDefault(); quit(); });
  shell.onResized(async () => (s.full = await shell.isFullscreen()));
  shell.listen('contacts-changed', () => import('./state.js').then((m) => m.refresh()));
  shell.listen('open-file', toOpen);
  shell.listen('tauri://drag-drop', (d) => { const f = d.paths?.find((p) => /\.(vcf|vcard|csv)$/i.test(p)); if (f && !dialogs.length) importFrom(f); });
  toOpen();
});
</script>
<template>
  <div ref="app" class="app" :class="{ narrow: s.settings.narrow }" :style="{ '--side-w': sideW + 'px', '--list-w': listW + 'px' }">
    <div class="clear"></div>
    <div v-if="s.broken" class="empty" style="height: 100%; justify-content: center"><b>Folio could not open your address book</b><span class="may">{{ s.broken }}</span></div>
    <div v-else-if="s.ready" class="panes" :inert="dialogs.length > 0 || undefined">
      <Sidebar @narrow="narrow(false)" /><div class="edge sideedge" @pointerdown="pull($event, 'side')"></div>
      <div class="rest"><div class="sheet"></div>
        <List><div class="edge" @pointerdown="pull($event, 'list')"></div></List>
        <Form v-if="s.form" :key="s.form.c.id + s.form.isNew" /><Page v-else />
      </div>
    </div>
    <div class="rim"></div>
    <div v-if="drag.kind === 'contacts'" class="ghost" :style="{ transform: `translate(${drag.x + 12}px, ${drag.y + 10}px)` }"><Face v-if="drag.line" :row="drag.line" /><Icon v-else name="users" style="margin-left: 6px" /><span class="cut">{{ toneless ? `${drag.ids.length} contacts` : drag.line?.display }}</span></div>
    <div v-if="drag.kind === 'line'" class="ghost line" :style="{ transform: `translate(${drag.x}px, ${drag.y - 17}px)` }"><Icon :name="drag.line.icon" :color="drag.line.color" /><span class="cut">{{ drag.line.name }}</span></div>
    <Floats />
    <div v-if="inApp && !s.full" class="grips"><i v-for="[d, css] in EDGES" :key="d" :style="css" @mousedown.prevent.stop="$event.button || shell.startResize(d)"></i></div>
  </div>
</template>
<style>
.sideedge { position: relative; right: auto; width: 0; flex: none; z-index: 5; } .sideedge::after { content: ""; position: absolute; inset: 0 -4px; cursor: col-resize; } .sideedge::before { left: -1px; } [data-look=glass] .sideedge::before { display: none; }
.onlynames .i, .onlynames .bar { visibility: hidden; } .onlynames .siderow::before { display: none; }
</style>
