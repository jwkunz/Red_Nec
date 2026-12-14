import { state, cx } from '../state.js';

export function extractSmithData(cfg) {
  const portRow = Number(cfg.portRow) || 0;
  if (state.lastSParams && state.lastSParams.points && state.lastSParams.points.length) {
    const n = state.lastSParams.n_ports;
    const r = Math.min(portRow, n - 1);
    const z0 = (state.lastSParams.z0_ohms && state.lastSParams.z0_ohms[r]) || state.prefs.z0 || 50;
    const points = state.lastSParams.points.map(p => {
      const g = cx(p.s_matrix[r * n + r]);
      return { label: `${p.frequency_mhz.toFixed(2)} MHz`, x: p.frequency_mhz, re: g.re, im: g.im };
    });
    return { points, z0, traceName: `S${r + 1}${r + 1}` };
  }
  if (state.lastSweep && state.lastSweep.points && state.lastSweep.points.length) {
    const z0 = state.lastSweep.z0_ohm || state.prefs.z0 || 50;
    const points = state.lastSweep.points.map(p => {
      const g = cx(p.gamma || [0, 0]);
      const isP = p.param_value !== undefined;
      return { label: isP ? `${p.param_value.toFixed(4)}` : `${p.frequency_mhz.toFixed(2)} MHz`, x: isP ? p.param_value : p.frequency_mhz, re: g.re, im: g.im };
    });
    return { points, z0, traceName: 'Sweep Γ' };
  }
  return { points: [], z0: state.prefs.z0 || 50, traceName: 'Γ' };
}

function gammaToZ(re, im, z0) {
  const denom = (1 - re) * (1 - re) + im * im || 1e-12;
  return {
    r: z0 * ((1 - re * re - im * im) / denom),
    x: z0 * ((2 * im) / denom)
  };
}

export function renderSmithCanvas(canvas, cfg, hoverPt) {
  const ctx = canvas.getContext('2d');
  const W = canvas.width, H = canvas.height;
  ctx.fillStyle = '#0a0909';
  ctx.fillRect(0, 0, W, H);

  const cx0 = W / 2, cy = H / 2, R = Math.min(cx0, cy) * 0.84;
  const data = extractSmithData(cfg);

  ctx.save();
  ctx.beginPath(); ctx.arc(cx0, cy, R, 0, Math.PI * 2); ctx.clip();
  // Constant resistance circles (r = 0.5, 1, 2)
  ctx.strokeStyle = 'rgba(88,56,40,0.55)';
  ctx.lineWidth = 1;
  [0.5, 1.0, 2.0].forEach(rv => {
    const cr = R / (1 + rv);
    ctx.beginPath();
    ctx.arc(cx0 + R * (rv / (1 + rv)), cy, cr, 0, Math.PI * 2);
    ctx.stroke();
  });
  // Constant reactance arcs (x = ±0.5, ±1, ±2)
  [0.5, 1.0, 2.0, -0.5, -1.0, -2.0].forEach(xv => {
    const xr = R / Math.abs(xv);
    ctx.beginPath();
    ctx.arc(cx0 + R, cy - R / xv, xr, 0, Math.PI * 2);
    ctx.stroke();
  });
  ctx.restore();

  // Unit circle & real axis
  ctx.strokeStyle = '#583828';
  ctx.lineWidth = 1.4;
  ctx.beginPath(); ctx.arc(cx0, cy, R, 0, Math.PI * 2); ctx.stroke();
  ctx.strokeStyle = '#3b271e';
  ctx.lineWidth = 1;
  ctx.beginPath(); ctx.moveTo(cx0 - R, cy); ctx.lineTo(cx0 + R, cy); ctx.stroke();
  // SWR = 2 ring (|Γ| = 1/3)
  ctx.setLineDash([4, 3]);
  ctx.strokeStyle = '#c81414';
  ctx.beginPath(); ctx.arc(cx0, cy, R / 3, 0, Math.PI * 2); ctx.stroke();
  ctx.setLineDash([]);

  if (!data.points.length) {
    ctx.fillStyle = '#9c8366';
    ctx.font = '12px system-ui, sans-serif';
    ctx.textAlign = 'center';
    ctx.fillText('Run Sweep or S-Params for Smith trajectory', cx0, cy - 10);
    return { data, readout: `Z0=${data.z0} Ω` };
  }

  ctx.strokeStyle = '#f2e2c4';
  ctx.lineWidth = 2;
  ctx.beginPath();
  data.points.forEach((pt, idx) => {
    const x = cx0 + R * pt.re, y = cy - R * pt.im;
    if (idx === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y);
  });
  ctx.stroke();
  data.points.forEach((pt, idx) => {
    const x = cx0 + R * pt.re, y = cy - R * pt.im;
    ctx.fillStyle = idx === 0 ? '#4ade80' : '#dc2626';
    ctx.beginPath(); ctx.arc(x, y, 3, 0, Math.PI * 2); ctx.fill();
  });

  let readout = `${data.traceName} (Z0=${data.z0} Ω, dashed ring SWR=2)`;
  if (hoverPt) {
    let best = data.points[0], bestD = Infinity;
    for (const pt of data.points) {
      const px = cx0 + R * pt.re, py = cy - R * pt.im;
      const d = Math.hypot(px - hoverPt.x, py - hoverPt.y);
      if (d < bestD) { bestD = d; best = pt; }
    }
    if (bestD < 32) {
      const bx = cx0 + R * best.re, by = cy - R * best.im;
      ctx.fillStyle = '#38bdf8';
      ctx.beginPath(); ctx.arc(bx, by, 5, 0, Math.PI * 2); ctx.fill();
      const mag = Math.min(0.9999, Math.hypot(best.re, best.im));
      const swr = (1 + mag) / (1 - mag);
      const z = gammaToZ(best.re, best.im, data.z0);
      readout = `${best.label} · Z=${z.r.toFixed(1)}${z.x >= 0 ? '+' : '-'}j${Math.abs(z.x).toFixed(1)}Ω · SWR=${swr.toFixed(2)}`;
    }
  }
  return { data, readout };
}

