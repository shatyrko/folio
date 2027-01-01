<script setup>
// What can be typed in the search. Every example works: a click tries it.
import { s, search } from '../state.js';
import { closeMenu } from '../ui.js';
const PARTS = [
  ['Words', [['anna bristol', 'both words, anywhere'], ['"Head of Design"', 'exactly these words'], ['rossi or bianchi', 'one of them'], ['hart -lily', 'but not this one']]],
  ['In one field', [['name:hart', 'also company: title: city: country:'], ['#Friends', 'a label'], ['at:"Northwind Labs"', 'where they work'], ['email:northwind', 'also phone: web: note: log:'], ['interest:chess', 'also language: related:']]],
  ['What is there', [['has:birthday', 'also phone, email, address, photo, note…'], ['no:photo', 'what is missing'], ['is:favorite', 'also person, company, due, test']]],
  ['Time', [['birthday:march', 'or birthday:30 for the next 30 days'], ['added:1w', 'new in the last week (d, w, m, y)'], ['changed:3d', 'changed in the last 3 days'], ['quiet:90', 'no contact for 90 days']]],
];
const use = (q) => { s.query = q; if (s.view !== 'all') s.view = 'all'; closeMenu(); search.now(); };
</script>
<template>
  <div class="help">
    <template v-for="[name, list] in PARTS" :key="name">
      <h4>{{ name }}</h4>
      <div class="grid"><button v-for="[q, text] in list" :key="q" @click="use(q)"><code>{{ q }}</code><span class="small cut">{{ text }}</span></button></div>
    </template>
  </div>
</template>
