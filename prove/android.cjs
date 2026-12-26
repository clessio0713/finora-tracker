// L'app vera su Android: schermate, dati, permesso, notifica in arrivo, file. Uso: node prove/android.cjs APK CARTELLA (emulatore con root acceso)
const { execFileSync } = require('child_process'), fs = require('fs'), path = require('path'), assert = require('assert');
const [apk, dir] = process.argv.slice(2), P = 'it.clessio.finora', wait = ms => new Promise(r => setTimeout(r, ms));
const adb = (...a) => execFileSync('adb', a, { maxBuffer: 1 << 28 }), sh = c => adb('shell', c).toString().trim();
const shot = n => fs.writeFileSync(path.join(dir, n + '.png'), adb('exec-out', 'screencap', '-p'));
const until = async (f, what, ms = 20000) => { const t = Date.now(); for (;;) { try { const v = await f(); if (v) return v; } catch {} if (Date.now() - t > ms) throw Error('mai vero: ' + what); await wait(300); } };
let ws, id = 0; const pending = new Map();
const connect = () => until(async () => {
  const pid = sh('pidof ' + P).split(' ')[0]; adb('forward', 'tcp:9333', `localabstract:webview_devtools_remote_${pid}`);
  const page = (await (await fetch('http://127.0.0.1:9333/json')).json()).find(x => x.type === 'page'); ws = new WebSocket(page.webSocketDebuggerUrl);
  await new Promise((ok, no) => { ws.onopen = ok; ws.onerror = no; }); ws.onmessage = m => { const d = JSON.parse(m.data); pending.get(d.id)?.(d.result); };
  return js('!!document.querySelector("#view")?.dataset.tab');
}, 'pagina pronta', 60000);
const js = e => new Promise((ok, no) => { const n = ++id; pending.set(n, r => r.exceptionDetails ? no(Error(r.exceptionDetails.exception?.description || 'js')) : ok(r.result.value)); ws.send(JSON.stringify({ id: n, method: 'Runtime.evaluate', params: { expression: e, awaitPromise: true, returnByValue: true } })); });
const inv = (c, a = {}) => js(`window.__TAURI__.core.invoke(${JSON.stringify(c)},${JSON.stringify(a)})`);
const click = s => js(`document.querySelector(${JSON.stringify(s)}).click()`);
/** Tocca un pulsante di sistema, cercandolo per testo o identificativo. */
const tap = (re, what) => until(() => { sh('uiautomator dump /sdcard/u.xml'); const n = sh('cat /sdcard/u.xml').match(/<node[^>]*>/g).find(x => re.test(x)), b = n?.match(/bounds="\[(\d+),(\d+)\]\[(\d+),(\d+)\]"/); if (!b) return false; sh(`input tap ${(+b[1] + +b[3]) / 2} ${(+b[2] + +b[4]) / 2}`); return true; }, 'pulsante di sistema ' + what, 40000);
let failed = 0; const step = async (n, f) => { try { await f(); console.log('ok  ', n); } catch (e) { failed = 1; console.log('NO  ', n, '\n    ', e.message); try { shot('errore-' + failed + '-' + n.replace(/\W+/g, '-')); } catch {} } };
const fits = () => js('(()=>{const v=document.querySelector("#view"),d=document.querySelector("#dlg"),b=d.open?d.querySelector(".body"):v;return b.scrollHeight-b.clientHeight})()');
(async () => {
  adb('root'); await wait(3000); adb('wait-for-device'); sh('wm size 720x1600; wm density 320; settings put global auto_time 0; settings put global hide_error_dialogs 1');
  adb('install', '-r', apk); sh('logcat -c'); sh(`am start -W -n ${P}/.MainActivity`);
  await step('si avvia e mostra la pagina', async () => { await connect(); assert.match(await js('document.querySelector("#view").innerText'), /Finora/); console.log('     ', await js('navigator.userAgent.match(/Chrome\\/\\d+/)[0]+" "+innerWidth+"x"+innerHeight')); await wait(800); shot('01-vuota'); });
  await step('modulo in una schermata', async () => { await click('[data-act=add]'); await wait(700); shot('02-modulo'); assert(await fits() <= 1, 'il modulo scorre'); });
  const day = n => new Date(Date.parse(sh('date +%Y-%m-%d') + 'T00:00:00Z') + n * 864e5).toISOString().slice(0, 10), due = day(1);
  await step('salva una voce e chiede il permesso per le notifiche', async () => {
    await js(`(()=>{const s=(i,v)=>{const e=document.querySelector('#i-'+i);e.value=v;e.dispatchEvent(new Event('input',{bubbles:true}))};s('name','Prova Android');s('amount','9,99');s('start','${due}');document.querySelector('#dlg form > .acts .main').click()})()`);
    await until(async () => (await inv('items')).length === 1, 'voce salvata'); await until(() => /GrantPermissionsActivity/.test(sh('dumpsys activity activities')), 'richiesta di permesso'); await wait(700); shot('03-permesso');
    await tap(/permission_allow_button"/, 'Consenti'); await until(() => /POST_NOTIFICATIONS: granted=true/.test(sh('dumpsys package ' + P)), 'permesso concesso');
  });
  await step('le pagine stanno in una schermata', async () => { await inv('samples'); await js('location.reload()'); await wait(2500); await connect(); for (const k of ['home', 'calendar', 'items', 'stats', 'settings']) { await click('#n-' + k); await until(() => js(`document.querySelector('#view').dataset.tab==='${k}'`), k); await wait(500); shot('1-' + k); assert(await fits() <= 1, k + ' scorre'); } });
  await step('salva una copia con la finestra di Android', async () => { js(`window.__TAURI__.core.invoke('export_file',{what:'json'}).then(r=>window.esito=r.saved,e=>window.esito=e.message)`); await wait(2500); shot('20-salva'); await tap(/resource-id="android:id\/button1"|text="(SAVE|Save|SALVA|Salva)"/, 'Salva'); await until(() => js('window.esito===true'), 'file salvato'); const f = sh('find /sdcard/ -name "finora-*.json" | head -1'); assert(JSON.parse(sh(`cat "${f}"`)).items.some(i => i.name === 'Prova Android'), 'contenuto'); });
  await step('la rilegge scegliendola dai file', async () => { js(`window.__TAURI__.core.invoke('pick_import').then(r=>window.letto=r?.count,e=>window.letto=e.message)`); await wait(2500); shot('21-scegli'); await tap(/text="finora-[^"]*\.json"/, 'il file'); await until(() => js('window.letto===11'), 'copia letta: 11 voci'); });
  await step('dati presenti dopo la chiusura', async () => { sh('am force-stop ' + P); sh(`am start -W -n ${P}/.MainActivity`); await connect(); assert.equal((await inv('items')).length, 11); });
  await step('la notifica arriva ad app chiusa', async () => {
    // Allarmi in attesa di Finora: dal riepilogo di sistema, solo quelli ancora da consegnare.
    const alarms = () => sh('dumpsys alarm').split(/\n(?=\s+RTC_WAKEUP #|\s+RTC #|\s+ELAPSED)/).filter(x => /RTC_WAKEUP #/.test(x) && x.includes(P)).length;
    assert(/USE_EXACT_ALARM: granted=true/.test(sh('dumpsys package ' + P)), 'permesso per gli allarmi esatti');
    const full = await until(alarms, 'avvisi programmati'); await wait(4000); const n = alarms(); console.log('      avvisi in attesa:', full, '->', n);
    // Chiudere e riaprire in fretta non deve far sparire i promemoria.
    let least = n; for (let i = 0; i < 4; i++) { sh('input keyevent KEYCODE_HOME'); await wait(600); sh('am kill ' + P); sh(`am start -n ${P}/.MainActivity`); for (let k = 0; k < 6; k++) { await wait(250); least = Math.min(least, alarms()); } }
    console.log('      minimo durante quattro riaperture:', least); assert(least >= n - 1, `promemoria persi: ${least} su ${n}`);
    await wait(4000); sh('input keyevent KEYCODE_HOME'); await wait(1500); sh('am kill ' + P); console.log('      processo dopo la chiusura:', sh(`pidof ${P} || echo chiuso`), 'avvisi', alarms());
    const [, m, d] = due.split('-'); sh('logcat -c'); sh(`date ${m}${d}0901${due.slice(0, 4)}.00`); sh('am broadcast -a android.intent.action.TIME_SET > /dev/null');
    try { await until(() => { const x = sh('dumpsys notification --noredact'); return x.includes('Prova Android') && /9,99/.test(x); }, 'notifica di Prova Android', 90000); }
    catch (e) { console.log('      ora:', sh('date'), '| avvisi rimasti:', alarms(), '| notifiche:', (sh('dumpsys notification --noredact').match(/android\.title=.*/g) || []).slice(0, 12).join(' ; ')); console.log(sh('logcat -d').split('\n').filter(l => /finora|Notif.*(rate|block|drop)|AlarmManager/i.test(l)).slice(-25).map(l => '      ' + l.slice(0, 210)).join('\n')); throw e; }
    sh('cmd statusbar expand-notifications'); await wait(1500); shot('30-notifica');
  });
  const crash = sh('logcat -d').split('\n').filter(l => /RustPanic|FATAL EXCEPTION|Fatal signal/.test(l)); console.log('crash:', crash.length ? crash.slice(0, 5) : 'nessuno'); process.exit(failed || crash.some(l => /Rust/.test(l)) ? 1 : 0);
})().catch(e => { console.error(e); process.exit(1); });
