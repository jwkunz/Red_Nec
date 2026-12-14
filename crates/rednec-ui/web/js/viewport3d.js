import { state, cx } from './state.js';
import { evaluateVariablesLocal, compileGeometryLocal, evalExprLocal, parseExprOrNum } from './expr.js';

let canvas = null;
let ctx = null;
let yaw = 0.78;
let pitch = 0.45;
let dist = 2.4;
let dragging = false;
let lx = 0;
let ly = 0;

export function initViewport() {
  canvas = document.getElementById('viewport');
  if (!canvas) return;
  ctx = canvas.getContext('2d');
  canvas.addEventListener('mousedown', e => { dragging = true; lx = e.clientX; ly = e.clientY; });
  window.addEventListener('mouseup', () => { dragging = false; });
  window.addEventListener('mousemove', e => {
    if (!dragging) return;
    yaw += (e.clientX - lx) * 0.008;
    pitch = Math.max(-1.5, Math.min(1.5, pitch + (e.clientY - ly) * 0.008));
    lx = e.clientX; ly = e.clientY;
    draw();
  });
  canvas.addEventListener('wheel', e => {
    e.preventDefault();
    dist = Math.max(0.3, Math.min(20, dist * (1 + e.deltaY * 0.001)));
    draw();
  }, { passive: false });
  const pane = document.getElementById('pane-viewport');
  if (pane && typeof ResizeObserver !== 'undefined') {
    new ResizeObserver(() => resizeViewport()).observe(pane);
  }
}

export function updateViewportHud() {
  const hud = document.getElementById('viewport-hud');
  if (hud) {
    const mode = state.prefs.projection === 'perspective' ? 'Perspective' : 'Orthographic';
    hud.innerHTML = `Drag: Orbit &middot; Wheel: Zoom &middot; Projection: ${mode}`;
  }
}

export function resetCamera() {
  yaw = 0.78;
  pitch = 0.45;
  dist = 2.4;
  draw();
}

export function resizeViewport() {
  if (!canvas) return;
  const pane = document.getElementById('pane-viewport');
  if (pane && (pane.classList.contains('pane-hidden') || pane.classList.contains('hidden'))) return;
  if (!canvas.clientWidth || !canvas.clientHeight) return;
  canvas.width = canvas.clientWidth;
  canvas.height = canvas.clientHeight;
  draw();
}

export function project3d(p) {
  const cy = Math.cos(yaw), sy = Math.sin(yaw), cp = Math.cos(pitch), sp = Math.sin(pitch);
  const x1 = p[0] * cy - p[1] * sy, y1 = p[0] * sy + p[1] * cy;
  const y2 = y1 * cp - p[2] * sp, z2 = y1 * sp + p[2] * cp;
  const denom = state.prefs.projection === 'perspective' ? Math.max(0.2, dist - y2) : Math.max(0.2, dist);
  const scale = Math.min(canvas.width, canvas.height) * 0.75 / denom;
  return [canvas.width / 2 + x1 * scale, canvas.height / 2 - z2 * scale];
}

export function line3d(a, b, color, width = 1) {
  const pa = project3d(a), pb = project3d(b);
  ctx.strokeStyle = color;
  ctx.lineWidth = width;
  ctx.beginPath();
  ctx.moveTo(pa[0], pa[1]);
  ctx.lineTo(pb[0], pb[1]);
  ctx.stroke();
}

export function drawAxisGuides() {
  if (!state.prefs.showAxes) return;
  const len = 0.22, lbl = 0.27;
  const a = state.prefs.axisAlpha || 0.28, la = Math.min(0.85, a + 0.27);
  const axes = [
    ['X', [len, 0, 0], [lbl, 0, 0], `rgba(239,68,68,${a})`, `rgba(239,68,68,${la})`],
    ['Y', [0, len, 0], [0, lbl, 0], `rgba(34,197,94,${a})`, `rgba(34,197,94,${la})`],
    ['Z', [0, 0, len], [0, 0, lbl], `rgba(59,130,246,${a})`, `rgba(59,130,246,${la})`]
  ];
  ctx.font = '600 11px ui-monospace, SFMono-Regular, monospace';
  ctx.textAlign = 'center';
  ctx.textBaseline = 'middle';
  for (const [name, tip, lpos, lineCol, textCol] of axes) {
    line3d([0, 0, 0], tip, lineCol, 1.25);
    const lp = project3d(lpos);
    ctx.fillStyle = textCol;
    ctx.fillText(name, lp[0], lp[1]);
  }
}

