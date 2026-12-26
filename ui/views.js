import { t, catName } from "./i18n.js";
import { ICONS, findIcon, glyph, catGlyph } from "./icone.js";
import { S, api, esc, fmt, money, short, plain, when, freq, addDays, addMonths, lastDay, mobile, narrow, onColor } from "./lib.js";

export const view = { cal: "month", date: "", year: 0, q: "", kind: "", sort: "next", found: [], cmp: null };
const cat = id => S.categories.find(c => c.id === id);
export const color = id => cat(id)?.color || "#757575";
const sel = (v, x) => v === x ? "selected" : "";
export const options = (list, v) => list.map(([k, l]) => `<option value="${esc(k)}" ${sel(k, v)}>${esc(l)}</option>`).join("");
/** Icona di una voce: quella scelta, o quella del servizio riconosciuto dal nome. */
export const iconKey = o => ICONS[o.icon] ? o.icon : findIcon(o.name);
const paint = o => { const k = iconKey(o); return k ? "#" + ICONS[k][1] : color(o.category); };
/** Colore del marchio e colore leggibile sopra. */
export const tint = o => `--c:${paint(o)};--on-c:${onColor(paint(o))}`;
export const mark = o => { const k = iconKey(o); return `<span class="mark" aria-hidden="true">${k ? glyph(k) : catGlyph(o.category)}</span>`; };
const amt = o => `<span class="amt ${o.flow === "in" ? "in" : ""}">${o.flow === "in" ? "+" : ""}${money(o.amount)}</span>`;
const part = o => o.of > 1 ? ` · ${o.n + 1}/${o.of}` : "";

/** Lo stato ha sempre una parola e un segno, mai solo un colore. */
export const badge = o => {
  const k = o.status === "paid" ? "paid" : o.status === "overdue" ? "overdue" : o.due === S.today ? "today" : "ok";
  return `<span class="badge ${k}">${t(k === "paid" && o.flow === "in" ? "b_got" : "b_" + k)}</span>`;
};
export const kindBadge = o => `<span class="badge kind">${t(o.flow === "in" ? "income1" : o.kind)}</span>`;
/** Riga di una scadenza. Il pulsante di pagamento c'è solo dove il pagamento non è automatico. */
export function occRow(o, { date = true, act = true } = {}) {
  const info = [date && (o.status === "paid" ? fmt(o.due) : o.due === S.today ? fmt(o.due, { day: "numeric", month: "short" }) : fmt(o.due, { day: "numeric", month: "short" }) + (narrow.matches && o.status !== "overdue" ? "" : `, ${when(o.due)}`)), o.status === "paid" && o.paid_on && t("paidOn", fmt(o.paid_on)), o.autopay && o.status !== "paid" && !date && t("auto")].filter(Boolean).join(" · ") + part(o);
  return `<li class="row item" style="${tint(o)}"><button class="open" data-act="open" data-id="${o.item}">${mark(o)}<span class="grow"><b>${esc(o.name)}</b><span class="bits">${badge(o)}<small>${info}</small></span></span>${amt(o)}</button>${act && !o.autopay && o.status !== "paid" ? `<button class="small" data-act="pay" data-id="${o.item}" data-due="${o.due}">${t(o.flow === "in" ? "got" : "pay")}</button>` : ""}</li>`;
}
const sum = v => v.reduce((s, o) => s + o.amount, 0);
const list = (occ, o) => occ.length ? `<ul class="list">${occ.map(x => occRow(x, o)).join("")}</ul>` : `<p class="mute">${t("nothing")}</p>`;
const meter = (label, value, pct, c) => `<div class="meter"><div><span>${label}</span><b>${value}</b></div><div class="bar" style="--c:${c}"><i style="width:${Math.min(100, Math.max(0, pct))}%"></i></div></div>`;
const demoBar = () => S.samples && !narrow.matches ? `<p class="tip">${t("demoOn")} <button class="link" data-act="demoOff">${t("demoOff")}</button></p>` : "";

