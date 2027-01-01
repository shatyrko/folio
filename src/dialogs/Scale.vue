<script setup>
// The size of the whole app. It counts at once: nothing is started again and nothing is lost.
import { ref } from 'vue';
import { shell } from '../api.js';
import { patch, s } from '../state.js';
import Dialog from '../components/Dialog.vue';
import Num from '../components/Num.vue';
const emit = defineEmits(['done']);
const n = ref(s.settings.scale);
async function go() {
  const v = Math.max(50, Math.min(300, n.value));
  emit('done');
  await shell.zoom(v);
  await patch({ scale: v });
}
</script>
<template>
  <Dialog title="Scale Factor" :width="360" @done="emit('done')" @enter="go">
    <div class="dbody"><div class="line"><span class="grow">Size of the whole app</span><Num v-model="n" :min="50" :max="300" :step="5" unit=" %" first label="Scale factor in percent" /></div><div class="small">50 to 300 %. It counts at once.</div></div>
    <div class="dacts"><button class="btn left" :disabled="n === 100" @click="n = 100">100 %</button><button class="btn" @click="emit('done')">Cancel</button><button class="btn main" @click="go">OK</button></div>
  </Dialog>
</template>