export function drawWizardGhost(env, segs) {
  if (!state.activeWizard) return;
  const { kind, data } = state.activeWizard;
  const ev = (v, fb = 0) => evalExprLocal(parseExprOrNum(v), env, fb);
  ctx.save();
  ctx.setLineDash([6, 4]);
  if (kind === 'wire') {
    const a = [ev(data.x1, 0), ev(data.y1, 0), ev(data.z1, 0)];
    const b = [ev(data.x2, 0), ev(data.y2, 0), ev(data.z2, 0)];
    line3d(a, b, 'rgba(56,189,248,0.9)', 2.5);
    [a, b].forEach(p => {
      const sp = project3d(p);
      ctx.fillStyle = '#38bdf8';
      ctx.beginPath();
      ctx.arc(sp[0], sp[1], 4, 0, Math.PI * 2);
      ctx.fill();
    });
  } else if (kind === 'arc') {
    const n = Math.max(4, Math.min(64, Number(data.segments) || 12)), ra = ev(data.arc_radius, 0.25);
    const a1 = ev(data.start_angle_deg, 0) * Math.PI / 180, a2 = ev(data.end_angle_deg, 180) * Math.PI / 180;
    for (let k = 0; k < n; k++) {
      const t1 = a1 + (a2 - a1) * k / n, t2 = a1 + (a2 - a1) * (k + 1) / n;
      line3d([ra * Math.cos(t1), 0, ra * Math.sin(t1)], [ra * Math.cos(t2), 0, ra * Math.sin(t2)], 'rgba(56,189,248,0.9)', 2.2);
    }
  } else if (kind === 'helix') {
    const n = Math.max(8, Math.min(96, Number(data.segments) || 32)), sp = ev(data.spacing, 0.1) || 0.1, hl = ev(data.total_length, 0.2);
    const rx1 = ev(data.radius_x_start, 0.1), ry1 = ev(data.radius_y_start, 0.1), rx2 = ev(data.radius_x_end, rx1), ry2 = ev(data.radius_y_end, ry1);
    const angT = 2 * Math.PI * (hl / sp);
    const pt = f => [(rx1 + (rx2 - rx1) * f) * Math.cos(angT * f), (ry1 + (ry2 - ry1) * f) * Math.sin(angT * f), hl * f];
    for (let k = 0; k < n; k++) line3d(pt(k / n), pt((k + 1) / n), 'rgba(56,189,248,0.9)', 2.0);
  } else if (kind === 'patch') {
    const c = [ev(data.cx, 0), ev(data.cy, 0), ev(data.cz, 0)], s = Math.sqrt(Math.max(1e-4, ev(data.area_m2, 0.02))) * 0.5;
    line3d([c[0] - s, c[1] - s, c[2]], [c[0] + s, c[1] - s, c[2]], 'rgba(56,189,248,0.9)', 2);
    line3d([c[0] + s, c[1] - s, c[2]], [c[0] + s, c[1] + s, c[2]], 'rgba(56,189,248,0.9)', 2);
    line3d([c[0] + s, c[1] + s, c[2]], [c[0] - s, c[1] + s, c[2]], 'rgba(56,189,248,0.9)', 2);
    line3d([c[0] - s, c[1] + s, c[2]], [c[0] - s, c[1] - s, c[2]], 'rgba(56,189,248,0.9)', 2);
  } else if (kind === 'port') {
    const tag = Number(data.tag) || 0, segNum = Number(data.segment) || 0;
    const match = tag === 0 ? segs[segNum - 1] : segs.find(s => s.tag === tag && s.segInTag === segNum);
    if (match) {
      const fp = project3d(match.c);
      ctx.strokeStyle = '#38bdf8';
      ctx.lineWidth = 2;
      ctx.beginPath();
      ctx.arc(fp[0], fp[1], 8, 0, Math.PI * 2);
      ctx.stroke();
    }
  }
  ctx.restore();
}

