// ---- profile-schema's CommandTemplateDialog / CommandManagerDialog /
// AmmSettingsDialog (spec: profile-schema's "コマンド追加テンプレートと
// per-command 編集ダイアログ") ----

// Port of SessionProfileLoader.CommandTemplates - only the "behavior"
// fields ApplyTypePreset actually copies (executable/args/outputEncoding/
// autoChcp/waitPatterns/sendLineByLine/selectWorkingDirOnStart/
// promptNewNameOnCommandAdd). name/nickname/workingDirectory/quickPrompts
// are deliberately NOT part of a preset (matches the .NET original's own
// comment: "名前 / Nickname / 作業ディレクトリ / クイック送信は保持します").
// newlineMode/useBracketedPaste were dropped entirely (fix-unwired-profile-
// settings): newlineMode was dead in the .NET original too (no reader
// found anywhere), and bracketed-paste sending was never implemented in
// this port, so the field only ever recorded a setting nothing acted on.
// Note: the .NET template array also has an "Antigravity" entry, but it
// has no CommandType assigned so it's unreachable from this same dropdown
// in the .NET original too (the dropdown is keyed by the CommandType enum,
// which has no Antigravity value) - not ported here for that reason,
// tracked in PARITY-AUDIT.md.
// titleBarColor defaults let panes for different CLI tools be told apart at
// a glance when several are tiled at once (user request) - Cmd/PowerShell
// keep the neutral default (null = no override).
//
// spec: pane-management's「コマンドタイプ」タブ(ユーザー要望、2026-08-03) -
// 型プリセット自体はもうJSにハードコードせず、Rust側(profile.rs::
// load_command_type_presets、File>開くで切り替わるprofiles.ammとは独立した
// アプリ全体設定)から取得したcachedCommandTypePresets(events-integration.js
// の起動IIFEでget_command_type_presetsにより解決、pane-layout.js側で宣言)を
// そのまま使う。Rust側は起動時プラットフォーム(#[cfg(windows)]/#[cfg(not
// (windows))])に応じた既定値を、ファイル未作成なら返す。
function commandTypePresets() {
  const presets = {};
  for (const p of cachedCommandTypePresets ?? []) presets[p.key] = p;
  return presets;
}
function commandTypeLabels() {
  const labels = (cachedCommandTypePresets ?? []).map((p) => [p.key, p.label]);
  labels.push(['Other', 'その他']);
  return labels;
}
const FONT_SIZE_OPTIONS = [[null, '(既定)'], [20, '極大 (20px)'], [16, '大 (16px)'], [13, '中 (13px)'], [11, '小 (11px)'], [9, '極小 (9px)']];

function defaultSessionProfile() {
  return {
    name: '', commandType: 'Other', executable: '', args: [], resumeOnStart: false,
    outputEncoding: 'UTF-8', autoChcp: false, waitPatterns: ['[>]\\s*$'], workingDirectory: null,
    ctrlCCopyOnSelection: false, initialCommands: [], sessionLog: false,
    theme: null, closeOnExit: false, autoStartCount: 0, closeProhibited: false,
    windowGeometry: [], nickname: null, sendLineByLine: false,
    selectWorkingDirOnStart: false, promptNewNameOnCommandAdd: false,
    autoSendOnIdle: { enabled: false, prompt: '', delayMs: 3000 }, fontSize: null, titleBarColor: null,
  };
}

