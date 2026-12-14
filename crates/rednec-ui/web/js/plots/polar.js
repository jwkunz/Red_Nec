import { state } from '../state.js';

export function extractPolarData(cfg) {
  if (!state.lastFarField || !state.lastFarField.points || !state.lastFarField.points.length) {
    return { points: [], maxG: 0, dynRange: 30, plane: cfg.plane || 'el', scale: cfg.scale || 'db' };
  }
  const plane = cfg.plane || 'el';
  const scale = cfg.scale || 'db';
  const dynRange = Math.max(10, Number(cfg.dynRange) || 30);
  const ff = state.lastFarField;
  const cut = plane === 'az'
    ? ff.points.filter(p => Math.abs(p.theta_deg - 90) < 1e-3 || Math.abs(p.theta_deg - ff.peak_theta_deg) < 1e-3)
    : ff.points.filter(p => Math.abs(p.phi_deg) < 1e-3);
  const key = plane === 'az' ? 'phi_deg' : 'theta_deg';
  const points = [...cut].sort((a, b) => a[key] - b[key]).map(p => ({ angle: p[key], gain_dbi: p.gain_total_dbi }));
  const maxG = Number.isFinite(ff.peak_gain_dbi) ? ff.peak_gain_dbi : Math.max(...points.map(p => p.gain_dbi), 0);
  return { points, maxG, dynRange, plane, scale };
}

function normRadius(gainDbi, maxG, dynRange, scale) {
  if (scale === 'linear') {
    const lin = Math.pow(10, (gainDbi - maxG) / 10);
    return Math.max(0, Math.min(1, lin));
  }
  return Math.max(0, Math.min(1, (gainDbi - (maxG - dynRange)) / dynRange));
}

export function renderPolarCanvas(canvas, cfg, hoverPt) {
  const ctx = canvas.getContext('2d');
  const W = canvas.width, H = canvas.height;
  ctx.fillStyle = '#0a0909';
  ctx.fillRect(0, 0, W, H);

  const cx0 = W / 2, cy = H / 2, R = Math.min(cx0, cy) * 0.80;
  const data = extractPolarData(cfg);

  ctx.strokeStyle = '#3b271e';
  ctx.lineWidth = 1;
  for (let k = 1; k <= 3; k++) {
    ctx.beginPath();
    ctx.arc(cx0, cy, (R * k) / 3, 0, Math.PI * 2);
    ctx.stroke();
  }
  for (let deg = 0; deg < 360; deg += 30) {
    const a = (deg * Math.PI) / 180;
    ctx.strokeStyle = 'rgba(59,39,30,0.45)';
    ctx.beginPath();
    ctx.moveTo(cx0, cy);
    ctx.lineTo(cx0 + R * Math.sin(a), cy - R * Math.cos(a));
    ctx.stroke();
  }
  ctx.fillStyle = '#9c8366';
  ctx.font = '10px ui-monospace, monospace';
  ctx.textAlign = 'center';
  ctx.fillText('0°', cx0, cy - R - 4);
  ctx.fillText('180°', cx0, cy + R + 11);
  ctx.fillText('90°', cx0 + R + 14, cy + 3);
  ctx.fillText('270°', cx0 - R - 16, cy + 3);

  if (!data.points.length) {
    ctx.fillStyle = '#9c8366';
    ctx.font = '12px system-ui, sans-serif';
    ctx.fillText('Run Solve to compute far-field cut', cx0, cy);
    return { data, readout: 'No far-field data' };
  }

  ctx.strokeStyle = '#dc2626';
  ctx.lineWidth = 2;
  ctx.beginPath();
  data.points.forEach((pt, idx) => {
    const r = R * normRadius(pt.gain_dbi, data.maxG, data.dynRange, data.scale);
    const a = (pt.angle * Math.PI) / 180;
    const x = cx0 + r * Math.sin(a), y = cy - r * Math.cos(a);
    if (idx === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y);
  });
  ctx.stroke();

  let readout = `Peak ${data.maxG.toFixed(2)} dBi (${data.scale === 'linear' ? 'Linear' : `${data.dynRange} dB range`})`;
  if (hoverPt) {
    const dx = hoverPt.x - cx0, dy = cy - hoverPt.y;
    if (Math.hypot(dx, dy) <= R + 16) {
      let ang = (Math.atan2(dx, dy) * 180) / Math.PI;
      if (ang < 0) ang += 360;
      let best = data.points[0], bestD = Infinity;
      for (const pt of data.points) {
        const d = Math.min(Math.abs(pt.angle - ang), 360 - Math.abs(pt.angle - ang));
        if (d < bestD) { bestD = d; best = pt; }
      }
      const r = R * normRadius(best.gain_dbi, data.maxG, data.dynRange, data.scale);
      const a = (best.angle * Math.PI) / 180;
      const bx = cx0 + r * Math.sin(a), by = cy - r * Math.cos(a);
      ctx.strokeStyle = 'rgba(242,226,196,0.45)';
      ctx.setLineDash([4, 3]);
      ctx.beginPath(); ctx.moveTo(cx0, cy); ctx.lineTo(cx0 + R * Math.sin(a), cy - R * Math.cos(a)); ctx.stroke();
      ctx.setLineDash([]);
      ctx.fillStyle = '#f2e2c4';
      ctx.beginPath(); ctx.arc(bx, by, 4, 0, Math.PI * 2); ctx.fill();
      readout = `${data.plane === 'az' ? 'φ' : 'θ'}=${best.angle.toFixed(1)}° · Gain=${best.gain_dbi.toFixed(2)} dBi`;
    }
  }
  return { data, readout };
}

