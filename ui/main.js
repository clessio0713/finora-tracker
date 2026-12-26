import { t, setLang } from "./i18n.js";
import { $, S, api, esc, plain, addDays, addMonths, toast, errorText, rgb, contrast, onColor, narrow, panes, showPane, refreshPane, onBack, closeDialog, initDialog } from "./lib.js";
import { view, render, itemRows, compare, options } from "./views.js";
import { partIcon, partColor } from "./icone.js";
import { ask, itemForm, itemDialog, sameFace, catForm, customForm, showFound, nums, val, dateInput } from "./forms.js";

const ICONS = {
  home: "M4 11 12 4l8 7v9h-5v-6H9v6H4z", calendar: "M4 6h16v14H4zM4 10h16M8 3v5M16 3v5", items: "M8 6h12M8 12h12M8 18h12M4 6h.01M4 12h.01M4 18h.01", stats: "M5 20v-7M12 20V5M19 20v-10",
  settings: "M12 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6zM12 3v3M12 18v3M3 12h3M18 12h3M5.6 5.6l2.1 2.1M16.3 16.3l2.1 2.1M18.4 5.6l-2.1 2.1M7.7 16.3l-2.1 2.1",
};
let tab = "home", turn = 0;

async function boot() {
  const b = await api("bootstrap");
  Object.assign(S, b, { builtin: new Set(b.builtin) });
  look();
}
/** Lingua, tema e colore scelto. Qualunque colore si scelga, i testi restano almeno a 4,5:1 (WCAG AA). */
function look() {
  const s = S.settings, r = document.documentElement, dark = s.theme === "dark" || (s.theme === "auto" && matchMedia("(prefers-color-scheme:dark)").matches);
  setLang(s.lang); r.dataset.theme = dark ? "dark" : "light";
  const a = rgb(s.accent), card = rgb(dark ? "#182141" : "#e8eefb"), to = dark ? 255 : 0;
  let link = a;
  for (let k = 0; k <= 20 && contrast(link, card) < 4.5; k++) link = a.map(v => Math.round(v + (to - v) * k / 20));
  r.style.setProperty("--accent", s.accent); r.style.setProperty("--on-accent", onColor(s.accent));
  // La testata sfuma verso il viola, o verso una tinta più chiara se sul colore scelto va il testo scuro.
  r.style.setProperty("--accent2", onColor(s.accent) === "#fff" ? "#7c3aed" : "color-mix(in srgb,var(--accent) 60%,#fff)");
  r.style.setProperty("--link", `rgb(${link})`); r.style.setProperty("--key", "color-mix(in srgb,var(--accent) 80%,#fff)");
  $("#skip").textContent = t("skip");
  $("#nav").innerHTML = `<b><img src="icona.png" alt="">Finora Tracker</b><p>${t("slogan")}</p>` + Object.entries(ICONS).map(([k, d]) => `<button id="n-${k}" data-act="go" data-to="${k}" ${k === tab ? 'aria-current="page"' : ""}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="${d}"/></svg>${t(k)}</button>`).join("");
}
async function draw() {
  const me = ++turn, focus = document.activeElement?.id;
  try {
    const html = await render(tab);
    if (me !== turn) return; // nel frattempo l'utente ha cambiato schermata
    $("#view").innerHTML = html; $("#view").dataset.tab = tab; tiles();
    if (focus && focus !== "view") document.getElementById(focus)?.focus();
  } catch (e) { if (me === turn) $("#view").innerHTML = `<p class="err empty">${esc(errorText(e))}</p>`; }
}
/** Sul telefono le sezioni diventano riquadri con il dato più utile; il resto si apre con un tocco. */
function tiles() {
  panes.clear();
  for (const e of document.querySelectorAll("#view section[data-k]")) {
    const h = e.querySelector("h2"), k = e.dataset.k, name = h.innerHTML, title = `<i class="chip" style="--c:${partColor(k)}">${partIcon(k)}</i>${name}`;
    h.classList.add("titled"); h.innerHTML = title;
    if (!narrow.matches) continue;
    h.remove(); panes.set(k, { title, html: e.innerHTML });
    e.outerHTML = `<button class="tile" data-act="pane" data-k="${k}" style="--c:${partColor(k)}">${partIcon(k)}<b>${name}</b><span>${esc(e.dataset.hint)}</span></button>`;
  }
  const demo = $(".tile[data-k=demo]"); if (demo) { demo.style.setProperty("--c", partColor("demo")); demo.insertAdjacentHTML("afterbegin", partIcon("demo")); }
  // I riquadri riempiono lo schermo senza diventare enormi.
  const g = $("#view>.grid,#view>.cols"); if (g) g.style.maxHeight = narrow.matches ? Math.ceil(g.children.length / 2) * 100 + "px" : "";
  refreshPane();
}
narrow.addEventListener("change", () => S.version && draw());
const refresh = async () => { await boot(); await draw(); };
const done = async (msg = t("saved")) => { closeDialog(); await refresh(); if (msg) toast(msg); };
function go(k, push = true) {
  if (k === tab && push) return;
  tab = k; look(); if (push) history.pushState({ tab }, "");
  draw(); $("#view").scrollTop = 0; scrollTo(0, 0);
}
/** Dopo un'azione dentro la scheda di una voce, la scheda resta aperta e aggiornata. */
const stay = async id => { await refresh(); if ($("#dlg").open) await sameFace(id); };

