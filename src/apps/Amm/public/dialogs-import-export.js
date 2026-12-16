// Import review and export for command profiles and MCP servers.

// ---- command-import-export (spec: command-import-export) ----
function formatProfileRow(p) {
  const nickname = p.nickname ?? '';
  const args = (p.args ?? []).join(' ');
  return `${p.name}  [${nickname}]  (${p.commandType})  —  ${p.executable} ${args}`;
}

// ---- インポート確認: 実行・入力に効く項目を全て表示する ----
// JSON.stringify で引用し、制御文字(改行含む)を見える形にする。JSON が
// 逃がさない双方向制御文字・行区切り文字も \uXXXX 表記にして、表示の偽装
// (実行行を画面外へ押し出す・文字順を入れ替える)を防ぐ。
function quoteForReview(value) {
  return JSON.stringify(String(value ?? '')).replace(
    /[\u061c\u200e\u200f\u2028\u2029\u202a-\u202e\u2066-\u2069]/g,
    (c) => '\\u' + c.charCodeAt(0).toString(16).padStart(4, '0'),
  );
}

function describeProfileForReview(p) {
  const lines = [`${quoteForReview(p.name)}  [${p.nickname ?? ''}]  (${p.commandType})`];
  lines.push(`  実行: ${quoteForReview(p.executable)} ${(p.args ?? []).map(quoteForReview).join(' ')}`.trimEnd());
  const dirs = [];
  if (p.workingDirectory) dirs.push(quoteForReview(p.workingDirectory));
  for (const g of p.windowGeometry ?? []) {
    if (g.workingDirectory) dirs.push(quoteForReview(g.workingDirectory));
  }
  if (dirs.length > 0) lines.push(`  作業ディレクトリ: ${dirs.join(', ')}`);
  if ((p.autoStartCount ?? 0) > 0) lines.push(`  自動起動数: ${p.autoStartCount} (取り込み時は 0 に無効化されます)`);
  const auto = p.autoSendOnIdle;
  if (auto && (auto.enabled || auto.prompt)) {
    lines.push(`  待機時の自動送信: ${auto.enabled ? '有効→取り込み時は無効化されます' : '無効'} ${quoteForReview(auto.prompt)}`);
  }
  if ((p.initialCommands ?? []).length > 0) {
    lines.push(`  起動直後に送信: ${p.initialCommands.map(quoteForReview).join(', ')}`);
  }
  const flags = [];
  if (p.resumeOnStart) flags.push('resumeOnStart');
  if (p.autoChcp) flags.push('autoChcp');
  if (flags.length > 0) lines.push(`  オプション: ${flags.join(', ')}`);
  return lines.join('\n');
}

function describeMcpServerForReview(s) {
  const lines = [`${quoteForReview(s.name)}  (${s.type ?? 'stdio'})`];
  if (s.command) lines.push(`  実行: ${quoteForReview(s.command)} ${(s.args ?? []).map(quoteForReview).join(' ')}`.trimEnd());
  if (s.url) lines.push(`  URL: ${quoteForReview(s.url)}`);
  const pairs = (m) => Object.entries(m ?? {}).map(([k, v]) => `${quoteForReview(k)}=${quoteForReview(v)}`).join(', ');
  if (s.env && Object.keys(s.env).length > 0) lines.push(`  環境変数: ${pairs(s.env)}`);
  if (s.headers && Object.keys(s.headers).length > 0) lines.push(`  ヘッダー: ${pairs(s.headers)}`);
  if (s.skipTlsVerify) lines.push('  TLS 証明書の検証: 無効');
  if (s.autoStart) lines.push('  自動起動: 有効 (取り込み時は無効化されます)');
  return lines.join('\n');
}

