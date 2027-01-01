<script setup>
// Contacts that are probably the same: what each of them has, what would become of them, and the two answers.
import { computed, onMounted, ref } from 'vue';
import { call } from '../api.js';
import { change, edit, merge, s, show } from '../state.js';
import { guard } from '../ui.js';
import { addressText, asText, cap, formatDate, plural, title } from '../words.js';
import Face from './Face.vue';
import Icon from './Icon.vue';
import Scroll from './Scroll.vue';
const p = defineProps({ list: Array, why: String });
const look = ref(null);
onMounted(() => guard(async () => (look.value = await call('same', { ids: p.list }))));
const lines = (c) => asText(c).split('\n').slice(1);
const all = computed(() => {
  const m = look.value?.merged;
  if (!m) return [];
  const v = (k, one) => m[k].filter((x) => x.value).map((x) => [cap(x.label) || one, x.value]);
  return [...v('phones', 'Phone'), ...v('emails', 'Email'), ...v('ims', 'Messenger'), ...m.orgs.map((o) => [o.company ? 'Company' : 'Job', [o.title, o.company].filter(Boolean).join(', ')]), ...m.addresses.map((a) => [cap(a.label) || 'Address', addressText(a)]), ...v('urls', 'Website'), ...v('social', 'Profile'), ...v('relations', 'Related'),
    ...m.dates.map((d) => [cap(d.label), formatDate(d)]), ...(m.categories.length ? [['Labels', m.categories.join(', ')]] : []), ...(m.notes ? [['Notes', m.notes]] : [])];
});
</script>
<template>
  <div class="pagetop topline" data-drag><span class="ptitle cut" style="margin: 0">{{ look ? title(look.contacts[0]) : '' }}</span><span class="grow"></span><button class="btn" @click="change('dismiss', { ids: list }, null)">Not the Same</button><button class="btn main" @click="merge(list)"><Icon name="merge" />Merge</button></div>
  <Scroll v-if="look"><div class="inner">
    <div class="note" style="--tone: var(--c-link)"><Icon name="info" /><span class="grow">These look like one: {{ why.split(' · ')[1] }}. Merging keeps everything both of them have, and Ctrl+Z takes it back.</span></div>
    <div class="both">
      <button v-for="c in look.contacts" :key="c.id" class="side1" @click="show(c.id)"><span class="line"><Face :src="c.photo" :name="title(c)" :org="c.kind === 'org'" /><b class="cut">{{ title(c) }}</b></span><span v-for="(l, i) in lines(c)" :key="i" class="small">{{ l }}</span><span v-if="c.notes" class="small">{{ c.notes }}</span></button>
    </div>
    <div><div class="sect">After merging</div><div v-for="([k, v], i) in all" :key="i" class="frow"><span class="fname">{{ k }}</span><span class="val may">{{ v }}</span></div></div>
  </div></Scroll>
</template>
<style>
.both { display: grid; grid-template-columns: repeat(auto-fit, minmax(210px, 1fr)); gap: 10px; }
.side1 { flex-direction: column; align-items: flex-start; gap: 3px; padding: 10px 12px; border-radius: 8px; background: var(--c-pill); min-width: 0; line-height: 1.35; } .side1:hover { background: var(--c-pillover, var(--c-hover)); } .side1 .line { max-width: 100%; margin-bottom: 3px; } .side1 b { font-weight: 600; }
</style>
