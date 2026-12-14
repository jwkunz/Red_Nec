import { state, normalizeVariable } from './state.js';

const EXPR_HELPERS = {
  sin: Math.sin, cos: Math.cos, tan: Math.tan,
  asin: Math.asin, acos: Math.acos, atan: Math.atan, atan2: Math.atan2,
  sqrt: Math.sqrt, abs: Math.abs, ln: Math.log, log: Math.log, log10: Math.log10,
  exp: Math.exp, min: Math.min, max: Math.max, pow: Math.pow,
  rad: x => x * Math.PI / 180, deg: x => x * 180 / Math.PI
};

export function parseExprOrNum(raw) {
  const s = String(raw ?? '').trim();
  const n = Number(s);
  return (s !== '' && Number.isFinite(n)) ? n : s;
}

export function evalExprLocal(raw, env, fallback = 0) {
  if (typeof raw === 'number') return Number.isFinite(raw) ? raw : fallback;
  if (typeof raw !== 'string') return fallback;
  const s = raw.trim();
  if (!s) return fallback;
  const n = Number(s);
  if (Number.isFinite(n)) return n;
  try {
    const keys = [...Object.keys(EXPR_HELPERS), ...Object.keys(env)];
    const vals = [...Object.values(EXPR_HELPERS), ...Object.values(env)];
    const fn = new Function(...keys, `return (${s});`);
    const res = Number(fn(...vals));
    return Number.isFinite(res) ? res : fallback;
  } catch {
    return fallback;
  }
}

export function evaluateVariablesLocal(project = state.currentProject) {
  const f = Number(project.frequency.start_mhz) || 300.0;
  const wl = 299792458.0 / (f * 1e6);
  const env = { pi: Math.PI, c: 299792458.0, freq_mhz: f, freq: f * 1e6, lambda: wl, wl };
  const vars = project.parameters || {};
  for (const [k, raw] of Object.entries(vars)) {
    const v = normalizeVariable(raw);
    if (v.kind === 'constant' || v.kind === 'parameter') env[k] = Number(v.value) || 0;
  }
  for (let pass = 0; pass < 6; pass++) {
    for (const [k, raw] of Object.entries(vars)) {
      const v = normalizeVariable(raw);
      if (v.kind !== 'equation') continue;
      const res = evalExprLocal(v.expr, env, NaN);
      if (Number.isFinite(res)) env[k] = res;
    }
  }
  return env;
}

export function rotateXyzDeg(p, rot) {
  const rx = rot[0] * Math.PI / 180, ry = rot[1] * Math.PI / 180, rz = rot[2] * Math.PI / 180;
  const sx = Math.sin(rx), cx0 = Math.cos(rx), sy = Math.sin(ry), cy = Math.cos(ry), sz = Math.sin(rz), cz = Math.cos(rz);
  const x1 = p[0], y1 = p[1] * cx0 - p[2] * sx, z1 = p[1] * sx + p[2] * cx0;
  const x2 = x1 * cy + z1 * sy, y2 = y1, z2 = -x1 * sy + z1 * cy;
  return [x2 * cz - y2 * sz, x2 * sz + y2 * cz, z2];
}

