// Chrome without a window, for the scripts here that need a real browser. Speaks
// its debugging protocol over Node's own WebSocket (Node 22 or later), so there is
// nothing to install. `CHROME` names another browser.
import { spawn } from 'node:child_process';
import { existsSync, mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

export const pause = ms => new Promise(resolve => setTimeout(resolve, ms));

/// Start the browser, with any more `flags` it needs. `tab(work)` opens a page of its own, hands `work` the two
/// ways to speak to it, and closes it; `close()` ends the browser.
export async function launch(flags = []) {
  const chrome = process.env.CHROME ?? [
    '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome', '/usr/bin/google-chrome', '/usr/bin/chromium',
  ].find(existsSync);
  if (!chrome) throw new Error('no Chrome found; set CHROME');

  const profile = mkdtempSync(join(tmpdir(), 'design-pages-'));
  const browser = spawn(chrome, [
    '--headless=new', '--remote-debugging-port=0', `--user-data-dir=${profile}`, '--hide-scrollbars',
    '--no-first-run', '--no-default-browser-check', ...flags, 'about:blank',
  ], { stdio: ['ignore', 'ignore', 'pipe'] });
  const endpoint = await new Promise((resolve, reject) => {
    let said = '';
    browser.stderr.on('data', chunk => {
      said += chunk;
      const found = said.match(/DevTools listening on (ws:\S+)/);
      if (found) resolve(found[1]);
    });
    browser.on('error', reject);
    browser.on('exit', code => reject(new Error(`Chrome left with ${code}: ${said.slice(-400)}`)));
  });

  const socket = new WebSocket(endpoint);
  await new Promise((resolve, reject) => { socket.onopen = resolve; socket.onerror = reject; });
  let last = 0;
  const waiting = new Map(), listening = new Map();
  socket.onmessage = ({ data }) => {
    const { id, result, error, method, params, sessionId } = JSON.parse(data);
    if (!id) { listening.get(sessionId)?.(method, params); return; }
    const call = waiting.get(id);
    waiting.delete(id);
    error ? call.reject(new Error(error.message)) : call.resolve(result);
  };
  const send = (method, params = {}, sessionId) => new Promise((resolve, reject) => {
    waiting.set(++last, { resolve, reject });
    socket.send(JSON.stringify({ id: last, method, params, sessionId }));
  });

  return {
    /// `heard(method, params)` is told what the page reports, once its domain is enabled.
    async tab(work, heard) {
      // A window each: a tab behind another is never drawn.
      const { targetId } = await send('Target.createTarget', { url: 'about:blank', newWindow: true });
      const { sessionId } = await send('Target.attachToTarget', { targetId, flatten: true });
      if (heard) listening.set(sessionId, heard);
      const page = (method, params) => send(method, params, sessionId);
      const run = async expression => {
        const { result, exceptionDetails } = await page('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true });
        if (exceptionDetails) throw new Error(exceptionDetails.exception?.description?.split('\n')[0] ?? exceptionDetails.text);
        return result.value;
      };
      try {
        return await work(page, run);
      } finally {
        listening.delete(sessionId);
        await send('Target.closeTarget', { targetId });
      }
    },
    async close() {
      browser.removeAllListeners('exit');
      browser.kill();
      await Promise.race([new Promise(resolve => browser.once('exit', resolve)), pause(3000)]);
      rmSync(profile, { recursive: true, force: true, maxRetries: 5 });
    },
  };
}
