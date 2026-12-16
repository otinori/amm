// spec: pane-management's「コマンドタイプ」タブ(ユーザー要望) - 1件のコマンド
// タイププリセットの追加・編集フォーム。openCommandTemplateDialogと似た構造
// だが対象は型プリセットのフィールドのみ(名前/Nickname/作業ディレクトリ/
// クイック送信/アイドル時自動送信等は「コマンド」インスタンス固有の情報で
// プリセットには含まれない)。keyは既存プリセット編集時は変更不可(他の
// コード(profile.rsのinfer_command_type/default_title_bar_color_for_type等)
// やprofiles.amm上の既存コマンドのcommandTypeがこのkey文字列を参照している
// ため、リネームすると既存の紐付けが壊れる)。
function openCommandTypeEditDialog(existing, isAddMode, onSave, onCancel, checkKeyConflict) {
  const cancel = onCancel ?? closeModal;
  const initial = existing ? JSON.parse(JSON.stringify(existing)) : {
    key: '', label: '', executable: '', args: [], outputEncoding: 'UTF-8', autoChcp: false,
    waitPatterns: ['[>]\\s*$'], sendLineByLine: false, selectWorkingDirOnStart: false,
    promptNewNameOnCommandAdd: false, titleBarColor: null,
  };
  const box = openModal(isAddMode ? 'コマンドタイプ追加' : 'コマンドタイプ編集', cancel);

  const keyInput = document.createElement('input');
  keyInput.type = 'text';
  keyInput.value = initial.key;
  keyInput.disabled = !isAddMode;
  addModalField(box, 'キー (内部識別子、既存プリセットは変更不可) *', keyInput);

  const labelInput = document.createElement('input');
  labelInput.type = 'text';
  labelInput.value = initial.label;
  addModalField(box, '表示名 (Label) *', labelInput);

  const executableInput = document.createElement('input');
  executableInput.type = 'text';
  executableInput.value = initial.executable;
  addModalField(box, '実行ファイル (Executable) *', executableInput);

  const argsInput = document.createElement('input');
  argsInput.type = 'text';
  argsInput.value = (initial.args ?? []).join(' ');
  addModalField(box, '引数 (スペース区切り)', argsInput);

  const outputEncodingInput = document.createElement('input');
  outputEncodingInput.type = 'text';
  outputEncodingInput.value = initial.outputEncoding ?? 'UTF-8';
  addModalField(box, '出力エンコーディング', outputEncodingInput);

  const autoChcpCb = addModalCheckbox(box, 'AutoChcp (起動直後に chcp 65001)', initial.autoChcp);

  const waitPatternsArea = document.createElement('textarea');
  waitPatternsArea.style.minHeight = '60px';
  waitPatternsArea.value = (initial.waitPatterns ?? []).join('\n');
  addModalField(box, 'wait パターン (1行1正規表現)', waitPatternsArea);

  const sendLineByLineCb = addModalCheckbox(box, 'マルチライン送信時、行ごとに個別の改行を送る (AI CLI 向け)', initial.sendLineByLine);
  const templateCb = addModalCheckbox(box, 'この設定をテンプレートに新しいコマンドを追加する (起動時に作業ディレクトリ・新しい名前を確認)', initial.selectWorkingDirOnStart || initial.promptNewNameOnCommandAdd);

  const titleColorWrap = document.createElement('div');
  titleColorWrap.style.cssText = 'display:flex; gap:6px; align-items:center;';
  const titleColorInput = document.createElement('input');
  titleColorInput.type = 'color';
  let titleBarColorValue = initial.titleBarColor ?? null;
  titleColorInput.value = titleBarColorValue ?? '#2d2d34';
  titleColorInput.addEventListener('input', () => { titleBarColorValue = titleColorInput.value; });
  const titleColorResetBtn = document.createElement('button');
  titleColorResetBtn.type = 'button';
  titleColorResetBtn.className = 'modal-btn';
  titleColorResetBtn.style.marginTop = '0';
  titleColorResetBtn.textContent = '既定に戻す';
  titleColorResetBtn.addEventListener('click', () => { titleBarColorValue = null; titleColorInput.value = '#2d2d34'; });
  titleColorWrap.appendChild(titleColorInput);
  titleColorWrap.appendChild(titleColorResetBtn);
  addModalField(box, 'タイトルバー色', titleColorWrap);

  addModalActions(box, [
    { label: 'キャンセル', onClick: cancel },
    {
      label: 'OK', primary: true,
      onClick: () => {
        const key = keyInput.value.trim();
        if (!key) { alert('キーは必須です。'); return; }
        if (!labelInput.value.trim()) { alert('表示名は必須です。'); return; }
        if (!executableInput.value.trim()) { alert('実行ファイルは必須です。'); return; }
        if (isAddMode && checkKeyConflict && checkKeyConflict(key)) {
          alert(`同じキーのコマンドタイプが既に存在します: ${key}`);
          return;
        }
        onSave({
          key,
          label: labelInput.value.trim(),
          executable: executableInput.value.trim(),
          args: splitArgsInput(argsInput.value),
          outputEncoding: outputEncodingInput.value.trim() || 'UTF-8',
          autoChcp: autoChcpCb.checked,
          waitPatterns: waitPatternsArea.value.split(/\r?\n/).map((s) => s.trim()).filter((s) => s.length > 0),
          sendLineByLine: sendLineByLineCb.checked,
          selectWorkingDirOnStart: templateCb.checked,
          promptNewNameOnCommandAdd: templateCb.checked,
          titleBarColor: titleBarColorValue,
        });
      },
    },
  ]);
}

