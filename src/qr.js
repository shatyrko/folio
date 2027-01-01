// A QR code, made here (no library): bytes, error correction M (L when it is long), versions 1 to 40, after ISO/IEC 18004.
const ECC = { // codewords for errors in a block, and how many blocks there are, by version
  M: [[10, 16, 26, 18, 24, 16, 18, 22, 22, 26, 30, 22, 22, 24, 24, 28, 28, 26, 26, 26, 26, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28, 28],
    [1, 1, 1, 2, 2, 4, 4, 4, 5, 5, 5, 8, 9, 9, 10, 10, 11, 13, 14, 16, 17, 17, 18, 20, 21, 23, 25, 26, 28, 29, 31, 33, 35, 37, 38, 40, 43, 45, 47, 49]],
  L: [[7, 10, 15, 20, 26, 18, 20, 24, 30, 18, 20, 24, 26, 30, 22, 24, 28, 30, 28, 28, 28, 28, 30, 30, 26, 28, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30, 30],
    [1, 1, 1, 1, 1, 2, 2, 2, 2, 4, 4, 4, 4, 4, 6, 6, 6, 6, 7, 8, 8, 9, 9, 10, 12, 12, 12, 13, 14, 15, 16, 17, 18, 19, 19, 20, 21, 22, 24, 25]],
};
const BITS = { L: 1, M: 0 };
/** All places for data, without the patterns. */
function room(v) {
  let n = (16 * v + 128) * v + 64;
  if (v >= 2) {
    const a = Math.floor(v / 7) + 2;
    n -= (25 * a - 10) * a - 55;
    if (v >= 7) n -= 36;
  }
  return n;
}
const dataWords = (v, e) => Math.floor(room(v) / 8) - ECC[e][0][v - 1] * ECC[e][1][v - 1];

function mul(a, b) {
  let r = 0;
  for (let i = 7; i >= 0; i--) r = (r << 1) ^ ((r >>> 7) * 0x11d) ^ (((b >>> i) & 1) * a);
  return r;
}
function divisor(n) {
  const r = Array(n).fill(0);
  r[n - 1] = 1;
  let root = 1;
  for (let i = 0; i < n; i++) {
    for (let j = 0; j < n; j++) r[j] = mul(r[j], root) ^ (r[j + 1] ?? 0);
    root = mul(root, 2);
  }
  return r;
}
function rest(data, div) {
  const r = Array(div.length).fill(0);
  for (const b of data) {
    const f = b ^ r.shift();
    r.push(0);
    div.forEach((c, i) => (r[i] ^= mul(c, f)));
  }
  return r;
}

