<script setup>
// A field of a form: its name above it, a mistake at the right end of that line, a plus for one more.
import Ib from './Ib.vue';
defineProps({ name: String, field: String, bad: String, plus: String });
defineEmits(['plus']);
</script>
<template>
  <div class="fl" :data-field="field"><label v-if="name">{{ name }}<Ib v-if="plus" icon="plus" :tip="plus" tabindex="-1" @click.prevent="$emit('plus')" /><span v-if="bad" class="bad" role="alert">{{ bad }}</span></label><slot /></div>
</template>
