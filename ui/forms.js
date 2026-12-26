import { t, catName } from "./i18n.js";
import { $, S, api, esc, fmt, money, plain, freq, FREQ, when, openDialog, narrow, onColor, errorText } from "./lib.js";
import { ICONS, SECTIONS, findIcon, glyph, search } from "./icone.js";
import { options, tint, mark, iconKey, badge, kindBadge, foundList, view } from "./views.js";

const val = id => $("#" + id)?.value.trim() ?? "";
const dateInput = (id, v, attr = "") => `<input id="${id}" type="date" value="${v || ""}" placeholder="AAAA-MM-GG" ${attr}>`;
export const nums = s => s.split(/[\s,;]+/).filter(Boolean).map(n => /^\d{1,5}$/.test(n) ? +n : 99);
const acts = main => `<p class="err" id="fErr" role="alert"></p><div class="acts"><button type="button" data-act="close">${t("close")}</button><button class="main">${main}</button></div>`;

/** Il modulo ha più facciate, una alla volta: così sta sempre in una schermata. */
function showPage(k) {
  document.querySelectorAll("#fAsk [data-page]").forEach(e => e.hidden = e.dataset.page !== k);
  $("#fAsk > .acts").hidden = k !== "main"; $("#dlg .body").scrollTop = 0;
  const h = $("#dlgT"); h.dataset.main ??= h.textContent; h.textContent = k === "icon" ? t("iconPick") : h.dataset.main;
}
/** Porta l'utente sul campo da correggere. */
function point(field) {
  document.querySelectorAll("#fAsk [aria-invalid]").forEach(e => e.removeAttribute("aria-invalid"));
  const e = field && document.querySelector(`#fAsk #i-${CSS.escape({ category: "cat", trial_end: "trial" }[field] || field)}`);
  const page = e?.closest("[data-page]"); if (page) showPage(page.dataset.page);
  if (e?.offsetParent) { e.setAttribute("aria-invalid", "true"); e.focus(); }
}
/** Finestra con un modulo: `send` parla con Rust, che valida; l'errore resta accanto ai campi. */
export function ask(title, body, main, send) {
  openDialog(`<h2 id="dlgT">${title}</h2><form id="fAsk" novalidate><div class="body">${body}</div>${acts(main)}</form>`);
  $("#fAsk").onsubmit = async e => {
    e.preventDefault();
    const b = e.submitter; if (b) b.disabled = true;
    try { await send(); } catch (x) { if ($("#fErr")) { $("#fErr").textContent = errorText(x); point(x.field); } } finally { if (b) b.disabled = false; }
  };
  if (!narrow.matches) $("#fAsk input:not([type=checkbox])")?.focus();
}

