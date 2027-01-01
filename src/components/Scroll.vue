<script setup>
// A place that scrolls, with a thin bar that lies over it and is only there while it moves.
import { onBeforeUnmount, onMounted, ref } from 'vue';
const emit = defineEmits(['scroll']);
const el = ref(null), thumb = ref(null), seen = ref(false), held = ref(false);
let timer, size = 0;
function place() {
  const e = el.value;
  const room = e.scrollHeight - e.clientHeight;
  if (room <= 1) return (seen.value = false);
  size = Math.max(24, (e.clientHeight * e.clientHeight) / e.scrollHeight);
  thumb.value.style.height = size + 'px';
  thumb.value.style.transform = `translateY(${(e.scrollTop / room) * (e.clientHeight - size)}px)`;
  return true;
}
const quiet = () => { clearTimeout(timer); timer = setTimeout(() => !held.value && (seen.value = false), 900); };
function moved() {
  if (place()) { seen.value = true; quiet(); }
  emit('scroll', el.value);
}
function grab(e) {
  e.preventDefault();
  const from = e.clientY, top = el.value.scrollTop, k = (el.value.scrollHeight - el.value.clientHeight) / (el.value.clientHeight - size);
  held.value = true;
  const go = (m) => (el.value.scrollTop = top + (m.clientY - from) * k);
  const end = () => { held.value = false; quiet(); removeEventListener('pointermove', go); removeEventListener('pointerup', end); };
  addEventListener('pointermove', go);
  addEventListener('pointerup', end);
}
onMounted(() => el.value.addEventListener('scroll', moved, { passive: true }));
onBeforeUnmount(() => clearTimeout(timer));
defineExpose({ el });
</script>
<template>
  <div class="scrollbox">
    <div ref="el" class="scroll" tabindex="-1"><slot /></div>
    <div ref="thumb" class="thumb" :class="{ seen, held }" @pointerdown="grab" @pointerenter="seen && (held = true)" @pointerleave="held = false; quiet()"></div>
  </div>
</template>
