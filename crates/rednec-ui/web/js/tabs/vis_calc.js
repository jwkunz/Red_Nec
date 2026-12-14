import { state, cx } from '../state.js';

function computeCutBeamMetrics(points, angleKey) {
  if (!points || points.length < 3) return { hpbw: null, fb: null };
  let peak = points[0];
  for (const pt of points) {
    if (pt.gain_total_dbi > peak.gain_total_dbi) peak = pt;
  }
  const target = peak.gain_total_dbi - 3.0;
  let hpbw = null;
  const sorted = [...points].sort((a, b) => a[angleKey] - b[angleKey]);
  const pIdx = sorted.findIndex(p => p === peak);
  if (pIdx >= 0) {
    let left = null, right = null;
    for (let i = pIdx - 1; i >= 0; i--) {
      if (sorted[i].gain_total_dbi <= target) {
        const g1 = sorted[i].gain_total_dbi, g2 = sorted[i + 1].gain_total_dbi;
        const f = Math.abs(g2 - g1) > 1e-6 ? (target - g1) / (g2 - g1) : 0.5;
        left = sorted[i][angleKey] + f * (sorted[i + 1][angleKey] - sorted[i][angleKey]);
        break;
      }
    }
    for (let i = pIdx + 1; i < sorted.length; i++) {
      if (sorted[i].gain_total_dbi <= target) {
        const g1 = sorted[i - 1].gain_total_dbi, g2 = sorted[i].gain_total_dbi;
        const f = Math.abs(g2 - g1) > 1e-6 ? (target - g1) / (g2 - g1) : 0.5;
        right = sorted[i - 1][angleKey] + f * (sorted[i][angleKey] - sorted[i - 1][angleKey]);
        break;
      }
    }
    if (left !== null && right !== null) hpbw = Math.abs(right - left);
  }
  const backAngle = (peak[angleKey] + 180) % 360;
  let closest = null, bestDiff = 1e9;
  for (const pt of points) {
    const diff = Math.min(Math.abs(pt[angleKey] - backAngle), 360 - Math.abs(pt[angleKey] - backAngle));
    if (diff < bestDiff) { bestDiff = diff; closest = pt; }
  }
  const fb = (closest && bestDiff <= 15) ? (peak.gain_total_dbi - closest.gain_total_dbi) : null;
  return { hpbw, fb };
}

export function renderCalculations() {
  const setT = (id, v) => { const e = document.getElementById(id); if (e) e.textContent = v; };
  const zl = document.getElementById('z0-label');
  if (zl) zl.textContent = String(state.prefs.z0 || 50);

  const r = state.lastSolve;
  if (r) {
    const z = cx((r.feedpoints && r.feedpoints[0] && r.feedpoints[0].impedance) || [0, 0]);
    const z0 = state.prefs.z0 || 50;
    setT('res-z', `${z.re.toFixed(2)} ${z.im >= 0 ? '+' : '-'} j${Math.abs(z.im).toFixed(2)} Ω`);
    const denom = (z.re + z0) ** 2 + z.im ** 2 || 1e-12;
    const gr = ((z.re - z0) * (z.re + z0) + z.im * z.im) / denom;
    const gi = (2 * z0 * z.im) / denom;
    const g = Math.min(0.9999, Math.hypot(gr, gi));
    setT('res-swr', ((1 + g) / (1 - g)).toFixed(2));
    setT('res-rl', `${(-20 * Math.log10(Math.max(1e-9, g))).toFixed(2)} dB`);
    if (typeof r.input_power_watts === 'number') setT('res-pin', `${r.input_power_watts.toExponential(2)} W`);
    setT('res-backend', `${r.backend} / ${r.precision}`);
    setT('res-res', r.linear_residual.toExponential(2));
  } else {
    ['res-z', 'res-swr', 'res-rl', 'res-pin', 'res-backend', 'res-res'].forEach(id => setT(id, '--'));
  }

  const ff = state.lastFarField;
  if (ff) {
    setT('res-gain', `${ff.peak_gain_dbi.toFixed(2)} dBi`);
    setT('res-peak-dir', `${ff.peak_theta_deg.toFixed(0)}°, ${ff.peak_phi_deg.toFixed(0)}°`);
    setT('res-eff', `${(ff.radiation_efficiency * 100).toFixed(1)}%`);
    setT('res-prad', `${ff.radiated_power_watts.toExponential(2)} W`);
    const elCut = (ff.points || []).filter(p => Math.abs(p.phi_deg - ff.peak_phi_deg) < 1e-3 || Math.abs(p.phi_deg) < 1e-3);
    const azCut = (ff.points || []).filter(p => Math.abs(p.theta_deg - ff.peak_theta_deg) < 1e-3 || Math.abs(p.theta_deg - 90) < 1e-3);
    const elM = computeCutBeamMetrics(elCut, 'theta_deg');
    const azM = computeCutBeamMetrics(azCut, 'phi_deg');
    setT('res-hpbw', elM.hpbw !== null ? `${elM.hpbw.toFixed(1)}°` : '--');
    setT('res-fb', azM.fb !== null ? `${azM.fb.toFixed(2)} dB` : (elM.fb !== null ? `${elM.fb.toFixed(2)} dB` : '--'));
  } else {
    ['res-gain', 'res-peak-dir', 'res-eff', 'res-prad', 'res-hpbw', 'res-fb'].forEach(id => setT(id, '--'));
  }
}
