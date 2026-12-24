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

// Il tasto Indietro del telefono chiude la finestra invece di uscire dall'app.
export function openDialog(html) {
  const d = $("#dlg");
  document.body.append($("#toast"));
  d.innerHTML = html;
  if (!d.open) { d.showModal(); history.pushState({ ...history.state, dlg: true }, ""); }
  d.scrollTop = 0;
}
export const closeDialog = () => { if ($("#dlg").open) $("#dlg").close(); };
export function initDialog() {
  $("#dlg").addEventListener("close", () => { document.body.append($("#toast")); if (history.state?.dlg) history.back(); });
}
