// Da finora.svg ai PNG 1024×1024 e poi a tutte le icone: node icona/crea.cjs && tauri icon icona/icona.json -o crates/app/icons
const { chromium } = require('playwright'), fs = require('fs'), path = require('path'), svg = fs.readFileSync(path.join(__dirname, 'finora.svg'), 'utf8');
const hide = (s, id) => s.replace(`id="${id}"`, `id="${id}" display="none"`);
(async () => {
  const b = await chromium.launch(), p = await b.newPage({ viewport: { width: 1024, height: 1024 } });
  for (const [n, s] of [['finora', svg], ['segno', hide(svg, 'fondo')], ['fondo', hide(svg, 'segno').replace(' rx="224"', '')], ['mono', hide(svg, 'fondo').replaceAll(/url\(#r\)|#22d3ee/g, '#fff')]]) {
    await p.setContent(`<style>*{margin:0}svg{display:block;width:1024px}</style>${s}`); await p.screenshot({ path: path.join(__dirname, n + '.png'), omitBackground: true });
  }
  await b.close();
})();