export function itemForm(x, done) {
  // x: voce esistente { item, summary } oppure valori iniziali.
  const old = x?.item, i = old || { name: "", kind: "subscription", flow: "out", category: "other", every: 1, unit: "m", start: S.today, autopay: true, plan: [], ...x };
  const price = old ? x.summary.price : i.amount, f = i.every + i.unit, preset = FREQ.includes(f);
  let icon = i.icon || "";
  let plan = i.plan.map(r => ({ due: r.due, amount: plain(r.amount) }));
  const backBtn = label => `<div class="acts"><button type="button" class="main" data-go="main">${label}</button></div>`;
  const body = `<div data-page="main" class="stack">
    <div class="two"><label>${t("flow")}<select id="i-flow">${options([["out", t("expense")], ["in", t("income")]], i.flow)}</select></label><label>${t("type")}<select id="i-kind"></select></label></div>
    <div class="named"><button type="button" id="b-icon" data-go="icon"></button><label>${t("name")}<input id="i-name" maxlength="60" autocomplete="off" value="${esc(i.name)}"></label></div><div id="hints" class="hints" hidden></div>
    <div class="two"><label id="l-amount">${t("amountEach")} (${S.settings.currency})<input id="i-amount" inputmode="decimal" value="${plain(price)}"></label><label id="l-freq">${t("freq")}<select id="i-freq">${options([...FREQ.map(k => [k, t("f" + k)]), ["x", t("fx")]], preset ? f : "x")}</select></label></div>
    <div class="two" id="b-price" hidden><label>${t("priceMode")}<select id="i-pmode">${options([["from", t("priceSince")], ["fix", t("priceFix")]], "from")}</select></label><label id="l-pfrom">${t("priceFrom")}${dateInput("i-pfrom", x?.summary?.next?.due || S.today)}</label></div>
    <div class="two" id="b-every"><label>${t("every")}<input id="i-every" type="number" min="1" max="365" value="${i.every}"></label><label>${t("unit")}<select id="i-unit">${options(["d", "w", "m"].map(u => [u, t(u)]), i.unit)}</select></label></div>
    <div class="two"><label id="l-start"><span id="t-start"></span>${dateInput("i-start", i.start)}</label><label id="l-count">${t("count")}<input id="i-count" type="number" min="2" max="600" value="${i.count > 1 ? i.count : 3}"></label></div>
    <label>${t("cat")}<select id="i-cat"></select></label>
    <div><label class="check"><input type="checkbox" id="i-auto" ${i.autopay ? "checked" : ""}>${t("autopay")}</label>
    <label class="check" id="l-already"><input type="checkbox" id="i-already" checked>${t("already")}</label></div>
    <div class="tools"><button type="button" class="small" data-go="more">${t("more")}</button><button type="button" class="small" id="b-plan" data-go="plan">${t("planBtn")}</button></div></div>
  <div data-page="icon" class="stack" hidden><input id="q-icon" type="search" autocomplete="off" placeholder="${t("search")}" aria-label="${t("iconSearch")}"><select id="s-icon" aria-label="${t("iconPart")}">${SECTIONS.map(s => `<option value="${s[0]}">${esc(s[S.settings.lang === "it" ? 1 : 2])}</option>`).join("")}</select>
    <div id="icons" class="icons"></div><div class="acts"><button type="button" id="auto-icon">${t("iconAuto")}</button><button type="button" class="main" data-go="main">${t("backTo")}</button></div></div>
  <div data-page="plan" class="stack" hidden><label class="check"><input type="checkbox" id="i-custom" ${plan.length ? "checked" : ""}>${t("usePlan")}</label><div id="plan" class="stack"></div>${backBtn(t("planDone"))}</div>
  <div data-page="more" class="stack" hidden>
    <div class="two"><label class="only-sub">${t("trialEnd")}${dateInput("i-trial", i.trial_end)}</label><label>${t("ownRemind")}<input id="i-remind" value="${i.remind ? i.remind.join(", ") : ""}" placeholder="${t("remindHint")}"></label></div>
    <label>${t("url")}<input id="i-url" type="url" value="${esc(i.url)}" placeholder="https://"></label>
    <label class="only-sub">${t("cancelUrl")}<input id="i-curl" type="url" value="${esc(i.cancel_url)}" placeholder="https://"></label>
    <label>${t("note")}<textarea id="i-note" rows="2" maxlength="1000">${esc(i.note)}</textarea></label>
    <label class="check only-sub"><input type="checkbox" id="i-low" ${i.low_use ? "checked" : ""}>${t("low")}</label>${backBtn(t("backTo"))}</div>`;

  ask(t(old ? "edit" : "add"), body, t("save"), async () => {
    const kind = val("i-kind"), custom = kind === "instalment" && $("#i-custom").checked, fr = val("i-freq");
    readPlan();
    const changed = old && !$("#b-price").hidden;
    const form = {
      id: old?.id || "", name: val("i-name"), kind, flow: val("i-flow"), category: val("i-cat"), amount: custom && plan.length ? "1" : val("i-amount"),
      price_from: changed && val("i-pmode") === "from" ? val("i-pfrom") || null : null, every: fr === "x" ? +val("i-every") : parseInt(fr), unit: fr === "x" ? val("i-unit") : fr.slice(-1),
      start: custom && plan.length ? plan[0].due : val("i-start"), count: kind === "instalment" ? +val("i-count") : null, trial_end: val("i-trial") || null, plan: custom ? plan : [],
      autopay: $("#i-auto").checked, already_paid: $("#i-already").checked, url: val("i-url"), cancel_url: val("i-curl"), low_use: $("#i-low").checked, remind: val("i-remind") ? nums(val("i-remind")) : null, note: val("i-note"), icon,
    };
    const dates = [form.start, form.trial_end, form.price_from, ...plan.map(r => r.due)].filter(d => d != null);
    if (dates.some(d => !/^\d{4}-\d\d-\d\d$/.test(d))) throw { code: "invalid", field: "start", message: t("badDate") };
    const { id } = await api("save_item", { form });
    await done(id);
  });

  const readPlan = () => { if ($("#plan .plan")) plan = [...document.querySelectorAll("#plan .plan")].map(r => ({ due: r.children[0].value, amount: r.children[1].value })); };
  function drawPlan() {
    const on = val("i-kind") === "instalment" && $("#i-custom").checked;
    $("#plan").innerHTML = !on ? "" : `<div class="two"><label>${t("total")}<input id="p-total" inputmode="decimal"></label><label>${t("deposit")}<input id="p-dep" inputmode="decimal"></label></div><div><button type="button" class="small" id="p-make">${t("makePlan")}</button></div>
      ${plan.map(r => `<div class="plan"><input type="date" value="${esc(r.due)}" aria-label="${t("date")}" placeholder="AAAA-MM-GG"><input inputmode="decimal" value="${esc(r.amount)}" aria-label="${t("amount")}"><button type="button" class="p-del" aria-label="${t("removeRate")}">×</button></div>`).join("")}<div><button type="button" class="small" id="p-add">${t("addRate")}</button></div>`;
    if (!on) return;
    $("#p-make").onclick = async () => {
      const fr = val("i-freq");
      try {
        const v = await api("split", { total: val("p-total"), deposit: val("p-dep"), count: +val("i-count"), start: val("i-start"), every: fr === "x" ? +val("i-every") : parseInt(fr), unit: fr === "x" ? val("i-unit") : fr.slice(-1) });
        plan = v.map(r => ({ due: r.due, amount: plain(r.amount) })); $("#fErr").textContent = ""; drawPlan();
      } catch (e) { $("#fErr").textContent = errorText(e); }
    };
    $("#p-add").onclick = () => { readPlan(); plan.push({ due: plan.at(-1)?.due || S.today, amount: "" }); drawPlan(); };
    document.querySelectorAll(".p-del").forEach((b, n) => b.onclick = () => { readPlan(); plan.splice(n, 1); drawPlan(); });
  }
  /** Fino a tre servizi noti, su una riga, solo mentre si scrive: l'elenco di Android coprirebbe tastiera e campi. */
  function hints() {
    const q = val("i-name").toLowerCase(), hit = q && val("i-flow") === "out" ? [...new Set([...S.services.map(s => s[0]), ...Object.entries(ICONS).filter(([k]) => !k.startsWith("g-")).map(([, v]) => v[0])])].filter(s => s.toLowerCase() !== q && s.toLowerCase().split(" ").some((_, k, w) => w.slice(k).join(" ").startsWith(q))).sort((a, b) => b.toLowerCase().startsWith(q) - a.toLowerCase().startsWith(q)).slice(0, 3) : [];
    $("#hints").hidden = !hit.length;
    $("#hints").innerHTML = hit.map(s => `<button type="button" class="small" data-name="${esc(s)}">${esc(s)}</button>`).join("");
  }
  /** L'icona accanto al nome è quella che la voce avrà davvero. */
  function showIcon() {
    const o = { name: val("i-name"), icon, category: val("i-cat") }, b = $("#b-icon"), k = iconKey(o);
    b.style = tint(o); b.innerHTML = mark(o); b.setAttribute("aria-label", t("iconPick") + (k ? ": " + ICONS[k][0] : ""));
  }
  const label = k => S.settings.lang === "en" && ICONS[k][4] || ICONS[k][0];
  function drawIcons() {
    const q = val("q-icon"), keys = q ? search(q).slice(0, 80) : SECTIONS.find(s => s[0] === val("s-icon"))[4], now = iconKey({ name: val("i-name"), icon });
    $("#icons").innerHTML = keys.map(k => `<button type="button" data-icon="${k}" ${k === now ? 'aria-pressed="true"' : ""} style="--c:#${ICONS[k][1]};--on-c:${onColor("#" + ICONS[k][1])}"><span class="mark" aria-hidden="true">${glyph(k)}</span><small>${esc(label(k))}</small></button>`).join("") || `<p class="mute">${t("nores")}</p>`;
    $("#icons").scrollTop = 0;
  }
  function openIcons() {
    const k = iconKey({ name: val("i-name"), icon }), s = SECTIONS.find(s => s[4].includes(k)) || SECTIONS.find(s => s[3] === val("i-cat")) || SECTIONS[0];
    $("#q-icon").value = ""; $("#s-icon").value = s[0]; drawIcons();
  }
  /** Alla scelta, un nome vuoto prende quello del servizio e una voce nuova la categoria della sezione. */
  $("#icons").onclick = e => {
    const k = e.target.closest("[data-icon]")?.dataset.icon; if (!k) return;
    if (!val("i-name")) { $("#i-name").value = label(k).slice(0, 60); $("#i-name").dispatchEvent(new Event("input", { bubbles: true })); $("#hints").hidden = true; }
    if (!old && val("i-flow") === "out") $("#i-cat").value = (SECTIONS.find(s => s[0] === val("s-icon") && s[4].includes(k)) || SECTIONS.find(s => s[4].includes(k)))[3];
    icon = findIcon(val("i-name")) === k ? "" : k; showIcon(); showPage("main");
  };
  $("#auto-icon").onclick = () => { icon = ""; showIcon(); showPage("main"); };
  $("#hints").onpointerdown = e => e.preventDefault(); // la tastiera resta aperta
  $("#hints").onclick = e => { const b = e.target.closest("[data-name]"); if (b) { $("#i-name").value = b.dataset.name; $("#i-name").dispatchEvent(new Event("input", { bubbles: true })); } };
  function kinds() {
    const inn = val("i-flow") === "in", ks = inn ? ["recurring", "single"] : ["subscription", "instalment", "recurring", "single"], cur = val("i-kind") || i.kind;
    $("#i-kind").innerHTML = options(ks.map(k => [k, inn && k === "recurring" ? t("recs") : inn ? t("once") : t(k)]), ks.includes(cur) ? cur : "recurring");
    const cs = S.categories.filter(c => c.flow === val("i-flow")), cc = val("i-cat") || i.category;
    $("#i-cat").innerHTML = options(cs.map(c => [c.id, catName(c)]), cs.some(c => c.id === cc) ? cc : inn ? "salary" : "other");
  }
  function sync() {
    const k = val("i-kind"), custom = k === "instalment" && $("#i-custom").checked;
    $("#l-freq").hidden = k === "single"; $("#b-every").hidden = k === "single" || val("i-freq") !== "x"; $("#l-count").hidden = k !== "instalment"; $("#b-plan").hidden = k !== "instalment"; $("#l-amount").hidden = custom;
    document.querySelectorAll(".only-sub").forEach(e => e.hidden = k !== "subscription");
    $("#t-start").textContent = t(k === "single" ? "date" : k === "subscription" ? "startSub" : "start");
    $("#l-already").hidden = !!old || $("#i-auto").checked || val("i-start") >= S.today;
    $("#b-price").hidden = !old || custom || k === "single" || val("i-amount") === plain(price); $("#l-pfrom").hidden = val("i-pmode") !== "from";
  }
  kinds(); drawPlan(); sync(); showIcon();
  $("#fAsk").onclick = e => { const g = e.target.closest("[data-go]"); if (g) { showPage(g.dataset.go); if (g.dataset.go === "icon") openIcons(); if (g.dataset.go === "plan" && !$("#i-custom").checked) { $("#i-custom").checked = true; drawPlan(); } sync(); } };
  $("#fAsk").oninput = e => {
    const id = e.target.id;
    if (id === "i-flow") kinds();
    if (id === "i-kind" && !old) $("#i-auto").checked = ["subscription", "instalment"].includes(val("i-kind"));
    if (["i-name", "i-cat", "i-flow"].includes(id)) showIcon();
    if (id === "s-icon") $("#q-icon").value = "";
    if (id === "q-icon" || id === "s-icon") drawIcons();
    if (id === "i-name") hints();
    if (id === "i-name" && !old) {
      const s = S.services.find(s => s[0].toLowerCase() === val("i-name").toLowerCase());
      if (s) { if (!val("i-url")) $("#i-url").value = s[1]; if (val("i-flow") === "out") $("#i-cat").value = s[2]; }
    }
    if (["i-kind", "i-custom", "i-flow"].includes(id)) { readPlan(); drawPlan(); }
    sync();
  };
}