// spec: CommandManagerDialog - 追加/編集/削除/並べ替えを working copy 上で
// 行い、OK で親側(ProfilesState)へコミットする(反映はメモリ上のみ - この
// 移植では command-import-export のエクスポート/インポートは既に独立した
// ツールバーボタンとして実装済みのため、CommandManagerDialog 自身の
// Import/Export ボタンは統合しない、意図的なスコープ整理として
// PARITY-AUDIT.md に記録)。
async function openCommandManagerDialog() {
  const profiles = (await invoke('list_profiles').catch(() => [])).map((p) => JSON.parse(JSON.stringify(p)));
  // spec: pane-management's「コマンドタイプ」タブ(ユーザー要望) - 編集用の
  // working copy はcachedCommandTypePresets(起動時にget_command_type_presets
  // で解決済み)のディープコピーから始める。OKで確定するまでは既存の「コマ
  // ンド」タブと同じくメモリ上のみの変更。
  const presets = JSON.parse(JSON.stringify(cachedCommandTypePresets ?? []));
  renderCommandManagerDialog(profiles, presets, 'commands');
}

// spec: pane-management - 「コマンド」(File>開くで切り替わる.ammファイルの
// 内容)と「コマンドタイプ」(アプリ全体設定、profile.rs::command_type_
// presets_file)はタブで切り替える1つのダイアログにまとめる(ユーザー要望)。
// 両タブとも working copy 上で編集し、ダイアログ下部のOKボタン1つで両方まとめて
// コミットする(コマンド: commit_profiles、コマンドタイプ: set_command_type_
// presets)。
function renderCommandManagerDialog(profiles, presets, activeTab) {
  const box = openModal('コマンドを管理');

  const tabBar = document.createElement('div');
  tabBar.className = 'modal-tab-bar';
  const tabs = [['commands', 'コマンド'], ['types', 'コマンドタイプ']];
  for (const [id, label] of tabs) {
    const tabBtn = document.createElement('button');
    tabBtn.className = 'modal-tab' + (id === activeTab ? ' active' : '');
    tabBtn.textContent = label;
    tabBtn.addEventListener('click', () => renderCommandManagerDialog(profiles, presets, id));
    tabBar.appendChild(tabBtn);
  }
  box.appendChild(tabBar);

  if (activeTab === 'types') {
    renderCommandTypesTab(box, profiles, presets);
  } else {
    renderCommandsTab(box, profiles, presets);
  }
}

