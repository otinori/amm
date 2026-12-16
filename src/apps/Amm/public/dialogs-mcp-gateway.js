// MCP gateway configuration, server editing, and status display.

// ---- mcp-gateway management dialog (spec: mcp-gateway's "管理サーバーの
// ステータス表示") ----
function statusIconFor(status) {
  switch (status) {
    case 'running': return '✓';
    case 'starting': return '⏳';
    case 'error': return '✗';
    case 'stopped': return '○';
    default: return '?';
  }
}

function joinEnvDisplay(env) {
  if (!env) return '';
  return Object.entries(env).map(([k, v]) => `${k}=${v}`).join('\n');
}

function parseEnvInput(text) {
  if (!text || !text.trim()) return null;
  const dict = {};
  for (const rawLine of text.split('\n')) {
    const l = rawLine.trim();
    if (!l || l.startsWith('#')) continue;
    const eq = l.indexOf('=');
    if (eq <= 0) continue;
    dict[l.slice(0, eq).trim()] = l.slice(eq + 1);
  }
  return Object.keys(dict).length > 0 ? dict : null;
}

// spec: McpServerEditDialog - single-entry add/edit sub-dialog.
function openMcpServerEditDialog(existing, onSave, onCancel) {
  // spec: same nested-dialog-cancel fix as openCommandTemplateDialog (found
  // via live CDP testing, phase 8.2) - without this, Cancel/Esc/backdrop-
  // click here would close the whole modal shell instead of returning to
  // openMcpGatewayDialog's list.
  const cancel = onCancel ?? closeModal;
  const box = openModal(existing ? 'MCP サーバを編集' : 'MCP サーバを追加', cancel);

  const nameInput = document.createElement('input');
  nameInput.type = 'text';
  nameInput.value = existing?.name ?? '';
  addModalField(box, '識別名 (*)', nameInput);

  // spec: add-mcp-http-transport's「http エントリの追加」- transport 選択で
  // 以下の stdio/http 各フィールド群の表示を切り替える。
  const transportSelect = document.createElement('select');
  for (const [value, label] of [['stdio', 'stdio (ローカルでコマンドを起動)'], ['http', 'HTTP (リモート/常駐サーバーへ接続)']]) {
    const opt = document.createElement('option');
    opt.value = value;
    opt.textContent = label;
    transportSelect.appendChild(opt);
  }
  transportSelect.value = existing?.type === 'http' ? 'http' : 'stdio';
  addModalField(box, '種別', transportSelect);

  // --- stdio 用フィールド ---
  const commandInput = document.createElement('input');
  commandInput.type = 'text';
  commandInput.value = existing?.command ?? '';
  const commandField = addModalField(box, 'コマンド (*)', commandInput);

  const argsInput = document.createElement('input');
  argsInput.type = 'text';
  argsInput.value = joinArgsDisplay(existing?.args).trim();
  const argsField = addModalField(box, '引数', argsInput);

  const envInput = document.createElement('textarea');
  envInput.style.minHeight = '70px';
  envInput.value = joinEnvDisplay(existing?.env);
  const envField = addModalField(box, '環境変数 (KEY=VALUE 形式、1行1変数)', envInput);

  const maxRestartsInput = document.createElement('input');
  maxRestartsInput.type = 'text';
  maxRestartsInput.value = String(existing?.maxRestarts ?? 3);
  const maxRestartsField = addModalField(box, '最大再起動回数 (0 = 再起動なし)', maxRestartsInput);

  // --- http 用フィールド ---
  const urlInput = document.createElement('input');
  urlInput.type = 'text';
  urlInput.placeholder = 'https://127.0.0.1:27124/mcp/';
  urlInput.value = existing?.url ?? '';
  const urlField = addModalField(box, 'URL (*)', urlInput);

  const headersInput = document.createElement('textarea');
  headersInput.style.minHeight = '70px';
  headersInput.value = joinEnvDisplay(existing?.headers);
  const headersField = addModalField(box, 'ヘッダー (KEY=VALUE 形式、1行1ヘッダー。例: Authorization=Bearer xxx)', headersInput);

  const skipTlsField = document.createElement('div');
  const skipTlsWrap = document.createElement('label');
  skipTlsWrap.className = 'modal-radio-row';
  skipTlsWrap.style.marginBottom = '4px';
  const skipTlsCb = document.createElement('input');
  skipTlsCb.type = 'checkbox';
  skipTlsCb.checked = existing?.skipTlsVerify ?? false;
  skipTlsWrap.appendChild(skipTlsCb);
  skipTlsWrap.appendChild(document.createTextNode('証明書検証をスキップする'));
  const skipTlsHint = document.createElement('div');
  skipTlsHint.className = 'modal-hint';
  skipTlsHint.style.marginBottom = '10px';
  skipTlsHint.textContent = '⚠ 自己署名証明書を使うローカルサーバー (127.0.0.1 等) 向け。信頼できないネットワーク越しの接続には使わないこと。';
  skipTlsField.appendChild(skipTlsWrap);
  skipTlsField.appendChild(skipTlsHint);
  box.appendChild(skipTlsField);

  // autoStart は transport 非依存 (spec: 「自動起動サーバーの一括起動」)
  const autoStartWrap = document.createElement('label');
  autoStartWrap.className = 'modal-radio-row';
  autoStartWrap.style.marginBottom = '10px';
  const autoStartCb = document.createElement('input');
  autoStartCb.type = 'checkbox';
  autoStartCb.checked = existing?.autoStart ?? true;
  autoStartWrap.appendChild(autoStartCb);
  autoStartWrap.appendChild(document.createTextNode('amm 起動時に自動起動 (http は接続) する'));
  box.appendChild(autoStartWrap);

  const updateFieldVisibility = () => {
    const isHttp = transportSelect.value === 'http';
    for (const f of [commandField, argsField, envField, maxRestartsField]) f.classList.toggle('hidden', isHttp);
    for (const f of [urlField, headersField, skipTlsField]) f.classList.toggle('hidden', !isHttp);
  };
  transportSelect.addEventListener('change', updateFieldVisibility);
  updateFieldVisibility();

  addModalActions(box, [
    { label: 'キャンセル', onClick: cancel },
    {
      label: 'OK', primary: true,
      onClick: () => {
        const name = nameInput.value.trim();
        if (!name) {
          alert('識別名は必須です。');
          return;
        }
        if (transportSelect.value === 'http') {
          const url = urlInput.value.trim();
          if (!url) {
            alert('URL は必須です。');
            return;
          }
          closeModal();
          onSave({
            name, type: 'http', command: '', args: [], env: null,
            autoStart: autoStartCb.checked, maxRestarts: 3,
            url, headers: parseEnvInput(headersInput.value), skipTlsVerify: skipTlsCb.checked,
          });
        } else {
          const command = commandInput.value.trim();
          if (!command) {
            alert('コマンドは必須です。');
            return;
          }
          const maxRestarts = Math.max(0, parseInt(maxRestartsInput.value, 10) || 0);
          closeModal();
          onSave({
            name, type: 'stdio', command, args: splitArgsInput(argsInput.value), env: parseEnvInput(envInput.value),
            autoStart: autoStartCb.checked, maxRestarts,
            url: null, headers: null, skipTlsVerify: false,
          });
        }
      },
    },
  ]);
}