const A = {
  go: d => { if ($("#dlg").open) $("#dlg").close(); go(d.to); }, close: closeDialog, pane: d => showPane(d.k), face: d => itemDialog(d.id, d.k), add: () => itemForm(null, async () => { await done(); if (S.settings.notify) await api("allow_notices"); }), // il permesso serve ora che c'è qualcosa da ricordare
  open: d => itemDialog(d.id),
  editItem: async d => itemForm(await api("item", { id: d.id }), () => done()),
  custom: () => customForm(() => done()), cat: d => catForm(S.categories.find(c => c.id === d.id), () => done()),
  delCat: async d => { await api("delete_category", { id: d.id }); await done(); },
  demo: async () => { await api("samples"); await refresh(); }, demoOff: async () => { await api("remove_samples"); await refresh(); },
  async pay(d) { await api("pay", { id: d.id, due: d.due }); await refresh(); toast(t("paid"), async () => { await api("unpay", { id: d.id, due: d.due }); await refresh(); }); },
  payForm: d => ask(t("recPay"), `<div class="two"><label>${t("payDate")}${dateInput("p-on", S.today)}</label><label>${t("amount")}<input id="p-amt" inputmode="decimal" value="${plain(+d.amount)}"></label></div>`, t("save"), async () => { await api("pay", { id: d.id, due: d.due, paid_on: val("p-on"), amount: val("p-amt") }); await stay(d.id); }),
  unpay: async d => { await api("unpay", { id: d.id, due: d.due }); await stay(d.id); }, settle: async d => { await api("settle", { id: d.id }); await stay(d.id); },
  priceForm: d => ask(t("newPrice"), `<div class="two"><label>${t("fromDay")}${dateInput("p-from", d.from)}</label><label>${t("amount")}<input id="p-amt" inputmode="decimal"></label></div>`, t("save"), async () => { await api("set_price", { id: d.id, from: val("p-from"), amount: val("p-amt") }); await stay(d.id); }),
  delPrice: async d => { await api("delete_price", { id: d.id, from: d.from }); await stay(d.id); },
  stopForm: d => ask(t("stop"), `<p>${t("stopHint")}</p><label>${t("stopDate")}${dateInput("p-end", S.today)}</label>`, t("save"), async () => { await api("cancel_item", { id: d.id, end: val("p-end") }); await stay(d.id); }),
  resume: async d => { await api("cancel_item", { id: d.id, end: null }); await stay(d.id); },
  async del(d) { const item = await api("delete_item", { id: d.id }); await done(""); toast(t("deleted"), async () => { await api("restore_item", { item }); await refresh(); }); },
  site: d => api("open_site", { url: d.url }),
  calView: d => { view.cal = d.k; draw(); }, calToday: () => { view.date = S.today; draw(); },
  calMove: d => { const n = +d.n, c = view.date; view.date = view.cal === "day" ? addDays(c, n) : view.cal === "week" ? addDays(c, 7 * n) : addMonths(c, view.cal === "month" ? n : 12 * n); draw(); },
  day: d => { view.cal = "day"; view.date = d.date; tab === "calendar" ? draw() : go("calendar"); }, month: d => { view.cal = "month"; view.date = d.date; draw(); },
  pickMail: async () => { const r = await api("pick_emails"); if (r) showFound(r); },
  addFound(d) { const f = view.found[+d.n]; itemForm({ ...f, amount: f.amount, flow: "out", category: "other", plan: [], autopay: true }, async () => { view.found.splice(+d.n, 1); await done(); }); },
  async renew(d) { const f = view.found[+d.n], r = f.renewal; await api("renew", { id: r.item, due: r.due, paid_on: f.paid_on, amount: plain(f.amount), update_price: !!d.price }); view.found.splice(+d.n, 1); await refresh(); toast(t("saved")); },
  export: async d => { const r = await api("export_file", { what: d.what, kind: d.what === "ics" ? val("icsKind") || null : null }); if (r.saved) toast(t("saved")); },
  exportEnc: () => ask(t("backEnc"), `<label>${t("pwd")}<input id="p-pwd" type="password" autocomplete="new-password"></label><p class="mute">${t("pwdHint")}</p>`, t("save"), async () => { const r = await api("export_file", { what: "encrypted", password: $("#p-pwd").value }); if (r.saved) await done(); }),
  async import() {
    const r = await api("pick_import"); if (!r) return;
    ask(t("restore"), `<p>${r.encrypted ? t("locked") : t("restoreHow", r.count)} ${t("restoreSafe")}</p>${r.encrypted ? `<label>${t("pwd")}<input id="p-pwd" type="password" autocomplete="off"></label>` : ""}<label>${t("restore")}<select id="p-merge">${options([["", t("replace")], ["1", t("merge")]], S.count ? "1" : "")}</select></label>`, t("use"),
      async () => { const n = await api("import_confirm", { password: $("#p-pwd")?.value ?? null, merge: !!val("p-merge") }); await done(t("restored", n.count)); });
  },
  useBackup: d => ask(t("use"), `<p>${t("restoreSafe")}</p>`, t("replace"), async () => { await api("restore_backup", { name: d.name }); await done(); }),
};
document.addEventListener("click", async e => {
  const b = e.target.closest("[data-act]"); if (!b || b.disabled) return;
  try { await A[b.dataset.act](b.dataset); } catch (x) { toast(errorText(x)); }
});
document.addEventListener("input", e => { if (e.target.id === "q") { view.q = e.target.value; $("#rows").innerHTML = itemRows(); } });
document.addEventListener("change", e => {
  const { id, value } = e.target;
  if (id === "kind" || id === "sort") { view[id] = value; $("#rows").innerHTML = itemRows(); }
  if (id === "year") { view.year = +value; draw(); }
  if (id.startsWith("c-")) view.cmp[id.slice(2)] = value;
});
document.addEventListener("submit", async e => {
  const err = (id, x) => $("#" + id).textContent = x ? errorText(x) : "";
  if (e.target.id === "fMail") { e.preventDefault(); if (val("mail")) { showFound(await api("read_email", { text: $("#mail").value })); } }
  if (e.target.id === "fCmp") { e.preventDefault(); try { $("#cmp").innerHTML = await compare(); err("cmpErr"); } catch (x) { err("cmpErr", x); } }
  if (e.target.classList.contains("set")) {
    e.preventDefault();
    const has = id => $("#s-" + id) && e.target.contains($("#s-" + id)), s = { ...S.settings };
    if (has("lang")) Object.assign(s, { lang: val("s-lang"), currency: val("s-currency"), theme: val("s-theme"), accent: val("s-accent") });
    if (has("notify")) Object.assign(s, { notify: $("#s-notify").checked, remind: nums(val("s-remind")), remind_hour: +val("s-hour") });
    try {
      if (has("notify") && s.notify && !await api("allow_notices").catch(() => true)) s.notify = false;
      S.settings = await api("save_settings", { settings: s, budget: has("budget") ? val("s-budget") : null }); await refresh(); toast(t("saved"));
    } catch (x) { e.target.querySelector(".err").textContent = errorText(x); }
  }
});
addEventListener("popstate", e => { onBack(e.state); if (e.state?.tab && e.state.tab !== tab) go(e.state.tab, false); });
matchMedia("(prefers-color-scheme:dark)").addEventListener("change", () => S.version && look());
// Riaperta il giorno dopo, l'app deve mostrare il giorno giusto.
document.addEventListener("visibilitychange", () => { if (!document.hidden && !$("#dlg").open) refresh().catch(() => {}); });

initDialog(); history.replaceState({ tab }, "");
try {
  await refresh();
} catch (e) { setLang(navigator.language.startsWith("it") ? "it" : "en"); $("#view").innerHTML = `<p class="err empty">${esc(errorText(e))}</p>`; }
