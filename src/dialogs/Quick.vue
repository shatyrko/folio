<script setup>
// Turns the end of an email, or any text, into a contact. The form opens with it, so that it can be checked.
import { computed, ref, watch } from 'vue';
import { call } from '../api.js';
import { EMPTY, tidy } from '../state.js';
import { later } from '../ui.js';
import { asText, clone } from '../words.js';
import Dialog from '../components/Dialog.vue';
const emit = defineEmits(['done']);
const text = ref(''), c = ref(null);
const read = later(async () => (c.value = text.value.trim() ? await call('quick', { text: text.value }).catch(() => null) : null), 120);
watch(text, () => read());
const seen = computed(() => (c.value ? asText(c.value).split('\n').filter((l) => l !== 'Unnamed') : []));
function go() {
  if (!c.value) return;
  const made = tidy({ ...clone(EMPTY), ...c.value });
  emit('done', { ...made, id: '', created: 0, updated: 0 });
}
</script>
<template>
  <Dialog title="New Contact from Text" :width="560" @done="emit('done')">
    <div class="dbody">
      <div class="small">Paste the end of an email or a line with a name, a number and an address. Folio finds the parts.</div>
      <textarea v-model="text" class="field" rows="6" data-first style="min-height: 130px" placeholder="Anna Bristol&#10;Head of Design, Northwind Labs&#10;+44 7700 900321&#10;anna@northwind.example" @keydown.ctrl.enter.prevent="go"></textarea>
      <div v-if="seen.length" class="note" style="--tone: var(--c-good); align-items: flex-start"><div class="grow may" style="white-space: pre-line">{{ seen.join('\n') }}</div></div>
    </div>
    <div class="dacts"><button class="btn" @click="emit('done')">Cancel</button><button class="btn main" :disabled="!seen.length" data-tip="Opens the form with it" data-keys="Ctrl+Return" @click="go">Continue</button></div>
  </Dialog>
</template>
