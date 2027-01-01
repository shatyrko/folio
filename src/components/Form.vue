<script setup>
import { computed, nextTick, onBeforeUnmount, onMounted, reactive, ref, watch } from 'vue';
import { call } from '../api.js';
import { cancelForm, dialog, patch, s, saveForm } from '../state.js';
import { guard, openDialog, openMenu, toast } from '../ui.js';
import { EVERY, everyText, LABELS, title } from '../words.js';
import Chips from './Chips.vue';
import DateField from './DateField.vue';
import Face from './Face.vue';
import Fl from './Fl.vue';
import Ib from './Ib.vue';
import Icon from './Icon.vue';
import Many from './Many.vue';
import Scroll from './Scroll.vue';
import Suggest from './Suggest.vue';

const f = s.form, c = f.c, box = ref(null), file = ref(null);
const org = computed(() => c.kind === 'org');
const added = reactive(new Set());
const known = ref({ name: [], company: [], title: [], department: [], city: [], country: [], language: [], interest: [] });
guard(async () => (known.value = { ...known.value, ...(await call('suggest')) }));
const zones = Intl.supportedValuesOf?.('timeZone') ?? [];

const some = (l) => l.some((x) => x.value);
const filled = {
  'name.prefix': () => c.name.prefix, 'name.middle': () => c.name.middle, 'name.suffix': () => c.name.suffix, 'name.maiden': () => c.name.maiden, 'name.phonetic': () => c.name.phonetic_given || c.name.phonetic_middle || c.name.phonetic_family, nicknames: () => c.nicknames.length,
  'org.company': () => c.orgs.some((o) => o.company), 'org.department': () => c.orgs.some((o) => o.department), 'org.title': () => c.orgs.some((o) => o.title), addresses: () => c.addresses.length, birthday: () => dateOf('birthday'), anniversary: () => dateOf('anniversary'), 'dates.other': () => others.value.length,
  gender: () => c.gender, pronouns: () => c.pronouns, languages: () => c.languages.length, timezone: () => c.timezone, geo: () => c.geo, interests: () => c.interests.length, notes: () => c.notes,
  ...Object.fromEntries(['phones', 'emails', 'urls', 'ims', 'social', 'keys', 'relations', 'custom'].map((k) => [k, () => some(c[k])])),
};
const dateOf = (label) => c.dates.find((d) => d.label === label);
const others = computed(() => c.dates.filter((d) => !['birthday', 'anniversary'].includes(d.label)));
const template = computed(() => s.catalog.templates.find((t) => t.name === s.settings.active_template) ?? s.catalog.templates[0]);
// what was filled in when the form came stays, also when it is emptied
const first = new Set(Object.keys(filled).filter((k) => filled[k]()));
const on = (k) => template.value.fields.includes(k) || added.has(k) || first.has(k);
const any = (...k) => k.some(on);
const hidden = computed(() => s.catalog.fields.filter((d) => !d.required && !['kind', 'categories'].includes(d.key) && !on(d.key)));

// a field that is shown has a line to write in
watch(() => s.catalog.fields.map((d) => on(d.key)).join(), () => {
  for (const k of ['phones', 'emails', 'urls', 'ims', 'social', 'keys', 'relations', 'custom']) if (on(k) && !c[k].length) more(k, false);
  if ((org.value || any('org.company', 'org.title', 'org.department')) && !c.orgs.length) c.orgs.push({ company: '', department: '', title: '', phonetic: '' });
  if (on('addresses') && !c.addresses.length) c.addresses.push(address());
  for (const k of ['birthday', 'anniversary']) if (on(k) && !dateOf(k)) c.dates.push({ label: k, year: null, month: 0, day: 0 });
  if (on('dates.other') && !others.value.length) c.dates.push({ label: 'other', year: null, month: 0, day: 0 });
}, { immediate: true });
function address() {
  return { label: ['home', 'work', 'other'].find((l) => !c.addresses.some((a) => a.label === l)) ?? 'other', po_box: '', extended: '', street: '', city: '', region: '', postcode: '', country: '', pref: false };
}
function more(k, focus = true) {
  const label = LABELS[k].find((l) => !c[k].some((x) => x.label === l)) ?? LABELS[k].at(-1) ?? '';
  c[k].push({ label, value: '', pref: false });
  if (focus) nextTick(() => box.value.el.querySelector(`[data-field="${k}"] .entry:last-of-type input`)?.focus());
}
const moreDates = () => c.dates.push({ label: 'other', year: null, month: 0, day: 0 });
function addField(k) {
  added.add(k);
  nextTick(() => { const e = box.value.el.querySelector(`[data-field="${k}"]`); e?.scrollIntoView({ block: 'center' }); e?.querySelector('input, textarea')?.focus(); });
}
const addMenu = () => {
  const groups = {};
  for (const d of hidden.value) (groups[d.group] ??= []).push(d);
  return Object.entries(groups).flatMap(([g, l], i) => [i && '-', { head: { Reach: 'Ways to reach', Personal: 'About' }[g] ?? g }, ...l.map((d) => ({ text: d.label, icon: d.icon === 'plus-square' ? 'plus-square' : d.icon, run: () => addField(d.key) }))]);
};
const templateMenu = () => [...s.catalog.templates.map((t) => ({ text: t.name, icon: 'sliders', chosen: t.name === template.value.name, run: () => patch({ active_template: t.name }) })), '-', { text: 'Choose Fields…', icon: 'settings', run: () => dialog('Fields') }];
const labelMenu = () => [{ input: 'New label…', icon: 'plus', run: (t) => c.categories.includes(t) || c.categories.push(t) }, ...[...new Set([...s.over.labels.map((l) => l.name), ...c.categories])].map((l) => ({ text: l, icon: 'tag', color: 'teal', checked: c.categories.includes(l), keep: true, run: () => (c.categories.includes(l) ? c.categories.splice(c.categories.indexOf(l), 1) : c.categories.push(l)) }))];

