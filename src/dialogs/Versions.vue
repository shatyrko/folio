<script setup>
// How a contact was before. A look at it first, then it can be brought back; the one of now becomes an earlier version too.
import { onMounted, ref } from 'vue';
import { call } from '../api.js';
import { change } from '../state.js';
import { guard } from '../ui.js';
import { asText, stamp } from '../words.js';
import Dialog from '../components/Dialog.vue';
import Scroll from '../components/Scroll.vue';
const p = defineProps({ id: String });
const emit = defineEmits(['done']);
const list = ref([]), at = ref(null), old = ref(null);
const look = (v) => guard(async () => { at.value = v.at; old.value = await call('version', { id: p.id, at: v.at }); });
onMounted(() => guard(async () => { list.value = await call('versions', { id: p.id }); if (list.value[0]) look(list.value[0]); }));
async function back() {
  if (await change('version_restore', { id: p.id, at: at.value }, p.id)) emit('done');
}
</script>
<template>
  <Dialog title="Earlier Versions" :width="640" :height="440" sizable @done="emit('done')">
    <div class="dbody grow" style="flex-direction: row">
      <div class="table" style="flex: 0 0 240px"><Scroll><button v-for="v in list" :key="v.at" class="trow col" style="align-items: flex-start; gap: 1px; justify-content: center; min-height: 44px" :style="v.at === at && { background: 'color-mix(in srgb, var(--accent) 22%, transparent)' }" @click="look(v)"><span>{{ stamp(v.at, true) }}</span><span class="small cut" style="max-width: 100%">{{ v.changed.length ? 'Before: ' + v.changed.join(', ') : 'Small changes' }}</span></button></Scroll></div>
      <div class="grow" style="display: flex"><Scroll><div v-if="old" class="may" style="white-space: pre-line; line-height: 1.5; padding: 4px 6px">{{ asText(old) }}<template v-if="old.notes">{{ '\n\n' + old.notes }}</template><template v-if="old.categories.length">{{ '\n\nLabels: ' + old.categories.join(', ') }}</template></div></Scroll></div>
    </div>
    <div class="dacts"><button class="btn" @click="emit('done')">Close</button><button class="btn main" :disabled="!old" @click="back">Bring Back</button></div>
  </Dialog>
</template>
