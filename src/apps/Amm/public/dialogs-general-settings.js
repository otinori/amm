// spec: 送信前のテキスト整形(連続空行をまとめる/コメント記号)・クイック
// 送信の登録内容・エディタ連携設定 - いずれもコマンドごとの設定からアプリ
// 全体設定へ変更(ユーザー要望: 送信前のテキスト整形は2026-08-04「共通入力欄
// ・エディタ連携のみ有効に」、クイック送信は同日「アプリ共通の設定で良い。
// ペイン毎の設定は不要とする」、エディタ連携設定は2026-08-05「アプリ全体で
// 良く、ペインごとに設定しなくても良い」)。エディタ連携設定はもともと
// design.md D2の時点でアプリ全体設定だった(get_editor_settings/
// set_editor_settings自体はプロファイル非依存)が、UI上は「AMM設定」という
// ペイン単位に見えるダイアログに置かれていて分かりにくかったため、ここへ
// 移設した。トップバーの新設「設定▶」ボタン(旧「設定▶」は「AI設定▶」に
// 改称)から呼ぶ。
async function openGeneralSettingsDialog() {
  const [settings, quickPrompts, editorSettings] = await Promise.all([
    invoke('get_format_settings').catch(() => ({ collapseBlankLines: true, commentPrefixes: ["'", '//'] })),
    invoke('get_quick_prompts').catch(() => []),
    invoke('get_editor_settings').catch(() => ({ editorMode: 'Associated', customEditorPath: '', postSendAction: 'Focus' })),
  ]);

  const box = openModal('全般設定');
  const hint = document.createElement('div');
  hint.className = 'modal-hint';
  hint.style.marginBottom = '10px';
  hint.textContent = '送信前のテキスト整形(連続空行/コメント記号)は共通入力欄・エディタ連携からの送信にのみ適用されます(クイック送信・プロンプト再送信・他CLIからのMCP経由送信・アイドル時自動送信には適用されません)。';
  box.appendChild(hint);

  const collapseBlankLinesCb = addModalCheckbox(box, '連続空行を 1 行にまとめる', settings.collapseBlankLines);
  const commentPrefixesInput = document.createElement('input');
  commentPrefixesInput.type = 'text';
  commentPrefixesInput.value = (settings.commentPrefixes ?? []).join(',');
  addModalField(box, 'コメント記号 (CSV)', commentPrefixesInput);

  const editorHeading = document.createElement('div');
  editorHeading.className = 'modal-group-title';
  editorHeading.textContent = 'エディタ連携';
  box.appendChild(editorHeading);

  const editorModeSelect = document.createElement('select');
  for (const [value, label] of [['Associated', '既定の関連付けアプリ'], ['Notepad', 'メモ帳'], ['Custom', 'カスタム...']]) {
    const opt = document.createElement('option');
    opt.value = value;
    opt.textContent = label;
    editorModeSelect.appendChild(opt);
  }
  editorModeSelect.value = editorSettings.editorMode ?? 'Associated';
  addModalField(box, '使用するエディタ', editorModeSelect);

  const customEditorWrap = document.createElement('div');
  customEditorWrap.style.cssText = 'display:flex; gap:6px;';
  const customEditorInput = document.createElement('input');
  customEditorInput.type = 'text';
  customEditorInput.value = editorSettings.customEditorPath ?? '';
  customEditorInput.style.flex = '1';
  const customEditorBrowseBtn = document.createElement('button');
  customEditorBrowseBtn.type = 'button';
  customEditorBrowseBtn.className = 'modal-btn';
  customEditorBrowseBtn.style.marginTop = '0';
  customEditorBrowseBtn.textContent = '...';
  customEditorBrowseBtn.addEventListener('click', async () => {
    const picked = await invoke('pick_editor_exe_path').catch(() => null);
    if (picked) customEditorInput.value = picked;
  });
  customEditorWrap.appendChild(customEditorInput);
  customEditorWrap.appendChild(customEditorBrowseBtn);
  addModalField(box, 'カスタムエディタのパス', customEditorWrap);

  const postSendActionSelect = document.createElement('select');
  for (const [value, label] of [['Focus', 'フォーカス'], ['Maximize', '最大化'], ['None', '何もしない']]) {
    const opt = document.createElement('option');
    opt.value = value;
    opt.textContent = label;
    postSendActionSelect.appendChild(opt);
  }
  postSendActionSelect.value = editorSettings.postSendAction ?? 'Focus';
  addModalField(box, '送信後アクション', postSendActionSelect);

  // spec: クイック送信 (右クリックメニュー) - simple add/remove-row editor,
  // 旧・コマンドごとの編集画面から移設した同じUIパターン。
  const quickPromptsHeading = document.createElement('div');
  quickPromptsHeading.className = 'modal-group-title';
  quickPromptsHeading.textContent = 'クイック送信 (右クリックメニュー、全ペイン共通)';
  box.appendChild(quickPromptsHeading);
  const quickPromptsList = document.createElement('div');
  quickPromptsList.className = 'modal-list';
  box.appendChild(quickPromptsList);
  const editableQuickPrompts = quickPrompts.map((q) => ({ label: q.label ?? '', prompt: q.prompt ?? '' }));
  function renderQuickPrompts() {
    quickPromptsList.innerHTML = '';
    editableQuickPrompts.forEach((qp, i) => {
      const row = document.createElement('div');
      row.className = 'modal-list-item';
      const labelInput = document.createElement('input');
      labelInput.type = 'text';
      labelInput.placeholder = 'Label';
      labelInput.value = qp.label;
      labelInput.style.width = '120px';
      labelInput.addEventListener('input', () => { qp.label = labelInput.value; });
      const promptInputEl = document.createElement('input');
      promptInputEl.type = 'text';
      promptInputEl.placeholder = 'Prompt';
      promptInputEl.value = qp.prompt;
      promptInputEl.style.flex = '1';
      promptInputEl.addEventListener('input', () => { qp.prompt = promptInputEl.value; });
      const removeBtn = document.createElement('button');
      removeBtn.textContent = '削除';
      removeBtn.addEventListener('click', () => { editableQuickPrompts.splice(i, 1); renderQuickPrompts(); });
      row.appendChild(labelInput);
      row.appendChild(promptInputEl);
      row.appendChild(removeBtn);
      quickPromptsList.appendChild(row);
    });
  }
  renderQuickPrompts();
  const addQuickPromptBtn = document.createElement('button');
  addQuickPromptBtn.className = 'modal-btn';
  addQuickPromptBtn.textContent = '行を追加';
  addQuickPromptBtn.addEventListener('click', () => { editableQuickPrompts.push({ label: '', prompt: '' }); renderQuickPrompts(); });
  box.appendChild(addQuickPromptBtn);

  addModalActions(box, [
    { label: 'キャンセル', onClick: closeModal },
    {
      label: 'OK', primary: true,
      onClick: async () => {
        closeModal();
        await invoke('set_format_settings', {
          settings: {
            collapseBlankLines: collapseBlankLinesCb.checked,
            commentPrefixes: commentPrefixesInput.value.split(',').map((s) => s.trim()).filter((s) => s.length > 0),
          },
        }).catch((err) => alert(`全般設定の更新に失敗しました。\n\n${err}`));
        await invoke('set_quick_prompts', {
          prompts: editableQuickPrompts.filter((q) => q.label || q.prompt),
        }).catch((err) => alert(`クイック送信の更新に失敗しました。\n\n${err}`));
        await invoke('set_editor_settings', {
          settings: {
            editorMode: editorModeSelect.value,
            customEditorPath: customEditorInput.value,
            postSendAction: postSendActionSelect.value,
          },
        }).catch((err) => alert(`エディタ連携設定の更新に失敗しました。\n\n${err}`));
      },
    },
  ]);
}
