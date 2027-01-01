<script setup>
// A row of the settings: name, one sentence when the name does not say it, and the control. With a switch the whole row works it.
const on = defineModel();
defineProps({ name: String, text: String, sw: Boolean, disabled: Boolean });
</script>
<template>
  <div v-if="sw" class="setting" @click="disabled || $event.target.closest('button, .field') || (on = !on)"><div class="grow">{{ name }}<div v-if="text" class="small">{{ text }}</div></div><slot /><button class="switch" :class="{ on }" role="switch" :aria-checked="!!on" :aria-label="name" :disabled="disabled" @click="on = !on"></button></div>
  <div v-else class="setting"><div class="grow">{{ name }}<div v-if="text" class="small">{{ text }}</div></div><slot /></div>
</template>
