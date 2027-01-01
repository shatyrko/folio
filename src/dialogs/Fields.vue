<script setup>
// Which fields a form begins with. Your own sets are kept beside the built-in ones.
import { computed, ref } from 'vue';
import { call } from '../api.js';
import { patch, s } from '../state.js';
import { guard } from '../ui.js';
import { clone } from '../words.js';
import Dialog from '../components/Dialog.vue';
import Icon from '../components/Icon.vue';
import Scroll from '../components/Scroll.vue';
const emit = defineEmits(['done']);
const all = ref(clone(s.catalog.templates)), now = ref(s.settings.active_template);
const t = computed(() => all.value.find((x) => x.name === now.value) ?? all.value[0]);
const groups = computed(() => { const g = {}; for (const f of s.catalog.fields) if (!['kind', 'categories'].includes(f.key)) (g[f.group] ??= []).push(f); return g; });
const names = { Reach: 'Ways to reach', Personal: 'About the person', Other: 'Other', Name: 'Name', Work: 'Work' };
function flip(f) {
  if (f.required) return;
  let x = t.value;
  if (x.builtin) {
    // a built-in set stays as it is: the change makes one of your own
    const free = (n, i = 1) => (all.value.some((o) => o.name === n + (i > 1 ? ' ' + i : '')) ? free(n, i + 1) : n + (i > 1 ? ' ' + i : ''));
    x = { name: free('My ' + x.name), builtin: false, fields: [...x.fields] };
    all.value.push(x);
    now.value = x.name;
  }
  x = t.value;
  x.fields = x.fields.includes(f.key) ? x.fields.filter((k) => k !== f.key) : [...x.fields, f.key];
}
const rename = (e) => { const n = e.target.value.trim(); if (!n || all.value.some((x) => x !== t.value && x.name === n)) return (e.target.value = t.value.name); t.value.name = n; now.value = n; };
function drop() { const i = all.value.indexOf(t.value); all.value.splice(i, 1); now.value = all.value[Math.max(0, i - 1)].name; }
async function go() {
  await patch({ custom_templates: all.value.filter((x) => !x.builtin), active_template: now.value });
  await guard(async () => (s.catalog = await call('catalog')));
  emit('done', true);
}
</script>
<template>
  <Dialog title="Fields of the Form" :width="640" :height="540" sizable @done="emit('done')" @enter="go">
    <div class="dbody grow" style="flex-direction: row">
      <div class="col" style="flex: 0 0 170px; gap: 2px"><button v-for="x in all" :key="x.name" class="siderow navrow" :class="{ on: x.name === now }" @click="now = x.name"><Icon name="sliders" :color="x.builtin ? '' : 'violet'" /><span class="cut">{{ x.name }}</span></button></div>
      <div class="grow col" style="gap: 8px">
        <div v-if="!t.builtin" class="line"><input class="field" :value="t.name" aria-label="Name" spellcheck="false" @change="rename" @keydown.enter.stop.prevent="rename" /><button class="btn danger" @click="drop"><Icon name="trash" />Delete</button></div>
        <div v-else class="small">Built in. Changing something makes a set of your own.</div>
        <div class="table"><Scroll><template v-for="(l, g) in groups" :key="g"><div class="mhead">{{ names[g] ?? g }}</div><button v-for="f in l" :key="f.key" class="trow tick" style="min-height: 30px" :class="{ on: f.required || t.fields.includes(f.key), off: f.required }" role="checkbox" :aria-checked="f.required || t.fields.includes(f.key)" @click="flip(f)"><span class="tbox"><Icon name="check" /></span><Icon :name="f.icon" style="color: var(--c-label); --s: 15px" /><span class="cut">{{ f.label }}</span></button></template></Scroll></div>
        <div class="small">A field that is filled in is always shown.</div>
      </div>
    </div>
    <div class="dacts"><button class="btn" @click="emit('done')">Cancel</button><button class="btn main" @click="go">OK</button></div>
  </Dialog>
</template>
<style>
[data-look=simple] .navrow.on::before { background: color-mix(in srgb, var(--accent) calc(var(--a-row) * 1%), var(--c-pane)); } [data-look=glass] .navrow.on::before { background: color-mix(in srgb, var(--accent) 26%, transparent); } .navrow { width: 100%; flex: none; }
</style>
