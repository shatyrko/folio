<script setup>
// A field that offers what is already in the address book while you type.
import { computed, ref } from 'vue';
const v = defineModel();
const p = defineProps({ from: { type: Array, default: () => [] }, placeholder: String, label: String });
const emit = defineEmits(['picked']);
const on = ref(false), hi = ref(-1);
const fold = (x) => x.normalize('NFD').replace(/\p{M}/gu, '').toLowerCase();
const found = computed(() => {
  const q = fold(v.value || '');
  if (!q) return [];
  const all = p.from.filter((x) => fold(x) !== q && fold(x).split(/\s+/).some((w, i, a) => fold(a.slice(i).join(' ')).startsWith(q)));
  return all.slice(0, 7);
});
const take = (x) => { v.value = x; on.value = false; hi.value = -1; emit('picked', x); };
function key(e) {
  if (!on.value || !found.value.length) return;
  if (e.key === 'ArrowDown' || e.key === 'ArrowUp') { e.preventDefault(); const n = found.value.length; hi.value = (hi.value + (e.key === 'ArrowDown' ? 1 : hi.value < 0 ? 0 : -1) + n) % n; }
  if (e.key === 'Enter' && hi.value >= 0) { e.preventDefault(); e.stopPropagation(); take(found.value[hi.value]); }
  if (e.key === 'Escape') { e.preventDefault(); e.stopPropagation(); on.value = false; }
}
</script>
<template>
  <div class="field" style="position: relative">
    <input v-model="v" :placeholder="placeholder" :aria-label="label" spellcheck="false" autocomplete="off" @input="on = true; hi = -1" @blur="on = false" @keydown="key" /><slot />
    <div v-if="on && found.length" class="menu" style="left: -1px; top: calc(100% + 4px); min-width: calc(100% + 2px)" @pointerdown.prevent>
      <div v-for="(x, i) in found" :key="x" class="mi" :class="{ hi: i === hi }" @pointermove="hi = i" @click="take(x)"><span class="cut">{{ x }}</span></div>
    </div>
  </div>
</template>
