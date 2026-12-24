// Prova dell'app vera su Linux: finestra Tauri, database su disco, avvisi, salvataggio con la finestra di sistema.
// Uso: dbus-run-session -- xvfb-run -a node prove/app.cjs ESEGUIBILE TAURI_DRIVER
const { spawn, execFileSync } = require('child_process'), fs = require('fs'), os = require('os'), path = require('path'), assert = require('assert');
const [bin, driver] = process.argv.slice(2), home = fs.mkdtempSync(path.join(os.tmpdir(), 's-')), U = 'http://127.0.0.1:4444';
const env = { ...process.env, HOME: home, XDG_DATA_HOME: home + '/data', WEBKIT_DISABLE_DMABUF_RENDERER: '1', LANG: 'it_IT.UTF-8' };
const wait = ms => new Promise(r => setTimeout(r, ms));
const mon = spawn('dbus-monitor', ["interface='org.freedesktop.Notifications'"], { env }); let bus = ''; mon.stdout.on('data', d => bus += d);
const drv = spawn(driver, [], { env, stdio: 'ignore' });
let sid;
const w = async (m, p, body) => { const r = await fetch(U + p, { method: m, body: body && JSON.stringify(body) }), v = (await r.json()).value; if (v?.error) throw Error(v.error + ': ' + v.message); return v; };
const js = (script, ...args) => w('POST', `/session/${sid}/execute/sync`, { script, args });
const inv = async (cmd, args = {}) => { const v = await w('POST', `/session/${sid}/execute/async`, { script: 'const [c,a,d]=arguments;window.__TAURI__.core.invoke(c,a).then(v=>d({v}),e=>d({e:JSON.stringify(e)}))', args: [cmd, args] }); if (v.e) throw Error(v.e); return v.v; };
const until = async (s, ms = 8000) => { const t = Date.now(); while (!await js('return !!(' + s + ')')) { if (Date.now() - t > ms) throw Error('mai vero: ' + s); await wait(100); } };
const open = async () => { sid = (await w('POST', '/session', { capabilities: { alwaysMatch: { 'tauri:options': { application: bin } } } })).sessionId; await until('document.querySelector("#view")?.dataset.tab'); };
const close = () => w('DELETE', '/session/' + sid);
const xdo = (...a) => execFileSync('xdotool', a, { env });
(async () => {
  await wait(1500); await open();
  assert.match(await js('return document.querySelector("#view").innerText'), /Aggiungi un abbonamento/); console.log('ok   avvio e pagina iniziale');
  await js(`document.querySelector('[data-act=add]').click()`); await until('document.querySelector("#dlg").open');
  const day = n => new Date(Date.now() + n * 864e5).toISOString().slice(0, 10);
  await js(`const s=(i,v)=>{const e=document.querySelector('#i-'+i);e.value=v;e.dispatchEvent(new Event('input',{bubbles:true}))};s('name','Prova vera');s('amount','9,99');s('start',arguments[0]);document.querySelector('#dlg form > .acts .main').click()`, day(0));
  await until('/Prova vera/.test(document.querySelector("#view").innerText)'); console.log('ok   voce salvata dal modulo');
  await assert.rejects(inv('save_item', { form: { name: 'X', kind: 'subscription', flow: 'out', category: 'video', amount: 'abc', every: 1, unit: 'm', start: day(0), autopay: true } }), /Importo non valido/); await assert.rejects(inv('item', { id: 'manca' }), /Voce non trovata/); console.log('ok   errori strutturati dal comando Tauri');
  await inv('save_settings', { settings: { ...(await inv('bootstrap')).settings, remind_hour: 0 }, budget: '' });
  await assert.rejects(inv('open_site', { url: 'file:///etc/passwd' }), /"field":"url".*http/); await assert.rejects(inv('inventato'), /not found/);
  assert.equal(await w('POST', `/session/${sid}/execute/async`, { script: 'const d=arguments[0];fetch("https://example.com").then(()=>d("rete"),()=>d("bloccato"))', args: [] }), 'bloccato'); console.log('ok   indirizzi strani, comandi ignoti e rete rifiutati');
  const out = path.join(home, 'copia.json');
  await js(`document.querySelector('#n-settings').click()`); await until('document.querySelector("#view").dataset.tab==="settings"'); const before = xdo('search', '--onlyvisible', '--name', '.').toString().trim().split('\n').length; await js(`document.querySelector('[data-what=json]').click()`);
  for (let i = 0; i < 60 && xdo('search', '--onlyvisible', '--name', '.').toString().trim().split('\n').length <= before; i++) await wait(150);
  await wait(1500); xdo('key', 'ctrl+a'); xdo('type', '--delay', '120', out); await wait(300); xdo('key', 'Return');
  for (let i = 0; i < 40 && !fs.existsSync(out); i++) await wait(100);
  assert.equal(JSON.parse(fs.readFileSync(out)).items[0].name, 'Prova vera'); console.log('ok   copia salvata con la finestra di sistema');
  const png = await w('GET', `/session/${sid}/screenshot`); if (process.argv[4]) fs.writeFileSync(process.argv[4], Buffer.from(png, 'base64'));
  await close(); await wait(500); await open(); await until('/Prova vera/.test(document.querySelector("#view").innerText)'); console.log('ok   dati presenti dopo la riapertura');
  await wait(6000); const n = bus.match(/Prova vera[\s\S]{0,200}/); assert(n && /9,99 € da pagare oggi/.test(n[0]), 'nessun avviso sul bus:\n' + bus.slice(-600)); console.log('ok   avviso inviato al sistema:', n[0].match(/9,99[^"]*/)[0]);
  await close(); await wait(300);
  const db = fs.readdirSync(home + '/data/it.clessio.finora'); assert(db.includes('finora.db')); assert.equal(fs.statSync(home + '/data/it.clessio.finora/finora.db').mode & 0o777, 0o600); console.log('ok   database privato:', db.join(' '));
})().then(() => 0, e => { console.log('NO  ', e.message); return 1; }).then(c => { mon.kill(); drv.kill(); process.exit(c); });