// spec: pane-management - 「コマンド追加」は最初にコマンドタイプだけを選ばせ
// てから編集画面へ進む2段階フロー(ユーザー要望: 種類を選ぶ前から全項目が
// 見えていると分かりにくい)。選んだ型のプリセットを事前適用した状態で
// openCommandTemplateDialog(isAddMode=true)へ渡すので、以降の編集画面自体は
// 「型変更時にプリセットを適用する」既存ロジックと完全に同じ土台を使う
// (二重実装にしない)。
// spec: pane-management - 選んだ型の初期値をdefaultSessionProfile()へ適用する
// 共通ロジック(次へ/編集ボタン・追加ボタンの両方で使う、二重実装にしない)。
function applyCommandTypePreset(profile, typeValue) {
  const preset = commandTypePresets()[typeValue];
  profile.commandType = typeValue;
  if (preset) {
    profile.executable = preset.executable;
    profile.args = preset.args;
    profile.outputEncoding = preset.outputEncoding;
    profile.autoChcp = preset.autoChcp;
    profile.waitPatterns = preset.waitPatterns;
    profile.sendLineByLine = preset.sendLineByLine;
    profile.selectWorkingDirOnStart = preset.selectWorkingDirOnStart;
    profile.promptNewNameOnCommandAdd = preset.promptNewNameOnCommandAdd;
    profile.titleBarColor = preset.titleBarColor;
  }
  return profile;
}

// spec: pane-management - 直前に選んだコマンドタイプを記憶し、次回この画面を
// 開いたときに選択済みの状態にする(ユーザー要望)。
const LAST_COMMAND_TYPE_STORAGE_KEY = 'amm-last-command-type';

