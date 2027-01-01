<script setup>
import { version } from '../../package.json';
import { openUrl } from '../api.js';
import { s } from '../state.js';
import { plural } from '../words.js';
import Dialog from '../components/Dialog.vue';
import logo from '../../src-tauri/icons/icon.svg';
const emit = defineEmits(['done']);
</script>
<template>
  <Dialog title="About Folio" :width="380" @done="emit('done')" @enter="emit('done')">
    <div class="dbody" style="align-items: center; text-align: center; gap: 6px"><img :src="logo" width="72" height="72" alt="" /><b style="font-size: var(--text-heading)">Folio {{ version }}</b><span>An address book for Linux.</span><span class="small">{{ plural(s.over.total, 'contact') }}, each in a vCard file of its own on this computer.</span><span class="small">Free software, GPL 3 or later. Icons by Lucide.</span><button class="link" style="margin-top: 6px" @click="openUrl('https://github.com/shatyrko/folio')">github.com/shatyrko/folio</button></div>
    <div class="dacts" style="justify-content: center"><button class="btn main" data-first @click="emit('done')">Close</button></div>
  </Dialog>
</template>
