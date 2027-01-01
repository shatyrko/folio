<script setup>
// A smart list is a search with a name.
import { ref, watch } from 'vue';
import { call } from '../api.js';
import { later } from '../ui.js';
import { plural } from '../words.js';
import Dialog from '../components/Dialog.vue';
import Fl from '../components/Fl.vue';
const p = defineProps({ list: Object });
const emit = defineEmits(['done']);
const name = ref(p.list.name), query = ref(p.list.query), bad = ref(''), count = ref(null);
const look = later(async () => (count.value = query.value.trim() ? await call('count', { text: query.value }).catch(() => null) : null), 120);
watch(query, () => look(), { immediate: true });
const TRY = [['birthday:30', 'birthday in the next 30 days'], ['quiet:90 has:log', 'not heard from for 90 days'], ['#Friends city:hamburg', 'friends in Hamburg'], ['is:company no:phone', 'companies without a phone number']];
async function go() {
  if (!name.value.trim()) return (bad.value = 'It needs a name.');
  try { emit('done', await call('smart_save', { list: { id: p.list.id, name: name.value, query: query.value } })); } catch (e) { bad.value = e.message; }
}
</script>
<template>
  <Dialog :title="list.id ? 'Edit Smart List' : 'New Smart List'" :width="500" @done="emit('done')" @enter="go">
    <div class="dbody">
      <div class="small">A smart list shows everybody who fits a search, now and later.</div>
      <Fl name="Name" :bad="bad"><input v-model="name" class="field" data-first spellcheck="false" @input="bad = ''" /></Fl>
      <Fl name="Search"><input v-model="query" class="field" placeholder="birthday:30" spellcheck="false" @input="bad = ''" /></Fl>
      <div class="small">{{ count == null ? 'For example:' : `${plural(count, 'contact')} ${count === 1 ? 'fits' : 'fit'} now.` }}</div>
      <div class="col" style="gap: 2px; margin-top: -6px"><button v-for="[q, t] in TRY" :key="q" class="trow" style="min-height: 30px" @click="query = q"><code>{{ q }}</code><span class="small cut">{{ t }}</span></button></div>
    </div>
    <div class="dacts"><button class="btn" @click="emit('done')">Cancel</button><button class="btn main" :disabled="!query.trim()" @click="go">{{ list.id ? 'Save' : 'Create' }}</button></div>
  </Dialog>
</template>
