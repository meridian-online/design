import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { chmodSync, existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';
import { findChrome, launch, pause, removeProfile } from './chrome.mjs';

const isProcessAlive = pid => {
  try {
    process.kill(pid, 0);
    return true;
  } catch (error) {
    return error?.code !== 'ESRCH';
  }
};

async function waitUntil(predicate, ms = 2000) {
  const deadline = Date.now() + ms;
  while (Date.now() < deadline) {
    if (predicate()) return true;
    await pause(10);
  }
  return predicate();
}

/// Build an executable stub browser script that speaks just enough of the DevTools
/// WebSocket handshake and spawns a helper process writing into `<profile>/Default`.
function createStubChrome(workDir) {
  const helperScript = join(workDir, 'helper.mjs');
  writeFileSync(helperScript, `
import { mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

const [profileDir, ignoreTerm] = process.argv.slice(2);
if (ignoreTerm === '1') process.on('SIGTERM', () => {});

const defaultDir = join(profileDir, 'Default');
mkdirSync(defaultDir, { recursive: true });
let n = 0;
setInterval(() => {
  try {
    mkdirSync(defaultDir, { recursive: true });
    writeFileSync(join(defaultDir, \`state-\${n++ % 16}.tmp\`), String(Date.now()));
  } catch {}
}, 2);
`);

  const stubScript = join(workDir, 'fake-chrome.mjs');
  writeFileSync(stubScript, `#!/usr/bin/env node
import { spawn } from 'node:child_process';
import { createHash } from 'node:crypto';
import { renameSync, writeFileSync } from 'node:fs';
import { createServer } from 'node:http';

const mode = process.env.STUB_MODE ?? 'graceful-leaky';
const stateFile = process.env.STUB_STATE_FILE;
const profileArg = process.argv.find(arg => arg.startsWith('--user-data-dir='));
const profileDir = profileArg?.slice('--user-data-dir='.length);
const writeState = data => {
  if (!stateFile) return;
  writeFileSync(\`\${stateFile}.tmp\`, JSON.stringify(data));
  renameSync(\`\${stateFile}.tmp\`, stateFile);
};

if (mode === 'fail-start') {
  writeState({ profileDir, pid: process.pid });
  process.stderr.write('simulated startup failure\\n');
  process.exit(1);
}

if (mode === 'hang') {
  process.on('SIGTERM', () => {});
}

let helperPid = null;
if (mode === 'graceful-leaky' || mode === 'hang') {
  const helper = spawn(process.execPath, [${JSON.stringify(helperScript)}, profileDir, '1'], {
    stdio: 'ignore',
  });
  helperPid = helper.pid;
}

writeState({ profileDir, pid: process.pid, helperPid });

const server = createServer();
server.on('upgrade', (req, socket) => {
  const key = req.headers['sec-websocket-key'];
  const accept = createHash('sha1').update(key + '258EAFA5-E914-47DA-95CA-C5AB0DC85B11').digest('base64');
  socket.write(
    'HTTP/1.1 101 Switching Protocols\\r\\n' +
    'Upgrade: websocket\\r\\n' +
    'Connection: Upgrade\\r\\n' +
    \`Sec-WebSocket-Accept: \${accept}\\r\\n\\r\\n\`,
  );
  socket.on('data', chunk => {
    if (chunk.length < 6) return;
    const opcode = chunk[0] & 0x0f;
    if (opcode === 0x08) { socket.end(); return; }
    if (opcode !== 0x01) return;
    const length = chunk[1] & 0x7f;
    const mask = chunk.subarray(2, 6);
    const payload = Buffer.alloc(length);
    for (let i = 0; i < length; i += 1) payload[i] = chunk[6 + i] ^ mask[i % 4];
    const message = JSON.parse(payload.toString('utf8'));
    if (message.method === 'Browser.close' && mode === 'graceful-leaky') {
      // Exit parent immediately while leaving the helper writing into Default/.
      process.exit(0);
    }
  });
});

server.listen(0, '127.0.0.1', () => {
  const { port } = server.address();
  process.stderr.write(\`DevTools listening on ws://127.0.0.1:\${port}/devtools/browser/test\\n\`);
});
`);
  chmodSync(stubScript, 0o755);
  return stubScript;
}

async function withStubEnv(stubPath, mode, stateFile, fn) {
  const saved = {
    CHROME: process.env.CHROME,
    STUB_MODE: process.env.STUB_MODE,
    STUB_STATE_FILE: process.env.STUB_STATE_FILE,
  };
  process.env.CHROME = stubPath;
  process.env.STUB_MODE = mode;
  process.env.STUB_STATE_FILE = stateFile;
  try {
    return await fn();
  } finally {
    for (const [key, value] of Object.entries(saved)) {
      if (value === undefined) delete process.env[key];
      else process.env[key] = value;
    }
  }
}

test('close kills stubborn helper processes in the browser process group and removes the profile', async () => {
  const workDir = mkdtempSync(join(tmpdir(), 'chrome-test-'));
  const stateFile = join(workDir, 'state.json');
  const stub = createStubChrome(workDir);
  const warnings = [];
  let state;
  try {
    await withStubEnv(stub, 'graceful-leaky', stateFile, async () => {
      const browser = await launch([], {
        gracefulMs: 500,
        termMs: 200,
        killMs: 1000,
        groupTermMs: 100,
        groupKillMs: 1000,
        warn: message => warnings.push(message),
      });
      state = JSON.parse(readFileSync(stateFile, 'utf8'));
      const defaultDir = join(browser.profile, 'Default');
      assert.equal(await waitUntil(() => existsSync(defaultDir) && readdirSync(defaultDir).length > 0), true);
      assert.equal(isProcessAlive(state.helperPid), true);
      await browser.close();
      assert.equal(existsSync(browser.profile), false);
    });
    assert.equal(isProcessAlive(state.helperPid), false);
    assert.deepEqual(warnings, []);
  } finally {
    if (state?.helperPid && isProcessAlive(state.helperPid)) {
      try { process.kill(state.helperPid, 'SIGKILL'); } catch {}
    }
    await rm(workDir, { recursive: true, force: true });
  }
});

test('close escalates to SIGKILL when Chrome and its helper ignore Browser.close and SIGTERM', async () => {
  const workDir = mkdtempSync(join(tmpdir(), 'chrome-test-'));
  const stateFile = join(workDir, 'state.json');
  const stub = createStubChrome(workDir);
  const warnings = [];
  let state;
  try {
    await withStubEnv(stub, 'hang', stateFile, async () => {
      const browser = await launch([], {
        gracefulMs: 100,
        termMs: 100,
        killMs: 1000,
        groupTermMs: 100,
        groupKillMs: 1000,
        warn: message => warnings.push(message),
      });
      state = JSON.parse(readFileSync(stateFile, 'utf8'));
      const defaultDir = join(browser.profile, 'Default');
      assert.equal(await waitUntil(() => existsSync(defaultDir) && readdirSync(defaultDir).length > 0), true);
      await browser.close();
      assert.equal(existsSync(browser.profile), false);
    });
    assert.equal(isProcessAlive(state.pid), false);
    assert.equal(isProcessAlive(state.helperPid), false);
    assert.deepEqual(warnings, []);
  } finally {
    for (const pid of [state?.pid, state?.helperPid]) {
      if (pid && isProcessAlive(pid)) {
        try { process.kill(pid, 'SIGKILL'); } catch {}
      }
    }
    await rm(workDir, { recursive: true, force: true });
  }
});

test('close returns promptly if Chrome already exited and is idempotent', async () => {
  const workDir = mkdtempSync(join(tmpdir(), 'chrome-test-'));
  const stateFile = join(workDir, 'state.json');
  const stub = createStubChrome(workDir);
  try {
    await withStubEnv(stub, 'exit-early', stateFile, async () => {
      const browser = await launch([], { gracefulMs: 5000, termMs: 5000, killMs: 5000 });
      const state = JSON.parse(readFileSync(stateFile, 'utf8'));
      process.kill(state.pid, 'SIGKILL');
      assert.equal(await waitUntil(() => !isProcessAlive(state.pid)), true);

      const started = Date.now();
      await browser.close();
      const elapsed = Date.now() - started;
      assert.ok(elapsed < 1000, `expected prompt close after prior exit, took ${elapsed}ms`);
      assert.equal(existsSync(browser.profile), false);
      await browser.close();
    });
  } finally {
    await rm(workDir, { recursive: true, force: true });
  }
});

test('launch cleans up the temporary profile when Chrome exits before listening', async () => {
  const workDir = mkdtempSync(join(tmpdir(), 'chrome-test-'));
  const stateFile = join(workDir, 'state.json');
  const stub = createStubChrome(workDir);
  try {
    await withStubEnv(stub, 'fail-start', stateFile, async () => {
      await assert.rejects(() => launch(), /Chrome left with 1/);
      const state = JSON.parse(readFileSync(stateFile, 'utf8'));
      assert.equal(existsSync(state.profileDir), false);
    });
  } finally {
    await rm(workDir, { recursive: true, force: true });
  }
});

test('removeProfile retries transient writes and warns instead of throwing on persistent ENOTEMPTY', async () => {
  const transientDir = mkdtempSync(join(tmpdir(), 'chrome-rm-transient-'));
  const sub = join(transientDir, 'Default');
  mkdirSync(sub, { recursive: true });
  let writing = true;
  const stopTimer = setTimeout(() => { writing = false; }, 100);
  const writer = (async () => {
    let n = 0;
    while (writing) {
      try {
        writeFileSync(join(sub, `f-${n++}`), 'x');
      } catch {}
      await new Promise(resolve => setImmediate(resolve));
    }
  })();

  const warnings = [];
  let removed;
  try {
    removed = await removeProfile(transientDir, {
      maxRetries: 10,
      retryDelay: 50,
      warn: message => warnings.push(message),
    });
  } finally {
    writing = false;
    clearTimeout(stopTimer);
    await writer;
  }
  try {
    assert.equal(removed, true);
    assert.equal(existsSync(transientDir), false);
    assert.deepEqual(warnings, []);
  } finally {
    await rm(transientDir, { recursive: true, force: true });
  }

  const enotempty = Object.assign(new Error("ENOTEMPTY: directory not empty, rmdir '/tmp/design-pages-x/Default'"), {
    code: 'ENOTEMPTY',
  });
  const persistentWarnings = [];
  const swallowed = await removeProfile('/tmp/design-pages-x', {
    rmImpl: async () => { throw enotempty; },
    warn: message => persistentWarnings.push(message),
  });
  assert.equal(swallowed, false);
  assert.equal(persistentWarnings.length, 1);
  assert.match(persistentWarnings[0], /ENOTEMPTY/);

  const fatal = Object.assign(new TypeError('bad argument'), { code: 'ERR_INVALID_ARG_TYPE' });
  await assert.rejects(
    () => removeProfile('/tmp/design-pages-x', { rmImpl: async () => { throw fatal; }, warn: () => {} }),
    /bad argument/,
  );
});

test('interrupting a script with SIGINT terminates the detached browser group instead of orphaning it', async () => {
  const workDir = mkdtempSync(join(tmpdir(), 'chrome-test-'));
  const stateFile = join(workDir, 'state.json');
  const readyFile = join(workDir, 'ready');
  const stub = createStubChrome(workDir);
  const chromeModuleUrl = new URL('./chrome.mjs', import.meta.url).href;
  const runnerScript = join(workDir, 'runner.mjs');
  writeFileSync(runnerScript, `
import { renameSync, writeFileSync } from 'node:fs';
import { launch } from ${JSON.stringify(chromeModuleUrl)};

const browser = await launch();
writeFileSync(${JSON.stringify(readyFile + '.tmp')}, browser.profile);
renameSync(${JSON.stringify(readyFile + '.tmp')}, ${JSON.stringify(readyFile)});
setInterval(() => {}, 60_000);
`);

  let state;
  let profileDir;
  let child;
  try {
    child = spawn(process.execPath, [runnerScript], {
      env: { ...process.env, CHROME: stub, STUB_MODE: 'hang', STUB_STATE_FILE: stateFile },
      stdio: 'ignore',
    });
    assert.equal(await waitUntil(() => existsSync(readyFile), 15_000), true);
    profileDir = readFileSync(readyFile, 'utf8');
    state = JSON.parse(readFileSync(stateFile, 'utf8'));
    const defaultDir = join(profileDir, 'Default');
    assert.equal(await waitUntil(() => existsSync(defaultDir) && readdirSync(defaultDir).length > 0, 5_000), true);

    const exited = new Promise(resolve => child.once('exit', (code, signal) => resolve({ code, signal })));
    child.kill('SIGINT');
    const result = await exited;
    assert.equal(result.signal, 'SIGINT');
    assert.equal(await waitUntil(() => !isProcessAlive(state.pid) && !isProcessAlive(state.helperPid), 5_000), true);
    assert.equal(existsSync(profileDir), false);
  } finally {
    if (child && child.exitCode === null && child.signalCode === null) {
      try { child.kill('SIGKILL'); } catch {}
    }
    for (const pid of [state?.pid, state?.helperPid]) {
      if (pid && isProcessAlive(pid)) {
        try { process.kill(pid, 'SIGKILL'); } catch {}
      }
    }
    if (profileDir) await rm(profileDir, { recursive: true, force: true });
    await rm(workDir, { recursive: true, force: true });
  }
});

test('real headless Chrome launches, evaluates concurrent tabs, and removes its profile on close', async t => {
  const chrome = findChrome();
  if (!chrome) {
    if (process.env.CI) assert.fail('no Chrome binary available in CI');
    t.skip('no Chrome binary available');
    return;
  }
  const warnings = [];
  const browser = await launch(['--enable-unsafe-swiftshader'], { warn: message => warnings.push(message) });
  try {
    const answers = await Promise.all([
      browser.tab(async (_page, run) => run('6 * 7')),
      browser.tab(async (_page, run) => run('10 + 32')),
    ]);
    assert.deepEqual(answers, [42, 42]);
  } finally {
    await browser.close();
  }
  assert.equal(existsSync(browser.profile), false);
  assert.deepEqual(warnings, []);
});
