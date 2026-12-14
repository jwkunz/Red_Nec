import { state, cx } from '../state.js';

const COLORS = ['#dc2626', '#f2e2c4', '#38bdf8', '#d89140', '#4ade80'];

function xmlEsc(s) {
  return String(s).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
}

export function extractCartesianData(cfg) {
  const metric = cfg.metric || 'swr';
  const scale = cfg.scale || 'linear';
  const portRow = Number(cfg.portRow) || 0;
  const portCol = Number(cfg.portCol) || 0;
  const series = [];
  let xLabel = 'Frequency (MHz)';
  let yLabel = '';

  if (metric === 'sparam' && state.lastSParams && state.lastSParams.points.length) {
    const n = state.lastSParams.n_ports;
    const r = Math.min(portRow, n - 1), c = Math.min(portCol, n - 1);
    const idx = r * n + c;
    const isDb = scale !== 'linear';
    yLabel = isDb ? `|S${r + 1}${c + 1}| (dB)` : `|S${r + 1}${c + 1}| (lin)`;
    series.push({
      name: `S${r + 1}${c + 1}`,
      color: COLORS[0],
      points: state.lastSParams.points.map(p => {
        const s = cx(p.s_matrix[idx]);
        const mag = Math.hypot(s.re, s.im);
        const y = isDb ? Math.max(-60, 20 * Math.log10(Math.max(1e-9, mag))) : mag;
        return { x: p.frequency_mhz, y };
      })
    });
  } else if (metric === 'swr') {
    yLabel = scale === 'db' ? 'Return Loss (dB)' : 'VSWR';
    if (state.lastSweep && state.lastSweep.points && state.lastSweep.points.length) {
      const isParam = state.lastSweep.points[0].param_value !== undefined;
      xLabel = isParam ? (state.lastSweep.param_name || 'Parameter') : 'Frequency (MHz)';
      series.push({
        name: scale === 'db' ? 'RL (dB)' : 'VSWR',
        color: COLORS[0],
        points: state.lastSweep.points.map(p => {
          const x = isParam ? p.param_value : p.frequency_mhz;
          const gm = cx(p.gamma || [0, 0]);
          const mag = Math.min(0.9999, Math.hypot(gm.re, gm.im));
          const swr = p.swr ?? ((1 + mag) / (1 - mag));
          const y = scale === 'db' ? Math.max(-60, 20 * Math.log10(Math.max(1e-9, mag))) : Math.min(20, swr);
          return { x, y };
        })
      });
    } else if (state.lastSParams && state.lastSParams.points.length) {
      const n = state.lastSParams.n_ports;
      const r = Math.min(portRow, n - 1);
      series.push({
        name: `P${r + 1} ${scale === 'db' ? '|Sii| dB' : 'VSWR'}`,
        color: COLORS[0],
        points: state.lastSParams.points.map(p => {
          const s = cx(p.s_matrix[r * n + r]);
          const mag = Math.min(0.9999, Math.hypot(s.re, s.im));
          const y = scale === 'db' ? Math.max(-60, 20 * Math.log10(Math.max(1e-9, mag))) : Math.min(20, (1 + mag) / (1 - mag));
          return { x: p.frequency_mhz, y };
        })
      });
    }
  } else if (metric === 'impedance') {
    yLabel = 'Impedance (Ω)';
    if (state.lastSweep && state.lastSweep.points && state.lastSweep.points.length && state.lastSweep.points[0].feedpoint_impedance) {
      const isParam = state.lastSweep.points[0].param_value !== undefined;
      xLabel = isParam ? (state.lastSweep.param_name || 'Parameter') : 'Frequency (MHz)';
      series.push({
        name: 'R (Ω)', color: COLORS[0],
        points: state.lastSweep.points.map(p => ({ x: isParam ? p.param_value : p.frequency_mhz, y: cx(p.feedpoint_impedance).re }))
      });
      series.push({
        name: 'X (Ω)', color: COLORS[2],
        points: state.lastSweep.points.map(p => ({ x: isParam ? p.param_value : p.frequency_mhz, y: cx(p.feedpoint_impedance).im }))
      });
    } else if (state.lastSParams && state.lastSParams.points.length) {
      const n = state.lastSParams.n_ports;
      const r = Math.min(portRow, n - 1), c = Math.min(portCol, n - 1);
      series.push({
        name: `Re(Z${r + 1}${c + 1})`, color: COLORS[0],
        points: state.lastSParams.points.map(p => ({ x: p.frequency_mhz, y: cx(p.z_matrix[r * n + c]).re }))
      });
      series.push({
        name: `Im(Z${r + 1}${c + 1})`, color: COLORS[2],
        points: state.lastSParams.points.map(p => ({ x: p.frequency_mhz, y: cx(p.z_matrix[r * n + c]).im }))
      });
    }
  } else if (metric === 'gain_cut' && state.lastFarField && state.lastFarField.points.length) {
    const isAz = (cfg.plane || 'el') === 'az';
    xLabel = isAz ? 'Azimuth φ (deg)' : 'Elevation θ (deg)';
    yLabel = scale === 'linear' ? 'Gain (linear)' : 'Gain (dBi)';
    const cut = isAz
      ? state.lastFarField.points.filter(p => Math.abs(p.theta_deg - 90) < 1e-3 || Math.abs(p.theta_deg - state.lastFarField.peak_theta_deg) < 1e-3)
      : state.lastFarField.points.filter(p => Math.abs(p.phi_deg) < 1e-3);
    const key = isAz ? 'phi_deg' : 'theta_deg';
    const sorted = [...cut].sort((a, b) => a[key] - b[key]);
    series.push({
      name: isAz ? 'Azimuth Gain' : 'Elevation Gain',
      color: COLORS[1],
      points: sorted.map(p => ({ x: p[key], y: scale === 'linear' ? Math.pow(10, p.gain_total_dbi / 10) : p.gain_total_dbi }))
    });
  }

  return { series: series.filter(s => s.points.length > 0), xLabel, yLabel };
}