// spec: command-import-export - both operate on 「コマンドを管理...」の作業
// コピー(まだOKでコミットされていないローカル配列)であって、ライブの
// ProfilesStateには一切触れない。ダイアログがキャンセルされれば選択も
// インポートも他の編集もろとも破棄される(旧.NET版CommandManagerDialogの
// _entriesと同じ「作業コピー」設計 - 以前はトップレベルのツールバーボタンに
// なっていたためライブ状態に直接触れていたが、それだと「開く」で管理ダイア
// ログの外から差し替えたアクティブファイルとの役割衝突が紛らわしいという
// フィードバックを受けて元の配置へ戻した)。
function openManagerExportDialog(profiles) {
  if (profiles.length === 0) {
    alert('エクスポートするコマンドがありません。');
    return;
  }
  const back = () => renderCommandManagerDialog(profiles);
  const box = openModal('コマンドのエクスポート', back);
  const list = document.createElement('div');
  list.className = 'modal-list';
  const checkboxes = [];
  profiles.forEach((p, i) => {
    const row = document.createElement('div');
    row.className = 'modal-list-item';
    const cb = document.createElement('input');
    cb.type = 'checkbox';
    cb.checked = true;
    cb.dataset.index = String(i);
    const label = document.createElement('label');
    label.textContent = formatProfileRow(p);
    row.appendChild(cb);
    row.appendChild(label);
    list.appendChild(row);
    checkboxes.push(cb);
  });
  box.appendChild(list);

  const selectRow = document.createElement('div');
  selectRow.className = 'modal-select-row';
  const selectAllBtn = document.createElement('button');
  selectAllBtn.textContent = 'すべて選択';
  selectAllBtn.addEventListener('click', () => checkboxes.forEach((c) => { c.checked = true; }));
  const deselectAllBtn = document.createElement('button');
  deselectAllBtn.textContent = 'すべて解除';
  deselectAllBtn.addEventListener('click', () => checkboxes.forEach((c) => { c.checked = false; }));
  selectRow.appendChild(selectAllBtn);
  selectRow.appendChild(deselectAllBtn);
  box.appendChild(selectRow);

  addModalActions(box, [
    { label: 'キャンセル', onClick: back },
    {
      label: 'OK', primary: true,
      onClick: async () => {
        const selected = checkboxes.filter((c) => c.checked).map((c) => profiles[Number(c.dataset.index)]);
        if (selected.length === 0) {
          // spec: "選択なしでOK" - stays open, doesn't proceed to the save dialog.
          alert('コマンドが選択されていません。');
          return;
        }
        const defaultFileName = `profiles-export-${new Date().toISOString().slice(0, 10)}.ammprofiles`;
        const path = await invoke('pick_export_save_path', { defaultFileName }).catch(() => null);
        if (!path) return; // user cancelled the native save dialog - keep the checklist open
        try {
          const count = await invoke('export_profiles_list_to_path', { path, profiles: selected });
          alert(`${count} 件のコマンドをエクスポートしました。`);
          back();
        } catch (err) {
          alert(`エクスポートに失敗しました。\n\n${err}`);
        }
      },
    },
  ]);
}

