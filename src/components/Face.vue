<script setup>
// The picture of a contact; without one, the first letters in a color of their own.
import { computed, watchEffect } from 'vue';
import { photo, s } from '../state.js';
import { initials, toneOf } from '../words.js';
import Icon from './Icon.vue';
const p = defineProps({ row: Object, src: String, name: String, org: Boolean });
const name = computed(() => p.row?.display ?? p.name);
const url = computed(() => (p.row ? p.row.has_photo && s.photos[p.row.id + ':' + p.row.updated] : p.src));
watchEffect(() => p.row?.has_photo && !url.value && photo(p.row.id, p.row.updated));
const letters = computed(() => initials(name.value));
</script>
<template>
  <span class="face" :style="!url && { '--tone': toneOf(name) }" aria-hidden="true">
    <img v-if="url" :src="url" alt="" decoding="async" /><Icon v-else-if="row?.is_org || org" name="building-2" /><template v-else-if="letters">{{ letters }}</template><Icon v-else name="user" />
  </span>
</template>