function computeBounds(series) {
  let xMin = Infinity, xMax = -Infinity, yMin = Infinity, yMax = -Infinity;
  for (const s of series) {
    for (const p of s.points) {
      if (p.x < xMin) xMin = p.x;
      if (p.x > xMax) xMax = p.x;
      if (p.y < yMin) yMin = p.y;
      if (p.y > yMax) yMax = p.y;
    }
  }
  if (xMin === xMax) { xMin -= 1; xMax += 1; }
  if (yMin === yMax) { yMin -= 1; yMax += 1; }
  const yPad = (yMax - yMin) * 0.08;
  return { xMin, xMax, yMin: yMin - yPad, yMax: yMax + yPad };
}

export function renderCartesianCanvas(canvas, cfg, hoverPt) {
  const ctx = canvas.getContext('2d');
  const W = canvas.width, H = canvas.height;
  ctx.fillStyle = '#0a0909';
  ctx.fillRect(0, 0, W, H);

  const data = extractCartesianData(cfg);
  if (!data.series.length) {
    ctx.fillStyle = '#9c8366';
    ctx.font = '12px system-ui, sans-serif';
    ctx.textAlign = 'center';
    ctx.fillText('Run Solve, Sweep, or S-Params to populate chart', W / 2, H / 2);
    return { data, readout: 'No data' };
  }

  const padL = 52, padR = 14, padT = 14, padB = 30;
  const pw = Math.max(20, W - padL - padR), ph = Math.max(20, H - padT - padB);
  const b = computeBounds(data.series);
  const toX = x => padL + ((x - b.xMin) / (b.xMax - b.xMin)) * pw;
  const toY = y => padT + (1 - (y - b.yMin) / (b.yMax - b.yMin)) * ph;

  ctx.strokeStyle = '#3b271e';
  ctx.lineWidth = 1;
  ctx.strokeRect(padL, padT, pw, ph);

  ctx.font = '10px ui-monospace, SFMono-Regular, monospace';
  ctx.fillStyle = '#9c8366';
  for (let i = 0; i <= 4; i++) {
    const gy = padT + (ph * i) / 4;
    const yv = b.yMax - ((b.yMax - b.yMin) * i) / 4;
    ctx.strokeStyle = 'rgba(59,39,30,0.45)';
    ctx.beginPath(); ctx.moveTo(padL, gy); ctx.lineTo(padL + pw, gy); ctx.stroke();
    ctx.textAlign = 'right';
    ctx.fillText(Math.abs(yv) >= 100 ? yv.toFixed(0) : yv.toFixed(2), padL - 5, gy + 3);

    const gx = padL + (pw * i) / 4;
    const xv = b.xMin + ((b.xMax - b.xMin) * i) / 4;
    ctx.beginPath(); ctx.moveTo(gx, padT); ctx.lineTo(gx, padT + ph); ctx.stroke();
    ctx.textAlign = 'center';
    ctx.fillText(Math.abs(xv) >= 100 ? xv.toFixed(1) : xv.toFixed(3), gx, padT + ph + 13);
  }
  ctx.fillStyle = '#c8b69e';
  ctx.textAlign = 'center';
  ctx.fillText(data.xLabel, padL + pw / 2, H - 5);

  for (const s of data.series) {
    ctx.strokeStyle = s.color;
    ctx.lineWidth = 2;
    ctx.beginPath();
    s.points.forEach((p, idx) => {
      const px = toX(p.x), py = toY(p.y);
      if (idx === 0) ctx.moveTo(px, py); else ctx.lineTo(px, py);
    });
    ctx.stroke();
    ctx.fillStyle = s.color;
    for (const p of s.points) {
      ctx.beginPath();
      ctx.arc(toX(p.x), toY(p.y), 2.5, 0, Math.PI * 2);
      ctx.fill();
    }
  }

  let readout = `${data.yLabel}`;
  if (hoverPt && hoverPt.x >= padL && hoverPt.x <= padL + pw && hoverPt.y >= padT && hoverPt.y <= padT + ph) {
    const xTarget = b.xMin + ((hoverPt.x - padL) / pw) * (b.xMax - b.xMin);
    ctx.strokeStyle = 'rgba(242,226,196,0.45)';
    ctx.setLineDash([4, 3]);
    ctx.beginPath(); ctx.moveTo(hoverPt.x, padT); ctx.lineTo(hoverPt.x, padT + ph); ctx.stroke();
    ctx.setLineDash([]);
    const parts = [];
    for (const s of data.series) {
      let best = s.points[0], bestD = Infinity;
      for (const p of s.points) {
        const d = Math.abs(p.x - xTarget);
        if (d < bestD) { bestD = d; best = p; }
      }
      const bx = toX(best.x), by = toY(best.y);
      ctx.fillStyle = '#f2e2c4';
      ctx.beginPath(); ctx.arc(bx, by, 4, 0, Math.PI * 2); ctx.fill();
      parts.push(`${s.name}=${best.y.toFixed(2)}`);
    }
    readout = `x=${xTarget.toFixed(3)} · ${parts.join(', ')}`;
  }
  return { data, readout };
}

