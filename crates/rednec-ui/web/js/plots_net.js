import { state, cx } from './state.js';
import { logMessage, downloadBlob } from './console.js';

export function drawPolar() {
  if (!state.paneVisibility.plots) return;
  const c = document.getElementById('polar-canvas');
  if (!c) return;
  c.width = c.clientWidth || 300;
  c.height = c.clientHeight || 170;
  const g = c.getContext('2d');
  g.fillStyle = '#0b0a0a';
  g.fillRect(0, 0, c.width, c.height);
  const cx0 = c.width / 2, cy = c.height / 2, R = Math.min(cx0, cy) * 0.84;
  g.strokeStyle = '#3b271e';
  for (let k = 1; k <= 3; k++) {
    g.beginPath();
    g.arc(cx0, cy, R * k / 3, 0, Math.PI * 2);
    g.stroke();
  }
  if (!state.lastFarField) return;
  const cut = state.lastFarField.points.filter(p => Math.abs(p.phi_deg) < 1e-3);
  const maxG = state.lastFarField.peak_gain_dbi || 0, minG = maxG - 30;
  g.strokeStyle = '#dc2626';
  g.lineWidth = 2;
  g.beginPath();
  cut.forEach((pt, idx) => {
    const r = R * Math.max(0, Math.min(1, (pt.gain_total_dbi - minG) / 30));
    const a = pt.theta_deg * Math.PI / 180;
    const x = cx0 + r * Math.sin(a), y = cy - r * Math.cos(a);
    if (idx === 0) g.moveTo(x, y); else g.lineTo(x, y);
  });
  g.stroke();
}

export function drawSmith() {
  if (!state.paneVisibility.plots) return;
  const c = document.getElementById('smith-canvas');
  if (!c) return;
  c.width = c.clientWidth || 300;
  c.height = c.clientHeight || 170;
  const g = c.getContext('2d');
  g.fillStyle = '#0b0a0a';
  g.fillRect(0, 0, c.width, c.height);
  const cx0 = c.width / 2, cy = c.height / 2, R = Math.min(cx0, cy) * 0.84;
  g.strokeStyle = '#583828';
  g.beginPath(); g.arc(cx0, cy, R, 0, Math.PI * 2); g.stroke();
  g.strokeStyle = '#3b271e';
  g.beginPath(); g.moveTo(cx0 - R, cy); g.lineTo(cx0 + R, cy); g.stroke();
  g.setLineDash([4, 3]);
  g.strokeStyle = '#c81414';
  g.beginPath(); g.arc(cx0, cy, R / 3, 0, Math.PI * 2); g.stroke();
  g.setLineDash([]);
  if (!state.lastSweep || !state.lastSweep.points.length) return;
  g.strokeStyle = '#f2e2c4';
  g.lineWidth = 2;
  g.beginPath();
  state.lastSweep.points.forEach((pt, idx) => {
    const gm = cx(pt.gamma);
    const x = cx0 + R * gm.re, y = cy - R * gm.im;
    if (idx === 0) g.moveTo(x, y); else g.lineTo(x, y);
  });
  g.stroke();
}

export function exportTouchstoneSnp() {
  if (!state.lastSParams || !state.lastTouchstone) {
    logMessage('warn', 'Extract S-parameters before exporting Touchstone');
    return;
  }
  const fname = `${(state.currentProject.name || 'antenna').replace(/[^a-zA-Z0-9_-]/g, '_')}.s${state.lastSParams.n_ports}p`;
  downloadBlob(fname, state.lastTouchstone, 'text/plain');
  logMessage('ok', `Exported ${fname}`);
}

export function selectNetCell(r, c) {
  state.selectedNetCell = [r, c];
  renderNetworkParams();
  if (state.lastSParams && state.lastSParams.points.length && r === c) {
    const n = state.lastSParams.n_ports;
    state.lastSweep = {
      z0_ohm: state.lastSParams.z0_ohms[r] || 50,
      points: state.lastSParams.points.map(p => ({ frequency_mhz: p.frequency_mhz, gamma: p.s_matrix[r * n + c] }))
    };
    drawSmith();
  }
}

export function drawSParamChart() {
  const c = document.getElementById('sparam-canvas');
  if (!c || !state.paneVisibility.networkParams) return;
  c.width = c.clientWidth || 300;
  c.height = c.clientHeight || 130;
  const g = c.getContext('2d');
  g.fillStyle = '#0b0a0a';
  g.fillRect(0, 0, c.width, c.height);
  const pad = 22, w = Math.max(10, c.width - pad * 2), h = Math.max(10, c.height - pad * 2);
  g.strokeStyle = '#3b271e';
  g.strokeRect(pad, pad, w, h);
  for (let db = -10; db >= -30; db -= 10) {
    const y = pad + h * ((-db) / 40);
    g.strokeStyle = 'rgba(59,39,30,0.5)';
    g.beginPath(); g.moveTo(pad, y); g.lineTo(pad + w, y); g.stroke();
  }
  if (!state.lastSParams || !state.lastSParams.points.length) return;
  const pts = state.lastSParams.points, n = state.lastSParams.n_ports;
  const [sr, sc] = state.selectedNetCell;
  const idx = sr * n + sc;
  const fMin = pts[0].frequency_mhz, fMax = pts[pts.length - 1].frequency_mhz, fSpan = Math.max(1e-6, fMax - fMin);
  g.strokeStyle = '#dc2626';
  g.lineWidth = 2;
  g.beginPath();
  pts.forEach((p, k) => {
    const s = cx(p.s_matrix[idx]);
    const db = Math.max(-40, Math.min(0, 20 * Math.log10(Math.max(1e-9, Math.hypot(s.re, s.im)))));
    const x = pts.length === 1 ? pad + w * 0.5 : pad + w * ((p.frequency_mhz - fMin) / fSpan);
    const y = pad + h * ((-db) / 40);
    if (k === 0) g.moveTo(x, y); else g.lineTo(x, y);
    g.fillStyle = '#f2e2c4';
    g.fillRect(x - 2, y - 2, 4, 4);
  });
  g.stroke();
  g.fillStyle = '#9c8366';
  g.font = '10px ui-monospace, monospace';
  g.fillText(`S${sr + 1}${sc + 1} (0 to -40 dB)`, pad + 4, pad + 11);
}

