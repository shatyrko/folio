<script setup>
// A day, a month and, if you know it, a year.
import { MONTHS } from '../words.js';
import Pick from './Pick.vue';
const p = defineProps({ d: Object });
const months = MONTHS.map((m, i) => [i + 1, m, 'calendar']);
const num = (v, max) => { const n = parseInt(v, 10); return n > 0 && n <= max ? n : null; };
</script>
<template>
  <div class="line" style="gap: 6px">
    <input class="field" style="flex: 0 0 52px" :value="d.day || ''" placeholder="Day" aria-label="Day" inputmode="numeric" maxlength="2" @input="d.day = num($event.target.value, 31) ?? 0" />
    <Pick :model-value="d.month || ''" :options="[['', 'Month', 'calendar'], ...months]" label="Month" class="grow" @update:model-value="d.month = $event || 0" />
    <input class="field" style="flex: 0 0 64px" :value="d.year || ''" placeholder="Year" aria-label="Year" inputmode="numeric" maxlength="4" @input="d.year = $event.target.value.length === 4 ? num($event.target.value, 9999) : null" />
  </div>
</template>
