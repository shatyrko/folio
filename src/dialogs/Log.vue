<script setup>
// Writes down that you were in touch, when and about what.
import { reactive, ref } from 'vue';
import Dialog from '../components/Dialog.vue';
import Fl from '../components/Fl.vue';
import Icon from '../components/Icon.vue';
import { iso, LOGS } from '../words.js';
const p = defineProps({ kind: String, who: String });
const emit = defineEmits(['done']);
const e = reactive({ kind: p.kind, date: iso(), text: '' });
const day = (n) => iso(new Date(Date.now() - n * 86400000));
const other = ref(false);
const go = () => emit('done', { ...e, text: e.text.trim() });
</script>
<template>
  <Dialog :title="`Log a Contact with ${who}`" :width="530" @done="emit('done')" @enter="go">
    <div class="dbody">
      <div class="seg" style="align-self: flex-start; max-width: 100%"><button v-for="(v, k) in LOGS" :key="k" style="padding: 0 9px" :class="{ on: e.kind === k }" @click="e.kind = k"><Icon :name="v[0]" />{{ v[1] }}</button></div>
      <Fl name="When"><div class="line"><div class="seg"><button :class="{ on: !other && e.date === day(0) }" @click="other = false; e.date = day(0)">Today</button><button :class="{ on: !other && e.date === day(1) }" @click="other = false; e.date = day(1)">Yesterday</button><button :class="{ on: other }" @click="other = true">Another Day</button></div><input v-if="other" v-model="e.date" type="date" class="field" :max="iso()" aria-label="Day" /></div></Fl>
      <Fl name="What was it about?"><input v-model="e.text" class="field" data-first placeholder="You can leave this empty" /></Fl>
    </div>
    <div class="dacts"><button class="btn" @click="emit('done')">Cancel</button><button class="btn main" :disabled="!e.date" @click="go">Save</button></div>
  </Dialog>
</template>
