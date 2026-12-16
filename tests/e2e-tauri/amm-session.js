const assert = require('node:assert/strict');
const { execFile, spawn } = require('node:child_process');
const { access, mkdtemp, rm, writeFile } = require('node:fs/promises');
const { createServer } = require('node:net');
const { tmpdir } = require('node:os');
const { basename, dirname, join, resolve } = require('node:path');
const { setTimeout: delay } = require('node:timers/promises');
const { promisify } = require('node:util');
const { chromium } = require('playwright');
const { expect } = require('playwright/test');

const runFile = promisify(execFile);
const defaultExe = join(__dirname, '../../artifacts/target/debug/amm.exe');

function availablePort() {
  return new Promise((resolvePort, reject) => {
    const server = createServer();
    server.once('error', reject);
    server.listen(0, '127.0.0.1', () => {
      const { port } = server.address();
      server.close((error) => error ? reject(error) : resolvePort(port));
    });
  });
}

async function connectMainPage(port, getExit) {
  const endpoint = `http://127.0.0.1:${port}`;
  const deadline = Date.now() + 20_000;
  let browser;
  let connectError;
  try {
    while (Date.now() < deadline) {
      assert.equal(getExit(), undefined, 'amm exited before its WebView was ready');
      if (!browser) {
        browser = await chromium.connectOverCDP(endpoint, { timeout: 1000 }).catch((error) => {
          connectError = error;
        });
      }
      const page = browser?.contexts().flatMap((context) => context.pages())
        .find((candidate) => /^https?:\/\/tauri\.localhost\//.test(candidate.url()));
      if (page) {
        page.setDefaultTimeout(10_000);
        return { browser, page };
      }
      await delay(100);
    }
    throw new Error(`amm WebView did not become ready at ${endpoint}`, { cause: connectError });
  } catch (error) {
    await browser?.close().catch(() => {});
    throw error;
  }
}

function invoke(page, command, args) {
  return page.evaluate(({ command, args }) => window.__TAURI__.core.invoke(command, args), { command, args });
}

async function withAmm(profiles, run) {
  const executable = resolve(process.env.AMM_E2E_EXE ?? defaultExe);
  await access(executable);
  const { stdout: processes } = await runFile('tasklist.exe', ['/FO', 'CSV', '/NH'], { windowsHide: true });
  const names = ['amm.exe', basename(executable).toLowerCase()];
  assert.ok(!processes.split(/\r?\n/).some((row) => names.includes(row.split('"')[1]?.toLowerCase())),
    'Close the running amm instance before running the GUI tests');

  const tempBase = resolve(tmpdir());
  const root = await mkdtemp(join(tempBase, 'amm-e2e-'));
  const profilesPath = join(root, 'profiles.amm');
  const writeProfiles = (config) => writeFile(profilesPath, JSON.stringify(config));
  let browser;
  let child;
  let exited;
  let exit;
  let output = '';
  try {
    await writeProfiles(profiles);
    const port = await availablePort();
    const username = process.env.USERNAME ?? 'unknown';
    child = spawn(executable, [profilesPath], {
      cwd: root,
      env: {
        ...process.env,
        LOCALAPPDATA: join(root, 'local'),
        APPDATA: join(root, 'roaming'),
        WEBVIEW2_USER_DATA_FOLDER: join(root, 'webview'),
        WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${port}`,
      },
      windowsHide: true,
      stdio: ['ignore', 'pipe', 'pipe'],
    });
    exited = new Promise((done) => {
      child.once('exit', (code, signal) => {
        exit = code ?? signal;
        done();
      });
      child.once('error', (error) => {
        exit = error.message;
        done();
      });
    });
    for (const stream of [child.stdout, child.stderr]) {
      stream.on('data', (chunk) => { output = (output + chunk).slice(-8000); });
    }
    const connection = await connectMainPage(port, () => exit);
    browser = connection.browser;
    const { page } = connection;
    page.on('pageerror', (error) => { output = (output + '\n' + error.stack).slice(-8000); });
    page.on('console', (message) => {
      if (message.type() === 'error') output = (output + '\n' + message.text()).slice(-8000);
    });
    await expect.poll(() => invoke(page, 'get_active_profiles_path'), { timeout: 10_000 }).toBe(profilesPath);
    await run({ page, writeProfiles, pipe: `\\\\.\\pipe\\amm-mcp-${username}` });
  } catch (error) {
    if (output) console.error(output);
    throw error;
  } finally {
    try {
      if (child?.pid && exit === undefined) {
        // WebView2 and the test shells can hold the temporary directory open.
        await runFile('taskkill.exe', ['/PID', String(child.pid), '/T', '/F'], { windowsHide: true, timeout: 10_000 })
          .catch(() => child.kill());
      }
      await exited;
    } finally {
      child?.stdout.destroy();
      child?.stderr.destroy();
      await browser?.close().catch(() => {});
      assert.equal(dirname(root), tempBase);
      await rm(root, { recursive: true, force: true, maxRetries: 10, retryDelay: 200 });
    }
  }
}

module.exports = { invoke, withAmm };