// a mistake is written beside the name of its field, and goes with the next key
watch(() => f.bad, (b) => b && nextTick(() => { const e = box.value.el.querySelector(`[data-field="${b.field}"]`); e?.scrollIntoView({ block: 'center' }); e?.querySelector('input')?.focus(); }));
const bad = (k) => (f.bad?.field === k ? f.bad.text : '');

// the picture
async function crop(blob) {
  const url = URL.createObjectURL(blob);
  const made = await dialog('Crop', { url });
  URL.revokeObjectURL(url);
  if (made) c.photo = made;
}
async function pasteIt() {
  try {
    for (const item of await navigator.clipboard.read()) {
      const type = item.types.find((t) => t.startsWith('image/'));
      if (type) return crop(await item.getType(type));
    }
    toast('There is no picture on the clipboard', true);
  } catch {
    toast('Press Ctrl+V to paste a picture');
  }
}
const onPaste = (e) => { const i = [...(e.clipboardData?.items ?? [])].find((x) => x.type.startsWith('image/')); if (i) { e.preventDefault(); crop(i.getAsFile()); } };
const photoMenu = () => [{ text: 'Choose Picture…', icon: 'image', run: () => file.value.click() }, { text: 'Paste Picture', icon: 'paste', keys: 'Ctrl+V', run: pasteIt }, { text: 'Use an Emoji…', icon: 'smile', run: async () => { const e = await openDialog((await import('../dialogs/Emoji.vue')).default); if (e) c.photo = e; } }, c.photo && '-', c.photo && { text: 'Remove Picture', icon: 'trash', bad: true, run: () => (c.photo = null) }];
const picked = (e) => { const x = e.target.files[0]; e.target.value = ''; if (x) crop(x); };

