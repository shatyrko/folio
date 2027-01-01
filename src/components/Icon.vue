<script setup>
import { ICONS, tint } from '../icons.js';
defineProps({ name: String, color: String, fill: Boolean });
</script>
<template>
  <span class="i" :style="color && { color: tint(color) }"><component :is="ICONS[name] ?? ICONS.hash" :stroke-width="1.75" :fill="fill ? 'currentColor' : 'none'" aria-hidden="true" /></span>
</template>
