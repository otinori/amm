const test = require('node:test');
const assert = require('node:assert/strict');
const { createConnection } = require('node:net');
const { writeFile } = require('node:fs/promises');
const { dirname, join } = require('node:path');
const { createInterface } = require('node:readline');
const { expect } = require('playwright/test');
const { invoke, withAmm } = require('./amm-session');

const windowsOnly = { skip: process.platform !== 'win32', timeout: 90_000 };
const profileName = 'Regression shell';
const shell = { name: profileName, executable: 'cmd.exe', args: ['/d', '/q'] };
const paneElements = (page) => page.locator('#desk > .pane');
const resetButton = (page) => page.getByRole('button', { name: '並び順をリセット' });
const approval = (page) => page.locator('.modal-box').filter({
  has: page.getByText('未承認のプロファイルファイル', { exact: true }),
});

async function openShell(page, expectedCount) {
  await invoke(page, 'launch_profile_pane', { profileName, autoStart: false });
  // The pane DOM is inserted before its PTY input handler is connected.
  await expect.poll(() => page.evaluate((name) => panes.filter((pane) => pane.profileName === name).length,
    profileName)).toBe(expectedCount);
}

async function assertAutostartBlocked(page) {
  const result = await page.evaluate(async (profileName) => {
    try {
      await window.__TAURI__.core.invoke('launch_profile_pane', { profileName, autoStart: true });
      return 'launched';
    } catch (error) {
      return String(error);
    }
  }, profileName);
  assert.equal(result, 'autostart-not-approved');
}

test('.amm startup rejects unapproved launches and tops up only after approval', windowsOnly, async () => {
  await withAmm({ profiles: [{ ...shell, autoStartCount: 3 }] }, async ({ page, writeProfiles }) => {
    const dialog = approval(page);
    await expect(dialog).toBeVisible();
    await expect(dialog).toContainText(profileName);
    await assertAutostartBlocked(page);
    await expect(paneElements(page)).toHaveCount(0);
    await dialog.getByRole('button', { name: '拒否', exact: true }).click();
    await expect(dialog).toBeHidden();
    await assertAutostartBlocked(page);
    await expect(paneElements(page)).toHaveCount(0);

    // Start one explicitly, then fill the remaining two through the reset button.
    await openShell(page, 1);
    await expect(paneElements(page)).toHaveCount(1);
    await resetButton(page).click();
    await dialog.getByRole('button', { name: '許可', exact: true }).click();
    await expect(paneElements(page)).toHaveCount(3);

    const previous = await invoke(page, 'pane_autostart_status');
    assert.equal(previous.approved, true);
    await writeProfiles({ profiles: [{ ...shell, autoStartCount: 4 }] });
    await expect.poll(async () => {
      const status = await invoke(page, 'pane_autostart_status');
      return status.fingerprint !== previous.fingerprint && !status.approved;
    }, { timeout: 10_000 }).toBe(true);
    await assertAutostartBlocked(page);
    await expect(paneElements(page)).toHaveCount(3);

    await resetButton(page).click();
    await expect(dialog).toContainText('[ペイン x4]');
    await dialog.getByRole('button', { name: '拒否', exact: true }).click();
    await expect(page.locator('#status-line')).toContainText('起動しませんでした');
    await expect(paneElements(page)).toHaveCount(3);
    await resetButton(page).click();
    await dialog.getByRole('button', { name: '許可', exact: true }).click();
    await expect(paneElements(page)).toHaveCount(4);
  });
});

async function sendToTerminal(page, pane, command) {
  await pane.locator('.xterm-screen').click();
  const input = page.locator('#prompt-input');
  await input.fill(command);
  await input.press('Control+s');
}

