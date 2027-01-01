<script setup>
// A picture made of an emoji on a color.
import { ref } from 'vue';
import { COLORS } from '../icons.js';
import Dialog from '../components/Dialog.vue';
const emit = defineEmits(['done']);
const ALL = [...'😀😎🤓🥳😇🤠👩👨👧👦👵👴🧔👩‍🍳🐶🐱🦊🐻🐼🐸🦁🐝🦉🐢🌵🌻🌲🍀🍕🍰☕🍷⚽🎸🎨📚🚲⛵🏠🏥🏫🔧💼⭐❤️'.matchAll(/\p{Extended_Pictographic}(?:\uFE0F|\u200D\p{Extended_Pictographic})*/gu)].map((m) => m[0]);
const e = ref(ALL[0]), color = ref('blue');
function go() {
  const c = Object.assign(document.createElement('canvas'), { width: 320, height: 320 }), g = c.getContext('2d');
  g.fillStyle = COLORS[color.value];
  g.fillRect(0, 0, 320, 320);
  g.fillStyle = 'rgb(255 255 255 / .55)';
  g.fillRect(0, 0, 320, 320);
  g.font = '190px "Noto Color Emoji", sans-serif';
  g.textAlign = 'center';
  // in the middle by what is really drawn, not by the line of the text
  const m = g.measureText(e.value);
  g.fillText(e.value, 160, 160 + (m.actualBoundingBoxAscent - m.actualBoundingBoxDescent) / 2);
  emit('done', c.toDataURL('image/jpeg', 0.9));
}
</script>
<template>
  <Dialog title="Emoji as the Picture" :width="400" @done="emit('done')" @enter="go">
    <div class="dbody">
      <div class="emojis"><button v-for="x in ALL" :key="x" :class="{ on: x === e }" :style="x === e && { background: `color-mix(in srgb, ${COLORS[color]} 45%, #fff)` }" @click="e = x">{{ x }}</button></div>
      <div class="line accents" style="display: flex"><button v-for="(v, k) in COLORS" :key="k" :class="{ on: k === color }" :style="{ '--dot': v }" :aria-label="k" @click="color = k"></button></div>
    </div>
    <div class="dacts"><button class="btn" @click="emit('done')">Cancel</button><button class="btn main" data-first @click="go">Use Emoji</button></div>
  </Dialog>
</template>
<style>
.emojis { display: grid; grid-template-columns: repeat(9, 1fr); gap: 4px; } .emojis button { aspect-ratio: 1; justify-content: center; font-size: 21px; border-radius: 99px; } .emojis button:hover { background: var(--c-pill); }
</style>
