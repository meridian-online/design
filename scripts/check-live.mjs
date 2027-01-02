#!/usr/bin/env node
// Open every component page of a built site in Chrome and check that its live
// drawing starts, and that the keyboard can go in and come out at both ends. What
// draws the component takes Tab for itself, so without the page's help someone
// using the keyboard would never get past it.
//
//   node scripts/check-live.mjs _site
import { createServer } from 'node:http';
import { readFileSync, readdirSync } from 'node:fs';
import { extname, join, normalize } from 'node:path';
import { launch, pause } from './chrome.mjs';

const site = process.argv[2];
if (!site) { console.error('usage: check-live.mjs <built site>'); process.exit(2); }

const WINDOWS = 4;        // pages open at once
const PATIENCE = 20_000;  // for a drawing to start
const STOPS = 80;         // more than any part has controls

const TYPES = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.wasm': 'application/wasm', '.svg': 'image/svg+xml' };
const server = createServer((request, response) => {
  try {
    const path = normalize(decodeURIComponent(new URL(request.url, 'http://site').pathname));
    response.setHeader('content-type', TYPES[extname(path)] ?? 'application/octet-stream');
    response.end(readFileSync(join(site, path)));
  } catch { response.writeHead(404).end(); }
});
await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
const home = `http://127.0.0.1:${server.address().port}/components/`;

// A build machine has no graphics card, and Chrome draws WebGL in software only
// when it is asked to. Safe here, where the pages are our own.
const browser = await launch(['--enable-unsafe-swiftshader']);
const pages = readdirSync(join(site, 'components')).filter(name => name.endsWith('.html')).sort();
const total = pages.length;
const faults = [];

const check = name => {
  let said = ''; // the last error the page reported
  return browser.tab(async (page, run) => {
    await page('Runtime.enable');
    await page('Page.enable');
    await page('Emulation.setFocusEmulationEnabled', { enabled: true });
    await page('Emulation.setDeviceMetricsOverride', { width: 1440, height: 900, deviceScaleFactor: 1, mobile: false });
    await page('Page.navigate', { url: home + name });
    const state = () => run(`document.querySelector('[data-module]')?.dataset.ready`);
    let ready;
    for (const end = Date.now() + PATIENCE; !(ready = await state()) && Date.now() < end;) await pause(50);
    if (ready !== 'true') throw new Error(`the live drawing did not start${said && `: ${said}`}`);

    const where = () => run(`(() => { const a = document.activeElement, c = document.querySelector('.live canvas');
      return a === document.body ? 'nowhere' : a === c || a.matches('body > input') ? 'inside' : c.compareDocumentPosition(a) & 4 ? 'after' : 'before'; })()`);
    await pause(100);
    if (await where() !== 'nowhere') throw new Error('the live drawing took the keyboard as the page opened');
    const tab = async modifiers => {
      for (const type of ['rawKeyDown', 'keyUp']) await page('Input.dispatchKeyEvent', { type, modifiers, key: 'Tab', code: 'Tab', windowsVirtualKeyCode: 9 });
      await run('new Promise(done => requestAnimationFrame(() => requestAnimationFrame(() => setTimeout(done))))');
    };
    await run(`document.querySelector('.live canvas').focus()`);
    for (const [modifiers, side] of [[0, 'after'], [8, 'before']]) {
      let stops = 0;
      if (await where() !== 'inside') { await tab(modifiers); }
      if (await where() !== 'inside') throw new Error(`Tab does not go back into the drawing from ${await where()}`);
      while (await where() === 'inside' && stops < STOPS) { await tab(modifiers); stops += 1; }
      if (await where() !== side) throw new Error(`${stops} presses of ${modifiers ? 'Shift+Tab' : 'Tab'} end ${await where()} the drawing, not ${side} it`);
    }
  }, (method, params) => {
    if (method === 'Runtime.consoleAPICalled' && params.type === 'error') said = params.args.map(a => a.value ?? a.description).join(' ').split('\n')[0];
    if (method === 'Runtime.exceptionThrown') faults.push(`${name}: ${params.exceptionDetails.exception?.description ?? params.exceptionDetails.text}`);
  });
};

await Promise.all(Array.from({ length: WINDOWS }, async () => {
  for (let name; (name = pages.shift());) {
    try { await check(name); } catch (error) { faults.push(`${name}: ${error.message}`); }
  }
}));
await browser.close();
server.close();
for (const fault of faults) console.error(`check-live: ${fault}`);
console.log(`check-live: ${total} pages, ${faults.length} faults`);
process.exit(faults.length || !total ? 1 : 0);
