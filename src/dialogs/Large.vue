<script setup>
// Something large enough to read from across the room or to scan with a phone. Any click or key closes it.
import { computed, onBeforeUnmount, onMounted, ref } from 'vue';
import { qrPath } from '../qr.js';
import { copy } from '../state.js';
import Icon from '../components/Icon.vue';
const p = defineProps({ text: String, qr: String, photo: String, name: String, hint: String });
const emit = defineEmits(['done']);
const out = ref(false);
const code = computed(() => p.qr && qrPath(p.qr));
const end = () => { if (out.value) return; out.value = true; setTimeout(() => emit('done'), 150); };
const key = (e) => { if (e.key === 'F11') return; e.preventDefault(); e.stopImmediatePropagation(); if (e.ctrlKey && e.key === 'c' && p.text) return copy(p.text); if (!['Control', 'Shift', 'Alt'].includes(e.key)) end(); };
onMounted(() => addEventListener('keydown', key, true));
onBeforeUnmount(() => removeEventListener('keydown', key, true));
// a number is easier to read in groups, each digit as wide as the other
const shown = computed(() => p.text?.replace(/ /g, '\u2002'));
</script>
<template>
  <div class="dim big" :class="{ out }" @click="end">
    <div class="card2" role="dialog" :aria-label="name">
      <span style="font-weight: 600; font-size: var(--text-title)">{{ name }}</span>
      <img v-if="photo" :src="photo" alt="" />
      <div v-else-if="qr" class="qr"><svg v-if="code" :viewBox="`0 0 ${code.size} ${code.size}`" shape-rendering="crispEdges" role="img" aria-label="QR code"><path :d="code.path" fill="#000" /></svg><span v-else style="color: #1c1c21">This contact is too long for a code.</span></div>
      <div v-else class="huge" style="font-variant-numeric: tabular-nums">{{ shown }}</div>
      <span v-if="hint" class="small">{{ hint }}</span>
    </div>
  </div>
</template>
