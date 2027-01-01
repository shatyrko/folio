<script setup>
// A dialog inside of the window: the strip moves it, the corner changes its size, Esc and the cross are Cancel.
import { onBeforeUnmount, onMounted, ref } from 'vue';
import { dialogs, menu, root } from '../ui.js';
import Ib from './Ib.vue';
const p = defineProps({ title: String, width: Number, height: Number, sizable: Boolean, css: String, label: String });
const emit = defineEmits(['done', 'enter']);
const box = ref(null), moved = ref([0, 0]), size = ref([p.width, p.height]);
function pull(e, how) {
  if (e.button || e.target.closest('button')) return;
  e.preventDefault();
  const [x, y] = [e.clientX, e.clientY], r = box.value.getBoundingClientRect(), W = root().clientWidth, H = root().clientHeight, from = [...moved.value];
  const go = (m) => {
    const [dx, dy] = [m.clientX - x, m.clientY - y];
    if (how === 'move') {
      // partly out of the window is fine, but the cross stays in reach
      const nx = Math.max(60 - r.right, Math.min(W - 40 - r.right + 0, dx)), ny = Math.max(-r.top, Math.min(H - 44 - r.top, dy));
      moved.value = [from[0] + nx, from[1] + ny];
    } else {
      size.value = [Math.max(360, r.width + dx * 2), Math.max(240, r.height + dy * 2)];
    }
  };
  const end = () => {
    moved.value = moved.value.map(Math.round);
    removeEventListener('pointermove', go);
    removeEventListener('pointerup', end);
  };
  addEventListener('pointermove', go);
  addEventListener('pointerup', end);
}
function key(e) {
  if (menu.value || dialogs.at(-1)?.done === undefined || !box.value || box.value.closest('[inert]')) return;
  if (e.key === 'Escape') { e.preventDefault(); e.stopImmediatePropagation(); emit('done'); }
  if (e.key === 'Enter' && !e.target.matches('button, textarea') && !e.isComposing && !e.defaultPrevented) { e.preventDefault(); emit('enter'); }
}
onMounted(() => {
  addEventListener('keydown', key);
  const first = box.value.querySelector('[data-first]') ?? box.value;
  first.focus({ preventScroll: true });
  first.select?.();
});
onBeforeUnmount(() => removeEventListener('keydown', key));
</script>
<template>
  <div class="dim">
    <div ref="box" class="dialog" :class="css" role="dialog" aria-modal="true" :aria-label="title" tabindex="-1" :style="{ width: size[0] && size[0] + 'px', height: size[1] && size[1] + 'px', transform: `translate(${moved[0]}px, ${moved[1]}px)` }">
      <div class="strip" @pointerdown="pull($event, 'move')"><span class="cut">{{ title }}</span><Ib icon="x" tip="Close" keys="Esc" kind="ib cross" @click="$emit('done')" /></div>
      <slot />
      <div v-if="sizable" class="pull" @pointerdown="pull($event, 'size')"></div>
    </div>
  </div>
</template>
