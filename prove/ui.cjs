// Prova dell'interfaccia con il nucleo Rust vero (esempio `prova`). Uso: node prove/ui.cjs [cartella screenshot]
const { chromium } = require('playwright'), { spawn } = require('child_process'), fs = require('fs'), os = require('os'), path = require('path'), assert = require('assert');
const root = path.join(__dirname, '..'), shots = process.argv[2], data = fs.mkdtempSync(path.join(os.tmpdir(), 'scad-')), files = fs.mkdtempSync(path.join(os.tmpdir(), 'scadf-'));
fs.writeFileSync(path.join(files, 'a.eml'), 'From: Musica Srl <a@b.it>\r\nDate: Wed, 02 Dec 2026 10:00:00 +0100\r\nSubject: Ricevuta\r\n\r\nTotale 5,99 €\r\n');
const srv = spawn(path.join(root, 'target/debug/examples/prova'), [data, files], { stdio: 'inherit' });
(async () => {
  for (let i = 0; i < 50 && !await fetch('http://127.0.0.1:8124/').catch(() => 0); i++) await new Promise(r => setTimeout(r, 100));
  const b = await chromium.launch(), c = await b.newContext({ viewport: { width: 1280, height: 900 }, locale: 'it-IT' }), p = await c.newPage(), errors = [];
  p.setDefaultTimeout(4000);
  p.on('pageerror', e => errors.push('' + e)); p.on('console', m => m.type() === 'error' && !/400|favicon/.test(m.text()) && errors.push(m.text()));
  const btn = (n, o = {}) => p.getByRole('button', { name: n, exact: true, ...o }).first();
  const nav = async k => { await p.click('#n-' + k); await p.waitForFunction(k => document.querySelector('#view').dataset.tab === k, k); };
  const text = s => p.locator(s).innerText();
  const shot = n => shots && p.screenshot({ path: path.join(shots, n + '.png'), fullPage: true });
  const step = async (n, f) => { try { await f(); console.log('ok  ', n); } catch (e) { console.log('NO  ', n, '\n', e.message.slice(0, 700)); process.exitCode = 1; if (shots) await p.screenshot({ path: path.join(shots, 'errore.png') }); await p.evaluate(() => document.querySelector('#dlg').open && document.querySelector('#dlg').close()); } };
  const fill = (id, v) => p.fill('#i-' + id, v);
  const save = async () => { await p.evaluate(() => document.querySelector('#view').firstElementChild.dataset.old = 1); await p.click('#dlg form > .acts .main'); await p.waitForFunction(() => !document.querySelector('#dlg').open && !document.querySelector('[data-old]')); };
  // tiny_http può lasciare in coda una connessione quando ne arrivano molte insieme: si riprova.
  const load = async f => { for (let i = 0; ; i++) try { return await f(); } catch (e) { if (i === 4) throw e; } };
  await load(() => p.goto('http://127.0.0.1:8124/', { timeout: 5000 }));

  await step('abbonamento con servizio noto, errore accanto ai campi', async () => {
    await btn('Aggiungi').click(); await fill('name', 'netflix'); await fill('amount', 'boh'); await fill('start', '2026-10-10');
    assert.equal(await p.inputValue('#i-cat'), 'video');
    await p.click('#dlg form > .acts .main'); await p.waitForFunction(() => document.querySelector('#fErr').textContent);
    assert.match(await text('#fErr'), /Importo non valido/); assert.equal(await p.evaluate(() => document.activeElement.id + document.activeElement.getAttribute('aria-invalid')), 'i-amounttrue'); await fill('amount', '12,99'); await save();
    await nav('items'); assert.match(await text('#rows'), /netflix[\s\S]*12,99/i);
  });
  await step('entrata ricorrente', async () => {
    await btn('Aggiungi').click(); await p.selectOption('#i-flow', 'in'); await fill('name', 'Lavoro'); await fill('amount', '1.500,00'); await fill('start', '2026-12-27'); await save();
    assert.match(await text('#rows'), /Lavoro[\s\S]*\+1\.?500,00/);
  });
  await step('rate personalizzate calcolate da Rust', async () => {
    await btn('Aggiungi').click(); await p.selectOption('#i-kind', 'instalment'); await fill('name', 'Divano'); await fill('start', '2026-12-31'); await fill('count', '3'); await p.click('#b-plan');
    await p.fill('#p-total', '1000'); await p.fill('#p-dep', '100'); await p.click('#p-make'); await p.waitForSelector('.plan');
    const v = await p.$$eval('.plan', r => r.map(x => [x.children[0].value, x.children[1].value]));
    assert.deepEqual(v, [['2026-12-31', '100,00'], ['2027-01-31', '450,00'], ['2027-02-28', '450,00']]);
    await p.locator('.plan input').nth(3).fill('500'); await p.click('[data-page=plan] [data-go=main]'); await save(); assert.match(await text('#rows'), /Divano[\s\S]*0 di 3[\s\S]*1\.?050,00/);
  });
  await step('bolletta in ritardo, pagamento e annullamento', async () => {
    await btn('Aggiungi').click(); await p.selectOption('#i-kind', 'recurring'); await fill('name', 'Luce'); await fill('amount', '60'); await p.selectOption('#i-freq', '2m'); await fill('start', '2026-10-20'); await p.uncheck('#i-already'); await save();
    assert.match(await text('#rows'), /2 in ritardo/); await nav('home');
    const late = p.locator('section', { hasText: 'In ritardo' }).first(); assert.equal(await late.locator('li').count(), 2); assert.equal(await late.locator('.badge.overdue').count(), 2);
    await late.getByRole('button', { name: 'Segna pagato' }).first().click(); await p.waitForFunction(() => document.querySelectorAll('.late').length && [...document.querySelectorAll('section')].find(s => s.innerText.startsWith('In ritardo')).querySelectorAll('li').length === 1);
    await p.locator('#toast button').click(); await p.waitForFunction(() => [...document.querySelectorAll('section')].find(s => s.innerText.startsWith('In ritardo')).querySelectorAll('li').length === 2);
  });
  await step('aumento di prezzo e storico', async () => {
    await nav('items'); await p.getByText('netflix', { exact: true }).click(); await btn('Modifica').click(); await fill('amount', '15,99'); assert(await p.isVisible('#b-price')); await fill('pfrom', '2027-01-10'); await save();
    await p.getByText('netflix', { exact: true }).click(); await p.getByText('Storico dei prezzi').click(); await p.waitForFunction(() => /storico dei prezzi/.test(document.querySelector('#dlgT').innerText)); assert.match(await text('#dlg'), /dall'inizio[\s\S]*12,99[\s\S]*10 gen 2027[\s\S]*15,99/);
    await p.keyboard.press('Escape'); await nav('home'); assert.match(await text('#view'), /da 12,99[\s\S]*23%/);
  });
  await step('codice nei testi mostrato come testo', async () => {
    await nav('items'); await btn('Aggiungi').click(); await fill('name', '<img src=x onerror=alert(1)>"'); await fill('amount', '1'); await save();
    assert.equal(await p.locator('#view img').count(), 0); await p.fill('#q', '<img'); await p.locator('#rows button').first().click();
    assert.equal(await p.locator('#dlg img').count(), 0); await btn('Elimina').click(); await p.waitForFunction(() => /Nessun risultato/.test(document.querySelector('#rows')?.innerText)); await p.fill('#q', '');
  });
  await step('elimina e annulla', async () => {
    await p.getByText('Divano', { exact: true }).click(); await btn('Elimina').click(); await p.waitForFunction(() => !document.querySelector('#rows').innerText.includes('Divano')); await p.locator('#toast button').click(); await p.waitForFunction(() => document.querySelector('#rows').innerText.includes('Divano'));
  });
  await step('disdetta e riattivazione', async () => {
    await p.getByText('netflix', { exact: true }).click(); await btn('Disdetto').click(); await p.click('#dlg .main'); await btn('Riattiva').waitFor(); await btn('Riattiva').click(); await btn('Disdetto').waitFor(); await p.locator('#dlg').getByRole('button', { name: 'Chiudi' }).click();
  });
  await step('ricerca, filtro, ordine', async () => {
    await p.selectOption('#kind', 'in'); assert.equal(await p.locator('#rows li').count(), 1); await p.selectOption('#kind', ''); await p.selectOption('#sort', 'cost'); assert.match(await p.locator('#rows li').first().innerText(), /Divano/); await p.selectOption('#sort', 'next');
  });
  await step('calendario: giorno, settimana, mese, anno', async () => {
    await nav('calendar'); assert.match(await text('h1'), /dicembre 2026/); await p.locator('[data-date="2026-12-31"]').click(); await p.waitForFunction(() => /31 dicembre/.test(document.querySelector('h1').innerText)); assert.match(await text('#view'), /Divano/);
    await btn('Settimana').click(); await p.waitForSelector('.week'); assert.match(await text('.week'), /Divano/); await btn('Anno').click(); await p.waitForSelector('.year'); assert.equal(await p.locator('.year button').count(), 12);
    await p.locator('.year button').nth(11).click(); await p.waitForSelector('.month'); await btn('Successivo').click(); await p.waitForFunction(() => /gennaio 2027/.test(document.querySelector('h1').innerText)); await btn('Oggi').click(); await p.waitForFunction(() => /dicembre 2026/.test(document.querySelector('h1').innerText));
  });
  await step('statistiche e confronto', async () => {
    await nav('stats'); await btn('Confronta').click(); await p.waitForFunction(() => /Periodo A[\s\S]*Differenza/.test(document.querySelector('#cmp').innerText)); await p.fill('#c-a_to', '2020-01-01'); await btn('Confronta').click(); await p.waitForFunction(() => /non può finire prima/.test(document.querySelector('#cmpErr').innerText));
  });
  await step('email: rinnovo con aumento e file', async () => {
    await nav('settings'); await p.fill('#mail', 'Hai pagato 13,99 € EUR a Netflix. 10/12/2026'); await btn('Leggi testo').click(); await btn('Registra e aggiorna il prezzo').click(); await p.waitForFunction(() => !document.querySelector('#found li'));
    await btn('Scegli file').click(); await p.waitForFunction(() => /Musica Srl/.test(document.querySelector('#found').innerText)); assert.match(await text('#mailErr'), /vuota.txt/); await p.locator('#found').getByRole('button', { name: 'Aggiungi' }).click(); assert.equal(await p.inputValue('#i-amount'), '5,99'); await save();
  });
  await step('esportazioni e ripristino protetto', async () => {
    for (const n of ['Salva copia', 'Voci (CSV)', 'Pagamenti (CSV)', 'Riepilogo (PDF)', 'Calendario (ICS)']) { await btn(n).click(); await p.waitForTimeout(120); }
    await btn('Salva copia protetta').click(); await p.fill('#p-pwd', 'password lunga'); await p.click('#dlg .main'); await p.waitForFunction(() => !document.querySelector('#dlg').open, null, { timeout: 15000 });
    const out = fs.readdirSync(files); assert.equal(out.length, 7, out.join()); const enc = out.find(f => fs.readFileSync(path.join(files, f)).subarray(0, 1).toString() !== '{' && !/csv|pdf|ics|eml/.test(f)); fs.copyFileSync(path.join(files, enc), path.join(files, 'importa'));
    await btn('Ripristina da file').click(); await p.fill('#p-pwd', 'sbagliata!'); await p.selectOption('#p-merge', ''); await p.click('#dlg .main'); await p.waitForFunction(() => /Password sbagliata/.test(document.querySelector('#fErr').innerText), null, { timeout: 15000 });
    await p.fill('#p-pwd', 'password lunga'); await p.click('#dlg .main'); await p.waitForFunction(() => /Ripristinate 5/.test(document.querySelector('#toast').innerText), null, { timeout: 15000 });
  });
  await step('categoria nuova, limite, budget, riquadri', async () => {
    await btn('Nuova categoria').click(); await p.fill('#k-name', 'Animali'); await p.fill('#k-budget', '50'); await save(); assert.match(await text('#view'), /Animali[\s\S]*50,00/);
    await p.fill('#s-budget', '100'); await p.locator('#fBudget .main').click(); await p.waitForFunction(() => /Salvato/.test(document.querySelector('#toast').innerText)); await nav('home'); assert.match(await text('#view'), /Tutte le uscite[\s\S]*100,00/);
    await btn('Personalizza').click(); await p.uncheck('#w-tips'); await btn('Sposta su: Budget del mese').click(); await save(); await p.waitForFunction(() => !/Dove puoi risparmiare/.test(document.querySelector('#view').innerText)); const h = await p.$$eval('.grid h2', x => x.map(e => e.innerText)); assert(h.indexOf('Budget del mese') < h.indexOf('Prossimi 30 giorni'), h.join());
  });
  await step('Indietro chiude la finestra, poi cambia scheda', async () => {
    await nav('items'); await p.getByText('Luce', { exact: true }).click(); await p.waitForSelector('#dlg[open]'); await p.goBack(); await p.waitForFunction(() => !document.querySelector('#dlg').open); assert(await p.locator('#n-items[aria-current]').count()); await p.goBack(); await p.waitForFunction(() => document.querySelector('#n-home').hasAttribute('aria-current'));
  });
  const sizes = async tag => { for (const w of [320, 390, 899, 900, 1280]) { await p.setViewportSize({ width: w, height: 900 }); for (const k of ['home', 'calendar', 'items', 'stats', 'settings']) { await nav(k); await p.waitForTimeout(60); const o = await p.evaluate(() => document.documentElement.scrollWidth - innerWidth); assert(o <= 0, `${tag} ${k} a ${w}: ${o}px`); if (w === 390 || w === 1280) await shot(`${tag}-${k}-${w}`); } } };
  await step('nessuno scorrimento orizzontale, tema scuro di serie', () => sizes('scuro'));
  await step('inglese, tema chiaro, colore', async () => {
    await p.selectOption('#s-lang', 'en'); await p.selectOption('#s-theme', 'light'); await p.fill('#s-accent', '#7c3aed'); await p.locator('#fLook .main').click(); await p.waitForFunction(() => document.documentElement.lang === 'en' && document.documentElement.dataset.theme === 'light'); await p.waitForFunction(() => document.querySelector('h1').innerText === 'Settings');
    assert.equal(await p.evaluate(() => getComputedStyle(document.documentElement).getPropertyValue('--on-accent')), '#fff'); await sizes('chiaro-en');
    for (const k of ['home', 'calendar', 'items', 'stats']) { await nav(k); assert(!/\b(Aggiungi|Uscite|Prossim|Categorie)\b/.test(await text('#view')), k); }
  });
  await step('contrasto WCAG AA di ogni testo, nei due temi e con colori difficili', async () => {
    const audit = () => p.evaluate(() => {
      const parse = c => { const n = c.match(/-?[\d.]+(e-?\d+)?/g).map(Number); return c.startsWith('color(') ? [n[0] * 255, n[1] * 255, n[2] * 255, n[3] ?? 1] : [n[0], n[1], n[2], n[3] ?? 1]; };
      const over = (a, b) => [0, 1, 2].map(i => a[i] * a[3] + b[i] * (1 - a[3])).concat(1);
      const lum = c => { const [r, g, b] = c.slice(0, 3).map(v => (v /= 255) <= .04045 ? v / 12.92 : ((v + .055) / 1.055) ** 2.4); return .2126 * r + .7152 * g + .0722 * b; };
      const bg = e => { const l = []; for (; e; e = e.parentElement) l.push(parse(getComputedStyle(e).backgroundColor)); return l.reverse().reduce((b, a) => over(a, b), [255, 255, 255, 1]); };
      const bad = [], w = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT); let n, seen = 0;
      while ((n = w.nextNode())) { const e = n.parentElement; if (!n.data.trim() || !e.checkVisibility({ opacityProperty: true, visibilityProperty: true }) || e.closest('.skip,:disabled,option,.off')) continue; seen++;
        const s = getComputedStyle(e), b = bg(e), [x, y] = [lum(over(parse(s.color), b)), lum(b)].sort((p, q) => q - p), k = (x + .05) / (y + .05), big = parseFloat(s.fontSize) >= 24 || (parseFloat(s.fontSize) >= 18.66 && +s.fontWeight >= 700);
        if (k < (big ? 3 : 4.5)) bad.push(`${n.data.trim().slice(0, 25)} ${k.toFixed(2)}`); }
      return { seen, bad: [...new Set(bad)] };
    });
    let seen = 0;
    for (const theme of ['dark', 'light']) for (const accent of ['#2563eb', '#ffd23f', '#0b0b12', '#ffffff']) {
      await nav('settings'); await p.selectOption('#s-theme', theme); await p.fill('#s-accent', accent); await p.locator('#fLook .main').click(); await p.waitForFunction(([t, a]) => document.documentElement.dataset.theme === t && document.documentElement.style.getPropertyValue('--accent') === a, [theme, accent]);
      for (const k of ['home', 'calendar', 'items', 'stats', 'settings']) { await nav(k); const r = await audit(); seen += r.seen; assert.deepEqual(r.bad, [], `${theme} ${accent} ${k}: ${r.bad.join(' | ')}`); }
      await nav('items'); await p.locator('#rows').getByText('Luce', { exact: true }).click(); await p.waitForSelector('#dlg[open]'); await p.waitForTimeout(200); { const q = (await audit()).bad; assert.deepEqual(q, [], `${theme} ${accent} scheda: ${q.join(' | ')}`); }; await p.keyboard.press('Escape'); await p.waitForFunction(() => !document.querySelector('#dlg').open);
    }
    console.log('     testi controllati:', seen); assert(seen > 1500);
    await nav('settings'); await p.selectOption('#s-theme', 'dark'); await p.fill('#s-accent', '#2563eb'); await p.locator('#fLook .main').click(); await p.waitForFunction(() => document.documentElement.dataset.theme === 'dark' && document.documentElement.style.getPropertyValue('--accent') === '#2563eb');
  });
  await step('ogni controllo ha un nome', async () => {
    for (const k of ['home', 'calendar', 'items', 'stats', 'settings']) { await nav(k); const bad = await p.$$eval('button,input,select,textarea', e => e.filter(x => x.offsetParent && !x.innerText?.trim() && !x.getAttribute('aria-label') && !x.labels?.length).map(x => x.outerHTML.slice(0, 90))); assert.deepEqual(bad, []); }
  });
  await step('i dati restano dopo il riavvio della pagina', async () => { await load(() => p.reload({ timeout: 5000 })); await p.waitForSelector('.hero'); assert.equal(await p.locator('html').getAttribute('lang'), 'en'); });
  if (shots) { await p.setViewportSize({ width: 390, height: 844 }); await nav('items'); await btn('Add').click(); await p.waitForTimeout(300); await p.screenshot({ path: path.join(shots, 'modulo.png') }); await p.keyboard.press('Escape'); await p.getByText('netflix', { exact: true }).click(); await p.waitForSelector('#dlg[open]'); await p.waitForTimeout(300); await p.screenshot({ path: path.join(shots, 'scheda.png') }); }
  console.log('errori in pagina:', errors); if (errors.length) process.exitCode = 1;
  await b.close(); srv.kill();
})().catch(e => { console.error(e); srv.kill(); process.exit(1); });
