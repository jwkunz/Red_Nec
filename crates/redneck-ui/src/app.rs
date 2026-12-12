//! Embedded web application shell with dark logo theme, 3D wire editor, templates,
//! 3D radiation pattern overlay, 2D polar plot, Smith chart, and frequency sweep plots.

use crate::theme::theme_css_vars;

/// Renders the embedded single-binary web UI HTML shell.
pub fn render_app_shell_html() -> String {
    let css_vars = theme_css_vars();
    let ver = redneck_core::VERSION;
    format!(
        r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8"/>
<meta name="viewport" content="width=device-width,initial-scale=1"/>
<title>Red_Neck v{ver} — Electromagnetic Studio</title>
<style>
{css_vars}
* {{ box-sizing: border-box; }}
html, body {{ margin: 0; padding: 0; height: 100%; background: var(--bg-primary); color: var(--text-primary); font-family: system-ui, -apple-system, Segoe UI, Roboto, sans-serif; overflow: hidden; }}
.app {{ display: grid; grid-template-rows: 52px 1fr 28px; grid-template-columns: 310px 1fr 360px; height: 100vh; }}
header {{ grid-column: 1 / -1; background: var(--bg-surface); border-bottom: 1px solid var(--border-umber); display: flex; align-items: center; justify-content: space-between; padding: 0 16px; }}
.brand {{ display: flex; align-items: center; gap: 10px; font-weight: 700; letter-spacing: 0.4px; }}
.brand img {{ height: 34px; width: auto; border-radius: 4px; border: 1px solid var(--border-bronze); }}
.badge {{ background: var(--accent-crimson-pressed); color: var(--text-primary); font-size: 11px; padding: 2px 8px; border-radius: 999px; }}
.toolbar {{ display: flex; gap: 8px; align-items: center; }}
button, select, input {{ background: var(--bg-elevated); color: var(--text-primary); border: 1px solid var(--border-bronze); padding: 6px 10px; border-radius: 6px; font-size: 13px; }}
button {{ cursor: pointer; font-weight: 600; }}
button:hover {{ border-color: var(--accent-crimson-hover); }}
button.primary {{ background: var(--accent-crimson); border-color: var(--accent-crimson-hover); }}
button.primary:hover {{ background: var(--accent-crimson-hover); }}
aside {{ background: var(--bg-surface); border-right: 1px solid var(--border-umber); padding: 12px; overflow-y: auto; }}
aside.right {{ border-right: none; border-left: 1px solid var(--border-umber); }}
main {{ position: relative; background: #0a0909; overflow: hidden; }}
#viewport {{ width: 100%; height: 100%; display: block; cursor: grab; }}
#viewport:active {{ cursor: grabbing; }}
.panel-title {{ font-size: 12px; text-transform: uppercase; letter-spacing: 0.08em; color: var(--text-muted); margin: 12px 0 6px; border-bottom: 1px solid var(--border-umber); padding-bottom: 4px; }}
.metric {{ display: flex; justify-content: space-between; padding: 4px 0; font-size: 13px; color: var(--text-secondary); }}
.metric strong {{ color: var(--text-primary); font-family: ui-monospace, SFMono-Regular, monospace; }}
.row {{ display: flex; gap: 6px; margin-bottom: 6px; align-items: center; }}
.row input, .row select {{ width: 100%; }}
.wire-item {{ display:flex; justify-content:space-between; align-items:center; padding: 5px 8px; background: var(--bg-elevated); border: 1px solid var(--border-umber); border-radius: 5px; margin-bottom: 4px; font-size: 12px; }}
.plot-box {{ background: var(--bg-primary); border: 1px solid var(--border-umber); border-radius: 6px; padding: 6px; margin-top: 6px; }}
.plot-canvas {{ width: 100%; height: 170px; display: block; }}
footer {{ grid-column: 1 / -1; background: var(--bg-surface); border-top: 1px solid var(--border-umber); display: flex; align-items: center; justify-content: space-between; padding: 0 12px; font-size: 12px; color: var(--text-muted); }}
.hud {{ position: absolute; left: 12px; bottom: 12px; background: rgba(20,16,16,0.85); border: 1px solid var(--border-umber); padding: 6px 10px; border-radius: 6px; font-size: 12px; color: var(--text-secondary); pointer-events: none; }}
</style>
</head>
<body>
<div class="app">
  <header>
    <div class="brand">
      <img src="/api/v1/logo.png" alt="Red_Neck"/>
      <span>Red_Neck</span>
      <span class="badge">v{ver}</span>
    </div>
    <div class="toolbar">
      <select id="template-select"></select>
      <button onclick="loadSelectedTemplate()">Template</button>
      <button onclick="undoEdit()">Undo</button>
      <button onclick="redoEdit()">Redo</button>
      <button onclick="resetCamera()">Reset</button>
      <select id="precision-select" title="Numerical Precision"><option value="strict_f64">Strict f64</option><option value="mixed">Mixed (f32+f64)</option><option value="fast_f32">Fast f32</option></select>
      <button onclick="runSweep()">Sweep</button>
      <button onclick="runOptimize()">Optimize</button>
      <button class="primary" onclick="runSolve()">Solve</button>
    </div>
  </header>
  <aside>
    <div class="panel-title">Project &amp; Frequency (MHz)</div>
    <div class="row"><input id="freq-input" type="number" step="0.1" value="300.0" title="Start MHz"/><input id="step-input" type="number" step="0.1" value="5.0" title="Step MHz"/><input id="count-input" type="number" value="5" title="Count"/></div>
    <div class="panel-title">3D Overlay</div>
    <div class="row"><label style="font-size:12px"><input id="toggle-pattern" type="checkbox" checked onchange="draw()"/> 3D Pattern</label><label style="font-size:12px"><input id="toggle-currents" type="checkbox" checked onchange="draw()"/> Currents</label><label style="font-size:12px"><input id="toggle-nf" type="checkbox" onchange="toggleNearField()"/> Near-Field</label></div>
    <div class="row"><label style="font-size:12px;width:100%">Phase <input id="phase-slider" type="range" min="0" max="360" value="0" oninput="draw()"/></label></div>
    <div class="panel-title">Parametric Variables</div>
    <div id="param-list"></div>
    <div class="panel-title">Add Wire (GW)</div>
    <div class="row"><input id="w-x1" value="0" placeholder="x1"/><input id="w-y1" value="0" placeholder="y1"/><input id="w-z1" value="-0.25" placeholder="z1"/></div>
    <div class="row"><input id="w-x2" value="0" placeholder="x2"/><input id="w-y2" value="0" placeholder="y2"/><input id="w-z2" value="0.25" placeholder="z2"/></div>
    <div class="row"><input id="w-segs" type="number" value="11" title="Segments"/><button onclick="addWire()">+ Wire</button></div>
    <div class="panel-title">Scene Inspector</div>
    <div id="wire-list"></div>
  </aside>
  <main>
    <canvas id="viewport"></canvas>
    <div class="hud">Drag: Orbit &middot; Wheel: Zoom &middot; Renderer: 3D Viewport (WebGPU/WebGL2)</div>
  </main>
  <aside class="right">
    <div class="panel-title">Feedpoint Results</div>
    <div class="metric"><span>Impedance Z</span><strong id="res-z">--</strong></div>
    <div class="metric"><span>SWR (50 &Omega;)</span><strong id="res-swr">--</strong></div>
    <div class="metric"><span>Peak Gain</span><strong id="res-gain">--</strong></div>
    <div class="metric"><span>Backend / Prec</span><strong id="res-backend">--</strong></div>
    <div class="metric"><span>Residual</span><strong id="res-res">--</strong></div>
    <div class="panel-title">2D Polar Cut (Elevation)</div>
    <div class="plot-box"><canvas id="polar-canvas" class="plot-canvas"></canvas></div>
    <div class="panel-title">Smith Chart &amp; SWR Sweep</div>
    <div class="plot-box"><canvas id="smith-canvas" class="plot-canvas"></canvas></div>
    <div class="panel-title">Geometry Linter</div>
    <div id="lint-box" style="font-size:12px;color:var(--text-secondary)">Click Solve to validate</div>
  </aside>
  <footer>
    <span id="status-text">Ready</span>
    <span>Red_Neck &middot; MIT OR Apache-2.0</span>
  </footer>
</div>
<script>
const canvas = document.getElementById('viewport');
const ctx = canvas.getContext('2d');
let yaw = 0.78, pitch = 0.45, dist = 2.4, dragging = false, lx = 0, ly = 0;
let undoStack = [], redoStack = [], lastFarField = null, lastSweep = null, lastSolve = null, lastNearField = null;
let currentProject = {{
  schema_version: 1, name: 'Half-Wave Dipole',
  frequency: {{ start_mhz: 300.0, step_mhz: 5.0, count: 5, multiplicative: false }},
  parameters: {{ half_len: '0.2375 * lambda' }},
  geometry: [{{ type: 'wire', tag: 1, segments: 21, start: {{x:0,y:0,z:'-half_len'}}, end: {{x:0,y:0,z:'half_len'}}, radius: 0.001 }}],
  excitations: [{{ type: 'voltage_source', tag: 1, segment: 11, voltage: {{ re: 1.0, im: 0.0 }} }}],
  loads: [], transmission_lines: [], networks: [], ground: {{ type: 'free_space' }}, extended_kernel: false
}};
function pushUndo(){{ undoStack.push(JSON.stringify(currentProject)); redoStack = []; }}
function undoEdit(){{ if(!undoStack.length) return; redoStack.push(JSON.stringify(currentProject)); currentProject = JSON.parse(undoStack.pop()); renderInspector(); draw(); }}
function redoEdit(){{ if(!redoStack.length) return; undoStack.push(JSON.stringify(currentProject)); currentProject = JSON.parse(redoStack.pop()); renderInspector(); draw(); }}
function resize(){{ canvas.width = canvas.clientWidth; canvas.height = canvas.clientHeight; draw(); drawPolar(); drawSmith(); }}
window.addEventListener('resize', resize);
canvas.addEventListener('mousedown', e => {{ dragging = true; lx = e.clientX; ly = e.clientY; }});
window.addEventListener('mouseup', () => dragging = false);
window.addEventListener('mousemove', e => {{
  if(!dragging) return;
  yaw += (e.clientX - lx) * 0.008;
  pitch = Math.max(-1.5, Math.min(1.5, pitch + (e.clientY - ly) * 0.008));
  lx = e.clientX; ly = e.clientY; draw();
}});
canvas.addEventListener('wheel', e => {{ e.preventDefault(); dist = Math.max(0.3, Math.min(20, dist * (1 + e.deltaY * 0.001))); draw(); }});
function resetCamera(){{ yaw = 0.78; pitch = 0.45; dist = 2.4; draw(); }}
function numOr(v, fallback){{ const n = Number(v); return Number.isFinite(n) ? n : fallback; }}
function project3d(p){{
  const cy = Math.cos(yaw), sy = Math.sin(yaw), cp = Math.cos(pitch), sp = Math.sin(pitch);
  const x1 = p[0]*cy - p[1]*sy, y1 = p[0]*sy + p[1]*cy;
  const y2 = y1*cp - p[2]*sp, z2 = y1*sp + p[2]*cp;
  const depth = dist - y2;
  const scale = Math.min(canvas.width, canvas.height) * 0.75 / Math.max(0.2, depth);
  return [canvas.width/2 + x1*scale, canvas.height/2 - z2*scale];
}}
function line3d(a, b, color, width=1){{
  const pa = project3d(a), pb = project3d(b);
  ctx.strokeStyle = color; ctx.lineWidth = width;
  ctx.beginPath(); ctx.moveTo(pa[0], pa[1]); ctx.lineTo(pb[0], pb[1]); ctx.stroke();
}}
function drawAxisGuides(){{
  const len = 0.22, lbl = 0.27;
  const axes = [
    ['X', [len,0,0], [lbl,0,0], 'rgba(239,68,68,0.28)', 'rgba(239,68,68,0.55)'],
    ['Y', [0,len,0], [0,lbl,0], 'rgba(34,197,94,0.28)', 'rgba(34,197,94,0.55)'],
    ['Z', [0,0,len], [0,0,lbl], 'rgba(59,130,246,0.28)', 'rgba(59,130,246,0.55)']
  ];
  ctx.font = '600 11px ui-monospace, SFMono-Regular, monospace';
  ctx.textAlign = 'center'; ctx.textBaseline = 'middle';
  for(const [name, tip, lpos, lineCol, textCol] of axes){{
    line3d([0,0,0], tip, lineCol, 1.25);
    const lp = project3d(lpos);
    ctx.fillStyle = textCol; ctx.fillText(name, lp[0], lp[1]);
  }}
}}
function draw(){{
  ctx.fillStyle = '#0a0909'; ctx.fillRect(0, 0, canvas.width, canvas.height);
  for(let i=-4;i<=4;i++){{ line3d([-1,i*0.25,0],[1,i*0.25,0],'rgba(59,39,30,0.55)',1); line3d([i*0.25,-1,0],[i*0.25,1,0],'rgba(59,39,30,0.55)',1); }}
  drawAxisGuides();
  if(lastFarField && document.getElementById('toggle-pattern').checked){{
    const maxG = lastFarField.peak_gain_dbi || 0, minG = maxG - 30;
    for(const pt of lastFarField.points){{
      const norm = Math.max(0, Math.min(1, (pt.gain_total_dbi - minG) / 30));
      const r = norm * 0.8;
      const t = pt.theta_deg * Math.PI / 180, p = pt.phi_deg * Math.PI / 180;
      const s = project3d([r*Math.sin(t)*Math.cos(p), r*Math.sin(t)*Math.sin(p), r*Math.cos(t)]);
      ctx.fillStyle = norm > 0.7 ? 'rgba(242,226,196,0.55)' : 'rgba(200,20,20,0.35)';
      ctx.fillRect(s[0]-1, s[1]-1, 2, 2);
    }}
  }}
  if(lastNearField && document.getElementById('toggle-nf').checked){{
    const maxE = Math.max(1e-6, ...lastNearField.map(p => p.e_mag_v_per_m));
    for(const p of lastNearField){{
      const norm = Math.min(1, p.e_mag_v_per_m / maxE);
      const s = project3d(p.position);
      ctx.fillStyle = p.power_density_w_per_m2 > 10.0 ? 'rgba(242,226,196,0.9)' : `rgba(220,38,38,${{(0.15 + 0.7 * norm).toFixed(2)}})`;
      ctx.fillRect(s[0]-3, s[1]-3, 6, 6);
    }}
  }}
  for(const g of currentProject.geometry){{
    if(g.type === 'wire'){{ line3d([numOr(g.start.x,0), numOr(g.start.y,0), numOr(g.start.z,-0.25)], [numOr(g.end.x,0), numOr(g.end.y,0), numOr(g.end.z,0.25)], '#f0d0a0', 3); }}
  }}
  if(lastSolve && document.getElementById('toggle-currents').checked && lastSolve.currents.length){{
    const ph = (Number(document.getElementById('phase-slider').value) || 0) * Math.PI / 180;
    const maxI = Math.max(1e-9, ...lastSolve.currents.map(c => Math.hypot(c.re, c.im)));
    const n = lastSolve.currents.length;
    for(let i=0;i<n;i++){{
      const z = -0.25 + 0.5 * (i + 0.5) / n;
      const c = lastSolve.currents[i];
      const inst = (c.re * Math.cos(ph) - c.im * Math.sin(ph)) / maxI;
      line3d([0, 0, z], [inst * 0.25, 0, z], inst >= 0 ? '#f2e2c4' : '#dc2626', 2);
    }}
  }}
  const fp = project3d([0,0,0]); ctx.fillStyle = '#e01e1e'; ctx.beginPath(); ctx.arc(fp[0], fp[1], 5, 0, Math.PI*2); ctx.fill();
}}
function drawPolar(){{
  const c = document.getElementById('polar-canvas'); c.width = c.clientWidth; c.height = c.clientHeight;
  const g = c.getContext('2d'); g.fillStyle = '#0b0a0a'; g.fillRect(0,0,c.width,c.height);
  const cx = c.width/2, cy = c.height/2, R = Math.min(cx,cy)*0.84;
  g.strokeStyle = '#3b271e';
  for(let k=1;k<=3;k++){{ g.beginPath(); g.arc(cx,cy,R*k/3,0,Math.PI*2); g.stroke(); }}
  if(!lastFarField) return;
  const cut = lastFarField.points.filter(p => Math.abs(p.phi_deg) < 1e-3);
  const maxG = lastFarField.peak_gain_dbi || 0, minG = maxG - 30;
  g.strokeStyle = '#dc2626'; g.lineWidth = 2; g.beginPath();
  cut.forEach((pt, idx) => {{
    const r = R * Math.max(0, Math.min(1, (pt.gain_total_dbi - minG) / 30));
    const a = pt.theta_deg * Math.PI / 180;
    const x = cx + r * Math.sin(a), y = cy - r * Math.cos(a);
    if(idx===0) g.moveTo(x,y); else g.lineTo(x,y);
  }}); g.stroke();
}}
function drawSmith(){{
  const c = document.getElementById('smith-canvas'); c.width = c.clientWidth; c.height = c.clientHeight;
  const g = c.getContext('2d'); g.fillStyle = '#0b0a0a'; g.fillRect(0,0,c.width,c.height);
  const cx = c.width/2, cy = c.height/2, R = Math.min(cx,cy)*0.84;
  g.strokeStyle = '#583828'; g.beginPath(); g.arc(cx,cy,R,0,Math.PI*2); g.stroke();
  g.strokeStyle = '#3b271e'; g.beginPath(); g.moveTo(cx-R,cy); g.lineTo(cx+R,cy); g.stroke();
  g.setLineDash([4,3]); g.strokeStyle = '#c81414'; g.beginPath(); g.arc(cx,cy,R/3,0,Math.PI*2); g.stroke(); g.setLineDash([]);
  if(!lastSweep || !lastSweep.points.length) return;
  g.strokeStyle = '#f2e2c4'; g.lineWidth = 2; g.beginPath();
  lastSweep.points.forEach((pt, idx) => {{
    const x = cx + R * pt.gamma.re, y = cy - R * pt.gamma.im;
    if(idx===0) g.moveTo(x,y); else g.lineTo(x,y);
  }}); g.stroke();
}}
function renderInspector(){{
  document.getElementById('freq-input').value = currentProject.frequency.start_mhz;
  document.getElementById('step-input').value = currentProject.frequency.step_mhz;
  document.getElementById('count-input').value = currentProject.frequency.count;
  const pl = document.getElementById('param-list'); pl.innerHTML = '';
  for(const [k,v] of Object.entries(currentProject.parameters || {{}})){{ const div = document.createElement('div'); div.className = 'row'; div.innerHTML = `<span style="min-width:85px;font-size:12px;color:var(--text-secondary)">${{k}}</span><input value="${{v}}" onchange="setParam('${{k}}', this.value)"/>`; pl.appendChild(div); }}
  const wl = document.getElementById('wire-list'); wl.innerHTML = '';
  currentProject.geometry.forEach((g, idx) => {{ const div = document.createElement('div'); div.className = 'wire-item'; div.innerHTML = `<span>#${{idx+1}} ${{g.type}} (tag ${{g.tag ?? '-'}})</span><button onclick="removeGeom(${{idx}})">x</button>`; wl.appendChild(div); }});
}}
function setParam(k, v){{ pushUndo(); const n = Number(v); currentProject.parameters[k] = Number.isFinite(n) ? n : v; }}
function removeGeom(idx){{ pushUndo(); currentProject.geometry.splice(idx, 1); renderInspector(); draw(); }}
function addWire(){{
  pushUndo(); const tag = currentProject.geometry.length + 1;
  const parseV = s => {{ const n = Number(s); return Number.isFinite(n) ? n : s; }};
  currentProject.geometry.push({{ type: 'wire', tag, segments: Number(document.getElementById('w-segs').value) || 11, start: {{ x: parseV(document.getElementById('w-x1').value), y: parseV(document.getElementById('w-y1').value), z: parseV(document.getElementById('w-z1').value) }}, end: {{ x: parseV(document.getElementById('w-x2').value), y: parseV(document.getElementById('w-y2').value), z: parseV(document.getElementById('w-z2').value) }}, radius: 0.001 }});
  renderInspector(); draw();
}}
async function loadTemplates(){{
  const list = await (await fetch('/api/v1/templates')).json();
  const sel = document.getElementById('template-select');
  list.forEach(t => {{ const o = document.createElement('option'); o.value = t.id; o.textContent = t.name; sel.appendChild(o); }});
}}
async function loadSelectedTemplate(){{
  const id = document.getElementById('template-select').value;
  const freq = Number(document.getElementById('freq-input').value) || 146.0;
  pushUndo();
  currentProject = await (await fetch('/api/v1/templates/build', {{ method:'POST', headers:{{'Content-Type':'application/json'}}, body: JSON.stringify({{ template: id, freq_mhz: freq }}) }})).json();
  renderInspector(); draw();
}}
function syncFreq(){{
  currentProject.frequency.start_mhz = Number(document.getElementById('freq-input').value) || 300.0;
  currentProject.frequency.step_mhz = Number(document.getElementById('step-input').value) || 5.0;
  currentProject.frequency.count = Math.max(1, Number(document.getElementById('count-input').value) || 1);
}}
async function pollJob(job_id){{
  for(let k=0;k<100;k++){{
    const jr = await (await fetch('/api/v1/jobs/' + job_id)).json();
    if(jr.status === 'completed' || jr.status === 'failed') return jr;
    await new Promise(r => setTimeout(r, 30));
  }}
  return null;
}}
async function runSolve(){{
  syncFreq(); document.getElementById('status-text').textContent = 'Solving...';
  const lint = await (await fetch('/api/v1/lint', {{ method:'POST', headers:{{'Content-Type':'application/json'}}, body: JSON.stringify(currentProject) }})).json();
  document.getElementById('lint-box').textContent = `${{lint.segment_count}} segs, ${{lint.diagnostics.length}} diagnostic(s)`;
  const prec = document.getElementById('precision-select').value || 'strict_f64';
  const {{ job_id }} = await (await fetch('/api/v1/jobs/solve', {{ method:'POST', headers:{{'Content-Type':'application/json'}}, body: JSON.stringify({{ project: currentProject, freq_mhz: currentProject.frequency.start_mhz, include_far_field: true, precision: prec }}) }})).json();
  const jr = await pollJob(job_id);
  if(jr && jr.status === 'completed'){{ const r = jr.output.result; lastSolve = r; const z = r.feedpoints[0].impedance; lastFarField = jr.output.far_field;
    document.getElementById('res-z').textContent = `${{z.re.toFixed(2)}} ${{z.im>=0?'+':'-'}} j${{Math.abs(z.im).toFixed(2)}} Ω`;
    const gr = ((z.re-50)*(z.re+50)+z.im*z.im)/((z.re+50)**2+z.im**2), gi = (2*50*z.im)/((z.re+50)**2+z.im**2);
    const g = Math.min(0.9999, Math.hypot(gr, gi));
    document.getElementById('res-swr').textContent = ((1+g)/(1-g)).toFixed(2);
    document.getElementById('res-gain').textContent = lastFarField ? `${{lastFarField.peak_gain_dbi.toFixed(2)}} dBi` : '--';
    document.getElementById('res-backend').textContent = `${{r.backend}} / ${{r.precision}}`;
    document.getElementById('res-res').textContent = r.linear_residual.toExponential(2);
    document.getElementById('status-text').textContent = 'Solve complete';
    draw(); drawPolar();
  }}
}}
async function runSweep(){{
  syncFreq(); document.getElementById('status-text').textContent = 'Sweeping...';
  const {{ job_id }} = await (await fetch('/api/v1/jobs/sweep', {{ method:'POST', headers:{{'Content-Type':'application/json'}}, body: JSON.stringify({{ project: currentProject, z0_ohm: 50.0 }}) }})).json();
  const jr = await pollJob(job_id);
  if(jr && jr.status === 'completed'){{ lastSweep = jr.output.result; drawSmith(); document.getElementById('status-text').textContent = `Sweep complete (${{lastSweep.points.length}} pts)`; }}
}}
async function runOptimize(){{
  const keys = Object.keys(currentProject.parameters || {{}});
  if(!keys.length){{ document.getElementById('status-text').textContent = 'Add a numeric parameter to optimize'; return; }}
  const k = keys[0]; const curVal = Number(currentProject.parameters[k]) || 0.2375;
  syncFreq(); document.getElementById('status-text').textContent = `Optimizing ${{k}}...`;
  const config = {{
    algorithm: 'nelder_mead',
    bounds: [{{ name: k, min: curVal * 0.7, max: curVal * 1.3, initial: curVal }}],
    frequencies_mhz: [currentProject.frequency.start_mhz],
    max_iterations: 15, population_size: 8, seed: 42, precision: 'fast_f32'
  }};
  const {{ job_id }} = await (await fetch('/api/v1/jobs/optimize', {{ method:'POST', headers:{{'Content-Type':'application/json'}}, body: JSON.stringify({{ project: currentProject, config }}) }})).json();
  const jr = await pollJob(job_id);
  if(jr && jr.status === 'completed'){{ const res = jr.output.result; currentProject = res.best_project; renderInspector(); draw(); document.getElementById('status-text').textContent = `Optimized ${{k}}=${{res.best_params[k].toFixed(4)}} (SWR ${{res.best_swr.toFixed(2)}})`; }}
}}
async function toggleNearField(){{
  if(!document.getElementById('toggle-nf').checked){{ draw(); return; }}
  syncFreq(); document.getElementById('status-text').textContent = 'Computing near-field slice...';
  lastNearField = await (await fetch('/api/v1/near-field', {{ method:'POST', headers:{{'Content-Type':'application/json'}}, body: JSON.stringify({{ project: currentProject, freq_mhz: currentProject.frequency.start_mhz }}) }})).json();
  document.getElementById('status-text').textContent = `Near-field slice ready (${{lastNearField.length}} pts)`;
  draw();
}}
loadTemplates(); renderInspector(); resize();
</script>
</body>
</html>"#
    )
}
