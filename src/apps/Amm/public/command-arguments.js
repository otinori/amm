// Shared argument format for command and MCP dialogs.

function joinArgsDisplay(args) {
  if (!args || args.length === 0) return '';
  return ' ' + args.map((a) => (a.includes(' ') ? `"${a}"` : a)).join(' ');
}

function splitArgsInput(text) {
  if (!text || !text.trim()) return [];
  const result = [];
  let sb = '';
  let inQuote = false;
  for (const c of text.trim()) {
    if (c === '"') { inQuote = !inQuote; continue; }
    if (c === ' ' && !inQuote) {
      if (sb.length > 0) { result.push(sb); sb = ''; }
      continue;
    }
    sb += c;
  }
  if (sb.length > 0) result.push(sb);
  return result;
}
