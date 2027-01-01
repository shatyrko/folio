<script setup>
// Everything above the panes, in this order: dialogs, messages, menus, the tooltip.
import { nextTick, ref, watch } from 'vue';
import { closeMenu, dialogs, menu, root, ui } from '../ui.js';
import Icon from './Icon.vue';
import Menu from './Menu.vue';
const tip = ref(null), at = ref({});
watch(() => ui.tip, async (t) => {
  if (!t) return;
  at.value = { visibility: 'hidden' };
  await nextTick();
  if (!tip.value) return;
  const w = tip.value.offsetWidth, h = tip.value.offsetHeight, W = root().clientWidth, H = root().clientHeight, b = t.box;
  let x = (b.left + b.right) / 2 - w / 2, y = b.bottom + 6;
  if (t.side) [x, y] = [b.right + 6, (b.top + b.bottom) / 2 - h / 2];
  else if (y + h > H - 6) y = b.top - 6 - h;
  at.value = { left: Math.round(Math.max(6, Math.min(x, W - w - 6))) + 'px', top: Math.round(Math.max(6, y)) + 'px' };
});
</script>
<template>
  <component :is="d.comp" v-for="d in dialogs" :key="d.key" v-bind="d.props" :inert="d !== dialogs.at(-1) || undefined" @done="d.done" />
  <div v-if="ui.toast" :key="ui.toast.key" class="toast" role="status"><Icon v-if="ui.toast.bad" name="warn" color="var(--c-warn)" />{{ ui.toast.text }}</div>
  <template v-if="menu">
    <div class="veil" @pointerdown.stop.prevent="closeMenu()" @contextmenu.prevent.stop="closeMenu()" @wheel.stop></div>
    <Menu :key="menu.key" :m="menu" />
  </template>
  <div v-if="ui.tip" ref="tip" class="tip" role="tooltip" :style="at">{{ ui.tip.text }}</div>
</template>
