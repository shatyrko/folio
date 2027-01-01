// What floats above the panes: menus, dialogs, tooltips, messages. And the ring of the keyboard focus.
import { markRaw, reactive, shallowReactive, shallowRef } from 'vue';

export const ui = reactive({ toast: null, tip: null });
export const menu = shallowRef(null); // { key, el or at, items, place, min, kbd }
export const dialogs = shallowReactive([]); // { key, comp, props, done }
export const root = () => document.querySelector('.app');
const html = document.documentElement;
let n = 0;
let before = null; // what had the focus before a menu or dialog came

// ───── menus ─────
// items: an array or a function that makes one (then it follows what changes while the menu is open). An item is '-', { head },
// { slot: component, props }, or { text, icon, color, dot, face, keys, run, sub, checked, chosen, bad, disabled, keep }.
// place: 'below' a button, 'bar' below the bar, 'right' of an icon, 'point' at the pointer
export function openMenu(at, items, opt = {}) {
  const el = at instanceof Element ? at : null;
  const again = el && menu.value?.el === el;
  const back = menu.value ? before : document.activeElement;
  closeMenu(false);
  if (again) return;
  before = back;
  hideTip();
  el?.setAttribute('data-down', '');
  menu.value = { key: ++n, el: el && markRaw(el), at: el ? null : at, items, place: el ? 'below' : 'point', kbd: html.hasAttribute('data-ring'), ...opt };
}
export function closeMenu(focus = true) {
  const m = menu.value;
  if (!m) return;
  m.el?.removeAttribute('data-down');
  m.mark?.removeAttribute('data-down');
  menu.value = null;
  if (focus) before?.isConnected && before.focus({ preventScroll: true });
}
/** A menu at the pointer; the thing it belongs to stays marked while it is open. */
export function contextMenu(e, items, mark) {
  e.preventDefault();
  e.stopPropagation();
  const el = mark ?? e.currentTarget;
  openMenu({ x: e.clientX, y: e.clientY }, items, { mark: el && markRaw(el) });
  el?.setAttribute?.('data-down', '');
}

/** In Glass the sidebar lies on the clear pane. Its sharp text would show through a menu under the blurred one, so it is cut out there. */
export function cutSidebar() {
  const el = document.querySelector('.side .scroll');
  if (!el) return;
  const at = el.getBoundingClientRect(), r = 10;
  const holes = html.dataset.look !== 'glass' ? [] : [...document.querySelectorAll('.menu')].map((m) => m.getBoundingClientRect()).filter((b) => b.width && b.left < at.right && b.right > at.left && b.top < at.bottom && b.bottom > at.top);
  const box = (b) => `M${b.left - at.left + r} ${b.top - at.top}h${b.width - 2 * r}a${r} ${r} 0 0 1 ${r} ${r}v${b.height - 2 * r}a${r} ${r} 0 0 1 ${-r} ${r}h${2 * r - b.width}a${r} ${r} 0 0 1 ${-r} ${-r}v${2 * r - b.height}a${r} ${r} 0 0 1 ${r} ${-r}z`;
  // the nested menu lies beside the first one, so the holes never lie on each other
  el.style.clipPath = holes.length ? `path(evenodd, "M0 0h${at.width}v${at.height}h${-at.width}z${holes.map(box).join('')}")` : '';
}

// ───── dialogs ─────
/** Opens a dialog inside of the window. The answer is what it is closed with; undefined is Cancel. */
export function openDialog(comp, props = {}) {
  closeMenu();
  hideTip();
  const back = document.activeElement;
  return new Promise((resolve) => {
    const d = { key: ++n, comp: markRaw(comp), props };
    d.done = (value) => {
      const i = dialogs.indexOf(d);
      if (i < 0) return;
      dialogs.splice(i, 1);
      setTimeout(() => back?.isConnected && !dialogs.length && back.focus({ preventScroll: true }));
      resolve(value);
    };
    dialogs.push(d);
  });
}

// ───── messages ─────
let toastTimer;
export function toast(text, bad = false) {
  clearTimeout(toastTimer);
  ui.toast = { text, bad, key: ++n };
  toastTimer = setTimeout(() => (ui.toast = null), Math.min(10000, Math.max(3000, text.length * 80)));
}
/** Runs something and says what went wrong, when it did. */
export async function guard(work) {
  try {
    return await work();
  } catch (e) {
    toast(e.message || String(e), true);
  }
}

