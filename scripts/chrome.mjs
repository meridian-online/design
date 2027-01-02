// Chrome without a window, for the scripts here that need a real browser. Speaks
// its debugging protocol over Node's own WebSocket (Node 22 or later), so there is
// nothing to install. `CHROME` names another browser.
import { spawn } from 'node:child_process';
import { existsSync, mkdtempSync, rmSync } from 'node:fs';
import { rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

export const pause = ms => new Promise(resolve => setTimeout(resolve, ms));

const TRANSIENT_RM_CODES = new Set(['ENOTEMPTY', 'EBUSY', 'EPERM', 'ENOENT']);
const DEFAULT_CHROME_PATHS = [
  '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome',
  '/usr/bin/google-chrome',
  '/usr/bin/chromium',
];

export function findChrome() {
  return process.env.CHROME ?? DEFAULT_CHROME_PATHS.find(existsSync);
}

/// Remove a temporary browser profile directory, retrying transient filesystem races
/// and warning rather than failing if a lingering helper still holds `/tmp` open.
export async function removeProfile(dir, { maxRetries = 10, retryDelay = 100, rmImpl = rm, warn = console.warn } = {}) {
  try {
    await rmImpl(dir, { recursive: true, force: true, maxRetries, retryDelay });
    return true;
  } catch (error) {
    if (!TRANSIENT_RM_CODES.has(error?.code)) throw error;
    warn(`chrome: could not remove temporary profile ${dir}: ${error.message}`);
    return false;
  }
}

/// Start the browser, with any more `flags` it needs. `tab(work)` opens a page of its own, hands `work` the two
/// ways to speak to it, and closes it; `close()` ends the browser.
export async function launch(flags = [], options = {}) {
  const {
    gracefulMs = 2000,
    termMs = 2000,
    killMs = 2000,
    groupTermMs = 500,
    groupKillMs = 1000,
    rmRetries = 10,
    rmRetryDelay = 100,
    warn = console.warn,
  } = options;

  const chrome = findChrome();
  if (!chrome) throw new Error('no Chrome found; set CHROME');

  const posix = process.platform !== 'win32';
  const profile = mkdtempSync(join(tmpdir(), 'design-pages-'));
  const browser = spawn(chrome, [
    '--headless=new', '--remote-debugging-port=0', `--user-data-dir=${profile}`, '--hide-scrollbars',
    '--no-first-run', '--no-default-browser-check', ...flags, 'about:blank',
  ], { stdio: ['ignore', 'ignore', 'pipe'], detached: posix });

  const hasExited = () => browser.exitCode !== null || browser.signalCode !== null;
  const isAlive = () => Boolean(browser.pid) && !hasExited();

  const signalGroup = signal => {
    if (!browser.pid) return;
    if (posix) {
      try {
        process.kill(-browser.pid, signal);
        return;
      } catch (error) {
        if (error?.code === 'ESRCH') return;
        // Fall through to signalling the direct child if process-group signalling fails.
      }
    }
    if (isAlive()) {
      try { browser.kill(signal); } catch {}
    }
  };

  const groupStillRunning = () => {
    if (!posix || !browser.pid) return false;
    try {
      process.kill(-browser.pid, 0);
      return true;
    } catch (error) {
      return error?.code !== 'ESRCH' && error?.code !== 'EPERM';
    }
  };

  const waitForExit = ms => {
    if (!isAlive()) return Promise.resolve(true);
    return new Promise(resolve => {
      const done = exited => {
        clearTimeout(timer);
        browser.off('exit', onExit);
        resolve(exited);
      };
      const onExit = () => done(true);
      const timer = setTimeout(() => done(false), ms);
      browser.once('exit', onExit);
    });
  };

  const waitForGroupDrain = async ms => {
    const deadline = Date.now() + ms;
    while (groupStillRunning() && Date.now() < deadline) {
      await pause(25);
    }
    return !groupStillRunning();
  };

  // Ensure a detached browser group does not linger if Node exits or is signalled without calling close().
  const signals = posix ? ['SIGINT', 'SIGTERM', 'SIGHUP'] : [];
  const signalHandlers = [];
  const onProcessExit = () => {
    if (isAlive() || groupStillRunning()) signalGroup('SIGKILL');
  };
  const removeProcessGuards = () => {
    process.off('exit', onProcessExit);
    for (const [signal, handler] of signalHandlers) process.off(signal, handler);
    signalHandlers.length = 0;
  };
  process.once('exit', onProcessExit);
  for (const signal of signals) {
    const handler = () => {
      removeProcessGuards();
      if (isAlive() || groupStillRunning()) signalGroup('SIGKILL');
      try { rmSync(profile, { recursive: true, force: true, maxRetries: 5, retryDelay: 25 }); } catch {}
      if (process.listenerCount(signal) === 0) process.kill(process.pid, signal);
    };
    signalHandlers.push([signal, handler]);
    process.once(signal, handler);
  }

  let socket;
  let send;
  let closing;
  const close = () => (closing ??= (async () => {
    let killedGroup = false;
    try {
      if (isAlive() && socket?.readyState === WebSocket.OPEN && send) {
        send('Browser.close').catch(() => {});
        await waitForExit(gracefulMs);
      }
      if (socket && socket.readyState <= WebSocket.OPEN) {
        try { socket.close(); } catch {}
      }
      if (isAlive()) {
        signalGroup('SIGTERM');
        await waitForExit(termMs);
      }
      if (isAlive()) {
        signalGroup('SIGKILL');
        killedGroup = true;
        await waitForExit(killMs);
      }
      if (groupStillRunning()) {
        if (!killedGroup) {
          signalGroup('SIGTERM');
          if (!(await waitForGroupDrain(groupTermMs))) {
            signalGroup('SIGKILL');
            await waitForGroupDrain(groupKillMs);
          }
        } else if (!(await waitForGroupDrain(groupKillMs))) {
          signalGroup('SIGKILL');
          await waitForGroupDrain(groupKillMs);
        }
      }
    } finally {
      removeProcessGuards();
      browser.stderr?.destroy();
    }
    await removeProfile(profile, { maxRetries: rmRetries, retryDelay: rmRetryDelay, warn });
  })());

  let last = 0;
  const waiting = new Map(), listening = new Map();
  try {
    const endpoint = await new Promise((resolve, reject) => {
      let said = '';
      const cleanup = () => {
        browser.stderr.off('data', onData);
        browser.off('error', onError);
        browser.off('exit', onExit);
      };
      const onData = chunk => {
        said += chunk;
        const found = said.match(/DevTools listening on (ws:\S+)/);
        if (found) {
          cleanup();
          browser.stderr.resume();
          resolve(found[1]);
        }
      };
      const onError = error => { cleanup(); reject(error); };
      const onExit = code => { cleanup(); reject(new Error(`Chrome left with ${code}: ${said.slice(-400)}`)); };
      browser.stderr.on('data', onData);
      browser.once('error', onError);
      browser.once('exit', onExit);
    });

    socket = new WebSocket(endpoint);
    await new Promise((resolve, reject) => {
      const cleanup = () => { socket.onopen = null; socket.onerror = null; socket.onclose = null; };
      socket.onopen = () => { cleanup(); resolve(); };
      socket.onerror = () => { cleanup(); reject(new Error('Chrome debugging socket failed to connect')); };
      socket.onclose = () => { cleanup(); reject(new Error('Chrome debugging socket closed before opening')); };
    });

    const failWaiting = message => {
      for (const call of waiting.values()) call.reject(new Error(message));
      waiting.clear();
    };
    socket.onclose = () => failWaiting('Chrome debugging socket closed');
    socket.onerror = () => failWaiting('Chrome debugging socket errored');
    socket.onmessage = ({ data }) => {
      const { id, result, error, method, params, sessionId } = JSON.parse(data);
      if (!id) { listening.get(sessionId)?.(method, params); return; }
      const call = waiting.get(id);
      if (!call) return;
      waiting.delete(id);
      error ? call.reject(new Error(error.message)) : call.resolve(result);
    };

    send = (method, params = {}, sessionId) => new Promise((resolve, reject) => {
      if (socket.readyState !== WebSocket.OPEN) {
        reject(new Error('Chrome debugging socket is not open'));
        return;
      }
      const id = ++last;
      waiting.set(id, { resolve, reject });
      try {
        socket.send(JSON.stringify({ id, method, params, sessionId }));
      } catch (error) {
        waiting.delete(id);
        reject(error);
      }
    });
  } catch (error) {
    await close();
    throw error;
  }

  return {
    profile,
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
        if (socket.readyState === WebSocket.OPEN) {
          await send('Target.closeTarget', { targetId }).catch(() => {});
        }
      }
    },
    close,
  };
}
