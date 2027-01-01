// Dragging, without the drag of the browser: contacts onto a line of the sidebar, and lines of the sidebar to another place.
import { reactive } from 'vue';
import { hideTip, root } from './ui.js';

export const drag = reactive({ kind: '', over: null, ids: [], row: null, line: null, x: 0, y: 0, slot: null });
/** What a line of the sidebar does with contacts that are dropped on it, by its view. */
export const takers = new Map();

function follow(e, { start, move, drop, distance, hold }) {
  if (e.button || e.pointerType === 'touch') return;
  const [x, y] = [e.clientX, e.clientY];
  let on = false, timer = hold && setTimeout(() => begin(e), hold), loop = 0, last = e;
  const begin = (m) => { if (on) return; clearTimeout(timer); start(m); on = true; hideTip(); root().style.cursor = 'grabbing'; move(m); loop = requestAnimationFrame(edges); };
  // near the upper and lower edge the sidebar scrolls
  const edges = () => {
    const box = root().querySelector('.side .scroll'), r = box.getBoundingClientRect();
    if (last.clientX < r.right) {
      if (last.clientY < r.top + 28) box.scrollTop -= 7;
      else if (last.clientY > r.bottom - 28) box.scrollTop += 7;
    }
    loop = requestAnimationFrame(edges);
  };
  const go = (m) => { last = m; if (on) move(m); else if (Math.hypot(m.clientX - x, m.clientY - y) > distance) begin(m); };
  const end = () => {
    clearTimeout(timer);
    cancelAnimationFrame(loop);
    for (const [t, f] of LIST) removeEventListener(t, f, true);
    root().style.cursor = '';
    Object.assign(drag, { kind: '', over: null, ids: [], row: null, line: null, slot: null });
  };
  const up = () => { const was = on; if (was) { drop(); addEventListener('click', (c) => c.stopPropagation(), { capture: true, once: true }); setTimeout(() => {}, 0); } end(); };
  const key = (k) => k.key === 'Escape' && (k.preventDefault(), k.stopImmediatePropagation(), end());
  const LIST = [['pointermove', go], ['pointerup', up], ['pointercancel', end], ['keydown', key], ['blur', (b) => b.target === window && end()]];
  for (const [t, f] of LIST) addEventListener(t, f, true);
}

export function dragContacts(e, get) {
  follow(e, {
    distance: 8,
    start: () => Object.assign(drag, { kind: 'contacts', ...get() }),
    move(m) {
      [drag.x, drag.y] = [m.clientX, m.clientY];
      const view = document.elementFromPoint(m.clientX, m.clientY)?.closest('.siderow')?.dataset.view;
      drag.over = takers.has(view) ? view : null;
    },
    drop: () => drag.over && takers.get(drag.over)(drag.ids),
  });
}

/** Lines of one section in another order. `names`: their views in the order of now, `done(from, to)` gets the places. */
export function dragLine(e, { view, line, names, done }) {
  let to = null;
  const el = (v) => root().querySelector(`.siderow[data-view="${CSS.escape(v)}"]`);
  follow(e, {
    distance: 12, hold: 500,
    start: () => void Object.assign(drag, { kind: 'line', line, row: view, x: el(view).getBoundingClientRect().left }),
    move(m) {
      drag.y = m.clientY;
      const mid = names.map((v) => { const r = el(v).getBoundingClientRect(); return [r.top, r.bottom]; });
      to = mid.findIndex(([a, b]) => m.clientY < (a + b) / 2);
      if (to < 0) to = names.length;
      const first = el(names[0]).offsetParent.getBoundingClientRect().top;
      drag.slot = { view: names[0], top: (to < names.length ? mid[to][0] : mid.at(-1)[1]) - first - 1 };
    },
    drop: () => { const from = names.indexOf(view); if (to !== null && to !== from && to !== from + 1) done(from, to > from ? to - 1 : to); },
  });
}