// ───── tooltips: data-tip is the text, data-keys the shortcut; data-cut shows the text of something that is cut off ─────
let tipTimer, tipFor, quiet;
export function hideTip() {
  clearTimeout(tipTimer);
  tipFor = null;
  ui.tip = null;
}
function overSomething(e) {
  if (e.pointerType === 'touch') return;
  const el = e.target.closest?.('[data-tip], [data-cut]');
  if (el === tipFor || (el && el === quiet)) return;
  quiet = null;
  hideTip();
  if (!el || menu.value) return;
  tipFor = el;
  tipTimer = setTimeout(() => {
    if (!el.isConnected || menu.value) return;
    let text = el.dataset.tip;
    if (!text) {
      // only when something is really cut
      const cut = el.classList.contains('cut') ? el : el.querySelector('.cut');
      if (!cut || cut.scrollWidth <= cut.clientWidth + 1) return;
      text = cut.textContent.trim();
    }
    const r = el.getBoundingClientRect();
    ui.tip = { text: text + (el.dataset.keys ? ` (${el.dataset.keys})` : ''), box: { left: r.left, top: r.top, right: r.right, bottom: r.bottom }, side: el.dataset.side === 'right' || !!el.closest('.narrow .side') };
  }, 700);
}

const TYPES = 'input, textarea';
export const typing = (el = document.activeElement) => !!el?.matches?.(TYPES);

export function install() {
  window.addEventListener('pointerover', overSomething);
  for (const t of ['pointerdown', 'wheel', 'keydown']) window.addEventListener(t, (e) => { quiet = tipFor ?? (e.type === 'pointerdown' ? e.target.closest?.('[data-tip], [data-cut]') : null) ?? quiet; hideTip(); }, { capture: true, passive: true }); // after a click it stays away until the pointer comes back
  html.addEventListener('pointerleave', hideTip);
  window.addEventListener('blur', () => (hideTip(), closeMenu()));
  // the ring: only after the keyboard went somewhere, never after a click
  window.addEventListener('keydown', (e) => e.key === 'Tab' && html.setAttribute('data-ring', ''), true);
  window.addEventListener('pointerdown', () => html.removeAttribute('data-ring'), true);
  window.addEventListener('dragstart', (e) => e.preventDefault());
  // never the menu of the browser. Text has one of its own; everything else brings one or has none
  window.addEventListener('contextmenu', (e) => {
    if (e.defaultPrevented) return;
    e.preventDefault();
    const field = e.target.closest?.(TYPES);
    const some = String(getSelection());
    if (field) {
      const marked = field.selectionStart !== field.selectionEnd;
      const go = (cmd) => () => (field.focus(), document.execCommand(cmd));
      openMenu({ x: e.clientX, y: e.clientY }, [
        { text: 'Cut', icon: 'scissors', keys: 'Ctrl+X', disabled: !marked, run: go('cut') }, { text: 'Copy', icon: 'copy', keys: 'Ctrl+C', disabled: !marked, run: go('copy') },
        { text: 'Paste', icon: 'paste', keys: 'Ctrl+V', run: async () => { field.focus(); try { document.execCommand('insertText', false, await navigator.clipboard.readText()); } catch { toast('Press Ctrl+V to paste'); } } },
        '-', { text: 'Select All', icon: 'select-all', keys: 'Ctrl+A', run: () => (field.focus(), field.select()) }]);
    } else if (some && !getSelection().isCollapsed) {
      openMenu({ x: e.clientX, y: e.clientY }, [{ text: 'Copy', icon: 'copy', keys: 'Ctrl+C', run: () => navigator.clipboard.writeText(some) }]);
    }
  });
}

/** Calls once, some time after the last call. */
export function later(f, ms) {
  let t;
  const g = (...a) => (clearTimeout(t), (t = setTimeout(() => f(...a), ms)));
  g.now = (...a) => (clearTimeout(t), f(...a));
  g.stop = () => clearTimeout(t);
  return g;
}
