// Genera ui/servizi.js. Prima: npm i --no-save simple-icons@16 @tabler/icons@3 — poi: node icona/servizi/crea.cjs
const fs = require('fs'), path = require('path'), S = require('./sezioni.cjs');
const si = Object.fromEntries(Object.values(require('simple-icons')).filter(x => x?.slug).map(x => [x.slug, x]));
const T = require('@tabler/icons/tabler-nodes-outline.json');
const node = ([tag, a]) => tag === 'path' ? a.d : null, tabler = n => T[n]?.map(node).every(Boolean) ? T[n].map(node).filter(d => d !== 'M0 0h24v24H0z').join('') : null;
const icons = {}, sections = [], missing = [];
const title = s => s.replace(/_/g, ' '), cap = s => s[0].toUpperCase() + s.slice(1);
for (const [id, name, cat, list] of S) {
  const keys = [];
  for (const w of list.split(/\s+/)) {
    let key, v;
    if (w.startsWith('m:')) { const [n, c, mono] = w.slice(2).split('|'); key = 'm-' + n.toLowerCase().normalize('NFD').replace(/[^a-z0-9]+/g, ''); v = [title(n), c, 2, mono]; }
    else if (w.startsWith('t:')) { const [n, rest] = w.slice(2).split('='), [label, c] = (rest || '').split('|'), d = tabler('brand-' + n); if (d) { key = 't-' + n; v = [title(label || cap(n)), c || '2563eb', 1, d]; } }
    else if (si[w]) { key = 's-' + w; v = [si[w].title, si[w].hex.toLowerCase(), 0, si[w].path]; }
    if (!key) { missing.push(w); continue; }
    // Se c'è già lo stesso nome con l'icona vera, quella di Tabler non serve.
    if (!keys.includes(key) && !keys.some(k => icons[k][0].toLowerCase() === v[0].toLowerCase())) { icons[key] = v; keys.push(key); }
  }
  sections.push([id, ...name, cat, keys]);
}
for (const [id, name, cat, color, list] of S.generic) {
  const keys = [];
  for (const w of list.split(/\s+/)) { const [n, l] = w.split('='), [it, en] = l.split('/'), d = tabler(n); if (!d) { missing.push('generica ' + n); continue; } const key = 'g-' + n; icons[key] ||= [cap(title(it)), color.slice(1), 1, d, cap(title(en))]; keys.push(key); }
  sections.push([id, ...name, cat, keys]);
}
const n = Object.keys(icons).length;
fs.writeFileSync(path.join(__dirname, '../../ui/servizi.js'), `// Generato da icona/servizi/crea.cjs: non modificare a mano. ${n} icone in ${sections.length} sezioni.
// Simple Icons, CC0 1.0 (https://simpleicons.org). Tabler Icons, licenza MIT, Copyright (c) 2020-2026 Paweł Kuna (https://tabler.io/icons).
// I marchi appartengono ai rispettivi proprietari e servono solo a riconoscere il servizio.
// chiave: [nome, colore, tipo (0 pieno, 1 a tratto, 2 sigla), disegno o sigla, nome inglese]
export const ICONS = {\n${Object.entries(icons).map(([k, v]) => JSON.stringify(k) + ':' + JSON.stringify(v)).join(',\n')}\n};
// [id, italiano, inglese, categoria di Finora, icone]
export const SECTIONS = ${JSON.stringify(sections)};\n`);
console.log(n, 'icone;', sections.map(s => s[0] + ' ' + s[4].length).join(', ')); if (process.argv[2]) console.log('mancano:', missing.length, missing.join(' '));
