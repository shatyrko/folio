// Words and little sums for what is shown.
import { COLORS, tint } from './icons.js';

export const MONTHS = ['January', 'February', 'March', 'April', 'May', 'June', 'July', 'August', 'September', 'October', 'November', 'December'];
const SPELLED = { github: 'GitHub', linkedin: 'LinkedIn', youtube: 'YouTube', tiktok: 'TikTok' };
export const cap = (s) => (s ? (SPELLED[s] ?? s[0].toUpperCase() + s.slice(1)) : '');
export const plural = (n, one, many = one + 's') => `${n} ${n === 1 ? one : many}`;
export const clone = (x) => JSON.parse(JSON.stringify(x));

export function fullName(c) {
  const n = c.name;
  const org = c.orgs.find((o) => o.company)?.company;
  if (c.kind === 'org' && org) return org;
  return [n.prefix, n.given, n.middle, n.family, n.suffix].filter(Boolean).join(' ') || c.nicknames.find(Boolean) || org || c.emails.find((e) => e.value)?.value || c.phones.find((e) => e.value)?.value || '';
}
export const title = (c) => fullName(c) || 'Unnamed';

export function formatDate(d) {
  if (!d?.month || !d.day) return '';
  return `${d.day} ${MONTHS[d.month - 1]}${d.year ? ' ' + d.year : ''}`;
}
const day = 86400000;
export const startOfDay = (t = new Date()) => new Date(t.getFullYear(), t.getMonth(), t.getDate());
export const iso = (t = new Date()) => `${t.getFullYear()}-${String(t.getMonth() + 1).padStart(2, '0')}-${String(t.getDate()).padStart(2, '0')}`;

/** Days until a date comes round again, and how many years it will be. */
export function nextTime(d) {
  if (!d?.month || !d.day) return null;
  const now = startOfDay();
  let when = new Date(now.getFullYear(), d.month - 1, d.day);
  if (when < now) when = new Date(now.getFullYear() + 1, d.month - 1, d.day);
  return { days: Math.round((when - now) / day), years: d.year ? when.getFullYear() - d.year : null };
}
export const inDays = (n) => (n === 0 ? 'today' : n === 1 ? 'tomorrow' : n < 60 ? `in ${n} days` : `in ${Math.round(n / 30)} months`);
export function aboutDate(d) {
  const t = nextTime(d);
  if (!t) return '';
  const now = d.label === 'birthday' && t.years != null ? `${t.days === 0 ? 'Turns' : `${t.years - 1} now, turns`} ${t.years}` : t.years ? `${plural(t.years, 'year')}` : 'Comes round';
  return `${now} ${inDays(t.days)}`;
}
export function ago(days) {
  if (days <= 0) return 'today';
  if (days === 1) return 'yesterday';
  if (days < 60) return `${days} days ago`;
  return days < 730 ? `${Math.round(days / 30)} months ago` : `${Math.round(days / 365)} years ago`;
}
export const daysSince = (isoDay) => Math.round((startOfDay() - new Date(isoDay + 'T00:00:00')) / day);
export const onDay = (isoDay) => formatDate({ day: +isoDay.slice(8, 10), month: +isoDay.slice(5, 7), year: +isoDay.slice(0, 4) });
export const stamp = (unix, time = false) => new Date(unix * 1000).toLocaleDateString('en-GB', { day: 'numeric', month: 'short', year: 'numeric', ...(time && { hour: '2-digit', minute: '2-digit' }) });

export const EVERY = [[7, 'Every Week'], [14, 'Every 2 Weeks'], [30, 'Every Month'], [60, 'Every 2 Months'], [90, 'Every 3 Months'], [180, 'Twice a Year'], [365, 'Once a Year']];
export const everyText = (n) => EVERY.find(([d]) => d === n)?.[1] ?? `Every ${n} Days`;

export function addressText(a) {
  const street = [a.street, a.extended].filter(Boolean).join(', ');
  const city = [a.postcode, a.city].filter(Boolean).join(' ');
  return [a.po_box && `PO Box ${a.po_box}`, street, [city, a.region].filter(Boolean).join(', '), a.country].filter(Boolean).join('\n');
}
const MAPS = { osm: 'https://www.openstreetmap.org/search?query=', google: 'https://www.google.com/maps/search/?api=1&query=', apple: 'https://maps.apple.com/?q=' };
export const MAP_NAMES = { osm: 'OpenStreetMap', google: 'Google Maps', apple: 'Apple Maps' };
export const mapUrl = (text, map) => (MAPS[map] ?? MAPS.osm) + encodeURIComponent(text.replace(/\n/g, ', '));

