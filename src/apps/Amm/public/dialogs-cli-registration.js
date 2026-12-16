// ---- mcp-server's "CLI設定ファイルへのMCPサーバ登録" UI (spec: McpRegistrationDialog
// port) - found entirely missing in the source-diff parity audit (tasks.md
// 8.6.17-b-2): hook_register/mcp_register/hook_unregister/mcp_unregister
// were fully implemented and unit-tested, but unreachable from the GUI -
// only a direct invoke() call (e.g. from a test script) could ever call
// them, so a user could not actually register amm-mcp.exe with any AI CLI
// without hand-editing that CLI's config file. Simplified vs. the .NET
// original: no per-row config-file-path display (would need 4 more
// command_path-style commands with little practical value over just
// showing registered/not), otherwise the same checkbox-per-CLI-per-kind
// (MCP tool server + hook) diff-and-apply flow.
const CLI_KINDS = [
  { kind: 'claudeCode', label: 'Claude Code' },
  { kind: 'codex', label: 'Codex' },
  { kind: 'copilotCli', label: 'Copilot CLI' },
  { kind: 'antigravity', label: 'Antigravity' },
];

async function openCliRegistrationDialog() {
  const exeInfo = await invoke('get_mcp_exe_path').catch(() => ({ path: '(unknown)', exists: false }));
  const [mcpStates, hookStates] = await Promise.all([
    Promise.all(CLI_KINDS.map((c) => invoke('mcp_registered_command', { kind: c.kind }).catch(() => null))),
    Promise.all(CLI_KINDS.map((c) => invoke('hook_registered_command', { kind: c.kind }).catch(() => null))),
  ]);

  const box = openModal('CLI への MCP / フック登録');

  const exeLabel = document.createElement('div');
  exeLabel.className = 'modal-hint';
  exeLabel.style.marginBottom = '10px';
  exeLabel.textContent = `amm-mcp.exe: ${exeInfo.path}${exeInfo.exists ? '' : '  (見つかりません)'}`;
  if (!exeInfo.exists) exeLabel.style.color = '#e57373';
  box.appendChild(exeLabel);

  function statusText(registeredCommand) {
    if (!registeredCommand) return '未登録';
    return registeredCommand.toLowerCase() === exeInfo.path.toLowerCase() ? '登録済' : '登録済 (パスが異なるため適用時に更新)';
  }

  const mcpTitle = document.createElement('div');
  mcpTitle.className = 'modal-group-title';
  mcpTitle.textContent = 'MCP サーバ登録 (AI からのツール呼び出し)';
  box.appendChild(mcpTitle);
  const mcpChecks = CLI_KINDS.map((c, i) => {
    const wrap = document.createElement('label');
    wrap.className = 'modal-radio-row';
    const cb = document.createElement('input');
    cb.type = 'checkbox';
    cb.checked = !!mcpStates[i];
    wrap.appendChild(cb);
    wrap.appendChild(document.createTextNode(`${c.label}  [${statusText(mcpStates[i])}]`));
    box.appendChild(wrap);
    return cb;
  });

  const hookTitle = document.createElement('div');
  hookTitle.className = 'modal-group-title';
  hookTitle.style.marginTop = '10px';
  hookTitle.textContent = 'フック登録 (応答完了・許可待ちの通知)';
  box.appendChild(hookTitle);
  const hookChecks = CLI_KINDS.map((c, i) => {
    const wrap = document.createElement('label');
    wrap.className = 'modal-radio-row';
    const cb = document.createElement('input');
    cb.type = 'checkbox';
    cb.checked = !!hookStates[i];
    wrap.appendChild(cb);
    wrap.appendChild(document.createTextNode(`${c.label} フック  [${statusText(hookStates[i])}]`));
    box.appendChild(wrap);
    return cb;
  });

  const hint = document.createElement('div');
  hint.className = 'modal-hint';
  hint.style.marginTop = '10px';
  hint.textContent = 'チェック = 登録 / チェック外し = 削除。対象はユーザー単位の設定ファイルです(プロジェクト単位ではありません)。CLI起動中の変更は次回起動から有効です。';
  box.appendChild(hint);

  addModalActions(box, [
    { label: 'キャンセル', onClick: closeModal },
    {
      label: '適用', primary: true,
      onClick: async () => {
        const results = [];
        for (let i = 0; i < CLI_KINDS.length; i++) {
          const { kind, label } = CLI_KINDS[i];
          const wasRegistered = !!mcpStates[i];
          const needsUpdate = wasRegistered && mcpStates[i].toLowerCase() !== exeInfo.path.toLowerCase();
          try {
            if (mcpChecks[i].checked) {
              if (!wasRegistered || needsUpdate) {
                await invoke('mcp_register', { kind });
                results.push(`${label}: ${wasRegistered ? 'パスを更新しました' : '登録しました'}`);
              }
            } else if (wasRegistered) {
              await invoke('mcp_unregister', { kind });
              results.push(`${label}: 削除しました`);
            }
          } catch (err) {
            results.push(`${label}: 失敗 — ${err}`);
          }
        }
        for (let i = 0; i < CLI_KINDS.length; i++) {
          const { kind, label } = CLI_KINDS[i];
          const wasRegistered = !!hookStates[i];
          const needsUpdate = wasRegistered && hookStates[i].toLowerCase() !== exeInfo.path.toLowerCase();
          try {
            if (hookChecks[i].checked) {
              if (!wasRegistered || needsUpdate) {
                await invoke('hook_register', { kind });
                results.push(`${label} フック: ${wasRegistered ? 'パスを更新しました' : '登録しました'}`);
              }
            } else if (wasRegistered) {
              await invoke('hook_unregister', { kind });
              results.push(`${label} フック: 削除しました`);
            }
          } catch (err) {
            results.push(`${label} フック: 失敗 — ${err}`);
          }
        }
        closeModal();
        alert(results.length > 0 ? results.join('\n') : '変更はありません。');
      },
    },
  ]);
}