function openManagerImportDialog(profiles) {
  const back = () => renderCommandManagerDialog(profiles);
  (async () => {
    const path = await invoke('pick_import_open_path').catch(() => null);
    if (!path) return;

    let imported;
    try {
      imported = await invoke('preview_import_profiles', { path });
    } catch (err) {
      alert(`ファイルの読み込みに失敗しました。\n\n${err}`);
      return;
    }

    const existingNicknames = new Set(profiles.map((p) => (p.nickname ?? '').toLowerCase()).filter((n) => n));

    const box = openModal('コマンドのインポート', back);
    const list = document.createElement('div');
    list.className = 'modal-list';
    const checkboxes = [];
    imported.forEach((p, i) => {
      const row = document.createElement('div');
      row.className = 'modal-list-item';
      const cb = document.createElement('input');
      cb.type = 'checkbox';
      cb.checked = true;
      cb.dataset.index = String(i);
      const label = document.createElement('label');
      const nick = (p.nickname ?? '').toLowerCase();
      // spec: 重複マークの表示 - Nickname が既存のいずれかと大文字小文字を無視して
      // 一致する場合のみ(両者ともnicknameを持つ場合)。
      const dup = nick !== '' && existingNicknames.has(nick);
      label.style.whiteSpace = 'pre-wrap';
      label.textContent = describeProfileForReview(p) + (dup ? '  ⚠ 重複' : '');
      row.appendChild(cb);
      row.appendChild(label);
      list.appendChild(row);
      checkboxes.push(cb);
    });
    box.appendChild(list);

    const policyField = document.createElement('div');
    policyField.className = 'modal-field';
    const policyLabel = document.createElement('label');
    policyLabel.textContent = '重複時の扱い';
    policyField.appendChild(policyLabel);
    const policyRow = document.createElement('div');
    policyRow.className = 'modal-radio-row';
    let selectedPolicy = 'skip';
    for (const [value, text] of [['skip', 'スキップ'], ['rename', 'リネーム'], ['overwrite', '上書き']]) {
      const wrap = document.createElement('label');
      const radio = document.createElement('input');
      radio.type = 'radio';
      radio.name = 'import-policy';
      radio.value = value;
      radio.checked = value === 'skip';
      radio.addEventListener('change', () => { selectedPolicy = value; });
      wrap.appendChild(radio);
      wrap.appendChild(document.createTextNode(text));
      policyRow.appendChild(wrap);
    }
    policyField.appendChild(policyRow);
    box.appendChild(policyField);

    addModalActions(box, [
      { label: 'キャンセル', onClick: back },
      {
        label: 'OK', primary: true,
        onClick: async () => {
          const selected = checkboxes.filter((c) => c.checked).map((c) => imported[Number(c.dataset.index)]);
          const [merged, summary] = await invoke('merge_profiles_into_list', { existing: profiles, imported: selected, policy: selectedPolicy });
          alert(`${summary.added} 件追加、${summary.overwritten} 件上書き、${summary.skipped} 件スキップしました。

取り込んだコマンドの自動起動数と待機時の自動送信は無効にしてあります(内容を確認して、必要なら管理画面で有効にしてください)。`);
          renderCommandManagerDialog(merged);
        },
      },
    ]);
  })();
}

// spec: mcp-gateway's「AMM共通」インポート/エクスポート - command-import-
// exportのopenManagerExportDialog/openManagerImportDialogと同じ形。両方とも
// openMcpGatewayDialogの作業コピー(globalServers)だけを操作し、ライブの
// グローバル設定ファイルには一切触れない(OK/キャンセルいずれでもopenMcp
// GatewayDialogへ戻り、そこで改めて保存するかを選べる)。
function openMcpServerExportDialog(globalServers, fileServers) {
  if (globalServers.length === 0) {
    alert('エクスポートするサーバーがありません。');
    return;
  }
  const back = () => openMcpGatewayDialog(globalServers, fileServers);
  const box = openModal('AMM 共通 MCP サーバーのエクスポート', back);
  const list = document.createElement('div');
  list.className = 'modal-list';
  const checkboxes = [];
  globalServers.forEach((cfg, i) => {
    const row = document.createElement('div');
    row.className = 'modal-list-item';
    const cb = document.createElement('input');
    cb.type = 'checkbox';
    cb.checked = true;
    cb.dataset.index = String(i);
    const label = document.createElement('label');
    label.textContent = `[${cfg.name}]  ${cfg.command}${joinArgsDisplay(cfg.args)}`;
    row.appendChild(cb);
    row.appendChild(label);
    list.appendChild(row);
    checkboxes.push(cb);
  });
  box.appendChild(list);

  const selectRow = document.createElement('div');
  selectRow.className = 'modal-select-row';
  const selectAllBtn = document.createElement('button');
  selectAllBtn.textContent = 'すべて選択';
  selectAllBtn.addEventListener('click', () => checkboxes.forEach((c) => { c.checked = true; }));
  const deselectAllBtn = document.createElement('button');
  deselectAllBtn.textContent = 'すべて解除';
  deselectAllBtn.addEventListener('click', () => checkboxes.forEach((c) => { c.checked = false; }));
  selectRow.appendChild(selectAllBtn);
  selectRow.appendChild(deselectAllBtn);
  box.appendChild(selectRow);

  addModalActions(box, [
    { label: 'キャンセル', onClick: back },
    {
      label: 'OK', primary: true,
      onClick: async () => {
        const selected = checkboxes.filter((c) => c.checked).map((c) => globalServers[Number(c.dataset.index)]);
        if (selected.length === 0) {
          alert('サーバーが選択されていません。');
          return;
        }
        const defaultFileName = `mcp-servers-export-${new Date().toISOString().slice(0, 10)}.json`;
        const path = await invoke('pick_export_mcp_servers_path', { defaultFileName }).catch(() => null);
        if (!path) return;
        try {
          const count = await invoke('export_mcp_servers_to_path', { path, servers: selected });
          alert(`${count} 件のサーバーをエクスポートしました。`);
          back();
        } catch (err) {
          alert(`エクスポートに失敗しました。\n\n${err}`);
        }
      },
    },
  ]);
}