function renderCommandsTab(box, profiles, presets) {
  const list = document.createElement('div');
  list.className = 'modal-list';
  profiles.forEach((p, i) => {
    const row = document.createElement('div');
    row.className = 'modal-list-item';
    const label = document.createElement('label');
    label.style.flex = '1';
    label.textContent = `[${p.commandType}]  ${p.name}  —  ${p.executable} ${(p.args ?? []).join(' ')}`;
    row.appendChild(label);
    const mkBtn = (text, onClick) => {
      const b = document.createElement('button');
      b.textContent = text;
      b.addEventListener('click', onClick);
      row.appendChild(b);
    };
    mkBtn('編集...', () => {
      closeModal();
      openCommandTemplateDialog(p, false, (updated) => {
        const next = profiles.slice();
        next[i] = updated;
        renderCommandManagerDialog(next, presets, 'commands');
      }, () => renderCommandManagerDialog(profiles, presets, 'commands'),
      (name) => profiles.some((other, j) => j !== i && other.name.toLowerCase() === name.toLowerCase()));
    });
    mkBtn('削除', async () => {
      if (!(await confirmDialog(`コマンド「${p.name}」を削除しますか?\n\n(OK 押下までは確定しません。キャンセルで削除を取り消せます。)`))) return;
      const next = profiles.slice();
      next.splice(i, 1);
      renderCommandManagerDialog(next, presets, 'commands');
    });
    mkBtn('↑', () => {
      if (i === 0) return;
      const next = profiles.slice();
      [next[i - 1], next[i]] = [next[i], next[i - 1]];
      renderCommandManagerDialog(next, presets, 'commands');
    });
    mkBtn('↓', () => {
      if (i === profiles.length - 1) return;
      const next = profiles.slice();
      [next[i], next[i + 1]] = [next[i + 1], next[i]];
      renderCommandManagerDialog(next, presets, 'commands');
    });
    list.appendChild(row);
  });
  box.appendChild(list);

  const addBtn = document.createElement('button');
  addBtn.className = 'modal-btn';
  addBtn.textContent = '追加...';
  addBtn.addEventListener('click', () => {
    closeModal();
    openCommandAddDialog((created) => {
      renderCommandManagerDialog([...profiles, created], presets, 'commands');
    }, () => renderCommandManagerDialog(profiles, presets, 'commands'),
    (name) => profiles.some((p) => p.name.toLowerCase() === name.toLowerCase()));
  });
  box.appendChild(addBtn);

  const exportBtn = document.createElement('button');
  exportBtn.className = 'modal-btn';
  exportBtn.textContent = 'エクスポート...';
  exportBtn.addEventListener('click', () => { closeModal(); openManagerExportDialog(profiles); });
  box.appendChild(exportBtn);

  const importBtn = document.createElement('button');
  importBtn.className = 'modal-btn';
  importBtn.textContent = 'インポート...';
  importBtn.addEventListener('click', () => { closeModal(); openManagerImportDialog(profiles); });
  box.appendChild(importBtn);

  renderCommandManagerFooter(box, profiles, presets);
}

// spec: pane-management's「コマンドタイプ」タブ本体(ユーザー要望) - 各プリ
// セットの編集・削除・追加、既定値への一括リセットを提供する。「コマンド」
// タブと同じ working-copy パターン(OK確定まではメモリ上のみ)。
function renderCommandTypesTab(box, profiles, presets) {
  const hint = document.createElement('div');
  hint.className = 'modal-hint';
  hint.style.marginBottom = '10px';
  hint.textContent = '「コマンド追加」画面でコマンドタイプを選んだ際に自動入力される初期値です。ここでの変更はどの「コマンド」ファイルを開いていても共通で適用されます。';
  box.appendChild(hint);

  const list = document.createElement('div');
  list.className = 'modal-list';
  presets.forEach((preset, i) => {
    const row = document.createElement('div');
    row.className = 'modal-list-item';
    const label = document.createElement('label');
    label.style.flex = '1';
    label.textContent = `[${preset.key}]  ${preset.label}  —  ${preset.executable} ${(preset.args ?? []).join(' ')}`;
    row.appendChild(label);
    const mkBtn = (text, onClick) => {
      const b = document.createElement('button');
      b.textContent = text;
      b.addEventListener('click', onClick);
      row.appendChild(b);
    };
    mkBtn('編集...', () => {
      closeModal();
      openCommandTypeEditDialog(preset, false, (updated) => {
        const next = presets.slice();
        next[i] = updated;
        renderCommandManagerDialog(profiles, next, 'types');
      }, () => renderCommandManagerDialog(profiles, presets, 'types'));
    });
    mkBtn('削除', async () => {
      if (!(await confirmDialog(`コマンドタイプ「${preset.label}」を削除しますか?\n\n(OK 押下までは確定しません。キャンセルで削除を取り消せます。)`))) return;
      const next = presets.slice();
      next.splice(i, 1);
      renderCommandManagerDialog(profiles, next, 'types');
    });
    list.appendChild(row);
  });
  box.appendChild(list);

  const addBtn = document.createElement('button');
  addBtn.className = 'modal-btn';
  addBtn.textContent = '追加...';
  addBtn.addEventListener('click', () => {
    closeModal();
    openCommandTypeEditDialog(null, true, (created) => {
      renderCommandManagerDialog(profiles, [...presets, created], 'types');
    }, () => renderCommandManagerDialog(profiles, presets, 'types'),
    (key) => presets.some((p) => p.key.toLowerCase() === key.toLowerCase()));
  });
  box.appendChild(addBtn);

  const resetBtn = document.createElement('button');
  resetBtn.className = 'modal-btn';
  resetBtn.textContent = '既定値に戻す';
  resetBtn.addEventListener('click', async () => {
    if (!(await confirmDialog('コマンドタイプを既定値に戻しますか?(現在の編集内容は失われます。OK 押下まで確定しません)'))) return;
    const defaults = await invoke('reset_command_type_presets').catch(() => presets);
    renderCommandManagerDialog(profiles, defaults, 'types');
  });
  box.appendChild(resetBtn);

  renderCommandManagerFooter(box, profiles, presets);
}