/** The code as rows of true (dark) and false, or null when the text is too long. `mask` is for tests. */
export function qr(text, level = 'M', mask = -1) {
  const bytes = [...new TextEncoder().encode(text)];
  let v = 1, e = level;
  const need = () => 4 + (v < 10 ? 8 : 16) + bytes.length * 8;
  for (;;) {
    if (need() <= dataWords(v, e) * 8) break;
    if (++v > 40) {
      if (e === 'L') return null;
      [v, e] = [1, 'L'];
    }
  }
  // the bits: kind, length, text, filling
  const bits = [];
  const put = (x, n) => { for (let i = n - 1; i >= 0; i--) bits.push((x >>> i) & 1); };
  put(4, 4);
  put(bytes.length, v < 10 ? 8 : 16);
  bytes.forEach((b) => put(b, 8));
  const cap = dataWords(v, e) * 8;
  put(0, Math.min(4, cap - bits.length));
  put(0, (8 - (bits.length % 8)) % 8);
  for (let p = 0xec; bits.length < cap; p ^= 0xec ^ 0x11) put(p, 8);
  const words = [];
  for (let i = 0; i < bits.length; i += 8) words.push(parseInt(bits.slice(i, i + 8).join(''), 2));

  // in blocks, each with its codewords for errors, then woven together
  const blocks = ECC[e][1][v - 1], ecc = ECC[e][0][v - 1], raw = Math.floor(room(v) / 8);
  const short = blocks - (raw % blocks), len = Math.floor(raw / blocks), div = divisor(ecc), parts = [];
  for (let i = 0, k = 0; i < blocks; i++) {
    const d = words.slice(k, (k += len - ecc + (i < short ? 0 : 1)));
    parts.push([...d, ...(i < short ? [null] : []), ...rest(d, div)]);
  }
  const all = [];
  for (let i = 0; i <= len; i++) for (const p of parts) if (p[i] != null) all.push(p[i]);

  // the patterns that are always there
  const n = v * 4 + 17, m = Array.from({ length: n }, () => Array(n).fill(false)), fixed = Array.from({ length: n }, () => Array(n).fill(false));
  const set = (x, y, on) => { if (x >= 0 && y >= 0 && x < n && y < n) { m[y][x] = !!on; fixed[y][x] = true; } };
  for (let i = 0; i < n; i++) (set(6, i, i % 2 === 0), set(i, 6, i % 2 === 0));
  for (const [cx, cy] of [[3, 3], [n - 4, 3], [3, n - 4]]) {
    for (let y = -4; y <= 4; y++) for (let x = -4; x <= 4; x++) { const d = Math.max(Math.abs(x), Math.abs(y)); set(cx + x, cy + y, d !== 2 && d !== 4); }
  }
  if (v > 1) {
    const a = Math.floor(v / 7) + 2, step = Math.floor((v * 8 + a * 3 + 5) / (a * 4 - 4)) * 2, at = [6];
    for (let p = n - 7; at.length < a; p -= step) at.splice(1, 0, p);
    at.forEach((x, i) => at.forEach((y, j) => {
      if ((!i && !j) || (!i && j === a - 1) || (i === a - 1 && !j)) return;
      for (let dy = -2; dy <= 2; dy++) for (let dx = -2; dx <= 2; dx++) set(x + dx, y + dy, Math.max(Math.abs(dx), Math.abs(dy)) !== 1);
    }));
  }
  if (v >= 7) {
    let r = v;
    for (let i = 0; i < 12; i++) r = (r << 1) ^ ((r >>> 11) * 0x1f25);
    const b = (v << 12) | r;
    for (let i = 0; i < 18; i++) { const x = n - 11 + (i % 3), y = Math.floor(i / 3), on = (b >>> i) & 1; set(x, y, on); set(y, x, on); }
  }
  const format = (k) => {
    const d = (BITS[e] << 3) | k;
    let r = d;
    for (let i = 0; i < 10; i++) r = (r << 1) ^ ((r >>> 9) * 0x537);
    const b = ((d << 10) | r) ^ 0x5412, bit = (i) => (b >>> i) & 1;
    for (let i = 0; i <= 5; i++) set(8, i, bit(i));
    set(8, 7, bit(6)); set(8, 8, bit(7)); set(7, 8, bit(8));
    for (let i = 9; i < 15; i++) set(14 - i, 8, bit(i));
    for (let i = 0; i < 8; i++) set(n - 1 - i, 8, bit(i));
    for (let i = 8; i < 15; i++) set(8, n - 15 + i, bit(i));
    set(8, n - 8, true);
  };
  format(0);

  // the data, two columns at a time, up and down
  let i = 0;
  for (let right = n - 1; right >= 1; right -= 2) {
    if (right === 6) right = 5;
    for (let k = 0; k < n; k++) for (let j = 0; j < 2; j++) {
      const x = right - j, y = ((right + 1) & 2) === 0 ? n - 1 - k : k;
      if (!fixed[y][x] && i < all.length * 8) { m[y][x] = !!((all[i >>> 3] >>> (7 - (i & 7))) & 1); i++; }
    }
  }
  const MASKS = [(x, y) => (x + y) % 2, (x, y) => y % 2, (x) => x % 3, (x, y) => (x + y) % 3, (x, y) => (Math.floor(x / 3) + Math.floor(y / 2)) % 2, (x, y) => ((x * y) % 2) + ((x * y) % 3), (x, y) => (((x * y) % 2) + ((x * y) % 3)) % 2, (x, y) => (((x + y) % 2) + ((x * y) % 3)) % 2];
  const turn = (k) => { for (let y = 0; y < n; y++) for (let x = 0; x < n; x++) if (!fixed[y][x] && MASKS[k](x, y) === 0) m[y][x] = !m[y][x]; };
  if (mask < 0) {
    let best = Infinity;
    for (let k = 0; k < 8; k++) {
      turn(k); format(k);
      const p = penalty(m, n);
      if (p < best) [best, mask] = [p, k];
      turn(k);
    }
  }
  turn(mask);
  format(mask);
  return m;
}

function penalty(m, n) {
  let p = 0, dark = 0;
  const line = (at) => {
    let run = 0, last = null, bits = 0;
    for (let i = 0; i < n; i++) {
      const b = at(i);
      if (b === last) { if (++run === 5) p += 3; else if (run > 5) p++; } else [run, last] = [1, b];
      bits = ((bits << 1) | (b ? 1 : 0)) & 0x7ff;
      if (i >= 10 && (bits === 0x05d || bits === 0x5d0)) p += 40;
    }
  };
  for (let a = 0; a < n; a++) (line((i) => m[a][i]), line((i) => m[i][a]));
  for (let y = 0; y < n; y++) for (let x = 0; x < n; x++) {
    if (m[y][x]) dark++;
    if (x && y && m[y][x] === m[y - 1][x] && m[y][x] === m[y][x - 1] && m[y][x] === m[y - 1][x - 1]) p += 3;
  }
  return p + Math.floor(Math.abs((dark * 20) / (n * n) - 10)) * 10;
}

/** One path for an svg. */
export function qrPath(text) {
  const m = qr(text);
  if (!m) return null;
  return { size: m.length, path: m.map((row, y) => row.map((on, x) => (on ? `M${x} ${y}h1v1h-1z` : '')).join('')).join('') };
}
