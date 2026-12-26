// Icone delle voci (dalla raccolta in servizi.js) e dei riquadri.
import { ICONS, SECTIONS } from "./servizi.js";
export { ICONS, SECTIONS };
/** Disegno generico di ogni categoria, quando il servizio non è riconosciuto. */
const CAT = { video: "g-movie", music: "g-music", software: "g-device-laptop", cloud: "g-cloud", games: "g-device-gamepad-2", news: "g-news", fitness: "g-barbell", home: "g-home", phone: "g-device-mobile", insurance: "g-shield-check", shopping: "g-shopping-cart", other: "g-dots", bills: "g-bulb", food: "g-tools-kitchen-2", transport: "g-car", health: "g-stethoscope", taxes: "g-receipt-tax", salary: "g-briefcase", refund: "g-cash-banknote", other_in: "g-coins" };
const TAG = "M4 4h8l8 8-8 8-8-8zM8 8h.01", GRID = "M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z", TREND = "M4 17l6-6 4 4 6-8M15 7h5v5", PIE = "M12 4a8 8 0 1 0 8 8h-8zM15 3.5A8 8 0 0 1 20.5 9H15z";
/** Riquadri: tinta (con testo bianco almeno 4,5:1) e icona. */
const PART = {
  overdue: ["#be123c", "M12 4 3 20h18zM12 10v4M12 17h.01"], upcoming: ["#2563eb", "M4 6h16v14H4zM4 10h16M8 3v5M16 3v5"], budget: ["#0e7490", PIE], forecast: ["#7c3aed", TREND], categories: ["#b8259f", GRID], prices: ["#c2410c", TAG],
  tips: ["#15803d", "M9 18h6M10 21h4M8 14a5.5 5.5 0 1 1 8 0c-.7.7-1 1.3-1 2H9c0-.7-.3-1.3-1-2z"], demo: ["#475569", "M5 5l14 14M19 5 5 19"],
  byMonth: ["#2563eb", "M5 20v-7M12 20V5M19 20v-10"], byCat: ["#b8259f", GRID], top: ["#c2410c", "M4 18h16M4 15 3 7l5 4 4-6 4 6 5-4-1 8z"], ahead12: ["#7c3aed", TREND], compare: ["#0e7490", "M7 20V4M4 7l3-3 3 3M17 4v16M14 17l3 3 3-3"],
  mail: ["#2563eb", "M4 6h16v12H4zM4 7l8 6 8-6"], back: ["#15803d", "M12 3v11M8 10l4 4 4-4M4 17v3h16v-3"], exp: ["#0e7490", "M12 15V4M8 8l4-4 4 4M4 14v6h16v-6"], look: ["#b8259f", "M12 3s6 6.5 6 11a6 6 0 0 1-12 0c0-4.5 6-11 6-11z"],
  notif: ["#c2410c", "M6 16v-5a6 6 0 0 1 12 0v5l2 2H4zM10 21h4"], budgets: ["#7c3aed", PIE], cats: ["#be123c", GRID],
};
const svg = d => `<svg class="ico" viewBox="0 0 24 24" aria-hidden="true"><path d="${d}"/></svg>`;
/** Un'icona della raccolta: disegno pieno, a tratto o sigla. */
export const glyph = k => {
  const [, , kind, d] = ICONS[k];
  if (kind < 2) return `<svg class="ico${kind ? "" : " full"}" viewBox="0 0 24 24" aria-hidden="true"><path d="${d}"/></svg>`;
  return `<svg class="ico" viewBox="0 0 24 24" aria-hidden="true"><text x="12" y="12.5" ${d.length > 2 ? 'textLength="22" lengthAdjust="spacingAndGlyphs"' : ""} font-size="${d.length > 3 ? 9 : d.length > 2 ? 11 : 14}">${d.replace("&", "&amp;")}</text></svg>`;
};
const norm = s => s.toLowerCase().replace(/\+/g, " plus").normalize("NFD").replace(/[\u0300-\u036f]/g, "").replace(/[^a-z0-9]+/g, " ").trim();
const byName = new Map(), words = new Map();
for (const [k, v] of Object.entries(ICONS)) for (const n of [v[0], v[4]]) if (n) {
  const m = norm(n);
  if (!byName.has(m)) byName.set(m, k);
  if (k.startsWith("g-") && !words.has(m)) words.set(m, k);
}
/** Riconosce il servizio dal nome: «Spotify Family» è Spotify, «Affitto di gennaio» è Affitto. */
export function findIcon(name) {
  const w = norm(name).split(" ").filter(Boolean);
  for (let n = w.length; n; n--) {
    const part = w.slice(0, n), k = byName.get(part.join(" ")) || byName.get(part.join(""));
    if (k && (n === w.length || part.join("").length > 2)) return k;
  }
  return w.map(x => words.get(x)).find(Boolean) || "";
}
/** Prima i nomi che iniziano così, poi i più corti. */
export const search = q => {
  const n = norm(q), hit = v => norm(v[0]).includes(n) || (v[4] && norm(v[4]).includes(n)), first = v => norm(v[0]).startsWith(n) ? 0 : 1;
  return Object.entries(ICONS).filter(([, v]) => hit(v)).sort(([, a], [, b]) => first(a) - first(b) || a[0].length - b[0].length).map(e => e[0]);
};
export const catGlyph = id => glyph(CAT[id] || "g-tag");
export const partIcon = k => PART[k] ? svg(PART[k][1]) : "";
export const partColor = k => PART[k]?.[0] || "#2563eb";
