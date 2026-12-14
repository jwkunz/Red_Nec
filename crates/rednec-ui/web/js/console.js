let onCollapseResize = null;

export function initConsole(resizeCb) {
  onCollapseResize = resizeCb || null;
  document.getElementById('btn-clear-messages')?.addEventListener('click', clearMessages);
  document.getElementById('btn-console-toggle')?.addEventListener('click', toggleConsoleCollapse);
}

export function logMessage(level, text) {
  const log = document.getElementById('messages-log');
  if (log) {
    const ts = new Date().toLocaleTimeString([], { hour12: false });
    const div = document.createElement('div');
    div.className = 'msg-entry';
    div.innerHTML = `<span class="msg-ts">[${ts}]</span><span class="msg-lvl-${level}">${String(text).replace(/</g, '&lt;')}</span>`;
    log.appendChild(div);
    log.scrollTop = log.scrollHeight;
  }
  const st = document.getElementById('status-text');
  if (st) st.textContent = text;
}

export function clearMessages() {
  const log = document.getElementById('messages-log');
  if (log) log.innerHTML = '';
}

export function toggleConsoleCollapse() {
  const sh = document.getElementById('app-shell');
  if (!sh) return;
  const collapsed = sh.classList.toggle('console-collapsed');
  const btn = document.getElementById('btn-console-toggle');
  if (btn) btn.textContent = collapsed ? 'Expand' : 'Minimize';
  if (onCollapseResize) requestAnimationFrame(onCollapseResize);
}

export function downloadBlob(filename, content, mime) {
  const blob = new Blob([content], { type: mime });
  const a = document.createElement('a');
  a.href = URL.createObjectURL(blob);
  a.download = filename;
  a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 1000);
}
