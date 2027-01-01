<script setup>
// What is in a file, before any of it is taken: what is new, and what is here already.
import { computed, ref } from 'vue';
import { call } from '../api.js';
import { s } from '../state.js';
import { guard } from '../ui.js';
import { plural } from '../words.js';
import Dialog from '../components/Dialog.vue';
import Face from '../components/Face.vue';
import Fl from '../components/Fl.vue';
import Icon from '../components/Icon.vue';
import Scroll from '../components/Scroll.vue';
import Suggest from '../components/Suggest.vue';
const p = defineProps({ path: String, rows: Array });
const emit = defineEmits(['done']);
const picks = ref(new Set(p.rows.filter((r) => r.state !== 'same').map((r) => r.index)));
const label = ref(''), busy = ref(false);
const WORDS = { new: ['New', 'var(--c-good)'], twin: ['Adds to one that is here', 'var(--c-link)'], changed: ['Replaces the one here', 'var(--c-warn)'], same: ['Is here already', 'var(--c-info)'] };
const flip = (i) => { const n = new Set(picks.value); n.has(i) ? n.delete(i) : n.add(i); picks.value = n; };
const all = computed(() => picks.value.size === p.rows.length);
async function go() {
  if (!picks.value.size || busy.value) return;
  busy.value = true;
  const ids = await guard(() => call('import', { path: p.path, picks: [...picks.value], label: label.value || null }));
  busy.value = false;
  if (ids) emit('done', ids);
}
</script>
<template>
  <Dialog :title="`Import from ${path.split('/').pop()}`" :width="600" :height="560" sizable @done="emit('done')" @enter="go">
    <div class="dbody grow">
      <div class="line"><span class="grow">{{ plural(rows.length, 'contact') }} in this file. Choose what you want to have.</span><button class="textb" @click="picks = new Set(all ? [] : rows.map((r) => r.index))">{{ all ? 'Choose none' : 'Choose all' }}</button></div>
      <div class="table"><Scroll><button v-for="r in rows" :key="r.index" class="trow tick" :class="{ on: picks.has(r.index) }" role="checkbox" :aria-checked="picks.has(r.index)" @click="flip(r.index)"><span class="tbox"><Icon name="check" /></span><Face :name="r.row.display" :org="r.row.is_org" /><span class="cut">{{ r.row.display }}</span><span class="small cut grow">{{ r.row.subtitle }}</span><span class="small" :style="{ color: WORDS[r.state][1] }">{{ WORDS[r.state][0] }}</span></button></Scroll></div>
      <Fl name="Give them a label"><Suggest v-model="label" :from="s.over.labels.map((l) => l.name)" placeholder="You can leave this empty" label="Label" /></Fl>
    </div>
    <div class="dacts"><span class="left small">A backup is made first.</span><button class="btn" @click="emit('done')">Cancel</button><button class="btn main" :disabled="!picks.size || busy" @click="go">Import {{ picks.size }}</button></div>
  </Dialog>
</template>
