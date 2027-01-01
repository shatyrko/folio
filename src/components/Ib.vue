<script setup>
// A button that is only an icon: its words and its shortcut are in a tooltip.
import Icon from './Icon.vue';
defineProps({ icon: String, tip: String, keys: String, fill: Boolean, kind: { type: String, default: 'ib' } });
</script>
<template>
  <button :class="kind" :data-tip="tip" :data-keys="keys" :aria-label="tip"><Icon :name="icon" :fill="fill" /></button>
</template>