export function compileGeometryLocal(env, project = state.currentProject) {
  const segs = [];
  const pushSeg = (a, b, tag, segInTag) => {
    segs.push({ tag, segInTag, a, b, c: [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5, (a[2] + b[2]) * 0.5] });
  };
  for (const g of (project.geometry || [])) {
    if (g.type === 'wire') {
      const n = Math.max(1, Number(g.segments) || 1);
      const p1 = [evalExprLocal(g.start.x, env, 0), evalExprLocal(g.start.y, env, 0), evalExprLocal(g.start.z, env, 0)];
      const p2 = [evalExprLocal(g.end.x, env, 0), evalExprLocal(g.end.y, env, 0), evalExprLocal(g.end.z, env, 0)];
      for (let k = 0; k < n; k++) {
        const t1 = k / n, t2 = (k + 1) / n;
        const a = [p1[0] + (p2[0] - p1[0]) * t1, p1[1] + (p2[1] - p1[1]) * t1, p1[2] + (p2[2] - p1[2]) * t1];
        const b = [p1[0] + (p2[0] - p1[0]) * t2, p1[1] + (p2[1] - p1[1]) * t2, p1[2] + (p2[2] - p1[2]) * t2];
        pushSeg(a, b, Number(g.tag) || 0, k + 1);
      }
    } else if (g.type === 'arc') {
      const n = Math.max(1, Number(g.segments) || 1);
      const ra = evalExprLocal(g.arc_radius, env, 0.25);
      const a1 = evalExprLocal(g.start_angle_deg, env, 0) * Math.PI / 180;
      const a2 = evalExprLocal(g.end_angle_deg, env, 180) * Math.PI / 180;
      for (let k = 0; k < n; k++) {
        const t1 = a1 + (a2 - a1) * k / n, t2 = a1 + (a2 - a1) * (k + 1) / n;
        pushSeg([ra * Math.cos(t1), 0, ra * Math.sin(t1)], [ra * Math.cos(t2), 0, ra * Math.sin(t2)], Number(g.tag) || 0, k + 1);
      }
    } else if (g.type === 'helix') {
      const n = Math.max(1, Number(g.segments) || 1);
      const sp = evalExprLocal(g.spacing, env, 0.1) || 0.1;
      const hl = evalExprLocal(g.total_length, env, 0.2);
      const rx1 = evalExprLocal(g.radius_x_start, env, 0.1), ry1 = evalExprLocal(g.radius_y_start, env, 0.1);
      const rx2 = evalExprLocal(g.radius_x_end, env, rx1), ry2 = evalExprLocal(g.radius_y_end, env, ry1);
      const totalAng = 2 * Math.PI * (hl / sp);
      const pt = f => { const ang = totalAng * f; return [(rx1 + (rx2 - rx1) * f) * Math.cos(ang), (ry1 + (ry2 - ry1) * f) * Math.sin(ang), hl * f]; };
      for (let k = 0; k < n; k++) pushSeg(pt(k / n), pt((k + 1) / n), Number(g.tag) || 0, k + 1);
    } else if (g.type === 'transform') {
      const rot = [evalExprLocal(g.rotate_deg.x, env, 0), evalExprLocal(g.rotate_deg.y, env, 0), evalExprLocal(g.rotate_deg.z, env, 0)];
      const tr = [evalExprLocal(g.translate.x, env, 0), evalExprLocal(g.translate.y, env, 0), evalExprLocal(g.translate.z, env, 0)];
      const stag = Number(g.start_tag) || 0, rep = Number(g.repeat_count) || 0, tinc = Number(g.tag_increment) || 0;
      const idxs = segs.map((s, i) => (stag === 0 || s.tag >= stag) ? i : -1).filter(i => i >= 0);
      if (rep === 0) {
        idxs.forEach(i => {
          const ra = rotateXyzDeg(segs[i].a, rot), rb = rotateXyzDeg(segs[i].b, rot);
          segs[i].a = [ra[0] + tr[0], ra[1] + tr[1], ra[2] + tr[2]];
          segs[i].b = [rb[0] + tr[0], rb[1] + tr[1], rb[2] + tr[2]];
          segs[i].c = [(segs[i].a[0] + segs[i].b[0]) * 0.5, (segs[i].a[1] + segs[i].b[1]) * 0.5, (segs[i].a[2] + segs[i].b[2]) * 0.5];
        });
      } else {
        let prev = idxs.map(i => ({ ...segs[i] }));
        for (let step = 1; step <= rep; step++) {
          const next = [];
          prev.forEach(s => {
            const ra = rotateXyzDeg(s.a, rot), rb = rotateXyzDeg(s.b, rot);
            const na = [ra[0] + tr[0], ra[1] + tr[1], ra[2] + tr[2]], nb = [rb[0] + tr[0], rb[1] + tr[1], rb[2] + tr[2]];
            const nt = s.tag > 0 ? s.tag + tinc * step : 0;
            pushSeg(na, nb, nt, s.segInTag);
            next.push({ tag: s.tag, segInTag: s.segInTag, a: na, b: nb });
          });
          prev = next;
        }
      }
    } else if (g.type === 'reflect') {
      const tinc = Number(g.tag_increment) || 0;
      let pIdx = 0;
      for (const [en, m] of [[g.reflect_x, [-1, 1, 1]], [g.reflect_y, [1, -1, 1]], [g.reflect_z, [1, 1, -1]]]) {
        if (!en) continue;
        pIdx++;
        const curLen = segs.length;
        for (let i = 0; i < curLen; i++) {
          const s = segs[i];
          pushSeg([s.a[0] * m[0], s.a[1] * m[1], s.a[2] * m[2]], [s.b[0] * m[0], s.b[1] * m[1], s.b[2] * m[2]], s.tag > 0 ? s.tag + tinc * pIdx : 0, s.segInTag);
        }
      }
    } else if (g.type === 'scale') {
      const f = evalExprLocal(g.factor, env, 1);
      segs.forEach(s => {
        s.a = [s.a[0] * f, s.a[1] * f, s.a[2] * f];
        s.b = [s.b[0] * f, s.b[1] * f, s.b[2] * f];
        s.c = [s.c[0] * f, s.c[1] * f, s.c[2] * f];
      });
    }
  }
  return segs;
}
