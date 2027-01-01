<script setup>
// Adds the country code to numbers without one. What will change is shown first, line by line.
import { ref, watch } from 'vue';
import { call } from '../api.js';
import { s } from '../state.js';
import { guard, later } from '../ui.js';
import Dialog from '../components/Dialog.vue';
import Icon from '../components/Icon.vue';
import Pick from '../components/Pick.vue';
import Scroll from '../components/Scroll.vue';
const emit = defineEmits(['done']);
const LANDS = [['1', 'USA, Canada'], ['43', 'Austria'], ['32', 'Belgium'], ['420', 'Czechia'], ['45', 'Denmark'], ['358', 'Finland'], ['33', 'France'], ['49', 'Germany'], ['353', 'Ireland'], ['39', 'Italy'], ['31', 'Netherlands'], ['47', 'Norway'], ['48', 'Poland'], ['351', 'Portugal'], ['34', 'Spain'], ['46', 'Sweden'], ['41', 'Switzerland'], ['380', 'Ukraine'], ['44', 'United Kingdom']];
const options = LANDS.map(([c, n]) => [c, `${n} (+${c})`, 'globe']);
const code = ref(s.settings.country_code || ''), rows = ref([]), off = ref(new Set());
const key = (r) => r.id + r.from;
const read = later(async () => (rows.value = (await guard(() => call('codes', { code: code.value.replace(/\D/g, '') || '0' }))) ?? []), 60);
watch(code, () => read(), { immediate: true });
const flip = (r) => { const n = new Set(off.value); n.has(key(r)) ? n.delete(key(r)) : n.add(key(r)); off.value = n; };
async function go() {
  const picks = rows.value.filter((r) => !off.value.has(key(r))).map((r) => [r.id, r.from]);
  if (await guard(async () => (await call('codes_add', { code: code.value.replace(/\D/g, ''), picks }), true))) emit('done', true);
}
</script>
<template>
  <Dialog title="Add Country Codes" :width="560" :height="460" sizable @done="emit('done')" @enter="code && go()">
    <div class="dbody grow">
      <div class="line"><span class="grow">These numbers are in</span><Pick v-model="code" :options="code ? options : [['', 'Choose a country', 'globe'], ...options]" own="Another Code…" label="Country" style="width: 230px" /></div>
      <div class="table"><Scroll><button v-for="r in rows" :key="key(r)" class="trow tick" :class="{ on: !off.has(key(r)) }" role="checkbox" :aria-checked="!off.has(key(r))" @click="flip(r)"><span class="tbox"><Icon name="check" /></span><span class="cut" style="flex: 1">{{ r.display }}</span><span class="small">{{ r.from }}</span><template v-if="code"><Icon name="right" style="--s: 13px; color: var(--c-info)" /><span>{{ r.to }}</span></template></button></Scroll></div>
      <div class="small">Take out the ones from another country, and do them on their own.</div>
    </div>
    <div class="dacts"><button class="btn" @click="emit('done')">Cancel</button><button class="btn main" :disabled="!code || off.size === rows.length" @click="go">Add to {{ rows.length - off.size }}</button></div>
  </Dialog>
</template>
