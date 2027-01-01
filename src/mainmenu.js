// The main menu. Its part “Appearance” has everything about how the app looks; the settings show the same.
import { markRaw } from 'vue';
import { shell } from './api.js';
import { create, dialog, exportItems, hooks, importFrom, leave, look, patch, redo, s, settings, sync, theme, undo } from './state.js';
import Accents from './components/Accents.vue';

export async function quit() {
  if (await leave()) shell.destroy();
}
export async function fullScreen() {
  const on = !(await shell.isFullscreen());
  await shell.setFullscreen(on);
  s.full = on;
}
const flag = (text, icon, name) => ({ text, icon, checked: s.settings[name], run: () => patch({ [name]: !s.settings[name] }) });

export const appearance = () => [
  { head: 'Look' },
  { text: 'Simple', icon: 'contrast', checked: look.value === 'simple', run: () => patch({ look: 'simple' }) },
  { text: s.glass ? 'Glass' : 'Glass (not on this desktop)', icon: 'sparkles', checked: look.value === 'glass', disabled: !s.glass, run: () => patch({ look: 'glass' }) },
  '-', { head: 'Color Theme' },
  ...[['system', 'Automatic', 'monitor'], ['light', 'Light', 'sun'], ['dark', 'Dark', 'moon']].map(([v, text, icon]) => ({ text, icon, checked: s.settings.theme === v, run: () => patch({ theme: v }) })),
  { text: 'Accent Color', dot: `var(--accent)`, sub: [{ slot: markRaw(Accents), props: { menu: true } }] },
  '-', { head: 'View' },
  { text: 'Full Screen', icon: s.full ? 'unfull' : 'full', keys: 'F11', checked: s.full, run: fullScreen },
  { text: 'Narrow Sidebar', icon: 'side', keys: 'F9', checked: s.settings.narrow, run: () => hooks.narrow() },
  flag('Compact', 'rows', 'compact'),
  look.value === 'simple' && flag('Striped Rows', 'stripes', 'striped'),
  flag('One-Line Entries', 'list', 'one_line'),
  flag('Letters between Names', 'letters', 'letters'),
  { text: `Scale Factor: ${s.settings.scale}%…`, icon: 'scale', run: () => dialog('Scale') },
];

export const mainMenu = () => [
  { text: 'New from Text…', icon: 'from-text', keys: 'Ctrl+Shift+N', run: async () => (await leave()) && create2(await dialog('Quick')) },
  { text: 'Import…', icon: 'download', keys: 'Ctrl+O', run: () => importFrom() },
  { text: 'Export All', icon: 'upload', sub: exportItems(null), disabled: !s.over.total },
  s.google.signed_in
    ? { text: 'Google Contacts', icon: 'cloud', sub: [{ text: 'Sync Now', icon: 'sync', keys: 'F5', disabled: s.sync === 'running', run: () => sync() }, { text: 'Settings…', icon: 'settings', run: () => settings('google') }] }
    : { text: 'Connect Google Contacts…', icon: 'cloud', run: () => settings('google') },
  '-',
  { text: s.over.undo ? `Undo ${s.over.undo}` : 'Undo', icon: 'undo', keys: 'Ctrl+Z', disabled: !s.over.undo || !!s.form, run: undo },
  { text: s.over.redo ? `Redo ${s.over.redo}` : 'Redo', icon: 'redo', keys: 'Ctrl+Shift+Z', disabled: !s.over.redo || !!s.form, run: redo },
  '-',
  { text: 'Appearance', icon: theme.value === 'dark' ? 'moon' : 'sun', sub: appearance() },
  { text: 'Settings…', icon: 'settings', keys: 'Ctrl+,', run: () => settings() },
  '-',
  { text: 'Keyboard Shortcuts…', icon: 'keyboard', run: () => dialog('Keys') },
  { text: 'About Folio…', icon: 'info', run: () => dialog('About') },
  '-',
  { text: 'Minimize', icon: 'minus', run: () => shell.minimize() },
  { text: 'Quit', icon: 'quit', keys: 'Ctrl+Q', run: quit },
];
export const create2 = (c) => c && create(c);

export const SORTS = [['given', 'First Name', 'user'], ['family', 'Last Name', 'users'], ['company', 'Company', 'building-2'], ['added', 'Date Added', 'calendar'], ['changed', 'Last Changed', 'history'], ['contact', 'Last Contact', 'bell']];