const pic = o => { const k = iconKey(o); return k ? glyph(k) : catGlyph(o.category); };
/** Una fila di icone piccole; quelle che non ci stanno diventano «+3». */
const minis = (p, max) => `<span class="minis">${(p.length > max ? p.slice(0, max - 1) : p).map(o => `<i class="mini" style="${tint(o)}">${pic(o)}</i>`).join("")}${p.length > max ? `<i class="mini more">+${p.length - max + 1}</i>` : ""}</span>`;
function monthGrid(r, dots) {
  const lead = (new Date(r.from + "T00:00:00Z").getUTCDay() + 6) % 7, by = {}, tr = {};
  for (const o of r.occurrences) (by[o.due] ??= []).push(o);
  for (const x of r.trials) (tr[x.date] ??= []).push(x);
  let h = [...Array(7)].map((_, i) => `<span>${fmt(addDays("2024-01-01", i), { weekday: "short" })}</span>`).join("") + "<span></span>".repeat(lead);
  for (let d = r.from; d <= r.to; d = addDays(d, 1)) {
    const p = by[d] || [], n = p.length + (tr[d]?.length || 0), cls = `day ${n ? "pay" : ""} ${d === S.today ? "today" : ""} ${p.some(o => o.status === "overdue") ? "overdue" : ""}`;
    const label = `${fmt(d)}${p.length ? ": " + p.map(o => `${o.name} ${money(o.amount)}${o.status === "overdue" ? " " + t("b_overdue") : ""}`).join(", ") : ""}${tr[d] ? " " + tr[d].map(x => t("trial", x.name)).join(", ") : ""}`;
    // Un servizio solo riempie il giorno; se sono di più, ognuno ha la sua icona.
    const names = dots ? "" : p.slice(0, 3).map(o => `<em style="${tint(o)}">${pic(o)}${esc(o.name)}</em>`).join("");
    h += `<button class="${cls} ${p.length > 1 ? "many" : ""}" ${p.length === 1 ? `style="${tint(p[0])}"` : ""} data-act="day" data-date="${d}" aria-label="${esc(label)}">${+d.slice(8)}${names}${p.length === 1 ? `<span class="logo1">${pic(p[0])}</span>` : p.length ? minis(p, 4) : ""}</button>`;
  }
  return `<div class="cal ${dots ? "" : "month"}">${h}</div>`;
}
/** Barre mensili; `b` è l'anno di confronto oppure le entrate. */
function chart(ms, other, cls) {
  const top = Math.max(1, ...ms.map(m => m.out), ...other);
  return `<div class="chart">${ms.map((m, i) => `<div role="img" aria-label="${fmt(m.month, { month: "long", year: "numeric" })}: ${money(m.out)}${cls === "b" ? " / " : ", "}${money(other[i])}" title="${money(m.out)} / ${money(other[i])}"><small aria-hidden="true">${m.out ? short(m.out) : ""}</small><span class="pair"><i style="height:${m.out / top * 100}%"></i><i class="${cls}" style="height:${other[i] / top * 100}%"></i></span>${fmt(m.month, { month: "narrow" })}</div>`).join("")}</div>`;
}
const key = (...k) => `<div class="key">${k.map(([c, l]) => `<span><i style="--c:${c}"></i>${l}</span>`).join("")}</div>`;
const cats = (rows, max = rows[0]?.[1] || 1) => rows.map(([id, v]) => meter(esc(catName(cat(id))), money(v), v / max * 100, color(id))).join("") || `<p class="mute">${t("none")}</p>`;
function tip(x) {
  if (x.tip === "low_use") return t("low_use", x.name, money(x.amount));
  if (x.tip === "saved") return t("savedTip", x.name, money(x.amount));
  return t("duplicates", x.names.length, catName(cat(x.category)), x.names.join(", "), money(x.amount));
}