export function renderNetworkParams() {
  const wrap = document.getElementById('net-matrix-container');
  const expBtn = document.getElementById('btn-export-snp');
  if (expBtn) expBtn.disabled = !state.lastSParams;
  if (!wrap) return;
  if (!state.lastSParams || !state.lastSParams.points.length) {
    wrap.innerHTML = '<div class="tree-empty">Run S-Params to compute N&times;N matrix</div>';
    const hl = document.getElementById('net-health-lbl');
    if (hl) hl.textContent = 'Passivity: --';
    drawSParamChart();
    return;
  }
  const mType = document.getElementById('net-matrix-type')?.value || 's';
  const fmt = document.getElementById('net-display-fmt')?.value || 'db_deg';
  const fIdx = Math.max(0, Math.min(state.lastSParams.points.length - 1, Number(document.getElementById('net-freq-idx')?.value) || 0));
  const pt = state.lastSParams.points[fIdx];
  const n = state.lastSParams.n_ports;
  const mat = mType === 'z' ? pt.z_matrix : (mType === 'y' ? pt.y_matrix : pt.s_matrix);
  const prefix = mType.toUpperCase();
  let maxColPwr = 0, maxRecip = 0;
  for (let j = 0; j < n; j++) {
    let colP = 0;
    for (let i = 0; i < n; i++) {
      const s = cx(pt.s_matrix[i * n + j]);
      colP += s.re * s.re + s.im * s.im;
      if (i < j) {
        const st = cx(pt.s_matrix[j * n + i]);
        maxRecip = Math.max(maxRecip, Math.hypot(s.re - st.re, s.im - st.im));
      }
    }
    maxColPwr = Math.max(maxColPwr, colP);
  }
  const hl = document.getElementById('net-health-lbl');
  if (hl) hl.textContent = `Pass: ${maxColPwr <= 1.001 ? 'OK' : 'WARN'} (${maxColPwr.toFixed(2)}) · Recip: ${maxRecip.toExponential(1)}`;
  const sl = document.getElementById('net-selected-lbl');
  if (sl) sl.textContent = `Trace: ${prefix}${state.selectedNetCell[0] + 1}${state.selectedNetCell[1] + 1} @ ${pt.frequency_mhz.toFixed(1)} MHz`;
  const table = document.createElement('table');
  table.className = 'net-matrix';
  const thead = document.createElement('thead');
  const htr = document.createElement('tr');
  htr.appendChild(document.createElement('th'));
  for (let c = 0; c < n; c++) {
    const th = document.createElement('th');
    th.title = state.lastSParams.port_names[c] || `P${c + 1}`;
    th.textContent = `P${c + 1}`;
    htr.appendChild(th);
  }
  thead.appendChild(htr);
  table.appendChild(thead);
  const tbody = document.createElement('tbody');
  for (let r = 0; r < n; r++) {
    const tr = document.createElement('tr');
    const rth = document.createElement('th');
    rth.title = state.lastSParams.port_names[r] || `P${r + 1}`;
    rth.textContent = `P${r + 1}`;
    tr.appendChild(rth);
    for (let c = 0; c < n; c++) {
      const val = cx(mat[r * n + c]);
      const mag = Math.hypot(val.re, val.im);
      const ang = Math.atan2(val.im, val.re) * 180 / Math.PI;
      const db = 20 * Math.log10(Math.max(1e-9, mag));
      let topTxt, subTxt;
      if (fmt === 'db_deg') { topTxt = mType === 's' ? `${db.toFixed(1)} dB` : `${mag.toFixed(2)}`; subTxt = `${ang.toFixed(0)}°`; }
      else if (fmt === 'mag_deg') { topTxt = mag < 0.01 ? mag.toExponential(1) : mag.toFixed(3); subTxt = `${ang.toFixed(0)}°`; }
      else { topTxt = `${val.re.toFixed(2)}`; subTxt = `${val.im >= 0 ? '+' : '-'}j${Math.abs(val.im).toFixed(2)}`; }
      const heat = mType === 's' ? Math.max(0, Math.min(1, (db + 40) / 40)) : Math.min(1, Math.log10(1 + mag) / 3);
      const td = document.createElement('td');
      if (state.selectedNetCell[0] === r && state.selectedNetCell[1] === c) td.className = 'selected-cell';
      td.style.background = `rgba(200, 20, 20, ${(0.08 + 0.52 * heat).toFixed(2)})`;
      td.title = `${prefix}${r + 1}${c + 1} = ${val.re.toFixed(4)} ${val.im >= 0 ? '+' : '-'} j${Math.abs(val.im).toFixed(4)}`;
      td.innerHTML = `<span class="net-cell-val">${topTxt}</span><span class="net-cell-sub">${subTxt}</span>`;
      td.addEventListener('click', () => selectNetCell(r, c));
      tr.appendChild(td);
    }
    tbody.appendChild(tr);
  }
  table.appendChild(tbody);
  wrap.innerHTML = '';
  wrap.appendChild(table);
  drawSParamChart();
}