export function exportPolarSvg(cfg) {
  const data = extractPolarData(cfg);
  if (!data.points.length) return null;
  const W = 420, H = 420, cx0 = W / 2, cy = H / 2, R = 165;
  let body = `<rect width="${W}" height="${H}" fill="#0a0909"/>`;
  for (let k = 1; k <= 3; k++) {
    body += `<circle cx="${cx0}" cy="${cy}" r="${((R * k) / 3).toFixed(1)}" fill="none" stroke="#3b271e"/>`;
  }
  for (let deg = 0; deg < 360; deg += 30) {
    const a = (deg * Math.PI) / 180;
    body += `<line x1="${cx0}" y1="${cy}" x2="${(cx0 + R * Math.sin(a)).toFixed(1)}" y2="${(cy - R * Math.cos(a)).toFixed(1)}" stroke="#3b271e" stroke-opacity="0.45"/>`;
  }
  body += `<text x="${cx0}" y="${cy - R - 8}" fill="#9c8366" font-size="11" font-family="monospace" text-anchor="middle">0°</text>`;
  body += `<text x="${cx0}" y="${cy + R + 16}" fill="#9c8366" font-size="11" font-family="monospace" text-anchor="middle">180°</text>`;
  const pts = data.points.map(pt => {
    const r = R * normRadius(pt.gain_dbi, data.maxG, data.dynRange, data.scale);
    const a = (pt.angle * Math.PI) / 180;
    return `${(cx0 + r * Math.sin(a)).toFixed(1)},${(cy - r * Math.cos(a)).toFixed(1)}`;
  }).join(' ');
  body += `<polyline fill="none" stroke="#dc2626" stroke-width="2" points="${pts}"/>`;
  return `<?xml version="1.0" encoding="UTF-8"?><svg xmlns="http://www.w3.org/2000/svg" width="${W}" height="${H}" viewBox="0 0 ${W} ${H}">${body}</svg>`;
}

export function exportPolarCsv(cfg) {
  const data = extractPolarData(cfg);
  if (!data.points.length) return null;
  const col = data.plane === 'az' ? 'phi_deg' : 'theta_deg';
  return `${col},gain_total_dbi\n` + data.points.map(p => `${p.angle},${p.gain_dbi}`).join('\n') + '\n';
}