const W = {
  async month(o) {
    const r = await api("calendar", { view: "month", date: S.today }), m = o.totals;
    return `<section class="hero"><div><h1 style="font-size:17px">${t("dueMonth")}</h1><div class="big">${money(m.out)}</div><div class="facts"><div>${t("left")}<b>${money(m.out_left)}</b></div><div>${t("inMonth")}<b>${money(m.income)}</b></div><div>${t("balance")}<b>${money(m.income - m.out)}</b></div><div>${t("prevMonth")}<b>${money(o.previous.out)}</b></div></div></div>
      <div><h2 style="margin-bottom:8px">${fmt(o.month, { month: "long", year: "numeric" })}</h2>${monthGrid(r, true)}</div></section>`;
  },
  overdue: o => o.overdue.length ? `<section data-k="overdue" data-hint="${o.overdue.length} · ${money(sum(o.overdue))}" class="alarm"><h2 class="late">${t("overdue")}</h2>${list(o.overdue)}${[...new Set(o.overdue.map(x => x.item))].filter(id => o.overdue.filter(x => x.item === id).length > 2).map(id => `<button class="small" data-act="settle" data-id="${id}">${esc(o.overdue.find(x => x.item === id).name)}: ${t("settle")}</button>`).join(" ")}</section>` : "",
  upcoming: o => `<section data-k="upcoming" data-hint="${o.upcoming.length} · ${money(sum(o.upcoming.filter(x => x.flow === "out")))}"><h2>${t("upcoming")}</h2>${o.trials.map(x => `<p class="tip">${esc(t("trialEnds", x.name, when(x.date)))}</p>`).join("")}${list(o.upcoming)}</section>`,
  budget: o => `<section data-k="budget" data-hint="${o.budgets.length ? `${money(o.budgets[0].planned)} / ${money(o.budgets[0].limit)}` : t("noBudget")}"><h2>${t("budget")}</h2>${o.budgets.map(b => meter(b.category ? esc(catName(cat(b.category))) : t("general"), `${money(b.planned)} / ${money(b.limit)}`, b.planned / b.limit * 100, b.planned > b.limit ? "var(--bad)" : "var(--good)") + `<small class="${b.planned > b.limit ? "late" : ""}">${b.planned > b.limit ? t("over", money(b.planned - b.limit)) : t("room", money(b.limit - b.planned))}</small>`).join("") || `<p class="mute">${t("noBudget")}</p><button class="link" data-act="go" data-to="settings">${t("setBudget")}</button>`}</section>`,
  forecast: o => `<section data-k="forecast" data-hint="${money(o.forecast.reduce((s, m) => s + m.out, 0))}"><h2>${t("forecast")}</h2>${key(["var(--key)", t("expense")], ["var(--good)", t("income")])}${chart(o.forecast, o.forecast.map(m => m.income), "in")}</section>`,
  categories: o => `<section data-k="categories" data-hint="${o.categories.length ? esc(`${catName(cat(o.categories[0][0]))} ${money(o.categories[0][1])}`) : t("none")}"><h2>${t("categories")}</h2>${cats(o.categories)}</section>`,
  prices: o => `<section data-k="prices" data-hint="${o.changes.length || t("none")}"><h2>${t("prices")}</h2>${o.changes.length ? `<ul>${o.changes.map(c => `<li class="row"><button class="open" data-act="open" data-id="${c.item}"><span class="grow"><b>${esc(c.name)}</b><small>${t("was", money(c.old), money(c.new), fmt(c.from))}</small></span><span class="amt ${c.new > c.old ? "late" : "in"}">${c.new > c.old ? "+" : "−"}${Math.abs((c.new - c.old) / c.old * 100).toFixed(0)}%</span></button></li>`).join("")}</ul>` : `<p class="mute">${t("noChange")}</p>`}</section>`,
  tips: o => `<section data-k="tips" data-hint="${o.tips.length || t("none")}"><h2>${t("tips")}</h2>${(o.tips.length ? o.tips.map(tip) : [t("noTips")]).map(x => `<p class="tip">${esc(x)}</p>`).join("")}</section>`,
};

