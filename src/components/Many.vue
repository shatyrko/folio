<script setup>
// Several of the same kind, each with a label: phone numbers, email addresses, messengers… With `only`, just the label.
import { LABELS } from '../words.js';
import Fl from './Fl.vue';
import Ib from './Ib.vue';
import Pick from './Pick.vue';
import Suggest from './Suggest.vue';
const list = defineModel();
const label = defineModel('label');
const p = defineProps({ name: String, field: String, bad: String, own: String, star: String, mode: String, from: Array, only: Boolean, free: Boolean });
defineEmits(['more']);
const main = (l) => { const on = !l.pref; for (const x of list.value) x.pref = false; l.pref = on; };
</script>
<template>
  <Pick v-if="only" v-model="label" :options="LABELS[field]" :own="own" label="Label" />
  <Fl v-else :name="name" :field="field" :bad="bad" plus="One more" @plus="$emit('more')">
    <div v-for="(l, i) in list" :key="i" class="entry">
      <div v-if="free" class="field drop"><input v-model="l.label" placeholder="Name" aria-label="Name of the field" spellcheck="false" /></div><Pick v-else v-model="l.label" :options="LABELS[field]" :own="own" label="Label" />
      <Suggest v-if="from" v-model="l.value" class="grow" :from="from" :label="name" /><input v-else v-model="l.value" class="field" :class="{ wrong: bad && mode === 'email' && l.value && !/^\S+@\S+$/.test(l.value.trim()) }" :inputmode="mode" :aria-label="name" spellcheck="false" autocomplete="off" />
      <Ib v-if="star && list.length > 1" icon="star" :fill="l.pref" :tip="star" :class="{ starred: l.pref }" tabindex="-1" @click="main(l)" /><Ib icon="x" tip="Remove" tabindex="-1" @click="list.splice(i, 1)" />
    </div>
  </Fl>
</template>
