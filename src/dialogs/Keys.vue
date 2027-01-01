<script setup>
import Dialog from '../components/Dialog.vue';
import Scroll from '../components/Scroll.vue';
const emit = defineEmits(['done']);
const ALL = [
  ['Contacts', [['Ctrl+N', 'New contact'], ['Ctrl+Shift+N', 'New contact from text'], ['Ctrl+E, F2, Return', 'Edit'], ['Ctrl+D', 'Duplicate'], ['Ctrl+Shift+F', 'Favorite'], ['Ctrl+C', 'Copy as text'], ['Delete', 'Move to the Trash'], ['Ctrl+Z', 'Undo'], ['Ctrl+Shift+Z', 'Redo']]],
  ['List', [['Ctrl+F, F3', 'Search'], ['F1', 'What can be typed there'], ['A to Z', 'Go to a name'], ['↑ ↓ Page Home End', 'Move'], ['Shift+↑ ↓', 'Choose several'], ['Ctrl+A', 'Choose all'], ['Menu, Shift+F10', 'Menu of the contact']]],
  ['Form', [['Ctrl+S', 'Save'], ['Esc', 'Leave'], ['Ctrl+V', 'Paste a picture']]],
  ['Window', [['F10', 'Main menu'], ['F9', 'Narrow sidebar'], ['F11', 'Full screen'], ['F5', 'Sync with Google'], ['Ctrl+O', 'Import'], ['Ctrl+,', 'Settings'], ['Ctrl+Q', 'Quit']]],
];
</script>
<template>
  <Dialog title="Keyboard Shortcuts" :width="680" :height="610" sizable @done="emit('done')" @enter="emit('done')">
    <Scroll><div class="keysgrid"><div v-for="[name, list] in ALL" :key="name"><div class="sect">{{ name }}</div><div v-for="[k, t] in list" :key="k" class="frow" style="min-height: 30px; padding: 3px 0"><span class="grow">{{ t }}</span><span class="small">{{ k }}</span></div></div></div></Scroll>
  </Dialog>
</template>
<style>
.keysgrid { display: grid; grid-template-columns: 1fr 1fr; gap: 14px 32px; padding: 4px 22px 22px; }
</style>
