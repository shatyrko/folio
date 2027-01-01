<script setup>
// A number with minus and plus: holding repeats; arrow keys and the wheel work once it has the focus.
import { ref, watch } from 'vue';
import Ib from './Ib.vue';
const v = defineModel();
const p = defineProps({ min: Number, max: Number, step: { type: Number, default: 1 }, unit: { type: String, default: '' }, first: Boolean, label: String });
const text = ref(v.value + p.unit), el = ref(null);
watch(v, (n) => document.activeElement !== el.value && (text.value = n + p.unit));
const set = (n) => { v.value = Math.max(p.min, Math.min(p.max, Math.round(n))); text.value = v.value + p.unit; };
function typed() {
  const n = parseInt(text.value, 10);
  if (n >= p.min && n <= p.max) v.value = n;
}
const by = (d) => set((Math.round(v.value / p.step) + d) * p.step);
let timer;
function hold(d, e) {
  if (e.button) return;
  by(d);
  const again = () => { by(d); timer = setTimeout(again, 60); };
  timer = setTimeout(again, 400);
  addEventListener('pointerup', () => clearTimeout(timer), { once: true });
}
</script>
<template>
  <div class="field number" @wheel="el === $event.currentTarget.ownerDocument.activeElement && ($event.preventDefault(), by($event.deltaY < 0 ? 1 : -1))">
    <Ib icon="minus" tip="Less" tabindex="-1" @pointerdown.prevent="hold(-1, $event)" />
    <input ref="el" v-model="text" :data-first="first || undefined" :aria-label="label" inputmode="numeric" @input="typed" @blur="set(v)" @keydown.up.prevent="by(1)" @keydown.down.prevent="by(-1)" />
    <Ib icon="plus" tip="More" tabindex="-1" @pointerdown.prevent="hold(1, $event)" />
  </div>
</template>
