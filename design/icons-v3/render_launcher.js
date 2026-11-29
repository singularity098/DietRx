// Renders export_launcher.py's SVGs to PNGs: node render_launcher.js <svg-dir>
const {chromium} = require('playwright'); const fs = require('fs'); const path = require('path');
const d = process.argv[2], res = path.resolve(__dirname, '../../android/app/src/main/res/drawable-nodpi');
const brand = path.resolve(__dirname, '../brand/icon');
(async () => {
  fs.mkdirSync(res, {recursive: true});
  const b = await chromium.launch();
  async function shot(svg, size, file, transparent) {
    const p = await b.newPage({viewport: {width: size, height: size}});
    const t = fs.readFileSync(svg, 'utf8').replace('width="1024" height="1024"', `width="${size}" height="${size}"`);
    await p.setContent('<body style="margin:0;background:transparent">' + t + '</body>'); await p.screenshot({path: file, omitBackground: transparent}); await p.close();
  }
  for (const n of ['foreground', 'background', 'monochrome'])
    await shot(path.join(d, n + '.svg'), 432, path.join(res, 'ic_launcher_' + n + '.png'), n !== 'background');
  await shot(path.join(brand, 'dietrx-icon.svg'), 1024, path.join(brand, 'dietrx-icon.png'), false);
  await shot(path.join(brand, 'dietrx-icon-foreground.svg'), 1024, path.join(brand, 'dietrx-icon-foreground.png'), true);
  await shot(path.join(brand, 'dietrx-icon-background.svg'), 1024, path.join(brand, 'dietrx-icon-background.png'), false);
  await b.close();
})();
