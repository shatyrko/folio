<script setup>
// Several short words in one field: Return or a comma makes one of them.
import { ref } from 'vue';
import Icon from './Icon.vue';
const v = defineModel();
defineProps({ label: String, placeholder: String });
const text = ref('');
function add() {
  const t = text.value.replace(/,/g, '').trim();
  text.value = '';
  if (t && !v.value.includes(t)) v.value = [...v.value, t];
}
</script>
<template>
  <div class="field chips" @click="$event.currentTarget.querySelector('input').focus()">
    <span v-for="(x, i) in v" :key="x" class="tag">{{ x }}<button :aria-label="`Remove ${x}`" tabindex="-1" @click.stop="v = v.filter((_, k) => k !== i)"><Icon name="x" /></button></span>
    <input v-model="text" :placeholder="v.length ? '' : placeholder" :aria-label="label" spellcheck="false" @keydown.enter.prevent.stop="add" @keydown="$event.key === ',' && ($event.preventDefault(), add())" @blur="add" @keydown.backspace="!text && v.length && (v = v.slice(0, -1))" />
  </div>
</template>
