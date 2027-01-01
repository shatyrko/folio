<script setup>
// One menu, and the one that is nested in it. Keys go to the deepest one.
import { computed, nextTick, onBeforeUnmount, onMounted, ref, shallowRef, watch } from 'vue';
import { closeMenu, cutSidebar, root } from '../ui.js';
import { tint } from '../icons.js';
import Icon from './Icon.vue';
const p = defineProps({ m: Object, depth: { type: Number, default: 0 } });
const emit = defineEmits(['back']);
const box = ref(null), hi = ref(-1), nested = shallowRef(null), pos = ref({ visibility: 'hidden' }), typed = ref('');
// without empty groups: no line at the ends, none twice
const list = computed(() => (typeof p.m.items === 'function' ? p.m.items() : p.m.items).filter(Boolean).filter((x, i, a) => x !== '-' || (i && i < a.length - 1 && a[i - 1] !== '-')));
const can = (x) => x && x !== '-' && !x.head && !x.slot && !x.input && !x.disabled;
let timer;

function place() {
  const e = box.value, W = root().clientWidth, H = root().clientHeight, g = 8;
  const { place: how } = p.m, r = (p.m.anchor ?? p.m.el)?.getBoundingClientRect();
  if (r && how !== 'side' && how !== 'right') e.style.minWidth = Math.max(how === 'field' ? 0 : 190, r.width) + 'px';
  const w = e.offsetWidth, h = Math.min(e.offsetHeight, H - 2 * g);
  let x, y;
  if (how === 'point') {
    ({ x, y } = p.m.at);
    if (x + w > W - g) x -= w;
    if (y + h > H - g) y = Math.max(g, H - g - h);
  } else if (how === 'side' || how === 'right') {
    const parent = how === 'side' ? p.m.el.closest('.menu').getBoundingClientRect() : r;
    x = parent.right + (how === 'side' ? 2 : 6);
    if (x + w > W - g) x = parent.left - w - 2;
    y = r.top - (how === 'side' ? 5 : 0);
  } else {
    const gap = how === 'bar' ? 6 : 4;
    // in the middle below it; what is wider than the bar starts at its left edge
    x = how === 'bar' && w > r.width ? r.left : how === 'field' ? r.left : r.left + r.width / 2 - w / 2;
    if (how !== 'bar' && x + w > W - g) x = Math.max(r.right, 0) - w;
    y = r.bottom + gap;
    if (y + h > H - g && r.top - gap - h > g) y = r.top - gap - h;
  }
  const top = Math.round(Math.max(g, Math.min(y, H - g - h)));
  pos.value = { left: Math.round(Math.max(g, Math.min(x, W - g - w))) + 'px', top: top + 'px', maxHeight: Math.min(how === 'field' ? 420 : 9999, H - g - top) + 'px', minWidth: e.style.minWidth };
  nextTick(cutSidebar);
}
onMounted(() => {
  place();
  const first = list.value.findIndex((x) => x.checked || x.chosen);
  if (p.m.kbd || p.m.place === 'field') hi.value = first >= 0 ? first : list.value.findIndex(can);
  box.value.focus({ preventScroll: true });
  nextTick(() => box.value?.querySelector('.hi')?.scrollIntoView({ block: 'nearest' }));
  addEventListener('keydown', key, true);
});
onBeforeUnmount(() => { nextTick(cutSidebar); clearTimeout(timer); removeEventListener('keydown', key, true); });
watch(() => list.value.length, () => nextTick(() => box.value && place()));

function nest(i, kbd = false) {
  const x = list.value[i];
  clearTimeout(timer);
  x.before?.();
  nested.value = { i, key: i, el: box.value.children[i], items: x.sub, place: 'side', kbd };
}
function enter(i) {
  const x = list.value[i];
  hi.value = can(x) ? i : -1;
  clearTimeout(timer);
  if (nested.value?.i === i) return;
  timer = setTimeout(() => (x.sub && !x.disabled ? nest(i) : (nested.value = null)), 120);
}
function run(i, kbd) {
  const x = list.value[i];
  if (!can(x)) return;
  if (x.sub) return nest(i, kbd);
  if (!x.keep) closeMenu();
  x.run?.();
}
function add(x) {
  const t = typed.value.trim();
  if (!t) return;
  typed.value = '';
  x.run(t);
}
function step(d, from = hi.value) {
  const n = list.value.length;
  for (let k = 1, i = from; k <= n; k++) {
    i = (i + d + n) % n;
    if (can(list.value[i])) return show(i);
  }
}
function show(i) {
  hi.value = i;
  nextTick(() => box.value?.querySelector('.hi')?.scrollIntoView({ block: 'nearest' }));
}
let word = '', wordTimer;
function key(e) {
  if (nested.value) return; // the nested one takes it
  const field = e.target.matches?.('input');
  const k = e.key;
  if (k === 'F11') return;
  const done = () => (e.preventDefault(), e.stopImmediatePropagation());
  if (k === 'Escape' || k === 'Tab') return done(), closeMenu();
  if (k === 'ArrowDown' || k === 'ArrowUp') return done(), box.value.focus(), step(k === 'ArrowDown' ? 1 : -1, hi.value < 0 && k === 'ArrowUp' ? 0 : hi.value);
  if (field) return e.stopImmediatePropagation();
  done();
  if (k === 'Home') return step(1, -1);
  if (k === 'End') return step(-1, 0);
  if (k === 'Enter' || k === ' ') return hi.value >= 0 && run(hi.value, true);
  if (k === 'ArrowRight') return list.value[hi.value]?.sub && nest(hi.value, true);
  if (k === 'ArrowLeft') return p.depth && emit('back');
  if (k.length === 1 && !e.ctrlKey && !e.altKey) {
    clearTimeout(wordTimer);
    word += k.toLowerCase();
    wordTimer = setTimeout(() => (word = ''), 700);
    const i = list.value.findIndex((x) => can(x) && x.text.toLowerCase().startsWith(word));
    if (i >= 0) show(i);
  }
}
</script>
<template>
  <div ref="box" class="menu" role="menu" tabindex="-1" :style="pos" @contextmenu.prevent.stop>
    <template v-for="(x, i) in list" :key="i">
      <div v-if="x === '-'" class="msep" role="separator"></div>
      <div v-else-if="x.head" class="mhead">{{ x.head }}</div>
      <component :is="x.slot" v-else-if="x.slot" v-bind="x.props" />
      <div v-else-if="x.input" class="field"><Icon :name="x.icon" /><input v-model="typed" :placeholder="x.input" spellcheck="false" @keydown.enter="add(x)" /></div>
      <div v-else class="mi" :class="{ hi: hi === i, open: nested?.i === i, chosen: x.chosen, bad: x.bad, dis: x.disabled }" role="menuitem" :aria-disabled="x.disabled" @pointermove="hi !== i && enter(i)" @pointerleave="nested?.i !== i && (hi = -1)" @click="run(i)">
        <span v-if="x.dot" class="dot" :style="{ '--dot': x.dot }"></span><Icon v-else :name="x.icon" :color="x.color" :fill="x.fill" />
        <span class="cut">{{ x.text }}</span><span v-if="x.keys" class="keys">{{ x.keys }}</span>
        <Icon v-if="x.sub" name="right" class="end" /><Icon v-else-if="x.checked" name="check" class="end" />
      </div>
    </template>
  </div>
  <Menu v-if="nested" :key="nested.key" :m="nested" :depth="depth + 1" @back="nested = null" />
</template>