const grow = (e) => { e.style.height = 'auto'; e.style.height = Math.min(300, e.scrollHeight + 2) + 'px'; };
const notes = ref(null);
watch(notes, (e) => e && grow(e));
onMounted(() => { addEventListener('paste', onPaste); box.value.el.querySelector('input')?.focus({ preventScroll: true }); });
onBeforeUnmount(() => removeEventListener('paste', onPaste));
</script>
<template>
  <section class="page form" :aria-label="f.isNew ? 'New contact' : 'Edit contact'" @input="f.bad = null">
    <div class="pagetop topline" data-drag>
      <button class="picon" data-tip="Change the picture" aria-label="Change the picture" @click="openMenu($event.currentTarget, photoMenu())"><Face :src="c.photo" :name="title(c) === 'Unnamed' ? '' : title(c)" :org="org" /></button>
      <span class="ptitle cut">{{ title(c) === 'Unnamed' ? (org ? 'New Company' : 'New Contact') : title(c) }}</span><span class="grow"></span>
      <button class="btn" data-tip="Leave without saving" data-keys="Esc" @click="cancelForm">Cancel</button><button class="btn main" data-tip="Save" data-keys="Ctrl+S" @click="saveForm">Save</button>
      <input ref="file" type="file" accept="image/*" style="display: none" @change="picked" />
    </div>
    <Scroll ref="box" class="tightbox"><div class="inner">
      <div class="part">
        <template v-if="org">
          <Fl v-for="(o, i) in c.orgs.slice(0, 1)" :key="i" name="Company" field="name.given" :bad="bad('name.given')"><input v-model="o.company" class="field" spellcheck="false" /></Fl>
        </template>
        <div v-else class="two">
          <Fl v-if="on('name.prefix')" name="Title" field="name.prefix"><input v-model="c.name.prefix" class="field" placeholder="Dr." /></Fl><Fl v-if="on('name.suffix')" name="Suffix" field="name.suffix"><input v-model="c.name.suffix" class="field" placeholder="Jr., PhD" /></Fl>
          <Fl name="First name" field="name.given" :bad="bad('name.given')" :class="{ wide: bad('name.given') }"><input v-model="c.name.given" class="field" spellcheck="false" /></Fl><Fl name="Last name" field="name.family"><input v-model="c.name.family" class="field" spellcheck="false" /></Fl>
          <Fl v-if="on('name.middle')" name="Middle name" field="name.middle"><input v-model="c.name.middle" class="field" spellcheck="false" /></Fl><Fl v-if="on('name.maiden')" name="Maiden name" field="name.maiden"><input v-model="c.name.maiden" class="field" spellcheck="false" /></Fl>
          <template v-if="on('name.phonetic')"><Fl name="First name, how it sounds" field="name.phonetic"><input v-model="c.name.phonetic_given" class="field" spellcheck="false" /></Fl><Fl name="Last name, how it sounds" field="name.phonetic2"><input v-model="c.name.phonetic_family" class="field" spellcheck="false" /></Fl></template>
          <Fl v-if="on('nicknames')" name="Nickname" field="nicknames" class="wide"><Chips v-model="c.nicknames" label="Nickname" /></Fl>
        </div>
      </div>

      <div class="part">
        <Many v-if="on('phones')" v-model="c.phones" name="Phone" field="phones" :bad="bad('phones')" own="Own Label…" star="Main number" mode="tel" @more="more('phones')" />
        <Many v-if="on('emails')" v-model="c.emails" name="Email" field="emails" :bad="bad('emails')" own="Own Label…" star="Main address" mode="email" @more="more('emails')" />
      </div>

      <div v-if="!org && any('org.company', 'org.title', 'org.department')" class="part">
        <div v-for="(o, i) in c.orgs" :key="i" class="two">
          <Fl v-if="any('org.company')" name="Company" field="org.company" :plus="i === c.orgs.length - 1 ? 'One more job' : ''" class="wide" @plus="c.orgs.push({ company: '', department: '', title: '', phonetic: '' })"><div class="entry"><Suggest v-model="o.company" class="grow" :from="known.company" label="Company" /><Ib v-if="c.orgs.length > 1" icon="x" tip="Remove" @click="c.orgs.splice(i, 1)" /></div></Fl>
          <Fl v-if="on('org.title')" name="Job title" field="org.title"><Suggest v-model="o.title" :from="known.title" label="Job title" /></Fl><Fl v-if="on('org.department')" name="Department" field="org.department"><Suggest v-model="o.department" :from="known.department" label="Department" /></Fl>
        </div>
      </div>

      <div v-if="on('addresses')" class="part" data-field="addresses">
        <div v-for="(a, i) in c.addresses" :key="i" class="col" style="gap: 6px">
          <Fl :name="i ? '' : 'Address'" :plus="i ? '' : 'One more address'" @plus="c.addresses.push(address())"><div class="entry"><Many v-model:label="a.label" only field="addresses" own="Own Label…" /><input v-model="a.street" class="field" placeholder="Street and number" aria-label="Street and number" spellcheck="false" /><Ib icon="x" tip="Remove" @click="c.addresses.splice(i, 1)" /></div></Fl>
          <div class="adr"><input v-model="a.extended" class="field" placeholder="Flat, floor" aria-label="Flat, floor" /><input v-model="a.postcode" class="field" placeholder="Postcode" aria-label="Postcode" /><Suggest v-model="a.city" :from="known.city" placeholder="City" label="City" /><input v-model="a.region" class="field" placeholder="State, region" aria-label="State, region" /><Suggest v-model="a.country" :from="known.country" placeholder="Country" label="Country" /><input v-if="a.po_box" v-model="a.po_box" class="field" placeholder="PO box" aria-label="PO box" /></div>
        </div>
      </div>

      <div v-if="any('birthday', 'anniversary', 'dates.other')" class="part">
        <div class="two dates">
          <Fl v-if="on('birthday') && dateOf('birthday')" name="Birthday" field="birthday"><DateField :d="dateOf('birthday')" /></Fl><Fl v-if="on('anniversary') && dateOf('anniversary')" name="Anniversary" field="anniversary"><DateField :d="dateOf('anniversary')" /></Fl>
        </div>
        <Fl v-if="on('dates.other')" name="Other dates" field="dates.other" plus="One more date" @plus="moreDates"><div v-for="(d, i) in others" :key="i" class="entry"><Many v-model:label="d.label" only field="dates" own="Own Label…" /><DateField :d="d" class="grow" /><Ib icon="x" tip="Remove" @click="c.dates.splice(c.dates.indexOf(d), 1)" /></div></Fl>
      </div>

      <div v-if="any('relations', 'urls', 'ims', 'social')" class="part">
        <Many v-if="on('relations')" v-model="c.relations" name="Related people" field="relations" own="Own Label…" :from="known.name" @more="more('relations')" />
        <Many v-if="on('urls')" v-model="c.urls" name="Website" field="urls" own="Own Label…" mode="url" @more="more('urls')" />
        <Many v-if="on('ims')" v-model="c.ims" name="Messengers" field="ims" own="Another Messenger…" @more="more('ims')" />
        <Many v-if="on('social')" v-model="c.social" name="Social profiles" field="social" own="Another Network…" @more="more('social')" />
      </div>

      <div v-if="on('notes')" class="part"><Fl name="Notes" field="notes"><textarea ref="notes" v-model="c.notes" class="field" rows="3" aria-label="Notes" @input="grow($event.target)"></textarea></Fl></div>

      <div v-if="any('pronouns', 'gender', 'languages', 'timezone', 'interests', 'geo')" class="part two">
        <Fl v-if="on('pronouns')" name="Pronouns" field="pronouns"><Suggest v-model="c.pronouns" :from="['she/her', 'he/him', 'they/them']" label="Pronouns" /></Fl><Fl v-if="on('gender')" name="Gender" field="gender"><Suggest v-model="c.gender" :from="['female', 'male', 'non-binary', 'other']" label="Gender" /></Fl>
        <Fl v-if="on('languages')" name="Languages" field="languages"><Chips v-model="c.languages" label="Languages" placeholder="English, French" /></Fl><Fl v-if="on('interests')" name="Interests" field="interests"><Chips v-model="c.interests" label="Interests" /></Fl>
        <Fl v-if="on('timezone')" name="Time zone" field="timezone"><Suggest v-model="c.timezone" :from="zones" placeholder="Europe/London" label="Time zone" /></Fl><Fl v-if="on('geo')" name="Location" field="geo"><input v-model="c.geo" class="field" placeholder="51.4545, -2.5879" aria-label="Location" /></Fl>
      </div>

      <div v-if="any('custom', 'keys')" class="part">
        <Many v-if="on('custom')" v-model="c.custom" name="Custom fields" field="custom" free @more="more('custom')" />
        <Many v-if="on('keys')" v-model="c.keys" name="Keys" field="keys" own="Another Kind…" @more="more('keys')" />
      </div>

      <div class="pills">
        <template v-if="f.isNew">
          <button class="btn pillm hasmenu" @click="openMenu($event.currentTarget, labelMenu)"><Icon name="tag" color="teal" />{{ c.categories.join(', ') || 'No label' }}<Icon name="down" /></button>
          <button class="btn pillm hasmenu" @click="openMenu($event.currentTarget, [{ text: 'Person', icon: 'user', color: 'violet', chosen: !org, run: () => (c.kind = '') }, { text: 'Company', icon: 'building-2', color: 'orange', chosen: org, run: () => (c.kind = 'org') }])"><Icon :name="org ? 'building-2' : 'user'" :color="org ? 'orange' : 'violet'" />{{ org ? 'Company' : 'Person' }}<Icon name="down" /></button>
          <button class="btn pillm hasmenu" @click="openMenu($event.currentTarget, [{ text: 'Off', icon: 'bell-off', checked: !c.every_days, run: () => (c.every_days = 0) }, '-', ...EVERY.map(([d, t]) => ({ text: t, icon: 'bell', checked: c.every_days === d, run: () => (c.every_days = d) }))])"><Icon :name="c.every_days ? 'bell' : 'bell-off'" :color="c.every_days ? 'green' : ''" />{{ c.every_days ? everyText(c.every_days) : 'No reminder' }}<Icon name="down" /></button>
        </template>
        <button v-if="hidden.length" class="btn pillm hasmenu" @click="openMenu($event.currentTarget, addMenu())"><Icon name="plus" />Add Field<Icon name="down" /></button>
        <button class="btn pillm hasmenu" data-tip="Which fields a form begins with" @click="openMenu($event.currentTarget, templateMenu)"><Icon name="sliders" />Fields: {{ template.name }}<Icon name="down" /></button>
      </div>
    </div></Scroll>
  </section>
</template>
<style>
.adr { display: grid; grid-template-columns: repeat(6, 1fr); gap: 6px; padding-left: 136px; } .adr > * { grid-column: span 2; } .adr > :nth-child(1), .adr > :nth-child(2) { grid-column: span 2; } .adr > :nth-child(4), .adr > :nth-child(5) { grid-column: span 3; }
</style>