// spec: pane-management - 「コマンド追加」フロー(ユーザー要望、2026-08-04):
// 以前は [種類を選択] → (「追加」クリック後に) [作業ディレクトリ選択] →
// [新しい名前/タイトルバー色] の3画面構成だったが、「種類を選ぶ前から全項目
// が見えていると分かりにくい」との当初方針とは逆に、今度は「作業ディレクトリ
// を選んでから種類・名前・タイトルバー色をまとめて確認したい」との要望を
// 受け、作業ディレクトリ選択を必ず最初に行い、そのあとに種類・名前・タイトル
// バー色を1画面に統合して表示する構成へ変更した。フォルダ選択をキャンセルし
// た場合はまだ何もモーダルを開いていないので、呼び出し元のcancel(コマンド
// 管理ダイアログへ戻る等)をそのまま呼んで抜ける。「編集...」ボタンは維持し、
// 実行ファイル/引数/waitパターン等まで調整したい場合の従来のフル編集画面
// (openCommandTemplateDialog)へ、選んだ種類・名前・タイトルバー色・作業
// ディレクトリを引き継いだ状態で遷移する。
async function openCommandAddDialog(onSave, onCancel, checkNameConflict) {
  const cancel = onCancel ?? closeModal;
  const picked = await invoke('pick_folder').catch(() => null);
  if (!picked) { cancel(); return; }
  const existing = await invoke('list_profiles').catch(() => []);

  const box = openModal('コマンド追加', cancel);
  // spec: pane-management - 項目が種類/名前/タイトルバー色の3つだけなので、
  // 全項目入りの編集ダイアログと同じ幅は横に長すぎるとの指摘(ユーザー報告)。
  box.classList.add('modal-box-narrow');
  const hint = document.createElement('div');
  hint.className = 'modal-hint';
  hint.style.marginBottom = '10px';
  hint.textContent = '種類を選ぶと、実行ファイルや wait パターンなどの初期値が自動入力されます(タイトルバー色もその種類の既定色に更新されます)。「編集...」で内容を確認・調整してから追加、「追加」でこのまま追加してすぐに起動できます。';
  box.appendChild(hint);

  const typeSelect = document.createElement('select');
  for (const [value, label] of commandTypeLabels()) {
    const opt = document.createElement('option');
    opt.value = value;
    opt.textContent = label;
    typeSelect.appendChild(opt);
  }
  const lastType = localStorage.getItem(LAST_COMMAND_TYPE_STORAGE_KEY);
  if (lastType && commandTypeLabels().some(([v]) => v === lastType)) typeSelect.value = lastType;
  addModalField(box, 'コマンドタイプ', typeSelect);

  const nameInput = document.createElement('input');
  nameInput.type = 'text';
  const typeLabelFor = (value) => commandTypeLabels().find(([v]) => v === value)?.[1] ?? value;
  nameInput.value = basenameOfPath(picked) || typeLabelFor(typeSelect.value);
  addModalField(box, '名前', nameInput);

  // spec: pane-management's titleBarColor - askNewCommandName と同じ
  // パターン(色ピッカー + 既定に戻すボタン)。種類変更のたびにその種類の
  // 既定色へ更新する(ユーザーが手で選んだ色を上書きしてしまう懸念より、
  // 「種類を選ぶと初期値が自動入力される」という一貫した挙動を優先)。
  const titleColorWrap = document.createElement('div');
  titleColorWrap.style.cssText = 'display:flex; gap:6px; align-items:center;';
  const titleColorInput = document.createElement('input');
  titleColorInput.type = 'color';
  let titleBarColorValue = commandTypePresets()[typeSelect.value]?.titleBarColor ?? null;
  titleColorInput.value = titleBarColorValue ?? '#2d2d34';
  titleColorInput.addEventListener('input', () => { titleBarColorValue = titleColorInput.value; });
  const titleColorResetBtn = document.createElement('button');
  titleColorResetBtn.type = 'button';
  titleColorResetBtn.className = 'modal-btn';
  titleColorResetBtn.style.marginTop = '0';
  titleColorResetBtn.textContent = '既定に戻す';
  titleColorResetBtn.addEventListener('click', () => {
    titleBarColorValue = commandTypePresets()[typeSelect.value]?.titleBarColor ?? null;
    titleColorInput.value = titleBarColorValue ?? '#2d2d34';
  });
  titleColorWrap.appendChild(titleColorInput);
  titleColorWrap.appendChild(titleColorResetBtn);
  addModalField(box, 'タイトルバー色', titleColorWrap);

  typeSelect.addEventListener('change', () => {
    localStorage.setItem(LAST_COMMAND_TYPE_STORAGE_KEY, typeSelect.value);
    titleBarColorValue = commandTypePresets()[typeSelect.value]?.titleBarColor ?? null;
    titleColorInput.value = titleBarColorValue ?? '#2d2d34';
  });

  const warn = document.createElement('div');
  warn.style.color = '#d18616';
  warn.style.marginTop = '-6px';
  warn.style.marginBottom = '10px';
  warn.style.display = 'none';
  box.appendChild(warn);

  const buildProfile = () => {
    const name = nameInput.value.trim();
    const profile = applyCommandTypePreset(defaultSessionProfile(), typeSelect.value);
    profile.name = name;
    profile.nickname = normalizeNickname(name);
    profile.workingDirectory = picked;
    profile.titleBarColor = titleBarColorValue;
    // spec: launchProfileFromMenuの複製ロジックと同じ規約 - 「テンプレートから
    // 生成された側」はもうテンプレートではないので両フラグをfalseにする。
    profile.selectWorkingDirOnStart = false;
    profile.promptNewNameOnCommandAdd = false;
    return { name, profile };
  };

  // spec: pane-management - ボタン配置は右から「追加」「編集...」「キャンセ
  // ル」、「追加」を primary(青色)にする(ユーザー要望、従来のボタン順序を
  // 維持)。addModalActionsは配列の並び順どおり左から描画するので、配列は
  // 左から キャンセル/編集.../追加 の順。
  addModalActions(box, [
    { label: 'キャンセル', onClick: cancel },
    {
      label: '編集...',
      onClick: () => {
        localStorage.setItem(LAST_COMMAND_TYPE_STORAGE_KEY, typeSelect.value);
        const { profile } = buildProfile();
        openCommandTemplateDialog(profile, true, onSave, onCancel, checkNameConflict);
      },
    },
    {
      label: '追加', primary: true,
      onClick: () => {
        localStorage.setItem(LAST_COMMAND_TYPE_STORAGE_KEY, typeSelect.value);
        const { name, profile } = buildProfile();
        if (!name) { warn.textContent = '名前を入力してください。'; warn.style.display = ''; return; }
        if (existing.some((p) => p.name.toLowerCase() === name.toLowerCase()) || (checkNameConflict && checkNameConflict(name))) {
          warn.textContent = `同名のコマンドが既に存在します: ${name}`;
          warn.style.display = '';
          return;
        }
        // spec: pane-management - 「追加」ボタンでの追加は、その場ですぐ使い
        // たいという意図が明確なため、追加に成功したらそのまま起動する
        // (ユーザー要望)。「編集...」ボタン経由(openCommandTemplateDialog
        // のOK)はこのフラグを渡さない - 内容を確認・調整してから追加する
        // 意図の方なので、従来通り追加のみ。
        closeModal();
        onSave(profile, { launch: true });
      },
    },
  ]);
  nameInput.focus();
  nameInput.select();
}