function openMcpServerImportDialog(globalServers, fileServers) {
  const back = () => openMcpGatewayDialog(globalServers, fileServers);
  (async () => {
    const path = await invoke('pick_import_mcp_servers_path').catch(() => null);
    if (!path) return;

    let imported;
    try {
      imported = await invoke('preview_import_mcp_servers', { path });
    } catch (err) {
      alert(`ファイルの読み込みに失敗しました。\n\n${err}`);
      return;
    }

    const existingNames = new Set(globalServers.map((s) => s.name.toLowerCase()));

    const box = openModal('AMM 共通 MCP サーバーのインポート', back);
    const list = document.createElement('div');
    list.className = 'modal-list';
    const checkboxes = [];
    imported.forEach((s, i) => {
      const row = document.createElement('div');
      row.className = 'modal-list-item';
      const cb = document.createElement('input');
      cb.type = 'checkbox';
      cb.checked = true;
      cb.dataset.index = String(i);
      const label = document.createElement('label');
      const dup = existingNames.has(s.name.toLowerCase());
      label.style.whiteSpace = 'pre-wrap';
      label.textContent = describeMcpServerForReview(s) + (dup ? '  ⚠ 重複' : '');
      row.appendChild(cb);
      row.appendChild(label);
      list.appendChild(row);
      checkboxes.push(cb);
    });
    box.appendChild(list);

    const policyField = document.createElement('div');
    policyField.className = 'modal-field';
    const policyLabel = document.createElement('label');
    policyLabel.textContent = '重複時の扱い';
    policyField.appendChild(policyLabel);
    const policyRow = document.createElement('div');
    policyRow.className = 'modal-radio-row';
    let selectedPolicy = 'skip';
    for (const [value, text] of [['skip', 'スキップ'], ['rename', 'リネーム'], ['overwrite', '上書き']]) {
      const wrap = document.createElement('label');
      const radio = document.createElement('input');
      radio.type = 'radio';
      radio.name = 'mcp-import-policy';
      radio.value = value;
      radio.checked = value === 'skip';
      radio.addEventListener('change', () => { selectedPolicy = value; });
      wrap.appendChild(radio);
      wrap.appendChild(document.createTextNode(text));
      policyRow.appendChild(wrap);
    }
    policyField.appendChild(policyRow);
    box.appendChild(policyField);

    addModalActions(box, [
      { label: 'キャンセル', onClick: back },
      {
        label: 'OK', primary: true,
        onClick: async () => {
          const selected = checkboxes.filter((c) => c.checked).map((c) => imported[Number(c.dataset.index)]);
          const [merged, summary] = await invoke('merge_mcp_servers_list', { existing: globalServers, imported: selected, policy: selectedPolicy });
          alert(`${summary.added} 件追加、${summary.overwritten} 件上書き、${summary.skipped} 件スキップしました。

取り込んだサーバーの自動起動は無効にしてあります(内容を確認して、必要なら有効にしてください)。`);
          openMcpGatewayDialog(merged, fileServers);
        },
      },
    ]);
  })();
}