test('terminal output and input survive pane addition, zoom reset and font resize', windowsOnly, async () => {
  await withAmm({ profiles: [{ ...shell, autoChcp: false }] }, async ({ page }) => {
    // Simulate the layout left by a pre-v1.2.1 installation.
    await page.evaluate(() => localStorage.setItem('amm-pane-layout-v1', JSON.stringify({ order: [8, 9] })));
    await page.reload();
    await expect.poll(() => page.evaluate(() => cachedCommandTypePresets !== null)).toBe(true);
    await openShell(page, 1);
    await expect(paneElements(page)).toHaveCount(1);
    const first = paneElements(page).first();
    const rows = first.locator('.xterm-rows');
    // Check the calculated result so echoed keystrokes alone cannot pass.
    const existingOutput = '12345';
    await sendToTerminal(page, first, 'set /a 12000+345');
    await expect(rows).toContainText(existingOutput);

    // Observe real xterm refresh calls while leaving the renderer in place.
    await page.evaluate(() => {
      const { term } = panes[0];
      const refresh = term.refresh.bind(term);
      window.ammTestRefreshCount = 0;
      term.refresh = (start, end) => {
        if (start === 0 && end === term.rows - 1) window.ammTestRefreshCount++;
        return refresh(start, end);
      };
    });
    const refreshCount = () => page.evaluate(() => window.ammTestRefreshCount);

    let before = await refreshCount();
    await openShell(page, 2);
    const second = paneElements(page).nth(1);
    await expect(second).toBeVisible();
    assert.ok(await refreshCount() > before, 'adding a pane repaints the first pane');
    await expect(rows).toContainText(existingOutput);

    await first.locator('.pane-zoom').click();
    await expect(second).toBeHidden();
    before = await refreshCount();
    await resetButton(page).click();
    await expect(second).toBeVisible();
    assert.ok(await refreshCount() > before, 'resetting the layout repaints the first pane');
    await expect(rows).toContainText(existingOutput);

    before = await refreshCount();
    await first.locator('.pane-font').click();
    await page.getByText('16pt', { exact: true }).click();
    await expect.poll(() => page.evaluate(() => panes[0].term.options.fontSize)).toBe(16);
    assert.ok(await refreshCount() > before, 'changing the font repaints the first pane');
    await expect(rows).toContainText(existingOutput);
    await sendToTerminal(page, first, 'set /a 67000+890');
    await expect(rows).toContainText('67890');
  });
});

test('the stdio gateway discovers and forwards a fixture tool after startup approval', windowsOnly, async () => {
  const name = 'fixture';
  const server = {
    name,
    command: process.execPath,
    args: [join(__dirname, 'fixture-mcp-server.js')],
    autoStart: true,
  };
  const profiles = [{ ...shell, autoStartCount: 1 }];
  await withAmm({ profiles, mcpServers: [server] }, async ({ page, pipe }) => {
    const dialog = approval(page);
    await expect(dialog).toContainText('[MCP] fixture');
    await expect(paneElements(page)).toHaveCount(0);
    await dialog.getByRole('button', { name: '許可', exact: true }).click();
    await expect(paneElements(page)).toHaveCount(1);
    await expect.poll(async () => (await invoke(page, 'gateway_server_infos'))
      .find((server) => server.name === name)?.status, { timeout: 15_000 }).toBe('running');

    const socket = createConnection(pipe);
    socket.setTimeout(5000, () => socket.destroy(new Error('Timed out waiting for MCP response')));
    const lines = createInterface({ input: socket });
    const replies = lines[Symbol.asyncIterator]();
    let id = 0;
    async function request(method, params) {
      socket.write(JSON.stringify({ jsonrpc: '2.0', id: ++id, method, params }) + '\n');
      const { value, done } = await replies.next();
      assert.ok(!done, `MCP connection closed during ${method}`);
      const reply = JSON.parse(value);
      assert.equal(reply.id, id);
      assert.equal(reply.error, undefined, JSON.stringify(reply.error));
      return reply.result;
    }
    try {
      await request('initialize', { protocolVersion: '2024-11-05', capabilities: {}, clientInfo: { name: 'amm-e2e', version: '1' } });
      socket.write(JSON.stringify({ jsonrpc: '2.0', method: 'notifications/initialized' }) + '\n');
      const { tools } = await request('tools/list', {});
      assert.ok(tools.some((tool) => tool.name === 'fixture/echo'));
      const result = await request('tools/call', { name: 'fixture/echo', arguments: { text: 'regression' } });
      assert.deepEqual(result.content, [{ type: 'text', text: 'echo: regression' }]);
    } finally {
      lines.close();
      socket.destroy();
    }
  });
});