let face = ""; // facciata aperta della scheda: riepilogo, scadenze, storico, prezzi
export async function itemDialog(id, show = "") {
  face = show;
  const x = await api("item", { id }), { item: i, summary: s } = x, n = s.next, sub = i.kind === "subscription", stopped = !!i.end;
  const cat = S.categories.find(c => c.id === i.category), one = i.kind === "single", prices = !one && !i.plan.length;
  const line = o => `<li class="row pay"><span class="grow"><b>${fmt(o.due)}</b><span class="bits">${o.status === "due" && o.due !== S.today ? "" : badge(o)}<small>${o.paid_on ? t("paidOn", fmt(o.paid_on)) : o.status === "paid" ? "" : when(o.due)}${o.of > 1 ? ` ${o.n + 1}/${o.of}` : ""}</small></span></span><span class="amt">${money(o.amount)}</span>${o.paid_on ? `<button class="small" data-act="unpay" data-id="${i.id}" data-due="${o.due}" aria-label="${t("undoPay")}">${t("undo")}</button>` : o.status === "paid" ? "" : `<button class="small" data-act="payForm" data-id="${i.id}" data-due="${o.due}" data-amount="${o.amount}" aria-label="${t("recPay")}">${t("regPay")}</button>`}</li>`;
  const list = v => v.length ? `<ul>${v.map(line).join("")}</ul>` : `<p class="mute">${t("none")}</p>`;
  if (show) {
    const [title, body] = {
      ahead: () => [t("ahead"), list(x.ahead)],
      history: () => [t("history"), (s.overdue > 1 ? `<button class="small" data-act="settle" data-id="${i.id}">${t("settle")}</button>` : "") + list(x.history)],
      prices: () => [t("priceHist"), `<ul>${i.prices.map((p, k) => `<li class="row"><span class="grow">${k ? `${t("fromDay")} ${fmt(p.from)}` : t("fromStart")}</span><span class="amt">${money(p.amount)}</span>${k ? `<button class="small" data-act="delPrice" data-id="${i.id}" data-from="${p.from}" aria-label="${t("del")}">×</button>` : ""}</li>`).join("")}</ul><button class="small" data-act="priceForm" data-id="${i.id}" data-from="${n?.due || S.today}">${t("newPrice")}</button>`],
    }[show]();
    return openDialog(`<h2 id="dlgT">${esc(i.name)}: ${title.toLowerCase()}</h2><div class="body">${body}</div><div class="acts"><button data-act="open" data-id="${i.id}">${t("backTo")}</button></div>`);
  }
  const go = (k, label, c = "") => `<button data-act="face" data-id="${i.id}" data-k="${k}">${label}${c && ` <span class="mute">${c}</span>`}</button>`;
  openDialog(`<div class="band" style="${tint(i)}">${mark(i)}<div><h2 id="dlgT">${esc(i.name)}</h2><div class="big">${i.flow === "in" ? "+" : ""}${money(n?.amount ?? s.price)}</div></div></div><div class="body stack"><div><p class="bits">${kindBadge(i)}${s.overdue ? `<span class="badge overdue">${t("nLate", s.overdue)}</span>` : n ? badge(n) : ""}</p></div>
    <div><p>${freq(i)} · ${esc(catName(cat))}${i.autopay ? " · " + t("auto") : ""}</p><p>${n ? `${t(sub ? "renews" : "dueOn", fmt(n.due, { weekday: "short", day: "numeric", month: "long", year: "numeric" }))}, ${when(n.due)}` : stopped ? t("cancelledOn", fmt(i.end)) : t("done")}</p>
    ${s.progress?.of > 1 ? `<p>${t("nPaid", s.progress.paid, s.progress.of)}, ${t("toPay", money(s.progress.left))}</p><div class="bar"><i style="width:${s.progress.paid / s.progress.of * 100}%"></i></div>` : one ? "" : `<p>${t("y12")}: <b>${money(s.yearly)}</b></p>`}</div>
    ${i.trial_end && i.trial_end >= S.today ? `<p class="tip">${esc(t("trialEnds", i.name, when(i.trial_end)))}</p>` : ""}${i.note ? `<p class="tip note">${esc(i.note)}</p>` : ""}
    ${i.url || i.cancel_url ? `<div class="tools">${i.url ? `<button class="small" data-act="site" data-url="${esc(i.url)}">${t("site")}</button>` : ""}${i.cancel_url ? `<button class="small" data-act="site" data-url="${esc(i.cancel_url)}">${t("cancelSite")}</button>` : ""}</div>` : ""}
    <div class="menu">${x.ahead.length ? go("ahead", t("ahead")) : ""}${go("history", t("history"), s.overdue ? t("nLate", s.overdue) : "")}${prices ? go("prices", t("priceHist")) : ""}</div></div>
    <div class="acts even"><button class="danger" data-act="del" data-id="${i.id}">${t("del")}</button>${one ? "" : stopped ? `<button data-act="resume" data-id="${i.id}">${t("resume")}</button>` : `<button data-act="stopForm" data-id="${i.id}">${t("stop")}</button>`}<button data-act="close">${t("close")}</button><button class="main" data-act="editItem" data-id="${i.id}">${t("edit")}</button></div>`);
}
/** Dopo un'azione la scheda resta sulla facciata in cui eri. */
export const sameFace = id => itemDialog(id, face);