// spec: pane-management - 「コマンド」「コマンドタイプ」両タブ共通のOK/
// キャンセル。OKで両working copyを同時にコミットする(コマンド:
// commit_profiles、コマンドタイプ: set_command_type_presets)。コマンドタイプ
// は保存成功後にcachedCommandTypePresets(pane-layout.js)もその場で更新し、
// 次に開くコマンド追加画面等へ再起動なしで反映する。
function renderCommandManagerFooter(box, profiles, presets) {
  addModalActions(box, [
    { label: 'キャンセル', onClick: closeModal },
    {
      label: 'OK', primary: true,
      onClick: async () => {
        await invoke('commit_profiles', { profiles }).catch(() => {});
        try {
          await invoke('set_command_type_presets', { presets });
          cachedCommandTypePresets = presets;
        } catch (err) {
          alert(`コマンドタイプの保存に失敗しました。\n\n${err}`);
        }
        closeModal();
      },
    },
  ]);
}

// spec: AmmSettingsDialog - CloseProhibited(コマンドごと)を編集し、確定後に
// AMMファイルへ書き戻すかどうか確認する。連続空行をまとめる/コメント記号
// (2026-08-04)・エディタ連携設定(2026-08-05、ユーザー要望:「エディタ連携:
// 使用するエディタ」「カスタムエディタのパス」「送信後アクション」はアプリ
// 全体で良く、ペインごとに設定しなくても良い」)はいずれもアプリ全体設定へ
// 移動済み(「設定▶全般設定...」)。残る項目(クローズ禁止)はそのペインに
// 紐づいたコマンド固有の設定そのものなので、「AMM設定」から「コマンド設定」
// へ改称した(ユーザー要望、2026-08-05)。システムメニュー「コマンド設定…」
// から呼ぶ。
async function openCommandSettingsDialog(pane) {
  if (!pane?.profileName) {
    alert('このペインには紐付いたプロファイルがありません。');
    return;
  }
  const profiles = await invoke('list_profiles').catch(() => []);
  const profile = profiles.find((p) => p.name === pane.profileName);
  if (!profile) return;

  const box = openModal(`コマンド設定 — ${profile.name}`);
  const closeProhibitedCb = addModalCheckbox(box, 'クローズ禁止', profile.closeProhibited);

  addModalActions(box, [
    { label: 'キャンセル', onClick: closeModal },
    {
      label: 'OK', primary: true,
      onClick: async () => {
        closeModal();
        const persist = await confirmDialog('AMM ファイルへ保存しますか?\n(キャンセルするとメモリ上のみの変更になります)');
        await invoke('update_profile_settings', {
          profileName: profile.name,
          closeProhibited: closeProhibitedCb.checked,
          persist,
        }).catch((err) => alert(`コマンド設定の更新に失敗しました。\n\n${err}`));
      },
    },
  ]);
}
