// Sul telefono tutto deve stare in una schermata: pagine, finestre, pulsanti, menu. Uso: node prove/telefono.cjs [cartella screenshot]
// Ogni misura gira in un processo suo, in parallelo.
const { chromium } = require('playwright'), { spawn } = require('child_process'), fs = require('fs'), os = require('os'), path = require('path'), assert = require('assert');
const SIZES = [['it', 360, 640], ['it', 360, 738], ['it', 412, 915], ['en', 360, 640]], k = process.env.MISURA;
if (k === undefined) { let left = SIZES.length, bad = 0; SIZES.forEach((_, i) => spawn(process.execPath, process.argv.slice(1), { stdio: 'inherit', env: { ...process.env, MISURA: i, PORTA: 8130 + i } }).on('exit', c => { bad ||= c; if (!--left) process.exit(bad); })); return; }
const [lang, w, h] = SIZES[k];
const root = path.join(__dirname, '..'), shots = process.argv[2], data = fs.mkdtempSync(path.join(os.tmpdir(), 'fin-'));
const srv = spawn(path.join(root, 'target/debug/examples/prova'), [data], { stdio: 'ignore' }), url = `http://127.0.0.1:${process.env.PORTA}/`;
const call = (c, a = {}) => fetch(url + 'api/' + c, { method: 'POST', body: JSON.stringify(a) }).then(r => r.json());
(async () => {
  for (let i = 0; i < 50 && !await fetch(url).catch(() => 0); i++) await new Promise(r => setTimeout(r, 100));
  const b = await chromium.launch(), bad = [], errors = []; let n = 0;
  const p = await b.newPage({ viewport: { width: 360, height: 640 }, reducedMotion: 'reduce', locale: 'it-IT', hasTouch: true }); p.setDefaultTimeout(4000);
  p.on('pageerror', e => errors.push('' + e));
  /** Niente da scorrere (tranne gli elenchi), niente fuori schermo, niente menu troncati. */
  const fits = async (name, lists = false) => {
    n++; await p.waitForTimeout(shots ? 190 : 40);
    const r = await p.evaluate(lists => {
      const out = [], d = document.querySelector('#dlg'), box = d.open ? d : document.querySelector('#view');
      const areas = d.open ? [...d.querySelectorAll('.body')] : [box];
      for (const a of areas) if (!lists && a.scrollHeight - a.clientHeight > 1) out.push(`scorre di ${a.scrollHeight - a.clientHeight}px`);
      if (!d.open && box.scrollHeight - box.clientHeight > 1 && lists) out.push(`pagina scorre di ${box.scrollHeight - box.clientHeight}px`);
      const h = box.querySelector('.head'); if (!d.open && h && h.getBoundingClientRect().height > 72) out.push('testata a capo');
      if (box.scrollWidth - box.clientWidth > 1) out.push('scorre di lato');
      const c = document.createElement('canvas').getContext('2d');
      for (const e of box.querySelectorAll('button,input,select,textarea')) {
        if (!e.checkVisibility() || (lists && e.closest('.body,.list'))) continue;
        const q = e.getBoundingClientRect(); if (q.bottom > innerHeight + 1 || q.right > innerWidth + 1 || q.top < -1) out.push('fuori: ' + (e.id || e.textContent.trim().slice(0, 20)));
        if (e.tagName === 'BUTTON' && q.height < 34) out.push(`schiacciato: ${e.textContent.trim().slice(0, 20)}`);
        if (e.type === 'date') { const s = getComputedStyle(e); c.font = s.font; if (c.measureText('24/12/2026').width + 24 > e.clientWidth - parseFloat(s.paddingLeft) - parseFloat(s.paddingRight)) out.push('data tagliata: ' + (e.id || 'rata')); }
        if (e.tagName === 'SELECT') { const s = getComputedStyle(e); c.font = s.font; for (const o of e.options) { const w = c.measureText(o.text).width, room = e.clientWidth - parseFloat(s.paddingLeft) - parseFloat(s.paddingRight); if (w > room + 1) out.push(`troncato: ${o.text} (${Math.round(w - room)}px)`); } }
        if (e.tagName === 'BUTTON' && e.scrollWidth - e.clientWidth > 1 && !e.matches('.tile,.day,#b-icon')) out.push('testo tagliato: ' + e.textContent.trim().slice(0, 20));
      }
      return [...new Set(out)];
    }, lists);
    if (r.length) bad.push(`${size} ${name}: ${r.join('; ')}`);
    if (shots && size === '360x738') await p.screenshot({ path: path.join(shots, 't-' + name.replace(/\W+/g, '-') + '.png') });
  };
  let size; const act = s => p.locator(s).first().click(), nav = async k => { await p.click('#n-' + k); await p.waitForFunction(k => document.querySelector('#view').dataset.tab === k, k); };
  const close = async () => { for (let i = 0; i < 4 && await p.evaluate(() => document.querySelector('#dlg').open); i++) { await p.keyboard.press('Escape'); await p.waitForTimeout(60); } };
  const step = async (name, f) => { try { await f(); } catch (e) { bad.push(`${size} ${name}: ${e.message.split('\n').slice(0, 3).join(' ') + (e.stack.match(/telefono.cjs:\d+:\d+/) || '')}`); await close(); } };
  // tiny_http può lasciare in coda una connessione quando ne arrivano molte insieme: si riprova.
  const load = async f => { for (let i = 0; ; i++) try { return await f(); } catch (e) { if (i === 4) throw e; } };
  await load(() => p.goto(url, { timeout: 5000 })); size = `${w}x${h}`; await p.setViewportSize({ width: w, height: h }); await p.waitForSelector('.empty'); await fits('vuota');
  await call('samples'); const base = { flow: 'out', category: 'bills', every: 2, unit: 'm', autopay: false };
  await call('save_item', { form: { ...base, name: 'Luce e gas della casa al mare', kind: 'recurring', amount: '1260,50', start: '2026-06-20', url: 'https://a.it', cancel_url: 'https://b.it', note: 'Codice cliente 123456\nchiamare a gennaio' } });
  await call('save_category', { category: { name: 'Animali domestici', flow: 'out', color: '#2563eb' }, budget: '1500' }); await call('save_settings', { settings: (await call('bootstrap')).settings, budget: '1000' });
  const ids = Object.fromEntries((await call('items')).map(i => [i.name, i.id]));
  await call('set_price', { id: ids['Ondaradio'], from: '2027-02-01', amount: '12' });
  {
    await call('save_settings', { settings: { ...(await call('bootstrap')).settings, lang } }); await load(() => p.reload({ timeout: 5000 })); await p.waitForSelector('.hero');
    {
      await step('pagine', async () => {
        await nav('home'); await fits('panoramica'); await nav('items'); await fits('voci', true); await nav('stats'); await fits('statistiche'); await nav('settings'); await fits('opzioni'); await nav('calendar');
        for (const k of ['month', 'year', 'day', 'week']) { await act(`[data-k=${k}]`); await p.waitForFunction(k => document.querySelector(`[data-k=${k}]`).getAttribute('aria-pressed') === 'true', k); await fits('calendario ' + k, k === 'week' || k === 'day'); }
        await act('[data-k=month]');
      });
      for (const [tab, keys] of [['home', ['overdue', 'upcoming', 'budget', 'forecast', 'categories', 'prices', 'tips']], ['stats', ['byMonth', 'byCat', 'top', 'ahead12', 'compare']], ['settings', ['mail', 'back', 'exp', 'look', 'notif', 'budgets', 'cats']]])
        for (const k of keys) await step('riquadro ' + k, async () => { await nav(tab); await act(`[data-act=pane][data-k=${k}]`); await fits('riquadro ' + k, ['overdue', 'upcoming', 'byCat', 'categories', 'tips'].includes(k)); await close(); });
      await step('personalizza', async () => { await nav('home'); await act('[data-act=custom]'); await fits('personalizza'); await close(); });
      await step('modulo', async () => {
        await nav('home');
        for (const [kind, flow] of [['subscription', 'out'], ['instalment', 'out'], ['recurring', 'out'], ['single', 'out'], ['recurring', 'in']]) { await act('[data-act=add]'); await p.selectOption('#i-flow', flow); await p.selectOption('#i-kind', kind); await fits(`modulo ${flow} ${kind}`); assert(await p.isVisible('#dlg form > .acts .main')); if (kind !== 'single') { await p.selectOption('#i-freq', 'x'); await p.uncheck('#i-auto'); await p.fill('#i-start', '2026-01-10'); await fits(`modulo ${flow} ${kind} completo`, w === 360 && h === 640); } await act('[data-go=more]'); await fits(`modulo ${flow} ${kind} altre opzioni`); await close(); }
        await act('[data-act=add]'); await p.selectOption('#i-kind', 'instalment'); await act('[data-go=plan]'); await p.fill('#p-total', '900'); await p.click('#p-make'); await p.waitForSelector('.plan'); await fits('modulo rate personalizzate'); await act('[data-page=plan] [data-go=main]'); await fits('modulo rate tornate'); await close();
      });
      for (const [name, id] of Object.entries(ids).filter(([k]) => /Luce|Ondaradio|Lavatrice|Dentista|Palestra/.test(k))) await step('scheda ' + name, async () => {
        await nav('items'); await act(`#rows [data-id="${id}"]`); await fits('scheda ' + name); const f = p.locator('#dlg [data-act=face]');
        for (let i = 0, c = await f.count(); i < c; i++) { await f.nth(i).click(); await fits(`scheda ${name} ${i}`, true); assert(await p.isVisible('#dlg .acts button')); await p.locator('#dlg .acts button').click(); await p.waitForSelector('#dlg .menu'); }
        await act('[data-act=editItem]'); await p.waitForSelector('#i-name'); await fits('modifica ' + name); if (await p.isVisible('#i-amount')) { await p.fill('#i-amount', '77'); await fits('modifica prezzo ' + name); } await close();
      });
    }
  }
  // Flussi: la finestra torna al riquadro da cui sei partito, e il tasto Indietro fa lo stesso.
  await call('save_settings', { settings: { ...(await call('bootstrap')).settings, lang: 'it' } }); await load(() => p.reload({ timeout: 5000 })); await p.waitForSelector('.hero');
  await step('flussi', async () => {
    await act('[data-k=overdue]'); const rows = () => p.locator('#dlg .pane li').count(), before = await rows(); await act('#dlg [data-act=pay]'); await p.waitForFunction(k => document.querySelectorAll('#dlg .pane li').length === k - 1, before);
    await act('#dlg .pane .open'); await p.waitForSelector('#dlg .menu'); await p.goBack(); await p.waitForSelector('#dlg .pane'); await p.goBack(); await p.waitForFunction(() => !document.querySelector('#dlg').open); assert.equal(await p.evaluate(() => document.querySelector('#view').dataset.tab), 'home');
    await nav('settings'); await act('[data-k=cats]'); await act('#dlg [data-act=cat]'); await p.waitForSelector('#k-name'); await p.fill('#k-budget', '33'); await p.click('#dlg form > .acts .main'); await p.waitForFunction(() => /33,00/.test(document.querySelector('#dlg .pane')?.innerText));
    await close(); await act('[data-k=budgets]'); await p.fill('#s-budget', 'boh'); await p.locator('#dlg #fBudget .main').click(); await p.waitForFunction(() => /Importo non valido/.test(document.querySelector('#fBudget .err').textContent)); await close();
    await act('[data-k=mail]'); await p.fill('#mail', 'Hai pagato 10,99 € a Ondaradio il 29/11/2026'); await p.locator('#fMail .main').click(); await act('#dlg [data-act=renew]'); await p.waitForFunction(() => !document.querySelector('#found li')); await close();
    await nav('home'); await act('[data-act=add]'); await p.click('#dlg form > .acts .main'); await p.waitForFunction(() => /Scrivi un nome/.test(document.querySelector('#fErr').textContent)); await act('[data-go=more]'); await p.fill('#i-url', 'ftp://x'); await act('[data-page=more] [data-go=main]'); await p.fill('#i-name', 'Prova'); await p.fill('#i-amount', '5'); await p.click('#dlg form > .acts .main'); await p.waitForFunction(() => document.activeElement.id === 'i-url'); await close();
  });
  await step('suggerimenti del nome', async () => {
    await nav('home'); await act('[data-act=add]'); assert.equal(await p.locator('datalist,[list]').count(), 0); assert(await p.isHidden('#hints'));
    await p.fill('#i-name', 'a'); assert.equal(await p.locator('#hints button').count(), 3); await fits('suggerimenti', h === 640); const q = await p.locator('#hints').boundingBox(); assert(q.height < 45, 'più di una riga');
    await p.fill('#i-name', 'spo'); await p.locator('#hints button').first().click(); assert.equal(await p.inputValue('#i-name'), 'Spotify'); assert.equal(await p.inputValue('#i-cat'), 'music'); assert(await p.isHidden('#hints')); await p.fill('#i-name', 'zzz'); assert(await p.isHidden('#hints')); await close();
  });
  await step('icone nel calendario', async () => {
    const base = { kind: 'subscription', flow: 'out', category: 'video', amount: '5', every: 1, unit: 'm', autopay: true, start: '2026-12-17' }, ids = [];
    for (const name of ['Netflix', 'Spotify', 'Disney+', 'TIM', 'DAZN']) ids.push((await call('save_item', { form: { ...base, name } })).id);
    await nav('home'); await nav('calendar'); await act('[data-k=month]'); const cell = p.locator('.day[data-date="2026-12-17"]'); await cell.locator('.mini').first().waitFor(); assert.equal(await cell.locator('.mini').count(), 4); assert.match(await cell.locator('.more').innerText(), /\+2/); await fits('calendario con icone');
    const inside = await cell.evaluate(c => { const q = c.getBoundingClientRect(); return [...c.querySelectorAll('.mini')].every(m => { const r = m.getBoundingClientRect(); return r.left >= q.left && r.right <= q.right && r.bottom <= q.bottom + 1; }); }); assert(inside, 'icone fuori dal giorno');
    for (const id of ids.slice(1)) await call('delete_item', { id }); await nav('home'); await nav('calendar'); await cell.locator('.logo1 svg').waitFor(); await act('[data-k=year]'); await p.waitForSelector('.year .mini'); await fits('anno con icone'); await act('[data-k=month]'); await call('delete_item', { id: ids[0] }); await nav('home');
  });
  await step('icone dei servizi', async () => {
    await nav('home'); await act('[data-act=add]'); await p.fill('#i-name', 'Netflix Premium'); assert.match(await p.getAttribute('#b-icon', 'aria-label'), /Netflix/);
    await act('#b-icon'); await fits('icone', true); assert.equal(await p.inputValue('#s-icon'), 'video'); assert(await p.locator('#icons button').count() > 80); assert.equal(await p.locator('#icons [aria-pressed]').count(), 1);
    await p.fill('#q-icon', 'spotify'); await fits('icone cercate', true); await p.locator('#icons button').first().click(); assert.equal(await p.inputValue('#i-name'), 'Netflix Premium'); assert.match(await p.getAttribute('#b-icon', 'aria-label'), /Spotify/);
    await p.fill('#i-amount', '5'); await p.click('#dlg form > .acts .main'); await p.waitForFunction(() => !document.querySelector('#dlg').open); assert.equal((await call('items')).find(i => i.name === 'Netflix Premium').icon, 's-spotify');
    await act('[data-act=add]'); await act('#b-icon'); await p.selectOption('#s-icon', 'home'); await p.locator('[data-icon=m-enel]').click(); assert.deepEqual([await p.inputValue('#i-name'), await p.inputValue('#i-cat')], ['Enel', 'bills']); await close();
    const got = await p.evaluate(async () => { const m = await import('/icone.js'); const n = Object.keys(m.ICONS); return { n: n.length, doppi: m.SECTIONS.filter(s => new Set(s[4]).size !== s[4].length).length, orfane: m.SECTIONS.flatMap(s => s[4]).filter(k => !m.ICONS[k]).length, trova: ['Spotify Family', 'Disney+', 'Disney Plus', 'Affitto casa', 'Luce e gas', 'Il dentista', 'Amazon Prime', 'TIM fibra', 'xyzzy', 'Ondaradio'].map(m.findIcon) }; });
    assert(got.n > 1000 && !got.doppi && !got.orfane, JSON.stringify(got)); assert.deepEqual(got.trova, ['s-spotify', 't-disney', 't-disney', 'g-key', 'g-bulb', 'g-dental', 'm-amazonprime', 'm-tim', '', '']);
  });
  await step('tastiera aperta', async () => { await p.setViewportSize({ width: 360, height: 420 }); await act('[data-act=add]'); await p.waitForTimeout(150); const q = await p.locator('#dlg form > .acts .main').boundingBox(); assert(q.y + q.height <= 420, 'Salva coperto'); await close(); });
  console.log(`${lang} ${size}, controlli: ${n}, problemi: ${bad.length}`); for (const x of bad) console.log(' ', x); console.log('errori in pagina:', errors);
  await b.close(); srv.kill(); process.exit(bad.length || errors.length ? 1 : 0);
})().catch(e => { console.error(e); srv.kill(); process.exit(1); });