export function catForm(c, done) {
  ask(c ? esc(catName(c)) : t("newCat"), `<label>${t("name")}<input id="k-name" maxlength="40" value="${esc(c?.name)}" placeholder="${esc(c ? catName(c) : "")}"></label>
    ${c ? "" : `<label>${t("flow")}<select id="k-flow">${options([["out", t("expense")], ["in", t("income")]], "out")}</select></label>`}
    <label>${t("color")}<input type="color" id="k-color" value="${c?.color || "#2563eb"}"></label>${c?.flow === "in" ? "" : `<label id="k-lim">${t("limit")} (${S.settings.currency})<input id="k-budget" inputmode="decimal" value="${plain(c?.budget)}"></label>`}
    ${c && c.name && !S.builtin.has(c.id) ? `<div><button type="button" class="danger" data-act="delCat" data-id="${c.id}">${t("delCat")}</button> <span class="mute">${t("delCatHint")}</span></div>` : ""}`, t("save"),
    async () => { S.categories = await api("save_category", { category: { id: c?.id || "", name: val("k-name"), flow: c?.flow || val("k-flow"), color: val("k-color") }, budget: val("k-budget") }); await done(); });
}
export function customForm(done) {
  let v = [...S.settings.widgets.map(w => [w, true]), ...S.widgets.filter(w => !S.settings.widgets.includes(w)).map(w => [w, false])];
  const draw = () => {
    $("#wl").innerHTML = v.map(([w, on], n) => `<li class="row"><label class="check grow"><input type="checkbox" id="w-${w}" data-n="${n}" ${on ? "checked" : ""}>${t(w)}</label><button type="button" class="small" data-mv="-1" data-n="${n}" aria-label="${t("up")}: ${t(w)}" ${n ? "" : "disabled"}>↑</button><button type="button" class="small" data-mv="1" data-n="${n}" aria-label="${t("down")}: ${t(w)}" ${n < v.length - 1 ? "" : "disabled"}>↓</button></li>`).join("");
  };
  ask(t("custom"), `<ul id="wl"></ul>`, t("save"), async () => { S.settings = await api("save_settings", { settings: { ...S.settings, widgets: v.filter(w => w[1]).map(w => w[0]) } }); await done(); });
  draw();
  $("#wl").onclick = e => { const b = e.target.closest("[data-mv]"); if (!b) return; const n = +b.dataset.n, k = n + +b.dataset.mv; [v[n], v[k]] = [v[k], v[n]]; draw(); document.querySelector(`[data-mv="${b.dataset.mv}"][data-n="${k}"]:not(:disabled)`)?.focus(); };
  $("#wl").onchange = e => v[+e.target.dataset.n][1] = e.target.checked;
}
export function showFound(r) {
  view.found.push(...r.found);
  $("#found").innerHTML = foundList();
  const names = r.failed.filter(Boolean);
  $("#mailErr").textContent = names.length ? t("mailNo", names.join(", ")) : r.failed.length ? t("mailNoOne") : "";
}
export { val, dateInput };
