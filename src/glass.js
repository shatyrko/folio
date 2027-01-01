// Glass: the desktop blurs what is behind the window. Asked once whether it can, then told whenever the look changes.
import { watch } from 'vue';
import { call } from './api.js';
import { look, s } from './state.js';

export async function ready() {
  s.glass = await call('shell_glass').catch(() => false);
  if (s.glass) watch(look, (l) => call('shell_blur', { on: l === 'glass' }).catch(() => {}), { immediate: true });
}
