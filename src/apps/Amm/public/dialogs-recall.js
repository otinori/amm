// context-recall (openspec: add-context-recall-and-launcher).
// 記録: 共通入力欄の送信ごとに (profile, slot) 付きで1件(ブロードキャストも1件)。
// 表示: Ctrl+Shift+L の「文脈の復元」ダイアログ = ペイン別の目的/現在地/次の一手
// (規則ベース要約・外部送信なし) + 手動ゴールメモ + 全ペイン横断タイムライン。

const recallSlotCounters = {};
function nextRecallSlot(profileName) {
  const key = profileName ?? '(ad-hoc)';
  recallSlotCounters[key] = (recallSlotCounters[key] ?? 0) + 1;
  return recallSlotCounters[key];
}

function recordInstruction(targetPanes, text) {
  if (!text || !text.trim() || !targetPanes?.length) return;
  const first = targetPanes[0];
  invoke('recall_record', {
    profile: first.profileName ?? null,
    slot: first.slot ?? 0,
    nickname: first.nickname ?? null,
    targets: targetPanes.map((p) => p.label),
    text,
  }).catch(() => {});
}

// ゴールメモをペインタイトルのツールチップに表示する。
async function refreshGoalTooltip(pane) {
  try {
    const groups = await invoke('recall_groups');
    const g = groups.find((x) => x.profile === (pane.profileName ?? '(ad-hoc)') && x.slot === pane.slot);
    const textEl = pane.el.querySelector('.pane-title-text');
    if (textEl) textEl.title = g?.goal ? `ゴール: ${g.goal}` : '';
  } catch (_) { /* ignore */ }
}

function formatRecallTime(ts) {
  const d = new Date(ts * 1000);
  const p = (n) => String(n).padStart(2, '0');
  return `${d.getMonth() + 1}/${d.getDate()} ${p(d.getHours())}:${p(d.getMinutes())}`;
}

async function openRecallDialog() {
  const box = openModal('文脈の復元（どのペインで何を指示したか）');
  box.style.maxWidth = '820px';
  const groups = await invoke('recall_groups').catch(() => []);
  const timeline = await invoke('recall_timeline', { profile: null, limit: 200 }).catch(() => []);

  const h1 = document.createElement('div');
  h1.className = 'modal-title';
  h1.textContent = 'ペイン別: 目的 / 現在地 / 次の一手';
  box.appendChild(h1);
  if (groups.length === 0) {
    const empty = document.createElement('div');
    empty.textContent = 'まだ記録された指示がありません。';
    box.appendChild(empty);
  }
  for (const g of groups) {
    const card = document.createElement('div');
    card.className = 'modal-field';
    const head = document.createElement('div');
    head.textContent = `${g.profile} #${g.slot}（${g.summary.instruction_count}件 / 最終 ${formatRecallTime(g.last_ts)}）`;
    head.style.fontWeight = 'bold';
    card.appendChild(head);
    for (const [label, value] of [['目的', g.summary.purpose], ['現在地', g.summary.current], ['次の一手', g.summary.next]]) {
      const row = document.createElement('div');
      row.textContent = `${label}: ${value}`;
      card.appendChild(row);
    }
    const goal = document.createElement('input');
    goal.type = 'text';
    goal.placeholder = 'ゴールメモ（手動。空にすると削除）';
    goal.value = g.goal ?? '';
    goal.addEventListener('change', async () => {
      await invoke('recall_set_goal', { profile: g.profile, slot: g.slot, text: goal.value }).catch(() => {});
      panes.filter((p) => (p.profileName ?? '(ad-hoc)') === g.profile && p.slot === g.slot).forEach(refreshGoalTooltip);
    });
    card.appendChild(goal);
    box.appendChild(card);
  }

  const h2 = document.createElement('div');
  h2.className = 'modal-title';
  h2.textContent = '全ペイン横断タイムライン（新しい順）';
  box.appendChild(h2);
  const filter = document.createElement('select');
  const all = document.createElement('option');
  all.value = '';
  all.textContent = 'すべてのプロファイル';
  filter.appendChild(all);
  [...new Set(timeline.map((r) => r.profile))].forEach((name) => {
    const o = document.createElement('option');
    o.value = name;
    o.textContent = name;
    filter.appendChild(o);
  });
  box.appendChild(filter);
  const list = document.createElement('div');
  list.style.maxHeight = '260px';
  list.style.overflowY = 'auto';
  box.appendChild(list);
  const render = () => {
    list.textContent = '';
    for (const r of timeline.filter((x) => !filter.value || x.profile === filter.value)) {
      const row = document.createElement('div');
      row.style.cursor = 'pointer';
      const dest = r.targets.length > 1 ? `全${r.targets.length}ペイン` : (r.targets[0] ?? '');
      const firstLine = r.text.split('\n')[0];
      row.textContent = `${formatRecallTime(r.ts)} [${r.profile} #${r.slot} → ${dest}] ${firstLine}`;
      row.title = r.text;
      // 行クリックで該当ペインへフォーカス（生存していれば）
      row.addEventListener('click', () => {
        const pane = panes.find((p) => (p.profileName ?? '(ad-hoc)') === r.profile && p.slot === r.slot && p.state !== 'Stopped');
        if (pane) {
          closeModal();
          bringToFront(pane);
          setActivePane(pane);
          pane.term.focus();
        }
      });
      list.appendChild(row);
    }
  };
  filter.addEventListener('change', render);
  render();

  addModalActions(box, [
    {
      label: '全ログ削除',
      onClick: async () => {
        if (await confirmDialog('指示ログ・ゴールメモ・要約キャッシュをすべて削除します。よろしいですか？')) {
          await invoke('recall_clear_all').catch(() => {});
          closeModal();
        }
      },
    },
    { label: '閉じる', onClick: closeModal },
  ]);
}

document.addEventListener('keydown', (e) => {
  if (e.key === 'L' && e.ctrlKey && e.shiftKey) {
    e.preventDefault();
    openRecallDialog();
  }
});