function openCommandTemplateDialog(existing, isAddMode, onSave, onCancel, checkNameConflict) {
  // spec: found via live CDP testing (phase 8.2) - Cancel used to always
  // fall through to the generic closeModal, which loses the caller's own
  // modal (e.g. CommandManagerDialog's list) entirely rather than
  // returning to it, since this port's modal shell is a single-overlay
  // singleton. Defaults to closeModal for standalone callers.
  const cancel = onCancel ?? closeModal;
  const initial = existing ? JSON.parse(JSON.stringify(existing)) : defaultSessionProfile();
  const box = openModal(isAddMode ? 'コマンド追加' : 'コマンド編集', cancel);

  const typeSelect = document.createElement('select');
  for (const [value, label] of commandTypeLabels()) {
    const opt = document.createElement('option');
    opt.value = value;
    opt.textContent = label;
    typeSelect.appendChild(opt);
  }
  typeSelect.value = commandTypePresets()[initial.commandType] ? initial.commandType : 'Other';

  // spec: pane-management - 設定項目を意味のあるまとまり(基本情報/起動時の
  // 挙動/入出力/見た目/クイック送信/アイドル時自動送信)へグループ化
  // (ユーザー要望: 「設定項目の並び順がよくわからない」)。
  const basicHeading = document.createElement('div');
  basicHeading.className = 'modal-group-title';
  basicHeading.textContent = '基本情報';
  box.appendChild(basicHeading);
  addModalField(box, 'コマンドタイプ', typeSelect);

  const nameInput = document.createElement('input');
  nameInput.type = 'text';
  nameInput.value = initial.name;
  addModalField(box, '名前 (Name) *', nameInput);

  // spec: 「名前(Name)」はamm内でこのコマンドを識別・表示するための名前
  // (プロファイル一覧・各種メニュー・profiles.amm上のキー、重複不可)。
  // 「Nickname」はMCP経由でこのコマンドから起動したペインを送信先として
  // 指定する際の宛先名(mcp.rsのregister_participant/send_message)で、
  // 未設定ならName、重複してもよい(同じNicknameのペインが複数生存している
  // 場合はインスタンス番号で区別される) - Nameのすぐ後ろへ移動
  // (ユーザー要望)。
  const nicknameInput = document.createElement('input');
  nicknameInput.type = 'text';
  nicknameInput.value = initial.nickname ?? '';
  addModalField(box, 'Nickname (MCP 送信先名、任意)', nicknameInput);

  const executableInput = document.createElement('input');
  executableInput.type = 'text';
  executableInput.value = initial.executable;
  addModalField(box, '実行ファイル (Executable) *', executableInput);

  const argsInput = document.createElement('input');
  argsInput.type = 'text';
  argsInput.value = (initial.args ?? []).join(' ');
  addModalField(box, '引数 (スペース区切り)', argsInput);

  const workingDirWrap = document.createElement('div');
  workingDirWrap.style.cssText = 'display:flex; gap:6px;';
  const workingDirInput = document.createElement('input');
  workingDirInput.type = 'text';
  workingDirInput.value = initial.workingDirectory ?? '';
  workingDirInput.style.flex = '1';
  const browseBtn = document.createElement('button');
  browseBtn.type = 'button';
  browseBtn.className = 'modal-btn';
  browseBtn.style.marginTop = '0';
  browseBtn.textContent = '...';
  browseBtn.addEventListener('click', async () => {
    const picked = await invoke('pick_folder').catch(() => null);
    if (picked) workingDirInput.value = picked;
  });
  workingDirWrap.appendChild(workingDirInput);
  workingDirWrap.appendChild(browseBtn);
  addModalField(box, '作業ディレクトリ', workingDirWrap);

  // spec: 「起動時に作業ディレクトリを選択する」(selectWorkingDirOnStart)と
  // 「コマンド追加時に新しい名前を入力する」(promptNewNameOnCommandAdd)は
  // 全プリセットで常に同じ値のペアとして扱われていた(ClaudeCode/Codex/
  // CopilotCliは両方true、Cmd/PowerShell/Zshは両方false)ため、1つのチェック
  // ボックスへ統合(ユーザー要望)。「テンプレートから新規追加」する起動時に
  // 作業ディレクトリを聞き、続けて新しい名前を聞いてこのプロファイルを複製
  // する、という一連の挙動を1つの意味単位として扱う(launchProfileFromMenu
  // 参照)。Rust側のスキーマ自体は2フィールドのまま(他のコード経路が個別に
  // 参照するため)、このダイアログでの入力欄だけを統合する。
  const launchHeading = document.createElement('div');
  launchHeading.className = 'modal-group-title';
  launchHeading.textContent = '起動時の挙動';
  box.appendChild(launchHeading);
  const templateCb = addModalCheckbox(box, 'この設定をテンプレートに新しいコマンドを追加する (起動時に作業ディレクトリ・新しい名前を確認)', initial.selectWorkingDirOnStart || initial.promptNewNameOnCommandAdd);
  const resumeOnStartCb = addModalCheckbox(box, '起動時にセッションを復帰する (claude/copilot=--resume, codex=resume)', initial.resumeOnStart);
  const autoStartCountInput = addModalNumberField(box, '起動時自動生成数', initial.autoStartCount ?? 0, { min: 0, max: 16 });
  const closeProhibitedCb = addModalCheckbox(box, 'クローズ禁止', initial.closeProhibited);

  const ioHeading = document.createElement('div');
  ioHeading.className = 'modal-group-title';
  ioHeading.textContent = '入出力';
  box.appendChild(ioHeading);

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
  // spec: 連続空行をまとめる/コメント記号は、コマンドごとの設定からアプリ
  // 全体設定へ変更(ユーザー要望、2026-08-04) - 「設定▶全般設定...」へ移動。

  const appearanceHeading = document.createElement('div');
  appearanceHeading.className = 'modal-group-title';
  appearanceHeading.textContent = '見た目';
  box.appendChild(appearanceHeading);

  const fontSizeSelect = document.createElement('select');
  for (const [value, label] of FONT_SIZE_OPTIONS) {
    const opt = document.createElement('option');
    opt.value = value === null ? '' : String(value);
    opt.textContent = label;
    fontSizeSelect.appendChild(opt);
  }
  fontSizeSelect.value = initial.fontSize == null ? '' : String(initial.fontSize);
  addModalField(box, 'フォントサイズ', fontSizeSelect);

  // spec: pane-management's titleBarColor - <input type=color> always has
  // *some* value (browsers default to black), so "no override" is tracked
  // separately in titleBarColorValue rather than inferred from the input.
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

  // spec: クイック送信 (右クリックメニュー) - コマンドごとの設定からアプリ
  // 全体設定へ変更(ユーザー要望、2026-08-04) - 「設定▶全般設定...」へ移動。

  const autoSendHeading = document.createElement('div');
  autoSendHeading.className = 'modal-group-title';
  autoSendHeading.textContent = 'アイドル時自動送信 (AI 向け)';
  box.appendChild(autoSendHeading);
  const autoSendEnabledCb = addModalCheckbox(box, 'アイドル時(ToolUse なし)に自動送信する', initial.autoSendOnIdle?.enabled);
  const autoSendPromptArea = document.createElement('textarea');
  autoSendPromptArea.style.minHeight = '60px';
  autoSendPromptArea.value = initial.autoSendOnIdle?.prompt ?? '';
  addModalField(box, '送信プロンプト', autoSendPromptArea);
  const autoSendDelayInput = addModalNumberField(box, '遅延時間(秒、0=即時)', Math.round((initial.autoSendOnIdle?.delayMs ?? 3000) / 1000), { min: 0, max: 60 });

  const hint = document.createElement('div');
  hint.className = 'modal-hint';
  hint.textContent = '※ Theme / InitialCommands / SessionLog / CtrlCCopyOnSelection / CloseOnExit / WindowGeometry はこのダイアログでは編集できません。必要なら profiles.amm を直接編集してください。';
  box.appendChild(hint);

  let appliedType = typeSelect.value;
  typeSelect.addEventListener('change', async () => {
    const preset = commandTypePresets()[typeSelect.value];
    if (!preset) { appliedType = typeSelect.value; return; } // その他: プリセットなし
    const hasContent = (executableInput.value.trim() && executableInput.value.trim() !== preset.executable) || argsInput.value.trim() || waitPatternsArea.value.trim();
    if (hasContent) {
      const label = commandTypeLabels().find(([v]) => v === typeSelect.value)?.[1] ?? typeSelect.value;
      const ok = await confirmDialog(`「${label}」の既定設定を適用します。\n実行ファイル / 引数 / wait パターンなどが上書きされます。\n(名前 / Nickname / 作業ディレクトリ / クイック送信は保持します)\n\n続行しますか？`);
      if (!ok) { typeSelect.value = appliedType; return; }
    }
    executableInput.value = preset.executable;
    argsInput.value = preset.args.join(' ');
    outputEncodingInput.value = preset.outputEncoding;
    autoChcpCb.checked = preset.autoChcp;
    waitPatternsArea.value = preset.waitPatterns.join('\n');
    sendLineByLineCb.checked = preset.sendLineByLine;
    templateCb.checked = preset.selectWorkingDirOnStart || preset.promptNewNameOnCommandAdd;
    titleBarColorValue = preset.titleBarColor ?? null;
    titleColorInput.value = titleBarColorValue ?? '#2d2d34';
    appliedType = typeSelect.value;
  });

  addModalActions(box, [
    { label: 'キャンセル', onClick: cancel },
    {
      label: 'OK', primary: true,
      onClick: () => {
        if (!nameInput.value.trim()) { alert('名前 (Name) は必須です。'); return; }
        if (!executableInput.value.trim()) { alert('実行ファイル (Executable) は必須です。'); return; }
        // spec: profile-schema「コマンド追加・編集ダイアログでの名前重複時の
        // 入力保持」- 重複チェックは(呼び出し元のonSave内ではなく)ここで
        // closeModal より前に行う。入力済みドラフトを破棄せずこのダイアログに
        // 留まるため。
        if (checkNameConflict && checkNameConflict(nameInput.value.trim())) {
          alert(`同名のコマンドが既に存在します: ${nameInput.value.trim()}`);
          return;
        }
        const autoStartCount = Math.min(16, Math.max(0, parseInt(autoStartCountInput.value, 10) || 0));
        const delaySeconds = Math.min(60, Math.max(0, parseInt(autoSendDelayInput.value, 10) || 0));
        const result = {
          // spec: フィールドを収集しないこのダイアログ経由の保存で、profiles.amm
          // の他フィールド(将来拡張分含む)を失わないよう、defaultSessionProfile()
          // ではなく既存プロファイルの生JSON(initial)を土台にする(.NET原本は
          // BuildProfile()で新規POCOを組み立てるため未収集フィールドを既定値へ
          // 戻してしまう既知の挙動があるが、意図的な改善として保持する側を
          // 採用 - PARITY-AUDIT.md参照)。追加モードでは initial は
          // defaultSessionProfile() 相当なので同じ式で両モードをカバーできる。
          ...initial,
          name: nameInput.value.trim(),
          commandType: typeSelect.value,
          executable: executableInput.value.trim(),
          args: splitArgsInput(argsInput.value),
          workingDirectory: workingDirInput.value.trim() || null,
          outputEncoding: outputEncodingInput.value.trim() || 'UTF-8',
          autoChcp: autoChcpCb.checked,
          waitPatterns: waitPatternsArea.value.split(/\r?\n/).map((s) => s.trim()).filter((s) => s.length > 0),
          autoStartCount,
          closeProhibited: closeProhibitedCb.checked,
          // spec: Nickname 正規化 (EscapeNickname) - #/空白/制御文字を '_' へ、
          // 連続圧縮・前後除去、空なら null。SessionProfile 側は入力をそのまま
          // 保持するだけなので、正規化はここで簡易実装する。
          nickname: normalizeNickname(nicknameInput.value),
          sendLineByLine: sendLineByLineCb.checked,
          selectWorkingDirOnStart: templateCb.checked,
          resumeOnStart: resumeOnStartCb.checked,
          promptNewNameOnCommandAdd: templateCb.checked,
          fontSize: fontSizeSelect.value === '' ? null : parseInt(fontSizeSelect.value, 10),
          titleBarColor: titleBarColorValue,
          // windowGeometry/theme/initialCommands/sessionLog/ctrlCCopyOnSelection/
          // closeOnExit and any unknown forward-compat keys all come from the
          // ...initial spread above unchanged, since this dialog doesn't collect them.
          // quickPromptsはコマンドごとの設定からアプリ全体設定へ変更済み
          // (ユーザー要望2026-08-04) - ここでは扱わない。
          autoSendOnIdle: { enabled: autoSendEnabledCb.checked, prompt: autoSendPromptArea.value, delayMs: delaySeconds * 1000 },
        };
        closeModal();
        onSave(result);
      },
    },
  ]);
}