/** What time it is there, and how far that is from here. */
export function localTime(zone) {
  try {
    const at = (timeZone) => Object.fromEntries(new Intl.DateTimeFormat('en-GB', { timeZone, year: 'numeric', month: 'numeric', day: 'numeric', hour: 'numeric', minute: 'numeric', hourCycle: 'h23' }).formatToParts(new Date()).map((p) => [p.type, +p.value]));
    const sum = (p) => Date.UTC(p.year, p.month - 1, p.day, p.hour, p.minute);
    const there = at(zone), diff = (sum(there) - sum(at(undefined))) / 3600000;
    const h = Math.abs(diff), hours = `${Number.isInteger(h) ? h : h.toFixed(1)} ${h === 1 ? 'hour' : 'hours'}`;
    return `${String(there.hour).padStart(2, '0')}:${String(there.minute).padStart(2, '0')}${diff ? ` · ${hours} ${diff > 0 ? 'ahead' : 'behind'}` : ' · same time as here'}`;
  } catch {
    return '';
  }
}

const num = (v) => v.replace(/[^\d+]/g, '');
/** The pages that open a chat with somebody. */
export const CHATS = {
  Signal: (v) => (/^\+?\d[\d ]+$/.test(v) ? `https://signal.me/#p/${num(v)}` : ''), WhatsApp: (v) => `https://wa.me/${num(v).replace('+', '')}`, Telegram: (v) => (v.startsWith('+') ? `https://t.me/${num(v)}` : `https://t.me/${v.replace(/^@/, '')}`),
  Matrix: (v) => `https://matrix.to/#/${v}`, Discord: () => '', Skype: (v) => `skype:${v}?chat`, XMPP: (v) => `xmpp:${v}`,
};
const NETS = { mastodon: (v) => v.replace(/^@?([^@]+)@(.+)$/, 'https://$2/@$1'), linkedin: 'https://www.linkedin.com/in/', github: 'https://github.com/', instagram: 'https://www.instagram.com/', facebook: 'https://www.facebook.com/', bluesky: 'https://bsky.app/profile/', youtube: 'https://www.youtube.com/@', tiktok: 'https://www.tiktok.com/@', reddit: 'https://www.reddit.com/user/', twitter: 'https://x.com/', vimeo: 'https://vimeo.com/' };
export function socialUrl(net, v) {
  if (/^https?:/.test(v)) return v;
  const f = NETS[net.toLowerCase()];
  return !f ? '' : typeof f === 'function' ? webUrl(f(v)) : f + encodeURIComponent(v.replace(/^@/, ''));
}
/** Only pages of the web: a card from somewhere else may not start anything on this computer. */
export const webUrl = (v) => (/^https?:\/\//i.test(v) ? v : /^[a-z][a-z0-9+.-]*:(?!\d)/i.test(v) ? '' : 'https://' + v);

// Labels to choose from; your own words are fine too
export const LABELS = {
  phones: ['mobile', 'home', 'work', 'main', 'home fax', 'work fax', 'pager', 'other'], emails: ['home', 'work', 'other'], urls: ['homepage', 'blog', 'profile', 'work', 'other'], addresses: ['home', 'work', 'other'],
  relations: ['spouse', 'partner', 'child', 'parent', 'mother', 'father', 'brother', 'sister', 'friend', 'assistant', 'manager', 'relative'], ims: ['Signal', 'Telegram', 'WhatsApp', 'Matrix', 'XMPP', 'Discord', 'Slack', 'iMessage', 'LINE', 'Threema', 'Session'],
  social: ['mastodon', 'linkedin', 'github', 'instagram', 'facebook', 'bluesky', 'youtube', 'tiktok', 'reddit', 'twitter'], dates: ['anniversary', 'name day', 'first met', 'other'], keys: ['PGP', 'SSH', 'S/MIME', 'age'], custom: [],
};
export const LOGS = { call: ['phone', 'Call'], meeting: ['users', 'Meeting'], message: ['message-circle', 'Message'], email: ['mail', 'Email'], gift: ['gift', 'Gift'], note: ['notebook-pen', 'Note'] };

const TONES = ['blue', 'violet', 'green', 'orange', 'teal', 'pink', 'indigo', 'sky'];
export function toneOf(name) {
  let h = 0;
  for (const ch of name || '?') h = (h * 31 + ch.codePointAt(0)) >>> 0;
  return tint(TONES[h % TONES.length]);
}
export function initials(name) {
  const w = (name || '').replace(/[^\p{L}\p{N} ]/gu, ' ').split(/\s+/).filter(Boolean);
  const first = (x) => [...x][0];
  return !w.length ? '' : (w.length === 1 ? first(w[0]) : first(w[0]) + first(w.at(-1))).toUpperCase();
}
export const ACCENTS = ['lavender', 'violet', 'blue', 'teal', 'green', 'yellow', 'orange', 'red', 'pink', 'gray'];
export { COLORS };

/** Everything of a contact as plain text, for the clipboard. */
export function asText(c) {
  const out = [title(c)];
  const job = c.orgs.map((o) => [o.title, o.department, o.company].filter(Boolean).join(', ')).filter((x) => x && x !== out[0]);
  out.push(...job);
  for (const k of ['phones', 'emails', 'ims', 'urls', 'social']) for (const x of c[k]) if (x.value) out.push(`${cap(x.label) || 'Other'}: ${x.value}`);
  for (const a of c.addresses) out.push(addressText(a).replace(/\n/g, ', '));
  for (const d of c.dates) if (d.month) out.push(`${cap(d.label)}: ${formatDate(d)}`);
  return out.filter(Boolean).join('\n');
}
