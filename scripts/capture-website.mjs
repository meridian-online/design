#!/usr/bin/env node
// Picture each component where meridian.online draws it, in light and in dark,
// for the website panel of the component pages.
//
//   python3 scripts/component_pages.py > list.json
//   node scripts/capture-website.mjs list.json target/pages/website
//
// Needs Chrome and Node 22 (see `chrome.mjs`). Writes the pictures and a
// `captures.json` that lists them. A picture that cannot be taken is reported and
// left out, because the page says so and a site that is down should not stop the
// rest being published. It exits 1 when it could take none at all.
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { launch, pause } from './chrome.mjs';

const [listPath, out] = process.argv.slice(2);
if (!out) { console.error('usage: capture-website.mjs <list.json> <directory>'); process.exit(2); }
const list = JSON.parse(readFileSync(listPath, 'utf8'));

const TABS = 4;            // pages open at once
const PATIENCE = 15_000;   // for a page to draw what the picture needs
const ANSWER = 4_000;      // for a click to do its work
const TRIES = 3;           // a click that lands before the page listens is lost
const TALLEST = 720;       // a long list is pictured from its top
// Our own visits are not readers, so nothing that counts them is loaded.
const BLOCKED = ['*posthog*', '*google-analytics*', '*googletagmanager*'];

const browser = await launch().catch(error => { console.error(`capture-website: ${error.message}`); process.exit(2); });

const picture = (shot, theme) => browser.tab(async (page, run) => {
  const until = async (selector, patience = PATIENCE) => {
    for (const end = Date.now() + patience; Date.now() < end; await pause(100)) {
      if (await run(`(() => { const r = document.querySelector(${JSON.stringify(selector)})?.getBoundingClientRect(); return !!r && r.width > 0 && r.height > 0; })()`)) return;
    }
    throw new Error(`${selector} did not appear`);
  };
  await page('Network.enable');
  await page('Network.setBlockedURLs', { urls: BLOCKED });
  await page('Emulation.setDeviceMetricsOverride', { width: shot.width, height: 1100, deviceScaleFactor: 2, mobile: false });
  await page('Emulation.setEmulatedMedia', { features: [
    { name: 'prefers-color-scheme', value: theme }, { name: 'prefers-reduced-motion', value: 'reduce' },
  ] });
  await page('Page.enable');
  await page('Page.navigate', { url: shot.url });
  await until(shot.waitFor ?? shot.selector);
  await run('document.fonts.ready.then(() => true)');
  for (const step of shot.before ?? []) {
    const [[does, what]] = Object.entries(step);
    const [selector, text] = [what].flat();
    await until(selector, ANSWER);
    const at = `document.querySelector(${JSON.stringify(selector)})`;
    if (does === 'click') await run(`${at}.click()`);
    else if (does === 'focus') await run(`${at}.focus()`);
    else if (does === 'type') { await run(`${at}.focus()`); await page('Input.insertText', { text }); }
    else if (does !== 'wait') throw new Error(`no such step: ${does}`);
    await pause(150);
  }
  await until(shot.selector);
  await pause(500); // what eases in has come to rest
  const box = await run(`(() => {
    const el = document.querySelector(${JSON.stringify(shot.selector)});
    let r = el.getBoundingClientRect();
    // Only when it must: scrolling closes a menu.
    if (r.top < 0 || r.bottom > innerHeight) { el.scrollIntoView({ block: 'center' }); r = el.getBoundingClientRect(); }
    return { x: r.x + scrollX, y: r.y + scrollY, width: r.width, height: r.height };
  })()`);
  await pause(150);
  const margin = 8;
  const clip = {
    x: Math.max(0, box.x - margin), y: Math.max(0, box.y - margin),
    width: Math.min(box.width + 2 * margin, shot.width), height: Math.min(box.height + 2 * margin, shot.height ?? TALLEST), scale: 1,
  };
  const { data } = await page('Page.captureScreenshot', { format: 'webp', quality: 90, clip });
  const file = `${shot.name}-${theme}.webp`;
  writeFileSync(join(out, file), Buffer.from(data, 'base64'));
  return { file, width: Math.round(clip.width), height: Math.round(clip.height) };
});

mkdirSync(out, { recursive: true });
const pictures = {};
const jobs = list.flatMap(shot => ['light', 'dark'].map(theme => ({ shot, theme })));
const wanted = jobs.length;
let missed = 0;
await Promise.all(Array.from({ length: TABS }, async () => {
  for (let job; (job = jobs.shift());) {
    const { shot, theme } = job;
    for (let tried = 1; ; tried += 1) {
      try {
        (pictures[shot.name] ??= {})[theme] = await picture(shot, theme);
        break;
      } catch (error) {
        if (tried < TRIES) continue;
        missed += 1;
        console.error(`capture-website: no picture of ${shot.name} in ${theme}: ${error.message}`);
        break;
      }
    }
  }
}));
writeFileSync(join(out, 'captures.json'), JSON.stringify({ taken: new Date().toISOString().slice(0, 10), pictures }, null, 1));
console.log(`capture-website: ${wanted - missed} of ${wanted} pictures in ${out}`);

await browser.close();
process.exit(missed === wanted ? 1 : 0);
