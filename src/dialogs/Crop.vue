<script setup>
// The part of a picture that is used: pull it with the mouse, make it larger with the wheel or the slider.
import { onMounted, ref } from 'vue';
import Dialog from '../components/Dialog.vue';
import Icon from '../components/Icon.vue';
const p = defineProps({ url: String });
const emit = defineEmits(['done']);
const S = 280, OUT = 320;
const canvas = ref(null), zoom = ref(1), bad = ref(false);
let img, x = 0, y = 0;
const fit = () => (S / Math.min(img.width, img.height)) * zoom.value;
function paint(ctx, size) {
  const k = fit(), w = img.width * k, h = img.height * k, f = size / S;
  x = Math.max(S - w, Math.min(0, x));
  y = Math.max(S - h, Math.min(0, y));
  ctx.fillStyle = '#fff';
  ctx.fillRect(0, 0, size, size);
  ctx.imageSmoothingQuality = 'high';
  ctx.drawImage(img, x * f, y * f, w * f, h * f);
}
const draw = () => img && paint(canvas.value.getContext('2d'), canvas.value.width);
function larger(v) {
  const was = fit();
  zoom.value = Math.max(1, Math.min(5, v));
  const k = fit() / was; // the middle stays in the middle
  x = S / 2 - (S / 2 - x) * k;
  y = S / 2 - (S / 2 - y) * k;
  draw();
}
function pull(e) {
  const from = [e.clientX - x, e.clientY - y];
  const go = (m) => { [x, y] = [m.clientX - from[0], m.clientY - from[1]]; draw(); };
  const end = () => { removeEventListener('pointermove', go); removeEventListener('pointerup', end); };
  addEventListener('pointermove', go);
  addEventListener('pointerup', end);
}
onMounted(() => {
  const i = new Image();
  i.onload = () => { img = i; x = (S - i.width * fit()) / 2; y = (S - i.height * fit()) / 2; draw(); };
  i.onerror = () => (bad.value = true);
  i.src = p.url;
});
function go() {
  if (!img) return;
  const c = Object.assign(document.createElement('canvas'), { width: OUT, height: OUT });
  paint(c.getContext('2d'), OUT);
  emit('done', c.toDataURL('image/jpeg', 0.88));
}
</script>
<template>
  <Dialog title="Picture" :width="340" @done="emit('done')" @enter="go">
    <div class="dbody" style="align-items: center">
      <div v-if="bad" class="note" style="--tone: var(--c-danger)"><Icon name="warn" />This file is no picture that can be shown.</div>
      <template v-else><canvas ref="canvas" :width="S * 2" :height="S * 2" :style="{ width: S + 'px', height: S + 'px', borderRadius: '50%', cursor: 'grab', touchAction: 'none' }" @pointerdown.prevent="pull" @wheel.prevent="larger(zoom * ($event.deltaY < 0 ? 1.08 : 0.926))"></canvas>
        <div class="line" style="width: 100%; color: var(--c-label)"><Icon name="image" style="--s: 13px" /><input class="slide" type="range" min="1" max="5" step="0.01" :value="zoom" aria-label="Size" @input="larger(+$event.target.value)" /><Icon name="image" style="--s: 19px" /></div></template>
    </div>
    <div class="dacts"><button class="btn" @click="emit('done')">Cancel</button><button class="btn main" :disabled="bad" data-first @click="go">Use Picture</button></div>
  </Dialog>
</template>
<style>
.slide { -webkit-appearance: none; appearance: none; height: 16px; background: linear-gradient(var(--c-off), var(--c-off)) center / 100% 4px no-repeat; border-radius: 99px; cursor: default; } .slide::-webkit-slider-thumb { -webkit-appearance: none; width: 16px; height: 16px; border-radius: 99px; background: var(--accent); box-shadow: 0 1px 2px rgb(0 0 0 / .3); }
</style>
