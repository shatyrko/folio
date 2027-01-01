<script setup>
import { patch, s } from '../state.js';
import { closeMenu } from '../ui.js';
import { ACCENTS, cap } from '../words.js';
const p = defineProps({ menu: Boolean, now: String });
const emit = defineEmits(['choose']);
const choose = (a) => { if (!p.menu) return emit('choose', a); patch({ accent: a }); closeMenu(); };
</script>
<template>
  <div class="accents"><button v-for="a in ACCENTS" :key="a" :class="{ on: (now ?? s.settings.accent) === a }" :style="{ '--dot': `var(--accent-${a})` }" :title="null" :data-tip="cap(a)" :aria-label="cap(a)" @click="choose(a)"></button></div>
</template>
