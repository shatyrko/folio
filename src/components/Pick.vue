<script setup>
// A drop-down list: looks like a field, opens the menu of the app. `own`: words of your own are fine too.
import { computed, nextTick, ref } from 'vue';
import { openMenu } from '../ui.js';
import { cap } from '../words.js';
import Icon from './Icon.vue';
const v = defineModel();
const p = defineProps({ options: Array, own: String, label: String });
// an option is a word or [value, words, icon]
const all = computed(() => p.options.map((o) => (Array.isArray(o) ? o : [o, cap(o)])));
const shown = computed(() => all.value.find((o) => o[0] === v.value)?.[1] ?? cap(v.value));
const box = ref(null), writing = ref(false), input = ref(null);
function open() {
  const other = p.own && v.value && !all.value.some((o) => o[0] === v.value);
  openMenu(box.value, [
    ...all.value.map(([value, text, icon]) => ({ text, icon: icon ?? 'tag', checked: value === v.value, run: () => (v.value = value) })),
    ...(other ? [{ text: cap(v.value), icon: 'tag', checked: true }] : []),
    ...(p.own ? ['-', { text: p.own, icon: 'pencil', run: write }] : []),
  ], { place: 'field' });
}
async function write() {
  writing.value = true;
  await nextTick();
  input.value.focus();
  input.value.select();
}
function keys(e) {
  if (['ArrowDown', 'ArrowUp', 'Enter', ' '].includes(e.key)) (e.preventDefault(), e.stopPropagation(), open());
}
</script>
<template>
  <div v-if="writing" class="field drop"><input ref="input" v-model="v" :aria-label="label" spellcheck="false" @blur="writing = false" @keydown.enter.prevent.stop="writing = false" @keydown.esc.prevent.stop="writing = false" /></div>
  <button v-else ref="box" class="field drop" :aria-label="label" aria-haspopup="menu" @click="open" @keydown="keys"><span class="cut">{{ shown || 'Label' }}</span><Icon name="down" /></button>
</template>