function normalizeNickname(raw) {
  if (!raw || !raw.trim()) return null;
  let result = '';
  let pendingUnderscore = false;
  for (const ch of raw.trim()) {
    if (ch === '#' || /\s/.test(ch)) {
      pendingUnderscore = result.length > 0;
      continue;
    }
    if (pendingUnderscore) { result += '_'; pendingUnderscore = false; }
    result += ch;
  }
  return result.length === 0 ? null : result;
}

// spec: pane-management - 「コマンド」ボタンのメニュー(btn-command-menu、
// events-integration.js)から直接コマンドを追加する導線(ユーザー要望: 「コマ
// ンドを管理...」を経由しないと新規追加できないのが分かりにくい)。ダイアログ
// 自体はCommandManagerDialogの「追加...」ボタンと同じopenCommandTemplateDialog
// を再利用し、保存はadd_profile(反映はメモリ上のみ、他のプロファイル追加系
// コマンドと同じ convention - 永続化は別途「上書き保存」で行う)。
async function openQuickAddCommandDialog() {
  const existing = await invoke('list_profiles').catch(() => []);
  openCommandAddDialog(async (created, opts) => {
    try {
      await invoke('add_profile', { profile: created });
    } catch (err) {
      alert(`コマンドの追加に失敗しました。\n\n${err}`);
      return;
    }
    statusLine.textContent = `コマンド「${created.name}」を追加しました(「上書き保存」で .amm ファイルへ反映されます)。`;
    // spec: pane-management - 種類を選択画面の「追加」から来た場合は、追加した
    // コマンドをそのまま起動する(ユーザー要望)。
    if (opts?.launch) await launchProfilePane(created.name, created.workingDirectory);
  }, closeModal, (name) => existing.some((p) => p.name.toLowerCase() === name.toLowerCase()));
}