export function exportSmithSvg(cfg) {
  const data = extractSmithData(cfg);
  if (!data.points.length) return null;
  const W = 420, H = 420, cx0 = W / 2, cy = H / 2, R = 175;
  let body = `<defs><clipPath id="sc"><circle cx="${cx0}" cy="${cy}" r="${R}"/></clipPath></defs><rect width="${W}" height="${H}" fill="#0a0909"/><g clip-path="url(#sc)">`;
  [0.5, 1.0, 2.0].forEach(rv => {
    const cr = R / (1 + rv);
    body += `<circle cx="${(cx0 + R * (rv / (1 + rv))).toFixed(1)}" cy="${cy}" r="${cr.toFixed(1)}" fill="none" stroke="#583828" stroke-opacity="0.55"/>`;
  });
  [0.5, 1.0, 2.0, -0.5, -1.0, -2.0].forEach(xv => {
    body += `<circle cx="${cx0 + R}" cy="${(cy - R / xv).toFixed(1)}" r="${(R / Math.abs(xv)).toFixed(1)}" fill="none" stroke="#583828" stroke-opacity="0.55"/>`;
  });
  body += `</g><circle cx="${cx0}" cy="${cy}" r="${R}" fill="none" stroke="#583828" stroke-width="1.5"/>`;
  body += `<line x1="${cx0 - R}" y1="${cy}" x2="${cx0 + R}" y2="${cy}" stroke="#3b271e"/>`;
  body += `<circle cx="${cx0}" cy="${cy}" r="${(R / 3).toFixed(1)}" fill="none" stroke="#c81414" stroke-dasharray="4 3"/>`;
  const pts = data.points.map(pt => `${(cx0 + R * pt.re).toFixed(1)},${(cy - R * pt.im).toFixed(1)}`).join(' ');
  body += `<polyline fill="none" stroke="#f2e2c4" stroke-width="2" points="${pts}"/>`;
  return `<?xml version="1.0" encoding="UTF-8"?><svg xmlns="http://www.w3.org/2000/svg" width="${W}" height="${H}" viewBox="0 0 ${W} ${H}">${body}</svg>`;
}

export function exportSmithCsv(cfg) {
  const data = extractSmithData(cfg);
  if (!data.points.length) return null;
  return 'x,gamma_re,gamma_im,r_ohm,x_ohm,swr\n' + data.points.map(p => {
    const z = gammaToZ(p.re, p.im, data.z0);
    const m = Math.min(0.9999, Math.hypot(p.re, p.im));
    return `${p.x},${p.re},${p.im},${z.r.toFixed(4)},${z.x.toFixed(4)},${((1 + m) / (1 - m)).toFixed(4)}`;
  }).join('\n') + '\n';
}
