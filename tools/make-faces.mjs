// Draws the pictures of the test contacts (people and companies that do not exist): node tools/make-faces.mjs
// Needs Chrome or Chromium, and ffmpeg. The pictures go to crates/folio-core/src/samples.
import { execFileSync } from 'node:child_process';
import { mkdtempSync, writeFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

const out = join(dirname(fileURLToPath(import.meta.url)), '../crates/folio-core/src/samples');
const S = { pale: ['#f6d3bd', '#e8b79b'], warm: ['#eebc94', '#d99d70'], olive: ['#d9a273', '#bf8453'], brown: ['#a86f46', '#8d5833'], dark: ['#74472c', '#5b341e'] };
const back = {
  long: (c) => `<path d="M62 118 Q58 44 120 44 Q182 44 178 118 L186 196 Q120 214 54 196Z" fill="${c}"/>`,
  bob: (c) => `<path d="M64 120 Q58 46 120 46 Q182 46 176 120 L178 150 Q120 168 62 150Z" fill="${c}"/>`,
  curly: (c) => [[70, 92, 26], [84, 62, 26], [120, 50, 30], [156, 62, 26], [170, 92, 26], [66, 122, 22], [174, 122, 22]].map(([x, y, r]) => `<circle cx="${x}" cy="${y}" r="${r}" fill="${c}"/>`).join(''),
  bun: (c) => `<circle cx="120" cy="38" r="21" fill="${c}"/>`,
  scarf: (c) => `<path d="M62 120 Q56 40 120 40 Q184 40 178 120 Q182 176 158 206 L82 206 Q58 176 62 120Z" fill="${c}"/>`,
};
const front = {
  long: (c) => `<path d="M74 108 Q70 58 120 56 Q170 58 166 108 Q158 78 128 74 Q100 92 74 108Z" fill="${c}"/>`,
  bob: (c) => `<path d="M74 106 Q72 58 120 58 Q168 58 166 106 L160 88 L80 88Z" fill="${c}"/>`,
  curly: (c) => `<path d="M76 98 Q84 66 120 66 Q156 66 164 98 Q150 80 120 80 Q90 80 76 98Z" fill="${c}"/>`,
  bun: (c) => `<path d="M75 104 Q72 56 120 56 Q168 56 165 104 Q156 74 120 72 Q84 74 75 104Z" fill="${c}"/>`,
  short: (c) => `<path d="M73 108 Q66 54 120 50 Q174 50 167 108 Q163 86 152 80 Q118 84 92 74 Q78 84 73 108Z" fill="${c}"/>`,
  side: (c) => `<path d="M72 106 Q64 52 112 48 Q172 44 168 106 Q164 88 156 78 Q128 82 100 66 Q82 82 72 106Z" fill="${c}"/>`,
  buzz: (c) => `<path d="M74 102 Q72 58 120 56 Q168 58 166 102 Q160 76 120 74 Q80 76 74 102Z" fill="${c}"/>`,
  bald: () => '', scarf: (c) => `<path d="M70 124 Q66 50 120 50 Q174 50 170 124 Q166 72 120 70 Q74 72 70 124Z" fill="${c}"/>`,
};
function face({ bg, skin, hair, style, shirt, glasses, beard, old }) {
  const [a, b] = S[skin];
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 240 240"><defs><linearGradient id="g" x2="0" y2="1"><stop stop-color="${bg[0]}"/><stop offset="1" stop-color="${bg[1]}"/></linearGradient></defs>
  <rect width="240" height="240" fill="url(#g)"/>${back[style]?.(hair) ?? ''}
  <path d="M28 240 Q34 186 92 180 L148 180 Q206 186 212 240Z" fill="${shirt}"/><path d="M98 150 L98 184 Q120 204 142 184 L142 150Z" fill="${b}"/>
  ${style === 'scarf' ? `<path d="M76 158 Q120 214 164 158 L170 200 Q120 232 70 200Z" fill="${hair}"/>` : `<circle cx="73" cy="118" r="9" fill="${b}"/><circle cx="167" cy="118" r="9" fill="${b}"/>`}
  <path d="M74 106 Q74 60 120 60 Q166 60 166 106 Q166 168 120 170 Q74 168 74 106Z" fill="${a}"/>
  ${beard ? `<path d="M75 116 Q76 172 120 174 Q164 172 165 116 Q160 138 142 138 Q120 130 98 138 Q80 138 75 116Z" fill="${beard}"/>` : ''}
  ${front[style]?.(hair) ?? ''}
  <g fill="#2b2530"><ellipse cx="101" cy="114" rx="4.6" ry="5.4"/><ellipse cx="139" cy="114" rx="4.6" ry="5.4"/></g>
  <g fill="none" stroke="${beard || (old ? '#8f8a88' : style === 'scarf' ? '#4a3328' : hair)}" stroke-width="4" stroke-linecap="round"><path d="M91 100 Q101 94 110 99"/><path d="M130 99 Q139 94 149 100"/></g>
  <path d="M120 116 L116 130 Q120 133 125 130" fill="none" stroke="${b}" stroke-width="3.4" stroke-linecap="round" stroke-linejoin="round"/>
  <path d="M104 145 Q120 158 136 145" fill="#fff" stroke="#8c3f3a" stroke-width="3.2" stroke-linecap="round" stroke-linejoin="round"/>
  ${old ? `<g fill="none" stroke="${b}" stroke-width="2.4" stroke-linecap="round"><path d="M84 126 Q90 132 96 130"/><path d="M144 130 Q150 132 156 126"/></g>` : `<g fill="#e2725b" opacity=".22"><circle cx="90" cy="134" r="9"/><circle cx="150" cy="134" r="9"/></g>`}
  ${glasses ? `<g fill="none" stroke="${glasses}" stroke-width="4"><circle cx="101" cy="114" r="15"/><circle cx="139" cy="114" r="15"/><path d="M116 113 h8 M86 112 L74 108 M154 112 L166 108"/></g>` : ''}</svg>`;
}
const sign = (bg, inner) => `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 240 240"><defs><linearGradient id="g" x2="1" y2="1"><stop stop-color="${bg[0]}"/><stop offset="1" stop-color="${bg[1]}"/></linearGradient></defs><rect width="240" height="240" fill="url(#g)"/>${inner}</svg>`;

const pictures = {
  amelia: face({ bg: ['#c9d8ff', '#93aaf0'], skin: 'pale', hair: '#7a3d22', style: 'long', shirt: '#2f4a8a' }),
  jonas: face({ bg: ['#d7ecd9', '#9fcfa8'], skin: 'pale', hair: '#b98a4a', style: 'side', shirt: '#3c6a52', beard: '#a87a40' }),
  lily: face({ bg: ['#ffe0ea', '#f7a8c2'], skin: 'pale', hair: '#a8622f', style: 'bun', shirt: '#f2c14e' }),
  priya: face({ bg: ['#ffe2c4', '#f5b277'], skin: 'olive', hair: '#231a1e', style: 'long', shirt: '#b5375a' }),
  kenji: face({ bg: ['#dcdcec', '#a9a9cf'], skin: 'warm', hair: '#1d1b22', style: 'short', shirt: '#33363f', glasses: '#26262e' }),
  sofia: face({ bg: ['#ffd9cf', '#f29a86'], skin: 'warm', hair: '#3a211a', style: 'curly', shirt: '#1f7f86' }),
  omar: face({ bg: ['#cfeaf0', '#85c3d2'], skin: 'olive', hair: '#211c1c', style: 'buzz', shirt: '#e9e5dc', beard: '#2c2422' }),
  layla: face({ bg: ['#e9dcf8', '#bd9fe6'], skin: 'olive', hair: '#3f6f8f', style: 'scarf', shirt: '#31556e' }),
  amara: face({ bg: ['#fff0b8', '#f2cc55'], skin: 'dark', hair: '#1b1514', style: 'curly', shirt: '#c8452f' }),
  kwame: face({ bg: ['#d3f0e4', '#86cfb0'], skin: 'dark', hair: '#1a1514', style: 'buzz', shirt: '#2b5d9b', glasses: '#c9a13b' }),
  greta: face({ bg: ['#e4e7ee', '#b2bccd'], skin: 'pale', hair: '#d8d4ce', style: 'bob', shirt: '#6b4a7a', glasses: '#7a4b3a', old: true }),
  henrik: face({ bg: ['#d8e6f5', '#9dbfe0'], skin: 'pale', hair: '#cfcac4', style: 'bald', shirt: '#4f5b6b', beard: '#dad6d0', old: true }),
  ines: face({ bg: ['#dff3c9', '#a8d476'], skin: 'warm', hair: '#55301c', style: 'bob', shirt: '#f0efe8' }),
  marco: face({ bg: ['#ffdcc2', '#eb9f6a'], skin: 'olive', hair: '#2c211d', style: 'side', shirt: '#24344f' }),
  aiko: face({ bg: ['#ffdff0', '#f0a3cf'], skin: 'pale', hair: '#1f1c26', style: 'bob', shirt: '#4b4a9a' }),
  dmitri: face({ bg: ['#d9dee6', '#9aa7b8'], skin: 'pale', hair: '#6c5038', style: 'short', shirt: '#7b2f38' }),
  northwind: sign(['#3b4cca', '#1f2a7a'], '<path d="M64 150 L120 62 L176 150 L120 124Z" fill="#fff"/><path d="M64 166 L120 140 L176 166" fill="none" stroke="#9fb0ff" stroke-width="12" stroke-linejoin="round"/>'),
  bluebird: sign(['#7cc8ef', '#2f86c6'], '<path d="M70 96 h84 v44 q0 34 -42 34 q-42 0 -42 -34Z" fill="#fff"/><path d="M154 106 q26 0 26 20 q0 20 -28 20" fill="none" stroke="#fff" stroke-width="11"/><path d="M94 80 q-8 -12 0 -24 M118 80 q-8 -12 0 -24" fill="none" stroke="#e8f6ff" stroke-width="8" stroke-linecap="round"/>'),
  clinic: sign(['#57c5a5', '#1f8a72'], '<path d="M102 62 h36 v40 h40 v36 h-40 v40 h-36 v-40 h-40 v-36 h40Z" fill="#fff"/>'),
  helio: sign(['#ffb14a', '#ea6a2a'], '<circle cx="120" cy="120" r="36" fill="#fff"/><g stroke="#fff" stroke-width="12" stroke-linecap="round"><path d="M120 50 v12 M120 178 v12 M50 120 h12 M178 120 h12 M70.500 70.500 l8.500 8.500 M161 161 l8.500 8.500 M169.500 70.500 l-8.500 8.500 M79 161 l-8.500 8.500"/></g>'),
};
const tmp = mkdtempSync(join(tmpdir(), 'faces-'));
const names = Object.keys(pictures), cols = 5;
writeFileSync(join(tmp, 'all.html'), `<body style="margin:0;width:${cols * 240}px;display:flex;flex-wrap:wrap">${names.map((n) => pictures[n].replace('<svg', '<svg width="240" height="240" style="display:block"').replaceAll('id="g"', `id="${n}"`).replaceAll('#g)', `#${n})`)).join('')}</body>`);
const chrome = ['google-chrome-stable', 'chromium', 'google-chrome'].find((c) => { try { execFileSync('which', [c]); return true; } catch { return false; } });
execFileSync(chrome, ['--headless=new', '--disable-gpu', '--hide-scrollbars', `--user-data-dir=${tmp}/p`, `--window-size=${cols * 240},${Math.ceil(names.length / cols) * 240}`, `--screenshot=${tmp}/all.png`, `file://${tmp}/all.html`], { stdio: 'ignore' });
names.forEach((n, i) => execFileSync('ffmpeg', ['-y', '-loglevel', 'error', '-i', `${tmp}/all.png`, '-vf', `crop=240:240:${(i % cols) * 240}:${Math.floor(i / cols) * 240}`, '-q:v', '4', join(out, n + '.jpg')]));
if (process.argv[2]) execFileSync('cp', [`${tmp}/all.png`, process.argv[2]]);
rmSync(tmp, { recursive: true, force: true });
console.log(names.length + ' pictures in ' + out);