test('split dialog scripts preserve toolbar flows and their save and cancel behavior', windowsOnly, async () => {
  await withAmm({ profiles: [shell] }, async ({ page }) => {
    const modal = page.locator('.modal-box');
    const button = (name) => modal.getByRole('button', { name, exact: true });
    const field = (label) => modal.locator('.modal-field').filter({
      has: page.getByText(label, { exact: true }),
    }).locator('input, select, textarea');
    const openMenuItem = async (menu, item) => {
      await page.locator(menu).click();
      await page.locator('.ctx-menu-item').filter({ hasText: item }).click();
    };

    await openMenuItem('#btn-command-menu', 'コマンドを管理...');
    await button('コマンドタイプ').click();
    await expect(button('既定値に戻す')).toBeVisible();
    await button('コマンド').click();
    await button('編集...').click();
    await field('名前 (Name) *').fill('Working copy only');
    await field('引数 (スペース区切り)').fill('/d "two words"');
    await button('OK').click();
    await expect(modal.getByText('Working copy only', { exact: false })).toBeVisible();
    await button('エクスポート...').click();
    await expect(modal.getByText('コマンドのエクスポート', { exact: true })).toBeVisible();
    await expect(modal.getByText('Working copy only', { exact: false })).toBeVisible();
    await button('すべて解除').click();
    await expect(modal.getByRole('checkbox')).not.toBeChecked();
    await button('キャンセル').click();
    const importPath = join(dirname(await invoke(page, 'get_active_profiles_path')), 'import.ammprofiles');
    await writeFile(importPath, JSON.stringify({
      version: 1,
      profiles: [{ ...shell, name: 'Imported test command', autoStartCount: 2 }],
    }));
    // Exercise the real import preview and review text without automating the OS file picker.
    const [imported] = await invoke(page, 'preview_import_profiles', { path: importPath });
    const review = await page.evaluate((profile) => describeProfileForReview(profile), imported);
    assert.match(review, /Imported test command/);
    assert.match(review, /自動起動数: 2 \(取り込み時は 0 に無効化されます\)/);
    await button('キャンセル').click();
    const profiles = await invoke(page, 'list_profiles');
    assert.deepEqual(profiles.map(({ name, args }) => ({ name, args })), [{ name: profileName, args: shell.args }]);

    await openMenuItem('#btn-settings-menu', 'MCP ゲートウェイ設定...');
    await button('追加...').last().click();
    await field('識別名 (*)').fill('dialog-regression');
    await field('種別').selectOption('http');
    await expect(field('URL (*)')).toBeVisible();
    await expect(field('コマンド (*)')).toBeHidden();
    await field('種別').selectOption('stdio');
    await field('コマンド (*)').fill('cmd.exe');
    await field('引数').fill('/d "two words"');
    await modal.getByRole('checkbox', { name: 'amm 起動時に自動起動 (http は接続) する' }).uncheck();
    await button('OK').click();
    await expect(modal.getByText('dialog-regression', { exact: false })).toBeVisible();
    await button('OK').click();
    await expect.poll(async () => (await invoke(page, 'list_file_mcp_servers')).find((server) => server.name === 'dialog-regression'))
      .toMatchObject({ type: 'stdio', args: ['/d', 'two words'], autoStart: false });

    await openMenuItem('#btn-settings-menu', 'CLI への MCP 登録...');
    await expect(modal.getByText('CLI への MCP / フック登録', { exact: true })).toBeVisible();
    await expect(modal.getByRole('checkbox')).toHaveCount(8);
    await button('キャンセル').click();

    const initial = await invoke(page, 'get_format_settings');
    await openMenuItem('#btn-general-settings-menu', '全般設定...');
    await field('コメント記号 (CSV)').fill(';;,##');
    await button('キャンセル').click();
    assert.deepEqual(await invoke(page, 'get_format_settings'), initial);
    await openMenuItem('#btn-general-settings-menu', '全般設定...');
    await field('コメント記号 (CSV)').fill(';;,##');
    await button('OK').click();
    await expect.poll(() => invoke(page, 'get_format_settings')).toMatchObject({ commentPrefixes: [';;', '##'] });
  });
});
