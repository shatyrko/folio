<script setup>
// One word is asked for. `work` may refuse it; then the reason is at the field.
import { ref } from 'vue';
import Dialog from '../components/Dialog.vue';
import Fl from '../components/Fl.vue';
const p = defineProps({ title: String, label: String, value: { type: String, default: '' }, ok: String, work: Function });
const emit = defineEmits(['done']);
const text = ref(p.value), bad = ref('');
async function go() {
  const t = text.value.trim();
  if (!t || t === p.value) return t ? emit('done') : (bad.value = 'It needs a name.');
  try { await p.work(t); emit('done', t); } catch (e) { bad.value = e.message; }
}
</script>
<template>
  <Dialog :title="title" :width="400" @done="emit('done')" @enter="go">
    <div class="dbody"><Fl :name="label" :bad="bad"><input v-model="text" class="field" data-first spellcheck="false" @input="bad = ''" /></Fl></div>
    <div class="dacts"><button class="btn" @click="emit('done')">Cancel</button><button class="btn main" @click="go">{{ ok }}</button></div>
  </Dialog>
</template>
