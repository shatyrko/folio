// The drop of glass behind the chosen row: a spring takes it to the next one (stiffness 700, damping 40).
import { onBeforeUnmount } from 'vue';
import { look } from './state.js';

export function useGlide(blob) {
  let y = null, v = 0, to = 0, h = 0, raf = 0, last = 0, even = false;
  const still = matchMedia('(prefers-reduced-motion: reduce)');
  function draw() {
    const e = blob.value;
    if (!e) return;
    // at high speed it gets a little longer
    const longer = Math.min(10, Math.abs(v) / 260);
    e.style.height = h + 'px';
    e.style.transform = `translateY(${y - (v < 0 ? longer : 0)}px) scaleY(${h ? (h + longer) / h : 1})`;
    e.style.transformOrigin = 'top';
  }
  function frame(t) {
    let dt = Math.min(0.032, (t - last) / 1000 || 0.004);
    last = t;
    if (even) {
      const d = Math.sign(to - y) * 1800 * dt;
      y = Math.abs(to - y) <= Math.abs(d) ? to : y + d;
      v = 0;
    } else {
      for (; dt > 0; dt -= 0.004) {
        const k = Math.min(dt, 0.004);
        v += (700 * (to - y) - 40 * v) * k;
        y += v * k;
      }
    }
    if (Math.abs(to - y) < 0.3 && Math.abs(v) < 8) {
      [y, v, raf] = [to, 0, 0];
      return draw();
    }
    draw();
    raf = requestAnimationFrame(frame);
  }
  onBeforeUnmount(() => cancelAnimationFrame(raf));
  /** Goes behind `row`; `jump`: it is just there. `held`: a key is held, so it moves at an even speed. */
  return function follow(row, { jump = false, held = false, inset = 0 } = {}) {
    const e = blob.value;
    if (!e) return;
    e.style.opacity = row ? 1 : 0;
    if (!row || look.value !== 'glass') return void (y = null);
    [to, h, even] = [row.top + inset, row.height - 2 * inset, held];
    if (y === null || jump || still.matches || Math.abs(to - y) > 1200) {
      cancelAnimationFrame(raf);
      [y, v, raf] = [to, 0, 0];
      return draw();
    }
    if (!raf) {
      last = performance.now();
      raf = requestAnimationFrame(frame);
    }
  };
}