// spec: McpGatewayDialog. Operates on local copies of the global/file-local
// lists (only committed on OK, matching the .NET original's Cancel-discards
// semantics) - re-rendered via recursion after every add/edit/remove/move
// since this port's modal shell is a single-overlay singleton rather than
// something that supports nested/stacked dialogs.
async function openMcpGatewayDialog(globalServers, fileServers) {
  if (!globalServers || !fileServers) {
    [globalServers, fileServers] = await Promise.all([
      invoke('list_global_mcp_servers').catch(() => []),
      invoke('list_file_mcp_servers').catch(() => []),
    ]);
  }
  // spec: ステータス表示は app 起動時点の GatewayManager のライブスナップ
  // ショットを参照する。このダイアログ内で追加・編集した(まだ保存していない)
  // エントリは対応する info が無いため常に "●" (未設定) になる - 実行中
  // ゲートウェイのライブ再起動は本パスでは未実装(PARITY-AUDIT.md参照)。
  const infos = await invoke('gateway_server_infos').catch(() => []);

  const box = openModal('MCP ゲートウェイ設定');

  const buildGroup = (title, hint, servers, onChange) => {
    const heading = document.createElement('div');
    heading.className = 'modal-group-title';
    heading.textContent = `${title}  (${hint})`;
    box.appendChild(heading);

    const list = document.createElement('div');
    list.className = 'modal-list';
    servers.forEach((cfg, i) => {
      const info = infos.find((x) => x.name.toLowerCase() === cfg.name.toLowerCase());
      const icon = info ? statusIconFor(info.status) : '●';
      const toolCount = info && info.status === 'running' ? ` (${info.toolCount} ツール)` : '';
      const row = document.createElement('div');
      row.className = 'modal-list-item';
      const detail = cfg.type === 'http' ? (cfg.url ?? '') : `${cfg.command}${joinArgsDisplay(cfg.args)}`;
      const text = document.createElement('label');
      text.style.flex = '1';
      text.textContent = `${icon}  [${cfg.name}]  ${detail}${toolCount}`;
      row.appendChild(text);

      const mkBtn = (label, onClick) => {
        const b = document.createElement('button');
        b.textContent = label;
        b.addEventListener('click', onClick);
        row.appendChild(b);
      };
      mkBtn('編集...', () => {
        closeModal();
        openMcpServerEditDialog(cfg, (updated) => {
          const next = servers.slice();
          next[i] = updated;
          onChange(next);
        }, () => openMcpGatewayDialog(globalServers, fileServers));
      });
      mkBtn('削除', async () => {
        if (!(await confirmDialog(`「${cfg.name}」を削除しますか？`))) return;
        const next = servers.slice();
        next.splice(i, 1);
        onChange(next);
      });
      mkBtn('↑', () => {
        if (i === 0) return;
        const next = servers.slice();
        [next[i - 1], next[i]] = [next[i], next[i - 1]];
        onChange(next);
      });
      mkBtn('↓', () => {
        if (i === servers.length - 1) return;
        const next = servers.slice();
        [next[i], next[i + 1]] = [next[i + 1], next[i]];
        onChange(next);
      });
      list.appendChild(row);
    });
    box.appendChild(list);

    const addBtn = document.createElement('button');
    addBtn.className = 'modal-btn';
    addBtn.textContent = '追加...';
    addBtn.addEventListener('click', () => {
      closeModal();
      openMcpServerEditDialog(null, (created) => onChange([...servers, created]), () => openMcpGatewayDialog(globalServers, fileServers));
    });
    box.appendChild(addBtn);
  };

  buildGroup('AMM 共通', '全ワークスペースで読み込まれる', globalServers, (next) => openMcpGatewayDialog(next, fileServers));

  // spec: mcp-gateway's「AMM共通」グループのインポート/エクスポート -
  // command-import-exportと同じUXをここにも用意する(ユーザー要望)。ファイル
  // 固有グループは元々このファイルのprofiles.amm自体をエクスポート/インポート
  // すれば足りるため対象外。
  const globalIoRow = document.createElement('div');
  globalIoRow.className = 'modal-select-row';
  globalIoRow.style.marginTop = '-6px';
  globalIoRow.style.marginBottom = '14px';
  const exportGlobalBtn = document.createElement('button');
  exportGlobalBtn.textContent = 'AMM 共通をエクスポート...';
  exportGlobalBtn.addEventListener('click', () => { closeModal(); openMcpServerExportDialog(globalServers, fileServers); });
  const importGlobalBtn = document.createElement('button');
  importGlobalBtn.textContent = 'AMM 共通へインポート...';
  importGlobalBtn.addEventListener('click', () => { closeModal(); openMcpServerImportDialog(globalServers, fileServers); });
  globalIoRow.appendChild(exportGlobalBtn);
  globalIoRow.appendChild(importGlobalBtn);
  box.appendChild(globalIoRow);

  buildGroup('このファイル固有', '現在開いている profiles.amm にのみ適用', fileServers, (next) => openMcpGatewayDialog(globalServers, next));

  const legend = document.createElement('div');
  legend.className = 'modal-hint';
  legend.style.marginTop = '10px';
  legend.textContent = '✓ 実行中  ⏳ 起動中  ✗ エラー  ○ 停止  ● 未設定 (ゲートウェイ未反映)';
  box.appendChild(legend);

  addModalActions(box, [
    { label: 'キャンセル', onClick: closeModal },
    {
      label: 'OK', primary: true,
      onClick: async () => {
        // spec: グローバル側は即時保存、ファイル固有側はメモリ上のみ
        // (command-import-export と同じ "反映はメモリ上のみ" 規約)。
        try {
          await invoke('save_global_mcp_servers', { servers: globalServers });
        } catch (err) {
          alert(`グローバル MCP 設定の保存に失敗しました。\n\n${err}`);
        }
        await invoke('save_file_mcp_servers', { servers: fileServers }).catch(() => {});
        closeModal();
        // spec: GatewayManager は amm 起動時に一度だけ構築され、この保存操作
        // では再起動しない(lib.rsのlist_global_mcp_servers手前のコメント参照
        // - 意図的な簡略化)。保存内容がすぐ反映されたと誤解されないよう告知する。
        alert('MCP サーバー設定を保存しました。変更を反映するには amm の再起動が必要です。');
      },
    },
  ]);
}
