// Writes src/tokens.css from the design board of the guidelines: node tools/tokens.mjs <folder of the board>
// Values that were approved on the board (approved.json) win over the start values. Only what the app uses is written.
import { readFileSync, writeFileSync, existsSync, readdirSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const board = process.argv[2];
if (!board) { console.error('usage: node tools/tokens.mjs <folder of the board>'); process.exit(1); }
const src = join(dirname(fileURLToPath(import.meta.url)), '../src');
const { TOKENS, css } = await import(pathToFileURL(join(board, 'tokens.js')));
const approved = existsSync(join(board, 'approved.json')) ? JSON.parse(readFileSync(join(board, 'approved.json'))) : {};
const wins = approved.values ?? approved;

const text = readdirSync(src, { recursive: true }).filter((f) => /\.(css|vue|js)$/.test(f) && f !== 'tokens.css').map((f) => readFileSync(join(src, f), 'utf8')).join('\n');
const used = new Set(text.match(/--[a-z]+-[a-z]+/g));

const WHERE = {
  all: ':root', normal: ':root', compact: ':root[data-compact]', simple: ':root[data-look=simple]', glass: ':root[data-look=glass]', dark: ':root[data-theme=dark]', light: ':root[data-theme=light]',
  'simple.dark': ':root[data-look=simple][data-theme=dark]', 'simple.light': ':root[data-look=simple][data-theme=light]', 'glass.dark': ':root[data-look=glass][data-theme=dark]', 'glass.light': ':root[data-look=glass][data-theme=light]',
};
const blocks = Object.fromEntries(Object.values(WHERE).map((w) => [w, []]));
const accents = [];
for (const t of TOKENS) {
  const name = '--' + t.id.replace('.', '-');
  const values = { ...t.values, ...wins[t.id] };
  const accent = t.id.startsWith('accent.');
  if (!accent && !used.has(name)) continue;
  for (const [slot, value] of Object.entries(values)) {
    // a setting makes all text larger or smaller
    const v = t.unit === 'pt' ? `calc(${value}pt + var(--step))` : css(t, value);
    blocks[WHERE[slot]].push(`${name}: ${v};`);
  }
  if (accent) accents.push(`:root[data-accent=${t.id.slice(7)}] { --accent: var(${name}); }`);
}
const out = [
  '/* Written by tools/tokens.mjs from the design board of the guidelines. Change the values there, not here. */',
  ':root { --step: 0pt; }',
  ...Object.entries(blocks).filter(([, l]) => l.length).map(([w, l]) => `${w} {\n  ${l.join('\n  ')}\n}`),
  ...accents,
].join('\n') + '\n';
writeFileSync(join(src, 'tokens.css'), out);
console.log(`${out.split('\n').length} lines`);