export function draw() {
  if (!canvas || !ctx) return;
  const pane = document.getElementById('pane-viewport');
  if (pane && (pane.classList.contains('pane-hidden') || pane.classList.contains('hidden'))) return;
  ctx.fillStyle = '#0a0909';
  ctx.fillRect(0, 0, canvas.width, canvas.height);
  if (state.prefs.showGrid) {
    for (let i = -4; i <= 4; i++) {
      line3d([-1, i * 0.25, 0], [1, i * 0.25, 0], 'rgba(59,39,30,0.55)', 1);
      line3d([i * 0.25, -1, 0], [i * 0.25, 1, 0], 'rgba(59,39,30,0.55)', 1);
    }
  }
  drawAxisGuides();
  if (state.lastFarField && document.getElementById('toggle-pattern')?.checked) {
    const maxG = state.lastFarField.peak_gain_dbi || 0, minG = maxG - 30;
    for (const pt of state.lastFarField.points) {
      const norm = Math.max(0, Math.min(1, (pt.gain_total_dbi - minG) / 30));
      const r = norm * 0.8;
      const t = pt.theta_deg * Math.PI / 180, p = pt.phi_deg * Math.PI / 180;
      const s = project3d([r * Math.sin(t) * Math.cos(p), r * Math.sin(t) * Math.sin(p), r * Math.cos(t)]);
      ctx.fillStyle = norm > 0.7 ? 'rgba(242,226,196,0.55)' : 'rgba(200,20,20,0.35)';
      ctx.fillRect(s[0] - 1, s[1] - 1, 2, 2);
    }
  }
  if (state.lastNearField && document.getElementById('toggle-nf')?.checked) {
    const maxE = Math.max(1e-6, ...state.lastNearField.map(p => p.e_mag_v_per_m));
    for (const p of state.lastNearField) {
      const norm = Math.min(1, p.e_mag_v_per_m / maxE);
      const s = project3d(p.position);
      ctx.fillStyle = p.power_density_w_per_m2 > 10.0 ? 'rgba(242,226,196,0.9)' : `rgba(220,38,38,${(0.15 + 0.7 * norm).toFixed(2)})`;
      ctx.fillRect(s[0] - 3, s[1] - 3, 6, 6);
    }
  }
  for (const sl of (state.currentProject.dielectric_slabs || [])) {
    const c = sl.center || [0, 0, 0], sz = sl.size || [0.2, 0.2, 0.05];
    const hx = Math.abs(sz[0]) * 0.5, hy = Math.abs(sz[1]) * 0.5, hz = Math.abs(sz[2]) * 0.5;
    const corners = [
      [c[0] - hx, c[1] - hy, c[2] - hz], [c[0] + hx, c[1] - hy, c[2] - hz], [c[0] + hx, c[1] + hy, c[2] - hz], [c[0] - hx, c[1] + hy, c[2] - hz],
      [c[0] - hx, c[1] - hy, c[2] + hz], [c[0] + hx, c[1] - hy, c[2] + hz], [c[0] + hx, c[1] + hy, c[2] + hz], [c[0] - hx, c[1] + hy, c[2] + hz]
    ];
    [[0, 1], [1, 2], [2, 3], [3, 0], [4, 5], [5, 6], [6, 7], [7, 4], [0, 4], [1, 5], [2, 6], [3, 7]].forEach(([a, b]) => line3d(corners[a], corners[b], 'rgba(56,189,248,0.45)', 1.2));
  }
  for (const ms of (state.currentProject.meshes || [])) {
    const verts = ms.vertices || [];
    const tris = ms.triangles || [];
    const toPt = v => Array.isArray(v) ? v : [Number(v.x) || 0, Number(v.y) || 0, Number(v.z) || 0];
    for (const tri of tris) {
      const va = verts[tri[0]], vb = verts[tri[1]], vc = verts[tri[2]];
      if (!va || !vb || !vc) continue;
      const pa = toPt(va), pb = toPt(vb), pc = toPt(vc);
      line3d(pa, pb, 'rgba(216,145,64,0.65)', 1.1);
      line3d(pb, pc, 'rgba(216,145,64,0.65)', 1.1);
      line3d(pc, pa, 'rgba(216,145,64,0.65)', 1.1);
    }
  }
  const env = evaluateVariablesLocal();
  const segs = compileGeometryLocal(env);
  for (const s of segs) line3d(s.a, s.b, '#f0d0a0', 3);
  if (state.lastSolve && document.getElementById('toggle-currents')?.checked && state.lastSolve.currents.length) {
    const ph = (Number(document.getElementById('phase-slider')?.value) || 0) * Math.PI / 180;
    const maxI = Math.max(1e-9, ...state.lastSolve.currents.map(raw => { const c = cx(raw); return Math.hypot(c.re, c.im); }));
    const n = Math.min(segs.length, state.lastSolve.currents.length);
    for (let i = 0; i < n; i++) {
      const s = segs[i];
      const dx = s.b[0] - s.a[0], dy = s.b[1] - s.a[1], dz = s.b[2] - s.a[2];
      const dl = Math.hypot(dx, dy, dz) || 1;
      const ux = dx / dl, uy = dy / dl, uz = dz / dl;
      const rx = Math.abs(ux) < 0.9 ? 1 : 0, ry = Math.abs(ux) < 0.9 ? 0 : 1, rz = 0;
      let nx = uy * rz - uz * ry, ny = uz * rx - ux * rz, nz = ux * ry - uy * rx;
      const nl = Math.hypot(nx, ny, nz) || 1;
      nx /= nl; ny /= nl; nz /= nl;
      const c = cx(state.lastSolve.currents[i]);
      const inst = (c.re * Math.cos(ph) - c.im * Math.sin(ph)) / maxI;
      const tip = [s.c[0] + nx * inst * 0.25, s.c[1] + ny * inst * 0.25, s.c[2] + nz * inst * 0.25];
      line3d(s.c, tip, inst >= 0 ? '#f2e2c4' : '#dc2626', 2);
    }
  }
  for (const ex of (state.currentProject.excitations || [])) {
    let pos = null;
    if (ex.type === 'voltage_source' || ex.type === 'current_slope_source') {
      const tag = Number(ex.tag) || 0, segNum = Number(ex.segment) || 0;
      const match = tag === 0 ? segs[segNum - 1] : segs.find(s => s.tag === tag && s.segInTag === segNum);
      if (match) pos = match.c;
    } else if (ex.type === 'elementary_current' && Array.isArray(ex.position)) {
      pos = ex.position;
    }
    if (pos) {
      const fp = project3d(pos);
      ctx.fillStyle = '#e01e1e';
      ctx.beginPath();
      ctx.arc(fp[0], fp[1], 5, 0, Math.PI * 2);
      ctx.fill();
    }
  }
  for (const pt of (state.currentProject.ports || [])) {
    const tag = Number(pt.tag) || 0, segNum = Number(pt.segment) || 0;
    const match = tag === 0 ? segs[segNum - 1] : segs.find(s => s.tag === tag && s.segInTag === segNum);
    if (match) {
      const fp = project3d(match.c);
      const col = pt.mode === 'driving' ? '#e01e1e' : (pt.mode === 'absorbing' ? '#d97706' : (pt.mode === 'short' ? '#3b82f6' : '#a8a29e'));
      ctx.fillStyle = col;
      ctx.beginPath();
      ctx.arc(fp[0], fp[1], 5.5, 0, Math.PI * 2);
      ctx.fill();
      ctx.strokeStyle = '#f2e2c4';
      ctx.lineWidth = 1.2;
      ctx.stroke();
    }
  }
  for (const m of (state.currentProject.field_monitors || [])) {
    if (m.type === 'near_field_point' && Array.isArray(m.position)) {
      const mp = project3d(m.position);
      ctx.strokeStyle = '#38bdf8';
      ctx.lineWidth = 1.5;
      ctx.strokeRect(mp[0] - 4, mp[1] - 4, 8, 8);
    } else if (m.type === 'near_field_box' && Array.isArray(m.center) && Array.isArray(m.size)) {
      const c = m.center, sz = m.size;
      const hx = Math.abs(sz[0]) * 0.5, hy = Math.abs(sz[1]) * 0.5, hz = Math.abs(sz[2]) * 0.5;
      const corners = [
        [c[0] - hx, c[1] - hy, c[2] - hz], [c[0] + hx, c[1] - hy, c[2] - hz], [c[0] + hx, c[1] + hy, c[2] - hz], [c[0] - hx, c[1] + hy, c[2] - hz],
        [c[0] - hx, c[1] - hy, c[2] + hz], [c[0] + hx, c[1] - hy, c[2] + hz], [c[0] + hx, c[1] + hy, c[2] + hz], [c[0] - hx, c[1] + hy, c[2] + hz]
      ];
      [[0, 1], [1, 2], [2, 3], [3, 0], [4, 5], [5, 6], [6, 7], [7, 4], [0, 4], [1, 5], [2, 6], [3, 7]].forEach(([a, b]) => line3d(corners[a], corners[b], 'rgba(56,189,248,0.65)', 1.2));
    }
  }
  state.monitorResults.forEach((entry, idx) => {
    if (state.monitorVisible[idx] === false) return;
    const out = entry.output;
    if (out.kind === 'near_field_slice' || out.kind === 'near_field_box') {
      const maxE = Math.max(1e-6, out.max_e_v_per_m || 1);
      const lim = out.exposure_limit_w_per_m2 || 10.0;
      for (const p of (out.points || [])) {
        const norm = Math.min(1, p.e_mag_v_per_m / maxE);
        const s = project3d(p.position);
        ctx.fillStyle = p.power_density_w_per_m2 >= lim ? 'rgba(242,226,196,0.92)' : `rgba(56,189,248,${(0.15 + 0.65 * norm).toFixed(2)})`;
        ctx.fillRect(s[0] - 2.5, s[1] - 2.5, 5, 5);
      }
    }
  });
  drawWizardGhost(env, segs);
}
