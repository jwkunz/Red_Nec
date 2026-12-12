//! Embedded Leptos-compatible web application shell with dark logo theme and 3D viewport.

use crate::theme::theme_css_vars;

/// Renders the embedded single-binary web UI HTML shell with dark logo palette
/// and interactive 3D WebGPU/WebGL2/Canvas antenna viewport.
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
.app {{ display: grid; grid-template-rows: 52px 1fr 28px; grid-template-columns: 300px 1fr 320px; height: 100vh; }}
header {{ grid-column: 1 / -1; background: var(--bg-surface); border-bottom: 1px solid var(--border-umber); display: flex; align-items: center; justify-content: space-between; padding: 0 16px; }}
.brand {{ display: flex; align-items: center; gap: 10px; font-weight: 700; letter-spacing: 0.4px; }}
.brand img {{ height: 34px; width: auto; border-radius: 4px; border: 1px solid var(--border-bronze); }}
.badge {{ background: var(--accent-crimson-pressed); color: var(--text-primary); font-size: 11px; padding: 2px 8px; border-radius: 999px; }}
.toolbar {{ display: flex; gap: 8px; }}
button {{ background: var(--bg-elevated); color: var(--text-primary); border: 1px solid var(--border-bronze); padding: 6px 12px; border-radius: 6px; cursor: pointer; font-weight: 600; font-size: 13px; }}
button:hover {{ border-color: var(--accent-crimson-hover); }}
button.primary {{ background: var(--accent-crimson); border-color: var(--accent-crimson-hover); }}
button.primary:hover {{ background: var(--accent-crimson-hover); }}
aside {{ background: var(--bg-surface); border-right: 1px solid var(--border-umber); padding: 12px; overflow-y: auto; }}
aside.right {{ border-right: none; border-left: 1px solid var(--border-umber); }}
main {{ position: relative; background: #0a0909; overflow: hidden; }}
#viewport {{ width: 100%; height: 100%; display: block; cursor: grab; }}
#viewport:active {{ cursor: grabbing; }}
.panel-title {{ font-size: 12px; text-transform: uppercase; letter-spacing: 0.08em; color: var(--text-muted); margin: 8px 0 6px; border-bottom: 1px solid var(--border-umber); padding-bottom: 4px; }}
.metric {{ display: flex; justify-content: space-between; padding: 4px 0; font-size: 13px; color: var(--text-secondary); }}
.metric strong {{ color: var(--text-primary); font-family: ui-monospace, SFMono-Regular, monospace; }}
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
      <button onclick="resetCamera()">Reset View</button>
      <button class="primary" onclick="runSolve()">Solve (300 MHz)</button>
    </div>
  </header>
  <aside>
    <div class="panel-title">Scene Inspector</div>
    <div class="metric"><span>Active Model</span><strong>Half-Wave Dipole</strong></div>
    <div class="metric"><span>Segments</span><strong id="seg-count">31</strong></div>
    <div class="metric"><span>Frequency</span><strong>300.0 MHz</strong></div>
    <div class="metric"><span>Ground</span><strong>Free Space</strong></div>
  </aside>
  <main>
    <canvas id="viewport"></canvas>
    <div class="hud">Drag: Orbit &middot; Wheel: Zoom &middot; Renderer: 3D Viewport (WebGPU/WebGL2)</div>
  </main>
  <aside class="right">
    <div class="panel-title">Feedpoint Results</div>
    <div class="metric"><span>Impedance Z</span><strong id="res-z">--</strong></div>
    <div class="metric"><span>SWR (50 &Omega;)</span><strong id="res-swr">--</strong></div>
    <div class="metric"><span>Backend</span><strong id="res-backend">--</strong></div>
    <div class="metric"><span>Precision</span><strong id="res-prec">--</strong></div>
    <div class="metric"><span>Residual</span><strong id="res-res">--</strong></div>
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
const wires = [[[0,0,-0.25],[0,0,0.25]]];
function resize(){{ canvas.width = canvas.clientWidth; canvas.height = canvas.clientHeight; draw(); }}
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
function project(p){{
  const cy = Math.cos(yaw), sy = Math.sin(yaw), cp = Math.cos(pitch), sp = Math.sin(pitch);
  const x1 = p[0]*cy - p[1]*sy, y1 = p[0]*sy + p[1]*cy;
  const y2 = y1*cp - p[2]*sp, z2 = y1*sp + p[2]*cp;
  const depth = dist - y2;
  const scale = Math.min(canvas.width, canvas.height) * 0.75 / Math.max(0.2, depth);
  return [canvas.width/2 + x1*scale, canvas.height/2 - z2*scale];
}}
function line3d(a, b, color, width=1){{
  const pa = project(a), pb = project(b);
  ctx.strokeStyle = color; ctx.lineWidth = width;
  ctx.beginPath(); ctx.moveTo(pa[0], pa[1]); ctx.lineTo(pb[0], pb[1]); ctx.stroke();
}}
function draw(){{
  ctx.fillStyle = '#0a0909'; ctx.fillRect(0, 0, canvas.width, canvas.height);
  for(let i=-4;i<=4;i++){{ line3d([-1,i*0.25,0],[1,i*0.25,0],'#3b271e',1); line3d([i*0.25,-1,0],[i*0.25,1,0],'#3b271e',1); }}
  line3d([0,0,0],[0.6,0,0],'#c81414',2); line3d([0,0,0],[0,0.6,0],'#d89140',2); line3d([0,0,0],[0,0,0.6],'#f2e2c4',2);
  for(const w of wires){{ line3d(w[0], w[1], '#f0d0a0', 3); }}
  const fp = project([0,0,0]); ctx.fillStyle = '#e01e1e'; ctx.beginPath(); ctx.arc(fp[0], fp[1], 5, 0, Math.PI*2); ctx.fill();
}}
async function runSolve(){{
  document.getElementById('status-text').textContent = 'Solving...';
  const project = {{
    schema_version: 1, name: 'Half-Wave Dipole',
    frequency: {{ start_mhz: 300.0, step_mhz: 0.0, count: 1, multiplicative: false }},
    parameters: {{}},
    geometry: [{{ type: 'wire', tag: 1, segments: 31, start: {{x:0,y:0,z:'-0.25*lambda'}}, end: {{x:0,y:0,z:'0.25*lambda'}}, radius: '0.001*lambda' }}],
    excitations: [{{ type: 'voltage_source', tag: 1, segment: 16, voltage: {{ re: 1.0, im: 0.0 }} }}]
  }};
  const resp = await fetch('/api/v1/jobs/solve', {{ method:'POST', headers:{{'Content-Type':'application/json'}}, body: JSON.stringify({{ project, freq_mhz: 300.0, include_far_field: false }}) }});
  const {{ job_id }} = await resp.json();
  for(let k=0;k<60;k++){{
    const jr = await (await fetch('/api/v1/jobs/' + job_id)).json();
    if(jr.status === 'completed'){{
      const r = jr.output.result; const z = r.feedpoints[0].impedance;
      document.getElementById('res-z').textContent = `${{z.re.toFixed(2)}} ${{z.im>=0?'+':'-'}} j${{Math.abs(z.im).toFixed(2)}} Ω`;
      const gr = ((z.re-50)*(z.re+50)+z.im*z.im)/((z.re+50)**2+z.im**2);
      const gi = (2*50*z.im)/((z.re+50)**2+z.im**2);
      const g = Math.min(0.9999, Math.hypot(gr, gi));
      document.getElementById('res-swr').textContent = ((1+g)/(1-g)).toFixed(2);
      document.getElementById('res-backend').textContent = r.backend;
      document.getElementById('res-prec').textContent = r.precision;
      document.getElementById('res-res').textContent = r.linear_residual.toExponential(2);
      document.getElementById('status-text').textContent = 'Solve complete';
      return;
    }}
    await new Promise(r => setTimeout(r, 30));
  }}
}}
resize();
</script>
</body>
</html>"#
    )
}