const V = {
  async home() {
    if (!S.count) return `<div class="empty"><h1 class="logo"><img src="icona.png" alt="">Finora Tracker</h1><p style="margin:12px 0 4px"><b>${t("slogan")}</b></p><p>${t("empty")}</p><div class="tools"><button class="main" data-act="add">${t("add")}</button><button data-act="demo">${t("demo")}</button></div></div>`;
    const o = await api("overview"), on = S.settings.widgets, parts = {};
    for (const w of on) parts[w] = await W[w](o);
    // Il riquadro del mese è a tutta larghezza: sta sempre in cima, se è visibile.
    return `${parts.month || ""}<div class="head topbar"><div class="tools"><button class="main" data-act="add">${t("add")}</button><button data-act="custom">${t("custom")}</button></div></div>${demoBar()}<div class="grid" style="padding-top:8px">${on.filter(w => w !== "month").map(w => parts[w]).join("")}${S.samples && narrow.matches ? `<button class="tile" data-k="demo" data-act="demoOff"><b>${t("demoT")}</b><span>${t("demoOff")}</span></button>` : ""}</div>`;
  },
  async calendar() {
    view.date ||= S.today;
    const r = await api("calendar", { view: view.cal, date: view.date }), m = r.totals;
    const title = { day: () => fmt(r.from, narrow.matches ? { weekday: "short", day: "numeric", month: "short", year: "numeric" } : { weekday: "long", day: "numeric", month: "long", year: "numeric" }), week: () => `${fmt(r.from, { day: "numeric", month: "short" })} – ${fmt(r.to, { day: "numeric", month: "short", year: narrow.matches ? undefined : "numeric" })}`, month: () => fmt(r.from, { month: "long", year: "numeric" }), year: () => r.from.slice(0, 4) }[view.cal]();
    const trials = d => r.trials.filter(x => !d || x.date === d).map(x => `<p class="tip">${esc(t("trial", x.name))}</p>`).join("");
    const body = {
      day: () => trials() + list(r.occurrences, { date: false }),
      week: () => `<div class="week list">${[...Array(7)].map((_, i) => { const d = addDays(r.from, i), p = r.occurrences.filter(o => o.due === d); return `<div><h3 class="${d === S.today ? "today" : ""}">${fmt(d, { weekday: "short", day: "numeric" })}</h3>${trials(d)}${p.length ? list(p, { date: false }) : ""}</div>`; }).join("")}</div>`,
      month: () => monthGrid(r, false),
      year: () => `<div class="year">${[...Array(12)].map((_, i) => { const d = addMonths(r.from, i), p = r.occurrences.filter(o => o.due.slice(0, 7) === d.slice(0, 7)), out = p.filter(o => o.flow === "out").reduce((s, o) => s + o.amount, 0); const one = [...new Map(p.map(o => [o.item, o])).values()]; return `<button data-act="month" data-date="${d}">${fmt(d, { month: "long" })}<b>${money(out)}</b>${minis(one, innerHeight > 700 ? 8 : 4)}</button>`; }).join("")}</div>`,
    }[view.cal]();
    return `<div class="head"><h1>${title}</h1><div class="tools"><button data-act="calMove" data-n="-1" aria-label="${t("prev")}">‹</button><button data-act="calToday">${t("goToday")}</button><button data-act="calMove" data-n="1" aria-label="${t("next")}">›</button></div></div>
      <div class="seg" role="group">${["day", "week", "month", "year"].map(k => `<button data-act="calView" data-k="${k}" aria-pressed="${view.cal === k}">${t("v" + k)}</button>`).join("")}</div>
      <div class="facts line"><div>${t("expense")}<b>${money(m.out)}</b></div><div>${t("left")}<b>${money(m.out_left)}</b></div><div>${t("income")}<b>${money(m.income)}</b></div></div>${body}`;
  },
  async items() {
    view.items = await api("items");
    return `<div class="head"><h1>${t("items")}</h1><button class="main" data-act="add">${t("add")}</button></div>${demoBar()}<div class="tools filters"><input id="q" type="search" value="${esc(view.q)}" placeholder="${t("search")}" aria-label="${t("search")}">
      <select id="kind" aria-label="${t("type")}">${options([["", t("all")], ["subscription", t("subs")], ["instalment", t("instalment")], ["recurring", t("recs")], ["single", t("singles")], ["in", t("income")]], view.kind)}</select>
      <select id="sort" aria-label="${t("order")}">${options([["next", t("sortNext")], ["name", t("sortName")], ["cost", t("sortCost")]], view.sort)}</select></div><div id="rows" class="list">${itemRows()}</div>`;
  },
  async stats() {
    view.year ||= +S.today.slice(0, 4);
    const s = await api("stats", { year: view.year }), y = s.year, d = s.total.out - s.previous.out, f = +S.today.slice(0, 4);
    const m1 = S.today.slice(0, 8) + "01", c = view.cmp ??= { a_from: addMonths(m1, -1), a_to: lastDay(addMonths(m1, -1)), b_from: m1, b_to: lastDay(m1) };
    const field = (k, l) => `<label>${l}<input type="date" id="c-${k}" value="${c[k]}" placeholder="AAAA-MM-GG"></label>`;
    return `<div class="head"><h1>${t("stats")}</h1><label class="check">${t("year")} <select id="year" style="width:auto">${options([...Array(16)].map((_, i) => [f - 10 + i, f - 10 + i]), y)}</select></label></div>
      <div class="facts line"><div>${t("spent", y)}<b>${money(s.total.out)}</b><small class="${d > 0 ? "" : "in"}">${t("vs", (d > 0 ? "+" : "") + money(d), y - 1)}</small></div><div>${t("earned", y)}<b>${money(s.total.income)}</b></div><div>${t("balance")}<b>${money(s.total.income - s.total.out)}</b></div></div>
      <div class="grid"><section class="wide" data-k="byMonth" data-hint="${money(Math.round(s.total.out / 12))} ${t("perMonth")}"><h2>${t("byMonth")}</h2>${key(["var(--key)", y], ["var(--mute)", y - 1])}${chart(s.months, s.previous_months.map(m => m.out), "b")}</section>
      <section data-k="byCat" data-hint="${s.categories.length ? esc(`${catName(cat(s.categories[0][0]))} ${money(s.categories[0][1])}`) : t("none")}"><h2>${t("byCat")}</h2>${cats(s.categories)}</section><section data-k="top" data-hint="${s.top.length ? esc(`${s.top[0].name} ${money(s.top[0].yearly)}`) : t("none")}"><h2>${t("top")}</h2>${s.top.map(x => meter(esc(x.name), money(x.yearly), x.yearly / s.top[0].yearly * 100, color(x.category))).join("") || `<p class="mute">${t("none")}</p>`}</section>
      <section data-k="ahead12" data-hint="${money(s.ahead.out)}"><h2>${t("ahead12")}</h2><div class="facts"><div>${t("expense")}<b>${money(s.ahead.out)}</b></div><div>${t("avg")}<b>${money(Math.round(s.ahead.out / 12))}</b></div><div>${t("income")}<b>${money(s.ahead.income)}</b></div><div>${t("debt")}<b>${money(s.debt)}</b></div></div></section>
      <section data-k="compare" data-hint="${t("compareHint")}"><h2>${t("compare")}</h2><form id="fCmp"><div class="two">${field("a_from", `${t("periodA")}: ${t("fromDay").toLowerCase()}`)}${field("a_to", t("to"))}${field("b_from", `${t("periodB")}: ${t("fromDay").toLowerCase()}`)}${field("b_to", t("to"))}</div><p class="err" id="cmpErr" role="alert"></p><div><button>${t("compareGo")}</button></div></form><div id="cmp"></div></section></div>`;
  },
  async settings() {
    const s = S.settings, back = await api("backups");
    const when = n => `${fmt(`${n.slice(0, 4)}-${n.slice(4, 6)}-${n.slice(6, 8)}`)}, ${n.slice(9, 11)}:${n.slice(11, 13)}`;
    const pick = (id, label, list, v) => `<label>${label}<select id="s-${id}">${options(list, v)}</select></label>`, save = `<p class="err" role="alert"></p><div><button class="main">${t("save")}</button></div>`;
    return `<div class="head"><h1>${t("settings")}</h1></div><div class="cols">
      <section data-k="mail" data-hint="${t("mailHint")}"><h2>${t("mail")}</h2><div class="stack"><p>${t("mailP")}</p><form id="fMail"><label>${t("mailText")}<textarea id="mail" rows="4"></textarea></label><div class="tools"><button class="main">${t("read")}</button><button type="button" data-act="pickMail">${t("pick")}</button></div></form><p class="err" id="mailErr" role="alert"></p><div id="found">${foundList()}</div></div></section>
      <section data-k="back" data-hint="${back.length ? when(back[0]) : t("noBack")}"><h2>${t("back")}</h2><div class="stack"><p>${t("backP")}</p><div class="tools"><button class="main" data-act="export" data-what="json">${t("backJson")}</button><button data-act="exportEnc">${t("backEnc")}</button><button data-act="import">${t("restore")}</button></div>
        <h3>${t("autoBack")}</h3>${back.length ? `<ul class="tight">${back.slice(0, 4).map(b => `<li class="row"><span class="grow">${when(b)}</span><button class="small" data-act="useBackup" data-name="${esc(b)}">${t("use")}</button></li>`).join("")}</ul>` : `<p class="mute">${t("noBack")}</p>`}</div></section>
      <section data-k="exp" data-hint="CSV, PDF, ICS"><h2>${t("exp")}</h2><div class="stack"><div class="tools"><button data-act="export" data-what="csv">${t("expCsv")}</button><button data-act="export" data-what="payments_csv">${t("expPay")}</button><button data-act="export" data-what="pdf">${t("expPdf")}</button><button data-act="export" data-what="ics">${t("expIcs")}</button></div>
        <label>${t("icsKind")}<select id="icsKind">${options([["", t("all")], ["subscription", t("subs")], ["instalment", t("instalment")], ["recurring", t("recs")], ["single", t("singles")]], "")}</select></label></div></section>
      <section data-k="look" data-hint="${s.lang === "it" ? "Italiano" : "English"} · ${s.currency}"><h2>${t("look")}</h2><form class="set" id="fLook"><div class="two">${pick("lang", t("lang"), [["it", "Italiano"], ["en", "English"]], s.lang)}${pick("currency", t("currency"), S.currencies.map(c => [c, c]), s.currency)}${pick("theme", t("theme"), [["auto", t("tauto")], ["light", t("tlight")], ["dark", t("tdark")]], s.theme)}<label>${t("accent")}<input type="color" id="s-accent" value="${s.accent}"></label></div>${save}</form></section>
      <section data-k="notif" data-hint="${s.notify ? `${s.remind.join(", ")} · ${s.remind_hour}:00` : t("off")}"><h2>${t("notif")}</h2><form class="set" id="fNotif"><label class="check"><input type="checkbox" id="s-notify" ${s.notify ? "checked" : ""}>${t("notifOn")}</label><div class="two"><label>${t("remind")}<input id="s-remind" value="${s.remind.join(", ")}" inputmode="text"></label>${pick("hour", t("hour"), [...Array(24)].map((_, h) => [h, `${h}:00`]), s.remind_hour)}</div><p class="mute">${t(mobile ? "notifMob" : "notifDesk")}</p>${save}</form></section>
      <section data-k="budgets" data-hint="${s.budget ? money(s.budget) : t("noBudget")}"><h2>${t("budgets")}</h2><div class="stack"><form class="set" id="fBudget"><label>${t("budgetAll")} (${s.currency})<span class="join"><input id="s-budget" inputmode="decimal" value="${plain(s.budget)}"><button class="main">${t("save")}</button></span></label><p class="err" role="alert"></p></form></div></section>
      <section data-k="cats" data-hint="${S.categories.length}"><h2>${t("cats")}</h2><div class="stack"><ul class="cats">${S.categories.map(c => `<li><button data-act="cat" data-id="${c.id}"><i class="mark" style="--c:${c.color};--on-c:${onColor(c.color)}">${catGlyph(c.id)}</i><span>${esc(catName(c))}${c.flow === "in" ? ` <small>${t("income")}</small>` : ""}${c.budget ? `<b>${money(c.budget)}</b>` : ""}</span></button></li>`).join("")}</ul><div><button data-act="cat">${t("newCat")}</button></div></div></section>
      </div><p class="mute about">${t("about", S.version)}</p>`;
  },
};
export function itemRows() {
  const q = view.q.toLowerCase(), k = view.kind, cost = i => i.flow === "in" ? -1 : i.yearly, next = i => i.next?.due || "9999";
  const v = view.items.filter(i => i.name.toLowerCase().includes(q) && (!k || (k === "in" ? i.flow === "in" : i.kind === k && i.flow === "out")))
    .sort((a, b) => view.sort === "cost" ? cost(b) - cost(a) : view.sort === "next" && next(a) !== next(b) ? (next(a) < next(b) ? -1 : 1) : a.name.localeCompare(b.name));
  const row = i => {
    const late = i.overdue ? `<span class="badge overdue">${t("nLate", i.overdue)}</span>` : i.next?.due === S.today ? badge(i.next) : "";
    const bits = i.end && !i.active ? [t("cancelledOn", fmt(i.end))] : !i.active ? [t("done")] : narrow.matches ? [i.next && fmt(i.next.due, { day: "numeric", month: "short" }), i.count > 1 && `${i.progress.paid}/${i.progress.of}`] : [freq(i), i.next && `${fmt(i.next.due, { day: "numeric", month: "short" })}, ${when(i.next.due)}`, i.count > 1 && `${t("nPaid", i.progress.paid, i.progress.of)}, ${t("toPay", money(i.progress.left))}`];
    return `<li class="item ${i.active ? "" : "off"}" style="${tint(i)}"><button class="row" data-act="open" data-id="${i.id}">${mark(i)}<span class="grow"><b>${esc(i.name)}</b><span class="bits">${kindBadge(i)}${late}<small>${bits.filter(Boolean).join(" · ")}</small></span></span>${amt({ flow: i.flow, amount: i.next?.amount ?? i.price })}</button></li>`;
  };
  const on = v.filter(i => i.active), off = v.filter(i => !i.active);
  return `${on.length ? `<ul>${on.map(row).join("")}</ul>` : ""}${off.length ? `<h2 style="margin-top:24px">${t("ended")}</h2><ul>${off.map(row).join("")}</ul>` : ""}` || `<p class="empty">${t(S.count ? "nores" : "empty")}</p>`;
}
export const foundList = () => view.found.length ? `<h3>${t("found")}</h3><ul>${view.found.map((f, n) => {
  const r = f.renewal, sum = `${plain(f.amount)} ${esc(f.currency)}`, other = f.currency !== S.settings.currency;
  return `<li class="tip"><b>${r ? t("renewal", esc(r.name)) : esc(f.name || "?")}</b> <span class="mute">${sum} · ${fmt(f.paid_on)}${r && r.old !== f.amount && !other ? " · " + t("rise", money(r.old), money(f.amount)) : ""}</span>${other ? `<p class="late">${t("curW", esc(f.currency), S.settings.currency)}</p>` : ""}
    <div class="tools">${r && !other ? (r.due ? `<button class="small" data-act="renew" data-n="${n}">${t("regPay")}</button>` : "") + (r.old !== f.amount ? `<button class="small" data-act="renew" data-n="${n}" data-price="1">${t("regPrice")}</button>` : "") : ""}<button class="small" data-act="addFound" data-n="${n}">${t("add")}</button></div></li>`;
}).join("")}</ul>` : "";
export async function compare() {
  const c = view.cmp, r = await api("compare", c), max = Math.max(1, ...r.categories.flatMap(x => [x[1], x[2]])), d = r.b.out - r.a.out;
  return `<div class="facts" style="margin-bottom:12px"><div>${t("periodA")}<b>${money(r.a.out)}</b></div><div>${t("periodB")}<b>${money(r.b.out)}</b></div><div>${t("diff")}<b class="${d > 0 ? "" : "in"}">${d > 0 ? "+" : ""}${money(d)}</b></div></div>${r.categories.map(([id, a, b]) => `<div class="meter"><div><span>${esc(catName(cat(id)))}</span><b>${money(a)} → ${money(b)}</b></div><div class="bar" style="--c:var(--mute)"><i style="width:${a / max * 100}%"></i></div><div class="bar" style="--c:${color(id)}"><i style="width:${b / max * 100}%"></i></div></div>`).join("")}`;
}
export const render = tab => V[tab]();
