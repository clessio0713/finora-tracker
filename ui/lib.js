import { t, locale } from "./i18n.js";

export const $ = s => document.querySelector(s);
export const esc = s => String(s ?? "").replace(/[&<>"']/g, c => `&#${c.charCodeAt(0)};`);
export const S = { settings: {}, categories: [], today: "" };

// Tutta la logica è in Rust. Ogni comando ha argomenti e risposta tipizzati (crates/core/src/api.rs, `commands!`);
// un errore è { code, field?, message }, con il messaggio già nella lingua dell'utente.
const invoke = window.__TAURI__?.core.invoke;
export const mobile = /Android|iPhone|iPad/.test(navigator.userAgent);
export async function api(cmd, args = {}) {
  if (invoke) return invoke(cmd, args);
  const r = await fetch("/api/" + cmd, { method: "POST", body: JSON.stringify(args) });
  const v = await r.json();
  if (!r.ok) throw v;
  return v;
}
export function errorText(e) {
  if (e?.message && e.code) return e.message;
  console.error(e);
  return t("offline");
}

const rgb = h => [1, 3, 5].map(i => parseInt(h.slice(i, i + 2), 16));
const lum = c => { const [r, g, b] = c.map(v => (v /= 255) <= .04045 ? v / 12.92 : ((v + .055) / 1.055) ** 2.4); return .2126 * r + .7152 * g + .0722 * b; };
export const contrast = (a, b) => { const [x, y] = [lum(a), lum(b)].sort((p, q) => q - p); return (x + .05) / (y + .05); };
export const onColor = h => contrast(rgb(h), [255, 255, 255]) >= 4.5 ? "#fff" : "#090d1a";
export { rgb };

const utc = s => new Date(s + "T00:00:00Z");
export const fmt = (d, o = { day: "numeric", month: "short", year: "numeric" }) => new Intl.DateTimeFormat(locale(), { ...o, timeZone: "UTC" }).format(utc(d));
export const money = c => new Intl.NumberFormat(locale(), { style: "currency", currency: S.settings.currency, useGrouping: "always" }).format(c / 100);
export const short = c => Math.abs(c) >= 1e6 ? new Intl.NumberFormat(locale(), { notation: "compact", maximumFractionDigits: 1 }).format(c / 100) : String(Math.round(c / 100));
export const plain = c => c == null ? "" : (c / 100).toFixed(2).replace(".", S.settings.lang === "it" ? "," : ".");
export const addDays = (d, n) => new Date(+utc(d) + n * 864e5).toISOString().slice(0, 10);
export const addMonths = (d, n) => { const x = utc(d.slice(0, 8) + "01"); x.setUTCMonth(x.getUTCMonth() + n); return x.toISOString().slice(0, 10); };
export const lastDay = d => addDays(addMonths(d, 1), -1);
export function when(d) {
  const n = Math.round((utc(d) - utc(S.today)) / 864e5);
  return n === 0 ? t("today") : n === 1 ? t("tomorrow") : n === -1 ? t("yesterday") : n > 0 ? t("inD", n) : t("ago", -n);
}
const FREQ = ["1w", "2w", "4w", "1m", "2m", "3m", "6m", "12m"];
export { FREQ };
export const freq = i => i.kind === "single" ? t("once") : FREQ.includes(i.every + i.unit) ? t("f" + i.every + i.unit) : t("everyN", i.every, t(i.unit));

export function toast(msg, undo) {
  const b = $("#toast");
  b.textContent = msg; b.hidden = false;
  if (undo) {
    const u = document.createElement("button");
    u.textContent = t("undo"); u.onclick = () => { b.hidden = true; undo(); };
    b.append(u);
  }
  // Dentro una finestra modale il resto della pagina è coperto: il messaggio ci entra anche lui.
  ($("#dlg").open ? $("#dlg") : document.body).append(b);
  clearTimeout(toast.t); toast.t = setTimeout(() => b.hidden = true, 7000);
}

// Sul telefono ogni sezione di pagina diventa un riquadro che si apre in una finestra: niente pagine da scorrere.
export const narrow = matchMedia("(max-width:899px)");
export const panes = new Map();
let pane = null, back = null; // riquadro visibile; riquadro a cui tornare
/** Titolo e pulsanti restano fermi: se proprio serve, scorre solo `.body`. */
export function openDialog(html, key = null) {
  const d = $("#dlg");
  back = key ? null : pane || back; pane = key;
  document.body.append($("#toast"));
  d.innerHTML = html;
  if (!d.open) { d.showModal(); history.pushState({ ...history.state, dlg: true }, ""); }
  // Il fuoco sul titolo: su un campo aprirebbe subito la tastiera.
  const h = $("#dlgT"); h.tabIndex = -1; h.focus();
}
export const showPane = k => openDialog(`<h2 id="dlgT" class="titled">${panes.get(k).title}</h2><div class="body pane">${panes.get(k).html}</div><div class="acts"><button data-act="close">${t("close")}</button></div>`, k);
export const refreshPane = () => { if ($("#dlg").open && pane && panes.has(pane)) showPane(pane); };
export const closeDialog = () => { if (back && panes.has(back)) showPane(back); else if ($("#dlg").open) $("#dlg").close(); };
// Il tasto Indietro del telefono torna al riquadro o chiude la finestra, invece di uscire dall'app.
export function onBack(state) {
  if (!$("#dlg").open || state?.dlg) return;
  if (back && panes.has(back)) { history.pushState({ ...state, dlg: true }, ""); showPane(back); } else $("#dlg").close();
}
export function initDialog() {
  $("#dlg").addEventListener("close", () => { pane = back = null; document.body.append($("#toast")); if (history.state?.dlg) history.back(); });
}