export function exportCartesianSvg(cfg) {
  const W = 640, H = 320, padL = 58, padR = 18, padT = 20, padB = 38;
  const pw = W - padL - padR, ph = H - padT - padB;
  const data = extractCartesianData(cfg);
  if (!data.series.length) return null;
  const b = computeBounds(data.series);
  const toX = x => padL + ((x - b.xMin) / (b.xMax - b.xMin)) * pw;
  const toY = y => padT + (1 - (y - b.yMin) / (b.yMax - b.yMin)) * ph;
  let body = `<rect width="${W}" height="${H}" fill="#0a0909"/><rect x="${padL}" y="${padT}" width="${pw}" height="${ph}" fill="none" stroke="#583828"/>`;
  for (let i = 0; i <= 4; i++) {
    const gy = padT + (ph * i) / 4;
    const yv = b.yMax - ((b.yMax - b.yMin) * i) / 4;
    body += `<line x1="${padL}" y1="${gy.toFixed(1)}" x2="${padL + pw}" y2="${gy.toFixed(1)}" stroke="#3b271e" stroke-opacity="0.5"/>`;
    body += `<text x="${padL - 6}" y="${(gy + 3).toFixed(1)}" fill="#9c8366" font-size="10" font-family="monospace" text-anchor="end">${yv.toFixed(2)}</text>`;
    const gx = padL + (pw * i) / 4;
    const xv = b.xMin + ((b.xMax - b.xMin) * i) / 4;
    body += `<line x1="${gx.toFixed(1)}" y1="${padT}" x2="${gx.toFixed(1)}" y2="${padT + ph}" stroke="#3b271e" stroke-opacity="0.5"/>`;
    body += `<text x="${gx.toFixed(1)}" y="${padT + ph + 15}" fill="#9c8366" font-size="10" font-family="monospace" text-anchor="middle">${xv.toFixed(2)}</text>`;
  }
  body += `<text x="${padL + pw / 2}" y="${H - 8}" fill="#f2e2c4" font-size="11" font-family="sans-serif" text-anchor="middle">${xmlEsc(data.xLabel)} — ${xmlEsc(data.yLabel)}</text>`;
  for (const s of data.series) {
    const pts = s.points.map(p => `${toX(p.x).toFixed(1)},${toY(p.y).toFixed(1)}`).join(' ');
    body += `<polyline fill="none" stroke="${s.color}" stroke-width="2" points="${pts}"/>`;
  }
  return `<?xml version="1.0" encoding="UTF-8"?><svg xmlns="http://www.w3.org/2000/svg" width="${W}" height="${H}" viewBox="0 0 ${W} ${H}">${body}</svg>`;
}

export function exportCartesianCsv(cfg) {
  const data = extractCartesianData(cfg);
  if (!data.series.length) return null;
  const header = ['x', ...data.series.map(s => s.name)].join(',');
  const rows = [header];
  const n = data.series[0].points.length;
  for (let i = 0; i < n; i++) {
    const vals = [data.series[0].points[i].x, ...data.series.map(s => (s.points[i] ? s.points[i].y : ''))];
    rows.push(vals.join(','));
  }
  return rows.join('\n') + '\n';
}
