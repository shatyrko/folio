<script setup>
// A question: one sentence, and buttons that say what they do. A button is [answer, words, kind, 1 when Return means it].
import { computed } from 'vue';
import Dialog from '../components/Dialog.vue';
import Icon from '../components/Icon.vue';
const p = defineProps({ title: String, text: String, kind: String, buttons: Array });
const emit = defineEmits(['done']);
const first = computed(() => p.buttons.find((b) => b[3]) ?? p.buttons.find((b) => b[2] === 'main') ?? p.buttons[0]);
</script>
<template>
  <Dialog title="Folio" :width="430" @done="emit('done')" @enter="emit('done', first[0])">
    <div class="dbody"><div class="question"><Icon :name="kind === 'warning' ? 'warn' : 'help'" :color="kind === 'warning' ? 'var(--c-warn)' : 'var(--accent)'" /><div class="grow"><h3>{{ title }}</h3><div>{{ text }}</div></div></div></div>
    <div class="dacts"><button v-for="b in buttons" :key="b[1]" class="btn" :class="b[2]" :data-first="b === first || undefined" @click="emit('done', b[0])">{{ b[1] }}</button></div>
  </Dialog>
</template>
