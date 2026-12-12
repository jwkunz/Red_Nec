//! Embedded web application shell with dark logo theme, File/Edit/Run/View/Help ribbon,
//! 3D wire editor, templates, 3D radiation pattern overlay, 2D polar plot, Smith chart,
//! frequency sweeps, and optimizer dialogs.

use crate::theme::theme_css_vars;

/// Renders the embedded single-binary web UI HTML shell.
pub fn render_app_shell_html() -> String {
    let css_vars = theme_css_vars();
    let ver = rednec_core::VERSION;
    format!(
        r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8"/>
<meta name="viewport" content="width=device-width,initial-scale=1"/>
<title>Red_Nec v{ver} — Electromagnetic Studio</title>
<style>
{css_vars}
* {{ box-sizing: border-box; }}
html, body {{ margin: 0; padding: 0; height: 100%; background: var(--bg-primary); color: var(--text-primary); font-family: system-ui, -apple-system, Segoe UI, Roboto, sans-serif; overflow: hidden; }}
.app {{ display: grid; grid-template-rows: 34px 48px 1fr auto 28px; grid-template-columns: 310px 1fr 360px; height: 100vh; }}
.menubar {{ grid-column: 1 / -1; background: #100d0d; border-bottom: 1px solid var(--border-umber); display: flex; align-items: center; padding: 0 10px; gap: 4px; user-select: none; position: relative; z-index: 40; }}
.menu-item {{ position: relative; }}
.menu-trigger {{ background: transparent; border: 1px solid transparent; color: var(--text-secondary); padding: 4px 10px; border-radius: 4px; font-size: 13px; font-weight: 500; cursor: pointer; }}
.menu-trigger:hover, .menu-item.open .menu-trigger {{ background: var(--bg-elevated); border-color: var(--border-umber); color: var(--text-primary); }}
.menu-dropdown {{ display: none; position: absolute; top: 100%; left: 0; min-width: 215px; background: var(--bg-surface); border: 1px solid var(--border-bronze); border-radius: 6px; padding: 4px 0; box-shadow: 0 10px 28px rgba(0,0,0,0.75); z-index: 50; }}
.menu-item.open .menu-dropdown {{ display: block; }}
.menu-action {{ width: 100%; text-align: left; background: transparent; border: none; color: var(--text-primary); padding: 7px 14px; font-size: 13px; font-weight: 400; display: flex; justify-content: space-between; align-items: center; border-radius: 0; cursor: pointer; }}
.menu-action:hover {{ background: var(--accent-crimson-pressed); }}
.menu-sep {{ height: 1px; background: var(--border-umber); margin: 4px 0; }}
.menu-sub {{ position: relative; }}
.menu-sub > .menu-dropdown {{ top: -4px; left: 100%; display: none; }}
.menu-sub:hover > .menu-dropdown {{ display: block; }}
.menu-hint {{ color: var(--text-muted); font-size: 11px; margin-left: 16px; }}
header {{ grid-column: 1 / -1; background: var(--bg-surface); border-bottom: 1px solid var(--border-umber); display: flex; align-items: center; justify-content: space-between; padding: 0 14px; }}
.brand {{ display: flex; align-items: center; gap: 10px; font-weight: 700; letter-spacing: 0.4px; }}
.brand img {{ height: 30px; width: auto; border-radius: 4px; border: 1px solid var(--border-bronze); }}
.badge {{ background: var(--accent-crimson-pressed); color: var(--text-primary); font-size: 11px; padding: 2px 8px; border-radius: 999px; }}
.toolbar {{ display: flex; gap: 8px; align-items: center; }}
button, select, input {{ background: var(--bg-elevated); color: var(--text-primary); border: 1px solid var(--border-bronze); padding: 6px 10px; border-radius: 6px; font-size: 13px; }}
button {{ cursor: pointer; font-weight: 600; }}
button:hover {{ border-color: var(--accent-crimson-hover); }}
button.primary {{ background: var(--accent-crimson); border-color: var(--accent-crimson-hover); }}
button.primary:hover {{ background: var(--accent-crimson-hover); }}
button:disabled {{ opacity: 0.42; cursor: not-allowed; filter: grayscale(0.4); }}
aside {{ background: var(--bg-surface); border-right: 1px solid var(--border-umber); padding: 12px; overflow-y: auto; }}
aside.right {{ border-right: none; border-left: 1px solid var(--border-umber); }}
main {{ position: relative; background: #0a0909; overflow: hidden; }}
.pane-hidden {{ display: none !important; }}
#viewport {{ width: 100%; height: 100%; display: block; cursor: grab; }}
#viewport:active {{ cursor: grabbing; }}
.panel-card {{ margin-bottom: 10px; }}
.panel-title {{ font-size: 12px; text-transform: uppercase; letter-spacing: 0.08em; color: var(--text-muted); margin: 0 0 6px; border-bottom: 1px solid var(--border-umber); padding-bottom: 4px; display: flex; justify-content: space-between; align-items: center; }}
.panel-title button {{ padding: 2px 6px; font-size: 10px; font-weight: 500; }}
.msg-log {{ background: var(--bg-primary); border: 1px solid var(--border-umber); border-radius: 6px; padding: 6px 8px; height: 150px; overflow-y: auto; font-family: ui-monospace, SFMono-Regular, monospace; font-size: 11px; line-height: 1.45; }}
.msg-entry {{ padding: 2px 0; border-bottom: 1px solid rgba(59,39,30,0.35); color: var(--text-secondary); word-break: break-word; }}
.msg-entry:last-child {{ border-bottom: none; }}
.msg-ts {{ color: var(--text-muted); margin-right: 6px; }}
.msg-lvl-info {{ color: var(--text-primary); }}
.msg-lvl-warn {{ color: #d89140; }}
.msg-lvl-error {{ color: #ef4444; font-weight: 600; }}
.msg-lvl-ok {{ color: #4ade80; }}
.metric {{ display: flex; justify-content: space-between; padding: 4px 0; font-size: 13px; color: var(--text-secondary); }}
.metric strong {{ color: var(--text-primary); font-family: ui-monospace, SFMono-Regular, monospace; }}
.row {{ display: flex; gap: 6px; margin-bottom: 6px; align-items: center; }}
.row input, .row select {{ width: 100%; }}
.wire-item {{ display:flex; justify-content:space-between; align-items:center; padding: 5px 8px; background: var(--bg-elevated); border: 1px solid var(--border-umber); border-radius: 5px; margin-bottom: 4px; font-size: 12px; gap: 6px; }}
.wire-item-main {{ flex: 1; cursor: pointer; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }}
.wire-item-main:hover {{ color: var(--accent-crimson-hover); }}
.wire-item-sub {{ display: block; font-size: 10px; color: var(--text-muted); }}
.var-card {{ background: var(--bg-elevated); border: 1px solid var(--border-umber); border-radius: 5px; padding: 6px 8px; margin-bottom: 5px; font-size: 12px; }}
.var-head {{ display: flex; justify-content: space-between; align-items: center; gap: 4px; }}
.var-tag {{ font-size: 9px; font-weight: 700; text-transform: uppercase; padding: 1px 5px; border-radius: 3px; letter-spacing: 0.04em; }}
.var-tag-constant {{ background: #3b271e; color: #f2e2c4; }}
.var-tag-parameter {{ background: #8f0e0e; color: #f2e2c4; }}
.var-tag-equation {{ background: #583828; color: #f0d0a0; }}
.var-slider {{ width: 100%; margin: 4px 0 2px; accent-color: var(--accent-crimson); }}
.var-desc {{ font-size: 10px; color: var(--text-muted); margin-top: 2px; }}
.plot-box {{ background: var(--bg-primary); border: 1px solid var(--border-umber); border-radius: 6px; padding: 6px; margin-top: 6px; }}
.plot-canvas {{ width: 100%; height: 170px; display: block; }}
.solver-status-panel {{ grid-column: 1 / -1; background: var(--bg-surface); border-top: 1px solid var(--border-umber); padding: 10px 16px; display: grid; grid-template-columns: 1.5fr 1fr; gap: 20px; align-items: center; }}
.status-block {{ display: flex; flex-direction: column; gap: 6px; min-width: 0; }}
.status-header {{ display: flex; justify-content: space-between; align-items: center; gap: 10px; font-size: 12px; }}
.status-title {{ text-transform: uppercase; letter-spacing: 0.08em; color: var(--text-muted); font-weight: 700; }}
.status-meta {{ font-family: ui-monospace, SFMono-Regular, monospace; color: var(--text-secondary); display: flex; gap: 12px; align-items: center; }}
.status-meta strong {{ color: var(--text-primary); }}
.stage-bar {{ display: flex; gap: 6px; width: 100%; }}
.stage-seg {{ flex: 1; display: flex; flex-direction: column; gap: 3px; min-width: 0; }}
.stage-track {{ height: 10px; background: var(--bg-primary); border: 1px solid var(--border-umber); border-radius: 4px; overflow: hidden; }}
.stage-fill {{ height: 100%; width: 0%; background: linear-gradient(90deg, var(--accent-crimson-pressed), var(--accent-crimson-hover)); transition: width 0.18s ease; }}
.stage-fill.done {{ background: linear-gradient(90deg, #8f0e0e, #d89140); }}
.stage-lbl {{ font-size: 10px; color: var(--text-muted); display: flex; justify-content: space-between; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }}
.stage-lbl.active {{ color: var(--text-primary); font-weight: 600; }}
.util-grid {{ display: grid; grid-template-columns: repeat(3, 1fr); gap: 12px; }}
.util-item {{ display: flex; flex-direction: column; gap: 4px; }}
.util-head {{ display: flex; justify-content: space-between; font-size: 11px; color: var(--text-secondary); }}
.util-head strong {{ font-family: ui-monospace, SFMono-Regular, monospace; color: var(--text-primary); }}
.util-track {{ height: 9px; background: var(--bg-primary); border: 1px solid var(--border-umber); border-radius: 4px; overflow: hidden; }}
.util-fill {{ height: 100%; width: 0%; transition: width 0.3s ease; }}
.util-fill.cpu {{ background: #dc2626; }}
.util-fill.gpu {{ background: #d89140; }}
.util-fill.ram {{ background: #f2e2c4; }}
.util-sub {{ font-size: 10px; color: var(--text-muted); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }}
footer {{ grid-column: 1 / -1; background: var(--bg-surface); border-top: 1px solid var(--border-umber); display: flex; align-items: center; justify-content: space-between; padding: 0 12px; font-size: 12px; color: var(--text-muted); }}
.hud {{ position: absolute; left: 12px; bottom: 12px; background: rgba(20,16,16,0.85); border: 1px solid var(--border-umber); padding: 6px 10px; border-radius: 6px; font-size: 12px; color: var(--text-secondary); pointer-events: none; }}
.modal-backdrop {{ display: none; position: fixed; inset: 0; background: rgba(0,0,0,0.72); z-index: 100; align-items: center; justify-content: center; }}
.modal-backdrop.open {{ display: flex; }}
.modal {{ background: var(--bg-surface); border: 1px solid var(--border-bronze); border-radius: 10px; width: 460px; max-width: 92vw; padding: 18px; box-shadow: 0 18px 48px rgba(0,0,0,0.85); }}
.modal h2 {{ margin: 0 0 12px; font-size: 16px; color: var(--text-primary); border-bottom: 1px solid var(--border-umber); padding-bottom: 8px; }}
.modal label {{ display: block; font-size: 12px; color: var(--text-secondary); margin: 8px 0 4px; }}
.modal-actions {{ display: flex; justify-content: flex-end; gap: 8px; margin-top: 16px; }}
.modal p {{ font-size: 13px; line-height: 1.5; color: var(--text-secondary); margin: 8px 0; }}
</style>
</head>
<body>
<input id="file-open-input" type="file" accept=".json,.nec" style="display:none" onchange="handleFileOpen(event)"/>
<div class="app" id="app-grid">
  <nav class="menubar" id="menubar">
    <div class="menu-item" data-menu="file">
      <button class="menu-trigger" onclick="toggleMenu('file')">File</button>
      <div class="menu-dropdown">
        <button class="menu-action" onclick="fileSave()"><span>Save</span><span class="menu-hint">Ctrl+S</span></button>
        <button class="menu-action" onclick="openModal('modal-save-as')"><span>Save As...</span><span class="menu-hint">Ctrl+Shift+S</span></button>
        <div class="menu-sep"></div>
        <button class="menu-action" onclick="triggerFileOpen()"><span>Open...</span><span class="menu-hint">Ctrl+O</span></button>
        <div class="menu-sub">
          <button class="menu-action"><span>Open Recent</span><span class="menu-hint">&#9656;</span></button>
          <div class="menu-dropdown" id="menu-recents"></div>
        </div>
        <div class="menu-sub">
          <button class="menu-action"><span>Open Template</span><span class="menu-hint">&#9656;</span></button>
          <div class="menu-dropdown" id="menu-templates"></div>
        </div>
      </div>
    </div>
    <div class="menu-item" data-menu="edit">
      <button class="menu-trigger" onclick="toggleMenu('edit')">Edit</button>
      <div class="menu-dropdown">
        <button class="menu-action" onclick="closeMenus(); undoEdit()"><span>Undo</span><span class="menu-hint">Ctrl+Z</span></button>
        <button class="menu-action" onclick="closeMenus(); redoEdit()"><span>Redo</span><span class="menu-hint">Ctrl+Y</span></button>
        <div class="menu-sep"></div>
        <button class="menu-action" onclick="openPreferencesModal()"><span>Preferences...</span></button>
      </div>
    </div>
    <div class="menu-item" data-menu="run">
      <button class="menu-trigger" onclick="toggleMenu('run')">Run</button>
      <div class="menu-dropdown">
        <button class="menu-action" onclick="closeMenus(); runInspect()"><span>Inspect</span><span class="menu-hint">F6</span></button>
        <button class="menu-action" id="menu-solve" onclick="closeMenus(); runSolve()" disabled><span>Solve</span><span class="menu-hint">F5</span></button>
        <div class="menu-sep"></div>
        <button class="menu-action" id="menu-sweep" onclick="openSweepModal()" disabled><span>Frequency Sweep...</span></button>
        <button class="menu-action" onclick="openOptimizeModal()"><span>Optimize...</span></button>
      </div>
    </div>
    <div class="menu-item" data-menu="view">
      <button class="menu-trigger" onclick="toggleMenu('view')">View</button>
      <div class="menu-dropdown">
        <button class="menu-action" onclick="togglePane('freq')"><span>Project &amp; Frequency</span><span id="chk-pane-freq">&#10003;</span></button>
        <button class="menu-action" onclick="togglePane('overlay')"><span>Overlay Settings</span><span id="chk-pane-overlay">&#10003;</span></button>
        <button class="menu-action" onclick="togglePane('variables')"><span>Variables</span><span id="chk-pane-variables">&#10003;</span></button>
        <button class="menu-action" onclick="togglePane('draw')"><span>Draw</span><span id="chk-pane-draw">&#10003;</span></button>
        <button class="menu-action" onclick="togglePane('elements')"><span>Element Table</span><span id="chk-pane-elements">&#10003;</span></button>
        <button class="menu-action" onclick="togglePane('excitations')"><span>Excitations</span><span id="chk-pane-excitations">&#10003;</span></button>
        <div class="menu-sep"></div>
        <button class="menu-action" onclick="togglePane('viewport')"><span>Viewport</span><span id="chk-pane-viewport">&#10003;</span></button>
        <div class="menu-sep"></div>
        <button class="menu-action" onclick="togglePane('feedpoint')"><span>Feedpoint Analysis</span><span id="chk-pane-feedpoint">&#10003;</span></button>
        <button class="menu-action" onclick="togglePane('patternAnalysis')"><span>Pattern Analysis</span><span id="chk-pane-patternAnalysis">&#10003;</span></button>
        <button class="menu-action" onclick="togglePane('plots')"><span>Plots</span><span id="chk-pane-plots">&#10003;</span></button>
        <button class="menu-action" onclick="togglePane('messages')"><span>Messages</span><span id="chk-pane-messages">&#10003;</span></button>
        <div class="menu-sep"></div>
        <button class="menu-action" onclick="togglePane('status')"><span>Solver Status</span><span id="chk-pane-status">&#10003;</span></button>
        <div class="menu-sep"></div>
        <button class="menu-action" onclick="closeMenus(); resetCamera()"><span>Reset Camera</span></button>
        <button class="menu-action" onclick="closeMenus(); resetLayout()"><span>Reset Layout</span></button>
      </div>
    </div>
    <div class="menu-item" data-menu="help">
      <button class="menu-trigger" onclick="toggleMenu('help')">Help</button>
      <div class="menu-dropdown">
        <button class="menu-action" onclick="openModal('modal-manual')"><span>User Manual (mdBook)</span></button>
        <div class="menu-sep"></div>
        <button class="menu-action" onclick="openModal('modal-legal')"><span>Legal &amp; License...</span></button>
      </div>
    </div>
  </nav>
  <header>
    <div class="brand">
      <img src="/api/v1/logo.png" alt="Red_Nec"/>
      <span>Red_Nec</span>
      <span class="badge">v{ver}</span>
      <span id="project-name-badge" style="font-size:12px;color:var(--text-secondary);font-weight:400;">Half-Wave Dipole</span>
    </div>
    <div class="toolbar">
      <button onclick="undoEdit()">Undo</button>
      <button onclick="redoEdit()">Redo</button>
      <button onclick="resetCamera()">Reset View</button>
      <select id="precision-select" title="Numerical Precision"><option value="strict_f64">Strict f64</option><option value="mixed">Mixed (f32+f64)</option><option value="fast_f32">Fast f32</option></select>
      <button id="btn-sweep" onclick="openSweepModal()" disabled>Sweep</button>
      <button onclick="openOptimizeModal()">Optimize</button>
      <button id="btn-inspect" onclick="runInspect()">Inspect</button>
      <button class="primary" id="btn-solve" onclick="runSolve()" disabled>Solve</button>
    </div>
  </header>
  <aside id="col-left">
    <section class="panel-card" id="pane-freq">
      <div class="panel-title">Project &amp; Frequency (MHz)</div>
      <div class="row"><input id="freq-input" type="number" step="0.1" value="300.0" title="Start MHz"/><input id="step-input" type="number" step="0.1" value="5.0" title="Step MHz"/><input id="count-input" type="number" value="5" title="Count"/></div>
    </section>
    <section class="panel-card" id="pane-overlay">
      <div class="panel-title">Overlay Settings</div>
      <div class="row"><label style="font-size:12px"><input id="toggle-pattern" type="checkbox" checked onchange="draw()"/> 3D Pattern</label><label style="font-size:12px"><input id="toggle-currents" type="checkbox" checked onchange="draw()"/> Currents</label><label style="font-size:12px"><input id="toggle-nf" type="checkbox" onchange="toggleNearField()"/> Near-Field</label></div>
      <div class="row"><label style="font-size:12px;width:100%">Phase <input id="phase-slider" type="range" min="0" max="360" value="0" oninput="draw()"/></label></div>
    </section>
    <section class="panel-card" id="pane-variables">
      <div class="panel-title"><span>Variables</span><button id="btn-add-variable" onclick="openVariableEditor(null)">+ Var</button></div>
      <div id="param-list"></div>
    </section>
    <section class="panel-card" id="pane-draw">
      <div class="panel-title">Draw</div>
      <div class="row"><input id="w-x1" value="0" placeholder="x1"/><input id="w-y1" value="0" placeholder="y1"/><input id="w-z1" value="-0.25" placeholder="z1"/></div>
      <div class="row"><input id="w-x2" value="0" placeholder="x2"/><input id="w-y2" value="0" placeholder="y2"/><input id="w-z2" value="0.25" placeholder="z2"/></div>
      <div class="row"><input id="w-segs" type="number" value="11" title="Segments"/><button onclick="addWire()">+ Wire</button></div>
    </section>
    <section class="panel-card" id="pane-elements">
      <div class="panel-title"><span>Element Table</span><span style="font-size:10px;text-transform:none;font-weight:400;">Click to edit</span></div>
      <div id="wire-list"></div>
    </section>
    <section class="panel-card" id="pane-excitations">
      <div class="panel-title"><span>Excitations</span><button id="btn-add-excitation" onclick="openExcitationEditor(-1)">+ Source</button></div>
      <div id="excitation-list"></div>
    </section>
  </aside>
  <main id="pane-viewport">
    <canvas id="viewport"></canvas>
    <div class="hud" id="viewport-hud">Drag: Orbit &middot; Wheel: Zoom &middot; Projection: Orthographic</div>
  </main>
  <aside class="right" id="col-right">
    <section class="panel-card" id="pane-feedpoint">
      <div class="panel-title">Feedpoint Analysis</div>
      <div class="metric"><span>Impedance Z</span><strong id="res-z">--</strong></div>
      <div class="metric"><span>SWR (<span id="z0-label">50</span> &Omega;)</span><strong id="res-swr">--</strong></div>
      <div class="metric"><span>Backend / Prec</span><strong id="res-backend">--</strong></div>
      <div class="metric"><span>Residual</span><strong id="res-res">--</strong></div>
    </section>
    <section class="panel-card" id="pane-pattern-analysis">
      <div class="panel-title">Pattern Analysis</div>
      <div class="metric"><span>Peak Gain</span><strong id="res-gain">--</strong></div>
      <div class="metric"><span>Peak (&theta;, &phi;)</span><strong id="res-peak-dir">--</strong></div>
      <div class="metric"><span>Efficiency</span><strong id="res-eff">--</strong></div>
      <div class="metric"><span>Radiated Power</span><strong id="res-prad">--</strong></div>
    </section>
    <section class="panel-card" id="pane-plots">
      <div class="panel-title">Plots</div>
      <div style="font-size:11px;color:var(--text-muted);margin-bottom:4px;">2D Polar Cut (Elevation)</div>
      <div class="plot-box"><canvas id="polar-canvas" class="plot-canvas"></canvas></div>
      <div style="font-size:11px;color:var(--text-muted);margin:8px 0 4px;">Smith Chart &amp; SWR Sweep</div>
      <div class="plot-box"><canvas id="smith-canvas" class="plot-canvas"></canvas></div>
    </section>
    <section class="panel-card" id="pane-messages">
      <div class="panel-title"><span>Messages</span><button onclick="clearMessages()">Clear</button></div>
      <div class="msg-log" id="messages-log"></div>
    </section>
  </aside>
  <section class="solver-status-panel" id="pane-status">
    <div class="status-block">
      <div class="status-header">
        <span class="status-title">Solver Status</span>
        <span id="solver-stage-msg" style="color:var(--text-secondary);overflow:hidden;text-overflow:ellipsis;white-space:nowrap;">Idle</span>
        <div class="status-meta">
          <span>Progress <strong id="solver-pct">0%</strong></span>
          <span>ETA <strong id="solver-eta">--</strong></span>
          <span>Elapsed <strong id="solver-elapsed">0.0s</strong></span>
        </div>
      </div>
      <div class="stage-bar" id="solver-stage-bar"></div>
    </div>
    <div class="status-block">
      <div class="status-header">
        <span class="status-title">System Utilization</span>
        <span id="sys-gpu-name" style="font-size:11px;color:var(--text-muted);">Detecting...</span>
      </div>
      <div class="util-grid">
        <div class="util-item">
          <div class="util-head"><span>CPU</span><strong id="cpu-pct">0%</strong></div>
          <div class="util-track"><div class="util-fill cpu" id="cpu-bar"></div></div>
          <div class="util-sub" id="cpu-sub">Multi-thread</div>
        </div>
        <div class="util-item">
          <div class="util-head"><span>GPU</span><strong id="gpu-pct">0%</strong></div>
          <div class="util-track"><div class="util-fill gpu" id="gpu-bar"></div></div>
          <div class="util-sub" id="gpu-sub">wgpu / fallback</div>
        </div>
        <div class="util-item">
          <div class="util-head"><span>RAM</span><strong id="ram-pct">0%</strong></div>
          <div class="util-track"><div class="util-fill ram" id="ram-bar"></div></div>
          <div class="util-sub" id="ram-sub">-- / --</div>
        </div>
      </div>
    </div>
  </section>
  <footer>
    <span id="status-text">Ready</span>
    <span>Red_Nec v{ver} &middot; MIT OR Apache-2.0</span>
  </footer>
</div>

<!-- Save As Modal -->
<div class="modal-backdrop" id="modal-save-as">
  <div class="modal">
    <h2>Save Project As</h2>
    <label>Project Name / Filename</label>
    <input id="save-as-name" style="width:100%" value="antenna"/>
    <label>Format</label>
    <select id="save-as-format" style="width:100%">
      <option value="json">Red_Nec Project (.rednec.json)</option>
      <option value="nec">Legacy NEC Card Deck (.nec)</option>
    </select>
    <div class="modal-actions">
      <button onclick="closeModals()">Cancel</button>
      <button class="primary" onclick="confirmSaveAs()">Save</button>
    </div>
  </div>
</div>

<!-- Preferences Modal -->
<div class="modal-backdrop" id="modal-preferences">
  <div class="modal">
    <h2>Preferences</h2>
    <label>Default Reference Impedance Z0 (&Omega;)</label>
    <input id="pref-z0" type="number" step="1" value="50" style="width:100%"/>
    <label>Default Numerical Precision</label>
    <select id="pref-precision" style="width:100%">
      <option value="strict_f64">Strict f64</option>
      <option value="mixed">Mixed (f32 GPU + f64 refinement)</option>
      <option value="fast_f32">Fast f32</option>
    </select>
    <label>3D Viewport Projection</label>
    <select id="pref-projection" style="width:100%">
      <option value="orthographic">Orthographic</option>
      <option value="perspective">Perspective</option>
    </select>
    <label>Axis Guide Opacity (0.05 - 0.80)</label>
    <input id="pref-axis-alpha" type="number" step="0.05" min="0.05" max="0.8" value="0.28" style="width:100%"/>
    <div class="row" style="margin-top:10px;">
      <label style="display:flex;align-items:center;gap:6px;margin:0;"><input id="pref-show-grid" type="checkbox" checked/> Show Ground Grid</label>
      <label style="display:flex;align-items:center;gap:6px;margin:0;"><input id="pref-show-axes" type="checkbox" checked/> Show RGB Axis Guides</label>
    </div>
    <div class="modal-actions">
      <button onclick="closeModals()">Cancel</button>
      <button class="primary" onclick="savePreferences()">Apply</button>
    </div>
  </div>
</div>

<!-- Sweep Modal (Frequency or Unlocked Parameter) -->
<div class="modal-backdrop" id="modal-sweep">
  <div class="modal">
    <h2>Sweep Configuration</h2>
    <label>Sweep Mode</label>
    <select id="sw-mode" style="width:100%" onchange="toggleSweepModeFields()">
      <option value="frequency">Frequency Sweep (MHz)</option>
      <option value="parameter">Unlocked Parameter Sweep</option>
    </select>
    <div id="sw-freq-fields">
      <label>Start Frequency (MHz)</label>
      <input id="sw-start" type="number" step="0.1" style="width:100%"/>
      <label>Step (MHz or Multiplier)</label>
      <input id="sw-step" type="number" step="0.1" style="width:100%"/>
    </div>
    <div id="sw-param-fields" style="display:none">
      <label>Unlocked Parameter</label>
      <select id="sw-param-name" style="width:100%" onchange="syncSweepParamBounds()"></select>
      <div class="row">
        <div style="flex:1"><label>Start</label><input id="sw-pstart" type="number" step="0.001"/></div>
        <div style="flex:1"><label>End</label><input id="sw-pend" type="number" step="0.001"/></div>
      </div>
    </div>
    <label>Point Count</label>
    <input id="sw-count" type="number" min="2" max="500" style="width:100%"/>
    <label>Reference Impedance Z0 (&Omega;)</label>
    <input id="sw-z0" type="number" step="1" value="50" style="width:100%"/>
    <div class="modal-actions">
      <button onclick="closeModals()">Cancel</button>
      <button class="primary" onclick="confirmRunSweep()">Run Sweep</button>
    </div>
  </div>
</div>

<!-- Optimize Modal -->
<div class="modal-backdrop" id="modal-optimize">
  <div class="modal">
    <h2>Antenna Optimizer (Unlocked Parameters)</h2>
    <label>Algorithm</label>
    <select id="opt-alg" style="width:100%">
      <option value="nelder_mead">Nelder-Mead Simplex (Local)</option>
      <option value="differential_evolution">Differential Evolution (Global)</option>
      <option value="pso">Particle Swarm Optimization (PSO)</option>
    </select>
    <label>Unlocked Parameters to Optimize</label>
    <div id="opt-unlocked-list" style="max-height:130px;overflow-y:auto;background:var(--bg-primary);border:1px solid var(--border-umber);border-radius:6px;padding:6px;font-size:12px;"></div>
    <div class="row">
      <div style="flex:1"><label>Max Iterations</label><input id="opt-iters" type="number" value="15" min="1" max="500"/></div>
      <div style="flex:1"><label>Population</label><input id="opt-pop" type="number" value="8" min="4" max="128"/></div>
    </div>
    <div class="modal-actions">
      <button onclick="closeModals()">Cancel</button>
      <button class="primary" onclick="confirmRunOptimize()">Run Optimizer</button>
    </div>
  </div>
</div>

<!-- Variable Editor Modal -->
<div class="modal-backdrop" id="modal-variable-editor">
  <div class="modal">
    <h2 id="var-modal-title">Add / Edit Variable</h2>
    <div class="row">
      <div style="flex:1"><label>Name</label><input id="var-name" placeholder="e.g. len_wl"/></div>
      <div style="flex:1"><label>Type</label><select id="var-kind" onchange="renderVariableKindFields()"><option value="parameter">Parameter (Ranged)</option><option value="constant">Constant</option><option value="equation">Equation (JS)</option></select></div>
    </div>
    <div id="var-kind-fields"></div>
    <div class="row">
      <div style="flex:1"><label>Units (optional)</label><input id="var-units" placeholder="m, lambda, deg, MHz"/></div>
      <div style="flex:2"><label>Description (optional)</label><input id="var-desc" placeholder="Engineering description"/></div>
    </div>
    <div class="modal-actions">
      <button onclick="closeModals()">Cancel</button>
      <button class="primary" onclick="saveVariableEditor()">Save Variable</button>
    </div>
  </div>
</div>

<!-- Help Manual Placeholder Modal -->
<div class="modal-backdrop" id="modal-manual">
  <div class="modal">
    <h2>Red_Nec User Manual (Placeholder)</h2>
    <p>The full <strong>mdBook</strong> compiled help manual documenting the Red_Nec solver physics, GUI workflows, REST/WebSocket API, and antenna examples will be hosted here in a future release.</p>
    <p>Available now: <a href="/docs/manual" target="_blank" style="color:var(--accent-crimson-hover)">Manual Placeholder Page</a> &middot; <a href="/api/v1/openapi.json" target="_blank" style="color:var(--accent-crimson-hover)">OpenAPI 3.1 Schema</a></p>
    <div class="modal-actions">
      <button class="primary" onclick="closeModals()">Close</button>
    </div>
  </div>
</div>

<!-- Element Properties Editor Modal -->
<div class="modal-backdrop" id="modal-element-editor">
  <div class="modal">
    <h2 id="elem-modal-title">Edit Element Properties</h2>
    <div id="elem-editor-fields"></div>
    <div class="modal-actions">
      <button onclick="closeModals()">Cancel</button>
      <button class="primary" onclick="saveElementEditor()">Apply Changes</button>
    </div>
  </div>
</div>

<!-- Excitation Properties Editor Modal -->
<div class="modal-backdrop" id="modal-excitation-editor">
  <div class="modal">
    <h2 id="ex-modal-title">Configure Excitation</h2>
    <label>Source Type</label>
    <select id="ex-type" style="width:100%" onchange="renderExcitationTypeFields()">
      <option value="voltage_source">Voltage Source (EX 0)</option>
      <option value="current_slope_source">Current-Slope Source (EX 5)</option>
      <option value="plane_wave">Incident Plane Wave (EX 1)</option>
      <option value="elementary_current">Elementary Current Source (EX 4)</option>
    </select>
    <div id="ex-editor-fields"></div>
    <div class="modal-actions">
      <button onclick="closeModals()">Cancel</button>
      <button class="primary" onclick="saveExcitationEditor()">Save Excitation</button>
    </div>
  </div>
</div>

<!-- Legal Statement Modal -->
<div class="modal-backdrop" id="modal-legal">
  <div class="modal">
    <h2>Legal &amp; License Notice</h2>
    <p><strong>Red_Nec v{ver}</strong><br/>Copyright &copy; 2026 Jakob Kunzler.</p>
    <p>Licensed under your choice of the <strong>MIT License</strong> or the <strong>Apache License, Version 2.0</strong> (<code>MIT OR Apache-2.0</code>).</p>
    <p>THE SOFTWARE IS PROVIDED &ldquo;AS IS&rdquo;, WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED. Electromagnetic simulation outputs, near-field exposure estimates, and antenna impedance predictions are provided for engineering analysis and must be independently verified before physical deployment or regulatory RF compliance sign-off.</p>
    <div class="modal-actions">
      <button class="primary" onclick="closeModals()">Close</button>
    </div>
  </div>
</div>

<script>
const canvas = document.getElementById('viewport');
const ctx = canvas.getContext('2d');
let yaw = 0.78, pitch = 0.45, dist = 2.4, dragging = false, lx = 0, ly = 0;
let undoStack = [], redoStack = [], lastFarField = null, lastSweep = null, lastSolve = null, lastNearField = null;
let currentProjectId = null;
let inspectPassed = false;
let editingElementIdx = -1;
let editingExcitationIdx = -1;
let editingVariableName = null;
let paneVisibility = {{
  freq: true, overlay: true, variables: true, draw: true, elements: true, excitations: true,
  viewport: true,
  feedpoint: true, patternAnalysis: true, plots: true, messages: true,
  status: true
}};
let prefs = Object.assign({{ z0: 50, precision: 'strict_f64', projection: 'orthographic', axisAlpha: 0.28, showGrid: true, showAxes: true }}, JSON.parse(localStorage.getItem('rednec_prefs') || '{{}}'));
function cx(v){{
  if(Array.isArray(v)) return {{ re: Number(v[0]) || 0, im: Number(v[1]) || 0 }};
  if(v && typeof v === 'object') return {{ re: Number(v.re) || 0, im: Number(v.im) || 0 }};
  return {{ re: 0, im: 0 }};
}}
function normalizeVariable(v){{
  if(v && typeof v === 'object' && v.kind) return v;
  if(typeof v === 'number') return {{ kind: 'constant', value: v }};
  if(typeof v === 'string') return {{ kind: 'equation', expr: v }};
  return {{ kind: 'constant', value: 0 }};
}}
function normalizeProject(p){{
  if(p && p.parameters && typeof p.parameters === 'object'){{
    for(const [k, v] of Object.entries(p.parameters)){{
      p.parameters[k] = normalizeVariable(v);
    }}
  }}
  if(p && Array.isArray(p.excitations)){{
    p.excitations.forEach(ex => {{
      if((ex.type === 'voltage_source' || ex.type === 'current_slope_source') && ex.voltage && !Array.isArray(ex.voltage)){{
        const v = cx(ex.voltage);
        ex.voltage = [v.re, v.im];
      }}
    }});
  }}
  return p;
}}
function getUnlockedParameters(){{
  const out = [];
  for(const [name, raw] of Object.entries(currentProject.parameters || {{}})){{
    const v = normalizeVariable(raw);
    if(v.kind === 'parameter' && !v.locked){{
      out.push({{ name, value: Number(v.value) || 0, min: Number(v.min) || 0, max: Number(v.max) || 1, units: v.units || '' }});
    }}
  }}
  return out;
}}
const EXPR_HELPERS = {{ sin: Math.sin, cos: Math.cos, tan: Math.tan, asin: Math.asin, acos: Math.acos, atan: Math.atan, atan2: Math.atan2, sqrt: Math.sqrt, abs: Math.abs, ln: Math.log, log: Math.log, log10: Math.log10, exp: Math.exp, min: Math.min, max: Math.max, pow: Math.pow, rad: x => x * Math.PI / 180, deg: x => x * 180 / Math.PI }};
function evalExprLocal(raw, env, fallback = 0){{
  if(typeof raw === 'number') return Number.isFinite(raw) ? raw : fallback;
  if(typeof raw !== 'string') return fallback;
  const s = raw.trim();
  if(!s) return fallback;
  const n = Number(s);
  if(Number.isFinite(n)) return n;
  try {{
    const keys = [...Object.keys(EXPR_HELPERS), ...Object.keys(env)];
    const vals = [...Object.values(EXPR_HELPERS), ...Object.values(env)];
    const fn = new Function(...keys, `return (${{s}});`);
    const res = Number(fn(...vals));
    return Number.isFinite(res) ? res : fallback;
  }} catch {{ return fallback; }}
}}
function evaluateVariablesLocal(){{
  const f = Number(currentProject.frequency.start_mhz) || 300.0;
  const wl = 299792458.0 / (f * 1e6);
  const env = {{ pi: Math.PI, c: 299792458.0, freq_mhz: f, freq: f * 1e6, lambda: wl, wl }};
  const vars = currentProject.parameters || {{}};
  for(const [k, raw] of Object.entries(vars)){{
    const v = normalizeVariable(raw);
    if(v.kind === 'constant' || v.kind === 'parameter') env[k] = Number(v.value) || 0;
  }}
  for(let pass = 0; pass < 6; pass++){{
    for(const [k, raw] of Object.entries(vars)){{
      const v = normalizeVariable(raw);
      if(v.kind !== 'equation') continue;
      const res = evalExprLocal(v.expr, env, NaN);
      if(Number.isFinite(res)) env[k] = res;
    }}
  }}
  return env;
}}
function rotateXyzDeg(p, rot){{
  const rx = rot[0] * Math.PI / 180, ry = rot[1] * Math.PI / 180, rz = rot[2] * Math.PI / 180;
  const sx = Math.sin(rx), cx0 = Math.cos(rx), sy = Math.sin(ry), cy = Math.cos(ry), sz = Math.sin(rz), cz = Math.cos(rz);
  const x1 = p[0], y1 = p[1]*cx0 - p[2]*sx, z1 = p[1]*sx + p[2]*cx0;
  const x2 = x1*cy + z1*sy, y2 = y1, z2 = -x1*sy + z1*cy;
  return [x2*cz - y2*sz, x2*sz + y2*cz, z2];
}}
function compileGeometryLocal(env){{
  const segs = [];
  const pushSeg = (a, b, tag, segInTag) => {{
    segs.push({{ tag, segInTag, a, b, c: [(a[0]+b[0])*0.5, (a[1]+b[1])*0.5, (a[2]+b[2])*0.5] }});
  }};
  for(const g of (currentProject.geometry || [])){{ 
    if(g.type === 'wire'){{
      const n = Math.max(1, Number(g.segments) || 1);
      const p1 = [evalExprLocal(g.start.x, env, 0), evalExprLocal(g.start.y, env, 0), evalExprLocal(g.start.z, env, 0)];
      const p2 = [evalExprLocal(g.end.x, env, 0), evalExprLocal(g.end.y, env, 0), evalExprLocal(g.end.z, env, 0)];
      for(let k = 0; k < n; k++){{
        const t1 = k / n, t2 = (k + 1) / n;
        const a = [p1[0] + (p2[0]-p1[0])*t1, p1[1] + (p2[1]-p1[1])*t1, p1[2] + (p2[2]-p1[2])*t1];
        const b = [p1[0] + (p2[0]-p1[0])*t2, p1[1] + (p2[1]-p1[1])*t2, p1[2] + (p2[2]-p1[2])*t2];
        pushSeg(a, b, Number(g.tag) || 0, k + 1);
      }}
    }} else if(g.type === 'arc'){{
      const n = Math.max(1, Number(g.segments) || 1);
      const ra = evalExprLocal(g.arc_radius, env, 0.25);
      const a1 = evalExprLocal(g.start_angle_deg, env, 0) * Math.PI / 180;
      const a2 = evalExprLocal(g.end_angle_deg, env, 180) * Math.PI / 180;
      for(let k = 0; k < n; k++){{
        const t1 = a1 + (a2 - a1) * k / n, t2 = a1 + (a2 - a1) * (k + 1) / n;
        pushSeg([ra*Math.cos(t1), 0, ra*Math.sin(t1)], [ra*Math.cos(t2), 0, ra*Math.sin(t2)], Number(g.tag) || 0, k + 1);
      }}
    }} else if(g.type === 'helix'){{
      const n = Math.max(1, Number(g.segments) || 1);
      const sp = evalExprLocal(g.spacing, env, 0.1) || 0.1;
      const hl = evalExprLocal(g.total_length, env, 0.2);
      const rx1 = evalExprLocal(g.radius_x_start, env, 0.1), ry1 = evalExprLocal(g.radius_y_start, env, 0.1);
      const rx2 = evalExprLocal(g.radius_x_end, env, rx1), ry2 = evalExprLocal(g.radius_y_end, env, ry1);
      const totalAng = 2 * Math.PI * (hl / sp);
      const pt = f => {{ const ang = totalAng * f; return [(rx1+(rx2-rx1)*f)*Math.cos(ang), (ry1+(ry2-ry1)*f)*Math.sin(ang), hl*f]; }};
      for(let k = 0; k < n; k++) pushSeg(pt(k/n), pt((k+1)/n), Number(g.tag) || 0, k + 1);
    }} else if(g.type === 'transform'){{
      const rot = [evalExprLocal(g.rotate_deg.x, env, 0), evalExprLocal(g.rotate_deg.y, env, 0), evalExprLocal(g.rotate_deg.z, env, 0)];
      const tr = [evalExprLocal(g.translate.x, env, 0), evalExprLocal(g.translate.y, env, 0), evalExprLocal(g.translate.z, env, 0)];
      const stag = Number(g.start_tag) || 0, rep = Number(g.repeat_count) || 0, tinc = Number(g.tag_increment) || 0;
      const idxs = segs.map((s, i) => (stag === 0 || s.tag >= stag) ? i : -1).filter(i => i >= 0);
      if(rep === 0){{
        idxs.forEach(i => {{
          const ra = rotateXyzDeg(segs[i].a, rot), rb = rotateXyzDeg(segs[i].b, rot);
          segs[i].a = [ra[0]+tr[0], ra[1]+tr[1], ra[2]+tr[2]];
          segs[i].b = [rb[0]+tr[0], rb[1]+tr[1], rb[2]+tr[2]];
          segs[i].c = [(segs[i].a[0]+segs[i].b[0])*0.5, (segs[i].a[1]+segs[i].b[1])*0.5, (segs[i].a[2]+segs[i].b[2])*0.5];
        }});
      }} else {{
        let prev = idxs.map(i => ({{ ...segs[i] }}));
        for(let step = 1; step <= rep; step++){{
          const next = [];
          prev.forEach(s => {{
            const ra = rotateXyzDeg(s.a, rot), rb = rotateXyzDeg(s.b, rot);
            const na = [ra[0]+tr[0], ra[1]+tr[1], ra[2]+tr[2]], nb = [rb[0]+tr[0], rb[1]+tr[1], rb[2]+tr[2]];
            const nt = s.tag > 0 ? s.tag + tinc * step : 0;
            pushSeg(na, nb, nt, s.segInTag);
            next.push({{ tag: s.tag, segInTag: s.segInTag, a: na, b: nb }});
          }});
          prev = next;
        }}
      }}
    }} else if(g.type === 'reflect'){{
      const tinc = Number(g.tag_increment) || 0;
      let pIdx = 0;
      for(const [en, m] of [[g.reflect_x, [-1,1,1]], [g.reflect_y, [1,-1,1]], [g.reflect_z, [1,1,-1]]]){{
        if(!en) continue;
        pIdx++;
        const curLen = segs.length;
        for(let i = 0; i < curLen; i++){{
          const s = segs[i];
          pushSeg([s.a[0]*m[0], s.a[1]*m[1], s.a[2]*m[2]], [s.b[0]*m[0], s.b[1]*m[1], s.b[2]*m[2]], s.tag > 0 ? s.tag + tinc*pIdx : 0, s.segInTag);
        }}
      }}
    }} else if(g.type === 'scale'){{
      const f = evalExprLocal(g.factor, env, 1);
      segs.forEach(s => {{
        s.a = [s.a[0]*f, s.a[1]*f, s.a[2]*f]; s.b = [s.b[0]*f, s.b[1]*f, s.b[2]*f]; s.c = [s.c[0]*f, s.c[1]*f, s.c[2]*f];
      }});
    }}
  }}
  return segs;
}}
let currentProject = {{
  schema_version: 1, name: 'Half-Wave Dipole',
  frequency: {{ start_mhz: 300.0, step_mhz: 5.0, count: 5, multiplicative: false }},
  parameters: {{
    len_wl: {{ kind: 'parameter', value: 0.475, min: 0.35, max: 0.60, locked: false, units: 'lambda', description: 'Total dipole electrical length' }},
    wire_rad_wl: {{ kind: 'constant', value: 0.001, units: 'lambda', description: 'Conductor radius ratio' }},
    half_len: {{ kind: 'equation', expr: 'len_wl * lambda / 2', units: 'm', description: 'Half dipole physical length' }},
    wire_rad: {{ kind: 'equation', expr: 'wire_rad_wl * lambda', units: 'm', description: 'Conductor physical radius' }}
  }},
  geometry: [{{ type: 'wire', tag: 1, segments: 21, start: {{x:0,y:0,z:'-half_len'}}, end: {{x:0,y:0,z:'half_len'}}, radius: 'wire_rad' }}],
  excitations: [{{ type: 'voltage_source', tag: 1, segment: 11, voltage: [1.0, 0.0] }}],
  loads: [], sheaths: [], patches: [], meshes: [], transmission_lines: [], networks: [], ground: {{ type: 'free_space' }}, extended_kernel: false
}};

function closeMenus(){{ document.querySelectorAll('.menu-item.open').forEach(el => el.classList.remove('open')); }}
function toggleMenu(name){{
  const item = document.querySelector(`.menu-item[data-menu="${{name}}"]`);
  const wasOpen = item && item.classList.contains('open');
  closeMenus();
  if(item && !wasOpen) item.classList.add('open');
}}
document.addEventListener('click', e => {{ if(!e.target.closest('#menubar')) closeMenus(); }});
function openModal(id){{ closeMenus(); closeModals(); const el = document.getElementById(id); if(el) el.classList.add('open'); }}
function closeModals(){{ document.querySelectorAll('.modal-backdrop.open').forEach(el => el.classList.remove('open')); }}
document.querySelectorAll('.modal-backdrop').forEach(el => el.addEventListener('click', e => {{ if(e.target === el) closeModals(); }}));

const PANE_MAP = [
  ['freq', 'pane-freq'], ['overlay', 'pane-overlay'], ['variables', 'pane-variables'],
  ['draw', 'pane-draw'], ['elements', 'pane-elements'], ['excitations', 'pane-excitations'],
  ['viewport', 'pane-viewport'],
  ['feedpoint', 'pane-feedpoint'], ['patternAnalysis', 'pane-pattern-analysis'],
  ['plots', 'pane-plots'], ['messages', 'pane-messages'], ['status', 'pane-status']
];
function applyPaneLayout(){{
  for(const [key, domId] of PANE_MAP){{
    const vis = !!paneVisibility[key];
    const el = document.getElementById(domId);
    if(el) el.classList.toggle('pane-hidden', !vis);
    const chk = document.getElementById('chk-pane-' + key);
    if(chk) chk.innerHTML = vis ? '&#10003;' : '';
  }}
  const leftVis = paneVisibility.freq || paneVisibility.overlay || paneVisibility.variables || paneVisibility.draw || paneVisibility.elements || paneVisibility.excitations;
  const midVis = paneVisibility.viewport;
  const rightVis = paneVisibility.feedpoint || paneVisibility.patternAnalysis || paneVisibility.plots || paneVisibility.messages;
  document.getElementById('col-left').classList.toggle('pane-hidden', !leftVis);
  document.getElementById('col-right').classList.toggle('pane-hidden', !rightVis);
  const cols = [];
  if(leftVis) cols.push('310px');
  if(midVis) cols.push('1fr');
  if(rightVis) cols.push(midVis ? '360px' : '1fr');
  document.getElementById('app-grid').style.gridTemplateColumns = cols.length ? cols.join(' ') : '1fr';
  resize();
}}
function togglePane(key){{ paneVisibility[key] = !paneVisibility[key]; applyPaneLayout(); }}
function resetLayout(){{
  for(const [key] of PANE_MAP) paneVisibility[key] = true;
  applyPaneLayout();
}}
function logMessage(level, text){{
  const log = document.getElementById('messages-log');
  if(log){{
    const ts = new Date().toLocaleTimeString([], {{ hour12: false }});
    const div = document.createElement('div');
    div.className = 'msg-entry';
    div.innerHTML = `<span class="msg-ts">[${{ts}}]</span><span class="msg-lvl-${{level}}">${{String(text).replace(/</g,'&lt;')}}</span>`;
    log.appendChild(div);
    log.scrollTop = log.scrollHeight;
  }}
  document.getElementById('status-text').textContent = text;
}}
function clearMessages(){{
  const log = document.getElementById('messages-log');
  if(log) log.innerHTML = '';
}}
function clearSimulationData(){{
  lastFarField = null;
  lastSweep = null;
  lastSolve = null;
  lastNearField = null;
  inspectPassed = false;
  updateSolveLockout();
  const nf = document.getElementById('toggle-nf');
  if(nf) nf.checked = false;
  ['res-z', 'res-swr', 'res-backend', 'res-res', 'res-gain', 'res-peak-dir', 'res-eff', 'res-prad'].forEach(id => {{
    const el = document.getElementById(id);
    if(el) el.textContent = '--';
  }});
  renderSolverStatus({{ status: 'queued', progress: 0, message: 'Idle', stages: DEFAULT_SOLVE_STAGES, elapsed_secs: 0, eta_secs: null }});
  clearMessages();
}}
function loadProjectState(proj, message){{
  pushUndo();
  currentProject = normalizeProject(proj);
  currentProjectId = null;
  clearSimulationData();
  addRecent(currentProject);
  renderInspector();
  draw();
  drawPolar();
  drawSmith();
  logMessage('info', message);
}}

function getRecents(){{ try {{ return JSON.parse(localStorage.getItem('rednec_recents') || '[]'); }} catch {{ return []; }} }}
function addRecent(proj){{
  const recents = getRecents().filter(r => r.name !== proj.name);
  recents.unshift({{ name: proj.name || 'Untitled', savedAt: new Date().toISOString(), project: proj }});
  localStorage.setItem('rednec_recents', JSON.stringify(recents.slice(0, 8)));
  renderRecentsMenu();
}}
function renderRecentsMenu(){{
  const box = document.getElementById('menu-recents'); box.innerHTML = '';
  const recents = getRecents();
  if(!recents.length){{ box.innerHTML = '<div style="padding:7px 14px;font-size:12px;color:var(--text-muted)">No recent files</div>'; return; }}
  recents.forEach((r, idx) => {{
    const btn = document.createElement('button'); btn.className = 'menu-action';
    btn.textContent = r.name;
    btn.onclick = () => {{ closeMenus(); loadProjectState(r.project, `Opened recent: ${{r.name}}`); }};
    box.appendChild(btn);
  }});
  const sep = document.createElement('div'); sep.className = 'menu-sep'; box.appendChild(sep);
  const clr = document.createElement('button'); clr.className = 'menu-action'; clr.textContent = 'Clear Recents';
  clr.onclick = () => {{ localStorage.removeItem('rednec_recents'); renderRecentsMenu(); closeMenus(); }};
  box.appendChild(clr);
}}

async function fileSave(){{
  closeMenus(); syncFreq();
  const method = currentProjectId ? 'PUT' : 'POST';
  const url = currentProjectId ? `/api/v1/projects/${{currentProjectId}}` : '/api/v1/projects';
  const resp = await fetch(url, {{ method, headers:{{'Content-Type':'application/json'}}, body: JSON.stringify(currentProject) }});
  if(resp.ok){{
    const data = await resp.json();
    if(data.id) currentProjectId = data.id;
    addRecent(currentProject);
    logMessage('ok', `Saved '${{currentProject.name}}'`);
  }}
}}
function downloadBlob(filename, content, mime){{
  const blob = new Blob([content], {{ type: mime }});
  const a = document.createElement('a'); a.href = URL.createObjectURL(blob); a.download = filename; a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 1000);
}}
async function confirmSaveAs(){{
  syncFreq();
  const rawName = (document.getElementById('save-as-name').value || 'antenna').trim();
  const fmt = document.getElementById('save-as-format').value;
  currentProject.name = rawName;
  if(fmt === 'nec'){{
    const resp = await fetch('/api/v1/export/nec', {{ method:'POST', headers:{{'Content-Type':'application/json'}}, body: JSON.stringify(currentProject) }});
    const necText = await resp.text();
    downloadBlob(rawName.endsWith('.nec') ? rawName : `${{rawName}}.nec`, necText, 'text/plain');
  }} else {{
    downloadBlob(rawName.endsWith('.json') ? rawName : `${{rawName}}.rednec.json`, JSON.stringify(currentProject, null, 2), 'application/json');
  }}
  addRecent(currentProject); renderInspector(); closeModals();
  logMessage('ok', `Exported '${{rawName}}'`);
}}
function triggerFileOpen(){{ closeMenus(); document.getElementById('file-open-input').click(); }}
async function handleFileOpen(ev){{
  const file = ev.target.files && ev.target.files[0]; if(!file) return;
  const text = await file.text();
  try {{
    let proj;
    if(file.name.toLowerCase().endsWith('.nec')){{
      const resp = await fetch('/api/v1/import/nec', {{ method:'POST', headers:{{'Content-Type':'application/json'}}, body: JSON.stringify({{ nec: text }}) }});
      if(!resp.ok) throw new Error(await resp.text());
      proj = await resp.json();
    }} else {{
      proj = JSON.parse(text);
    }}
    loadProjectState(proj, `Opened ${{file.name}}`);
  }} catch(err) {{
    logMessage('error', `Open failed: ${{err.message}}`);
  }}
  ev.target.value = '';
}}

function updateViewportHud(){{
  const hud = document.getElementById('viewport-hud');
  if(hud){{
    const mode = prefs.projection === 'perspective' ? 'Perspective' : 'Orthographic';
    hud.innerHTML = `Drag: Orbit &middot; Wheel: Zoom &middot; Projection: ${{mode}}`;
  }}
}}
function openPreferencesModal(){{
  document.getElementById('pref-z0').value = prefs.z0;
  document.getElementById('pref-precision').value = prefs.precision;
  document.getElementById('pref-projection').value = prefs.projection || 'orthographic';
  document.getElementById('pref-axis-alpha').value = prefs.axisAlpha;
  document.getElementById('pref-show-grid').checked = prefs.showGrid;
  document.getElementById('pref-show-axes').checked = prefs.showAxes;
  openModal('modal-preferences');
}}
function savePreferences(){{
  prefs.z0 = Math.max(1, Number(document.getElementById('pref-z0').value) || 50);
  prefs.precision = document.getElementById('pref-precision').value || 'strict_f64';
  prefs.projection = document.getElementById('pref-projection').value === 'perspective' ? 'perspective' : 'orthographic';
  prefs.axisAlpha = Math.max(0.05, Math.min(0.8, Number(document.getElementById('pref-axis-alpha').value) || 0.28));
  prefs.showGrid = document.getElementById('pref-show-grid').checked;
  prefs.showAxes = document.getElementById('pref-show-axes').checked;
  localStorage.setItem('rednec_prefs', JSON.stringify(prefs));
  document.getElementById('precision-select').value = prefs.precision;
  document.getElementById('z0-label').textContent = String(prefs.z0);
  updateViewportHud();
  closeModals(); draw();
  logMessage('info', 'Preferences updated');
}}

function toggleSweepModeFields(){{
  const mode = document.getElementById('sw-mode').value;
  document.getElementById('sw-freq-fields').style.display = mode === 'frequency' ? '' : 'none';
  document.getElementById('sw-param-fields').style.display = mode === 'parameter' ? '' : 'none';
}}
function syncSweepParamBounds(){{
  const name = document.getElementById('sw-param-name').value;
  const v = currentProject.parameters && currentProject.parameters[name];
  if(v && v.kind === 'parameter'){{
    document.getElementById('sw-pstart').value = v.min;
    document.getElementById('sw-pend').value = v.max;
  }}
}}
function openSweepModal(){{
  syncFreq();
  document.getElementById('sw-start').value = currentProject.frequency.start_mhz;
  document.getElementById('sw-step').value = currentProject.frequency.step_mhz;
  document.getElementById('sw-count').value = Math.max(2, currentProject.frequency.count);
  document.getElementById('sw-z0').value = prefs.z0;
  const sel = document.getElementById('sw-param-name'); sel.innerHTML = '';
  const unlocked = getUnlockedParameters();
  if(!unlocked.length){{
    const o = document.createElement('option'); o.value = ''; o.textContent = '(No unlocked parameters)'; sel.appendChild(o);
  }} else {{
    unlocked.forEach(p => {{ const o = document.createElement('option'); o.value = p.name; o.textContent = `${{p.name}} [${{p.min}} .. ${{p.max}}]${{p.units ? ' ' + p.units : ''}}`; sel.appendChild(o); }});
    syncSweepParamBounds();
  }}
  toggleSweepModeFields();
  openModal('modal-sweep');
}}
async function confirmRunSweep(){{
  const mode = document.getElementById('sw-mode').value;
  const count = Math.max(2, Number(document.getElementById('sw-count').value) || 5);
  const z0 = Math.max(1, Number(document.getElementById('sw-z0').value) || prefs.z0);
  if(mode === 'parameter'){{
    const name = document.getElementById('sw-param-name').value;
    if(!name){{ closeModals(); logMessage('warn', 'Unlock a parameter variable first to run a parameter sweep'); return; }}
    const start = Number(document.getElementById('sw-pstart').value);
    const end = Number(document.getElementById('sw-pend').value);
    closeModals();
    await runParameterSweep(name, start, end, count, z0);
  }} else {{
    currentProject.frequency.start_mhz = Number(document.getElementById('sw-start').value) || 300.0;
    currentProject.frequency.step_mhz = Number(document.getElementById('sw-step').value) || 5.0;
    currentProject.frequency.count = count;
    renderInspector(); closeModals();
    await runSweep(z0);
  }}
}}

function openOptimizeModal(){{
  const box = document.getElementById('opt-unlocked-list'); box.innerHTML = '';
  const unlocked = getUnlockedParameters();
  if(!unlocked.length){{
    box.innerHTML = '<div style="color:var(--text-muted);padding:4px;">No unlocked Parameter variables available. Unlock a parameter in the Variables panel first.</div>';
  }} else {{
    unlocked.forEach(p => {{
      const row = document.createElement('label');
      row.style.cssText = 'display:flex;justify-content:space-between;align-items:center;padding:3px 2px;margin:0;cursor:pointer;';
      row.innerHTML = `<span><input type="checkbox" class="opt-param-chk" value="${{p.name}}" checked/> <strong>${{p.name}}</strong></span><span style="color:var(--text-muted);font-family:monospace">[${{p.min}} .. ${{p.max}}]${{p.units ? ' ' + p.units : ''}}</span>`;
      box.appendChild(row);
    }});
  }}
  openModal('modal-optimize');
}}
async function confirmRunOptimize(){{
  const checked = Array.from(document.querySelectorAll('.opt-param-chk:checked')).map(el => el.value);
  const unlockedMap = Object.fromEntries(getUnlockedParameters().map(p => [p.name, p]));
  const bounds = checked.filter(n => unlockedMap[n]).map(n => ({{ name: n, min: unlockedMap[n].min, max: unlockedMap[n].max, initial: unlockedMap[n].value }}));
  if(!bounds.length){{ closeModals(); logMessage('warn', 'Select at least one unlocked Parameter variable to optimize'); return; }}
  const alg = document.getElementById('opt-alg').value;
  const iters = Math.max(1, Number(document.getElementById('opt-iters').value) || 15);
  const pop = Math.max(4, Number(document.getElementById('opt-pop').value) || 8);
  closeModals();
  await runOptimize({{ algorithm: alg, bounds, frequencies_mhz: [currentProject.frequency.start_mhz], max_iterations: iters, population_size: pop, seed: 42, precision: 'fast_f32' }});
}}

function updateSolveLockout(){{
  const locked = !inspectPassed;
  const tip = locked ? 'Run Inspect with 0 warnings and 0 errors to unlock Solve' : '';
  ['btn-solve', 'btn-sweep', 'menu-solve', 'menu-sweep'].forEach(id => {{
    const el = document.getElementById(id);
    if(el){{ el.disabled = locked; el.title = tip; }}
  }});
}}
function invalidateInspect(){{
  if(inspectPassed){{
    inspectPassed = false;
    updateSolveLockout();
  }}
}}
function pushUndo(){{ undoStack.push(JSON.stringify(currentProject)); redoStack = []; invalidateInspect(); }}
function undoEdit(){{ if(!undoStack.length) return; redoStack.push(JSON.stringify(currentProject)); currentProject = JSON.parse(undoStack.pop()); invalidateInspect(); renderInspector(); draw(); }}
function redoEdit(){{ if(!redoStack.length) return; undoStack.push(JSON.stringify(currentProject)); currentProject = JSON.parse(redoStack.pop()); invalidateInspect(); renderInspector(); draw(); }}
function resize(){{ if(!paneVisibility.viewport) return; canvas.width = canvas.clientWidth; canvas.height = canvas.clientHeight; draw(); drawPolar(); drawSmith(); }}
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
  const denom = prefs.projection === 'perspective' ? Math.max(0.2, dist - y2) : Math.max(0.2, dist);
  const scale = Math.min(canvas.width, canvas.height) * 0.75 / denom;
  return [canvas.width/2 + x1*scale, canvas.height/2 - z2*scale];
}}
function line3d(a, b, color, width=1){{
  const pa = project3d(a), pb = project3d(b);
  ctx.strokeStyle = color; ctx.lineWidth = width;
  ctx.beginPath(); ctx.moveTo(pa[0], pa[1]); ctx.lineTo(pb[0], pb[1]); ctx.stroke();
}}
function drawAxisGuides(){{
  if(!prefs.showAxes) return;
  const len = 0.22, lbl = 0.27;
  const a = prefs.axisAlpha || 0.28, la = Math.min(0.85, a + 0.27);
  const axes = [
    ['X', [len,0,0], [lbl,0,0], `rgba(239,68,68,${{a}})`, `rgba(239,68,68,${{la}})`],
    ['Y', [0,len,0], [0,lbl,0], `rgba(34,197,94,${{a}})`, `rgba(34,197,94,${{la}})`],
    ['Z', [0,0,len], [0,0,lbl], `rgba(59,130,246,${{a}})`, `rgba(59,130,246,${{la}})`]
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
  if(!paneVisibility.viewport) return;
  ctx.fillStyle = '#0a0909'; ctx.fillRect(0, 0, canvas.width, canvas.height);
  if(prefs.showGrid){{ for(let i=-4;i<=4;i++){{ line3d([-1,i*0.25,0],[1,i*0.25,0],'rgba(59,39,30,0.55)',1); line3d([i*0.25,-1,0],[i*0.25,1,0],'rgba(59,39,30,0.55)',1); }} }}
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
  const env = evaluateVariablesLocal();
  const segs = compileGeometryLocal(env);
  for(const s of segs){{
    line3d(s.a, s.b, '#f0d0a0', 3);
  }}
  if(lastSolve && document.getElementById('toggle-currents').checked && lastSolve.currents.length){{
    const ph = (Number(document.getElementById('phase-slider').value) || 0) * Math.PI / 180;
    const maxI = Math.max(1e-9, ...lastSolve.currents.map(raw => {{ const c = cx(raw); return Math.hypot(c.re, c.im); }}));
    const n = Math.min(segs.length, lastSolve.currents.length);
    for(let i=0;i<n;i++){{
      const s = segs[i];
      const dx = s.b[0]-s.a[0], dy = s.b[1]-s.a[1], dz = s.b[2]-s.a[2];
      const dl = Math.hypot(dx, dy, dz) || 1;
      const ux = dx/dl, uy = dy/dl, uz = dz/dl;
      const rx = Math.abs(ux) < 0.9 ? 1 : 0, ry = Math.abs(ux) < 0.9 ? 0 : 1, rz = 0;
      let nx = uy*rz - uz*ry, ny = uz*rx - ux*rz, nz = ux*ry - uy*rx;
      const nl = Math.hypot(nx, ny, nz) || 1;
      nx /= nl; ny /= nl; nz /= nl;
      const c = cx(lastSolve.currents[i]);
      const inst = (c.re * Math.cos(ph) - c.im * Math.sin(ph)) / maxI;
      const tip = [s.c[0] + nx*inst*0.25, s.c[1] + ny*inst*0.25, s.c[2] + nz*inst*0.25];
      line3d(s.c, tip, inst >= 0 ? '#f2e2c4' : '#dc2626', 2);
    }}
  }}
  for(const ex of (currentProject.excitations || [])){{ 
    let pos = null;
    if(ex.type === 'voltage_source' || ex.type === 'current_slope_source'){{
      const tag = Number(ex.tag) || 0, segNum = Number(ex.segment) || 0;
      const match = tag === 0 ? segs[segNum - 1] : segs.find(s => s.tag === tag && s.segInTag === segNum);
      if(match) pos = match.c;
    }} else if(ex.type === 'elementary_current' && Array.isArray(ex.position)){{ 
      pos = ex.position;
    }}
    if(pos){{
      const fp = project3d(pos);
      ctx.fillStyle = '#e01e1e'; ctx.beginPath(); ctx.arc(fp[0], fp[1], 5, 0, Math.PI*2); ctx.fill();
    }}
  }}
}}
function drawPolar(){{
  if(!paneVisibility.plots) return;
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
  if(!paneVisibility.plots) return;
  const c = document.getElementById('smith-canvas'); c.width = c.clientWidth; c.height = c.clientHeight;
  const g = c.getContext('2d'); g.fillStyle = '#0b0a0a'; g.fillRect(0,0,c.width,c.height);
  const cx0 = c.width/2, cy = c.height/2, R = Math.min(cx0,cy)*0.84;
  g.strokeStyle = '#583828'; g.beginPath(); g.arc(cx0,cy,R,0,Math.PI*2); g.stroke();
  g.strokeStyle = '#3b271e'; g.beginPath(); g.moveTo(cx0-R,cy); g.lineTo(cx0+R,cy); g.stroke();
  g.setLineDash([4,3]); g.strokeStyle = '#c81414'; g.beginPath(); g.arc(cx0,cy,R/3,0,Math.PI*2); g.stroke(); g.setLineDash([]);
  if(!lastSweep || !lastSweep.points.length) return;
  g.strokeStyle = '#f2e2c4'; g.lineWidth = 2; g.beginPath();
  lastSweep.points.forEach((pt, idx) => {{
    const gm = cx(pt.gamma);
    const x = cx0 + R * gm.re, y = cy - R * gm.im;
    if(idx===0) g.moveTo(x,y); else g.lineTo(x,y);
  }}); g.stroke();
}}
function renderInspector(){{
  document.getElementById('project-name-badge').textContent = currentProject.name || 'Untitled';
  document.getElementById('freq-input').value = currentProject.frequency.start_mhz;
  document.getElementById('step-input').value = currentProject.frequency.step_mhz;
  document.getElementById('count-input').value = currentProject.frequency.count;
  renderVariablesPanel();
  const wl = document.getElementById('wire-list'); wl.innerHTML = '';
  currentProject.geometry.forEach((g, idx) => {{
    const div = document.createElement('div'); div.className = 'wire-item';
    const summary = formatElementSummary(g);
    div.innerHTML = `<div class="wire-item-main" onclick="openElementEditor(${{idx}})" title="Click to edit element properties"><strong>#${{idx+1}} ${{g.type}}</strong> (tag ${{g.tag ?? '-'}})<span class="wire-item-sub">${{summary}}</span></div><button onclick="openElementEditor(${{idx}})" title="Edit">Edit</button><button onclick="removeGeom(${{idx}})" title="Remove">x</button>`;
    wl.appendChild(div);
  }});
  renderExcitations();
}}
function formatElementSummary(g){{
  if(g.type === 'wire') return `${{g.segments}} segs, r=${{g.radius}}`;
  if(g.type === 'arc') return `${{g.segments}} segs, R=${{g.arc_radius}}`;
  if(g.type === 'helix') return `${{g.segments}} segs, L=${{g.total_length}}`;
  if(g.type === 'transform') return `repeat=${{g.repeat_count}}, dTag=${{g.tag_increment}}`;
  if(g.type === 'reflect') return `X:${{g.reflect_x?1:0}} Y:${{g.reflect_y?1:0}} Z:${{g.reflect_z?1:0}}`;
  if(g.type === 'scale') return `factor=${{g.factor}}`;
  return '';
}}
function parseExprOrNum(raw){{
  const s = String(raw ?? '').trim();
  const n = Number(s);
  return (s !== '' && Number.isFinite(n)) ? n : s;
}}
function openElementEditor(idx){{
  const g = currentProject.geometry[idx];
  if(!g) return;
  editingElementIdx = idx;
  document.getElementById('elem-modal-title').textContent = `Edit Element #${{idx + 1}} (${{g.type}})`;
  const box = document.getElementById('elem-editor-fields');
  if(g.type === 'wire'){{
    box.innerHTML = `
      <div class="row"><div style="flex:1"><label>Tag</label><input id="el-tag" type="number" value="${{g.tag}}"/></div><div style="flex:1"><label>Segments</label><input id="el-segs" type="number" min="1" value="${{g.segments}}"/></div><div style="flex:1"><label>Radius (m)</label><input id="el-rad" value="${{g.radius}}"/></div></div>
      <label>Start Point (x1, y1, z1)</label>
      <div class="row"><input id="el-x1" value="${{g.start.x}}"/><input id="el-y1" value="${{g.start.y}}"/><input id="el-z1" value="${{g.start.z}}"/></div>
      <label>End Point (x2, y2, z2)</label>
      <div class="row"><input id="el-x2" value="${{g.end.x}}"/><input id="el-y2" value="${{g.end.y}}"/><input id="el-z2" value="${{g.end.z}}"/></div>
      <div class="row"><div style="flex:1"><label>Length Taper Ratio (opt)</label><input id="el-lrat" value="${{g.length_ratio ?? ''}}" placeholder="1.0"/></div><div style="flex:1"><label>Radius Taper Ratio (opt)</label><input id="el-rrat" value="${{g.radius_ratio ?? ''}}" placeholder="1.0"/></div></div>`;
  }} else if(g.type === 'arc'){{
    box.innerHTML = `
      <div class="row"><div style="flex:1"><label>Tag</label><input id="el-tag" type="number" value="${{g.tag}}"/></div><div style="flex:1"><label>Segments</label><input id="el-segs" type="number" min="1" value="${{g.segments}}"/></div></div>
      <div class="row"><div style="flex:1"><label>Arc Radius</label><input id="el-arad" value="${{g.arc_radius}}"/></div><div style="flex:1"><label>Wire Radius</label><input id="el-rad" value="${{g.wire_radius}}"/></div></div>
      <div class="row"><div style="flex:1"><label>Start Angle (deg)</label><input id="el-a1" value="${{g.start_angle_deg}}"/></div><div style="flex:1"><label>End Angle (deg)</label><input id="el-a2" value="${{g.end_angle_deg}}"/></div></div>`;
  }} else if(g.type === 'helix'){{
    box.innerHTML = `
      <div class="row"><div style="flex:1"><label>Tag</label><input id="el-tag" type="number" value="${{g.tag}}"/></div><div style="flex:1"><label>Segments</label><input id="el-segs" type="number" min="1" value="${{g.segments}}"/></div><div style="flex:1"><label>Wire Radius</label><input id="el-rad" value="${{g.wire_radius}}"/></div></div>
      <div class="row"><div style="flex:1"><label>Spacing</label><input id="el-sp" value="${{g.spacing}}"/></div><div style="flex:1"><label>Total Length</label><input id="el-hl" value="${{g.total_length}}"/></div></div>
      <div class="row"><div style="flex:1"><label>Rx Start</label><input id="el-rx1" value="${{g.radius_x_start}}"/></div><div style="flex:1"><label>Ry Start</label><input id="el-ry1" value="${{g.radius_y_start}}"/></div></div>
      <div class="row"><div style="flex:1"><label>Rx End</label><input id="el-rx2" value="${{g.radius_x_end}}"/></div><div style="flex:1"><label>Ry End</label><input id="el-ry2" value="${{g.radius_y_end}}"/></div></div>`;
  }} else if(g.type === 'transform'){{
    box.innerHTML = `
      <div class="row"><div style="flex:1"><label>Tag Increment</label><input id="el-tinc" type="number" value="${{g.tag_increment}}"/></div><div style="flex:1"><label>Repeat Count</label><input id="el-rep" type="number" value="${{g.repeat_count}}"/></div><div style="flex:1"><label>Start Tag</label><input id="el-stag" type="number" value="${{g.start_tag ?? 0}}"/></div></div>
      <label>Rotate (deg X, Y, Z)</label>
      <div class="row"><input id="el-rx" value="${{g.rotate_deg.x}}"/><input id="el-ry" value="${{g.rotate_deg.y}}"/><input id="el-rz" value="${{g.rotate_deg.z}}"/></div>
      <label>Translate (m X, Y, Z)</label>
      <div class="row"><input id="el-tx" value="${{g.translate.x}}"/><input id="el-ty" value="${{g.translate.y}}"/><input id="el-tz" value="${{g.translate.z}}"/></div>`;
  }} else if(g.type === 'reflect'){{
    box.innerHTML = `
      <label>Tag Increment</label><input id="el-tinc" type="number" style="width:100%" value="${{g.tag_increment}}"/>
      <div class="row" style="margin-top:10px;">
        <label style="display:flex;align-items:center;gap:6px;margin:0;"><input id="el-refx" type="checkbox" ${{g.reflect_x ? 'checked' : ''}}/> Reflect X</label>
        <label style="display:flex;align-items:center;gap:6px;margin:0;"><input id="el-refy" type="checkbox" ${{g.reflect_y ? 'checked' : ''}}/> Reflect Y</label>
        <label style="display:flex;align-items:center;gap:6px;margin:0;"><input id="el-refz" type="checkbox" ${{g.reflect_z ? 'checked' : ''}}/> Reflect Z</label>
      </div>`;
  }} else if(g.type === 'scale'){{
    box.innerHTML = `<label>Scale Factor</label><input id="el-sf" style="width:100%" value="${{g.factor}}"/>`;
  }}
  openModal('modal-element-editor');
}}
function saveElementEditor(){{
  const g = currentProject.geometry[editingElementIdx];
  if(!g) return;
  pushUndo();
  if(g.type === 'wire'){{
    g.tag = Math.max(0, Number(document.getElementById('el-tag').value) || 1);
    g.segments = Math.max(1, Number(document.getElementById('el-segs').value) || 1);
    g.radius = parseExprOrNum(document.getElementById('el-rad').value);
    g.start = {{ x: parseExprOrNum(document.getElementById('el-x1').value), y: parseExprOrNum(document.getElementById('el-y1').value), z: parseExprOrNum(document.getElementById('el-z1').value) }};
    g.end = {{ x: parseExprOrNum(document.getElementById('el-x2').value), y: parseExprOrNum(document.getElementById('el-y2').value), z: parseExprOrNum(document.getElementById('el-z2').value) }};
    const lr = document.getElementById('el-lrat').value.trim();
    const rr = document.getElementById('el-rrat').value.trim();
    g.length_ratio = lr ? parseExprOrNum(lr) : null;
    g.radius_ratio = rr ? parseExprOrNum(rr) : null;
  }} else if(g.type === 'arc'){{
    g.tag = Math.max(0, Number(document.getElementById('el-tag').value) || 1);
    g.segments = Math.max(1, Number(document.getElementById('el-segs').value) || 1);
    g.arc_radius = parseExprOrNum(document.getElementById('el-arad').value);
    g.wire_radius = parseExprOrNum(document.getElementById('el-rad').value);
    g.start_angle_deg = parseExprOrNum(document.getElementById('el-a1').value);
    g.end_angle_deg = parseExprOrNum(document.getElementById('el-a2').value);
  }} else if(g.type === 'helix'){{
    g.tag = Math.max(0, Number(document.getElementById('el-tag').value) || 1);
    g.segments = Math.max(1, Number(document.getElementById('el-segs').value) || 1);
    g.wire_radius = parseExprOrNum(document.getElementById('el-rad').value);
    g.spacing = parseExprOrNum(document.getElementById('el-sp').value);
    g.total_length = parseExprOrNum(document.getElementById('el-hl').value);
    g.radius_x_start = parseExprOrNum(document.getElementById('el-rx1').value);
    g.radius_y_start = parseExprOrNum(document.getElementById('el-ry1').value);
    g.radius_x_end = parseExprOrNum(document.getElementById('el-rx2').value);
    g.radius_y_end = parseExprOrNum(document.getElementById('el-ry2').value);
  }} else if(g.type === 'transform'){{
    g.tag_increment = Math.max(0, Number(document.getElementById('el-tinc').value) || 0);
    g.repeat_count = Math.max(0, Number(document.getElementById('el-rep').value) || 0);
    g.start_tag = Math.max(0, Number(document.getElementById('el-stag').value) || 0);
    g.rotate_deg = {{ x: parseExprOrNum(document.getElementById('el-rx').value), y: parseExprOrNum(document.getElementById('el-ry').value), z: parseExprOrNum(document.getElementById('el-rz').value) }};
    g.translate = {{ x: parseExprOrNum(document.getElementById('el-tx').value), y: parseExprOrNum(document.getElementById('el-ty').value), z: parseExprOrNum(document.getElementById('el-tz').value) }};
  }} else if(g.type === 'reflect'){{
    g.tag_increment = Math.max(0, Number(document.getElementById('el-tinc').value) || 0);
    g.reflect_x = document.getElementById('el-refx').checked;
    g.reflect_y = document.getElementById('el-refy').checked;
    g.reflect_z = document.getElementById('el-refz').checked;
  }} else if(g.type === 'scale'){{
    g.factor = parseExprOrNum(document.getElementById('el-sf').value);
  }}
  closeModals(); renderInspector(); draw();
  logMessage('info', `Updated element #${{editingElementIdx + 1}} (${{g.type}})`);
}}
function renderExcitations(){{
  const list = document.getElementById('excitation-list');
  if(!list) return;
  list.innerHTML = '';
  const exs = currentProject.excitations || [];
  if(!exs.length){{
    list.innerHTML = '<div style="font-size:12px;color:var(--text-muted);padding:4px 0;">No excitations configured</div>';
    return;
  }}
  exs.forEach((ex, idx) => {{
    const div = document.createElement('div'); div.className = 'wire-item';
    let title = ex.type, detail = '';
    if(ex.type === 'voltage_source' || ex.type === 'current_slope_source'){{
      const v = cx(ex.voltage ?? [1, 0]);
      title = ex.type === 'voltage_source' ? `V-Source (Tag ${{ex.tag}}, Seg ${{ex.segment}})` : `I-Slope (Tag ${{ex.tag}}, Seg ${{ex.segment}})`;
      detail = `V = ${{v.re.toFixed(2)}} ${{v.im >= 0 ? '+' : '-'}} j${{Math.abs(v.im).toFixed(2)}} V`;
    }} else if(ex.type === 'plane_wave'){{
      title = 'Plane Wave';
      detail = `θ=${{ex.theta_deg}}° φ=${{ex.phi_deg}}° η=${{ex.eta_deg}}°`;
    }} else if(ex.type === 'elementary_current'){{
      title = 'Elementary Current';
      detail = `M=${{ex.moment}} A·m`;
    }}
    div.innerHTML = `<div class="wire-item-main" onclick="openExcitationEditor(${{idx}})" title="Click to configure excitation"><strong>#${{idx+1}} ${{title}}</strong><span class="wire-item-sub">${{detail}}</span></div><button onclick="openExcitationEditor(${{idx}})">Edit</button><button onclick="removeExcitation(${{idx}})">x</button>`;
    list.appendChild(div);
  }});
}}
function openExcitationEditor(idx){{
  editingExcitationIdx = idx;
  const isNew = idx < 0 || !currentProject.excitations[idx];
  const ex = isNew ? {{ type: 'voltage_source', tag: 1, segment: 1, voltage: [1.0, 0.0] }} : currentProject.excitations[idx];
  document.getElementById('ex-modal-title').textContent = isNew ? 'Add Excitation' : `Edit Excitation #${{idx + 1}}`;
  document.getElementById('ex-type').value = ex.type;
  renderExcitationTypeFields(ex);
  openModal('modal-excitation-editor');
}}
function renderExcitationTypeFields(exOverride){{
  const type = document.getElementById('ex-type').value;
  const ex = exOverride || (editingExcitationIdx >= 0 ? currentProject.excitations[editingExcitationIdx] : {{}}) || {{}};
  const box = document.getElementById('ex-editor-fields');
  if(type === 'voltage_source' || type === 'current_slope_source'){{
    const tagOpts = currentProject.geometry
      .filter(g => g.tag !== undefined)
      .map(g => `<option value="${{g.tag}}" ${{Number(ex.tag) === Number(g.tag) ? 'selected' : ''}}>Tag ${{g.tag}} (${{g.type}}, ${{g.segments ?? '?'}} segs)</option>`)
      .join('');
    const v = cx(ex.voltage ?? [1.0, 0.0]);
    box.innerHTML = `
      <label>Source Element (Tag)</label>
      <div class="row"><select id="ex-tag-sel" onchange="document.getElementById('ex-tag').value=this.value"><option value="">Custom tag...</option>${{tagOpts}}</select><input id="ex-tag" type="number" min="0" value="${{ex.tag ?? 1}}" style="max-width:90px"/></div>
      <label>Segment Index (1-based within tag)</label>
      <input id="ex-seg" type="number" min="1" style="width:100%" value="${{ex.segment ?? 1}}"/>
      <div class="row"><div style="flex:1"><label>Voltage Real (V)</label><input id="ex-vre" type="number" step="0.1" value="${{v.re}}"/></div><div style="flex:1"><label>Voltage Imag (V)</label><input id="ex-vim" type="number" step="0.1" value="${{v.im}}"/></div></div>`;
  }} else if(type === 'plane_wave'){{
    box.innerHTML = `
      <div class="row"><div style="flex:1"><label>Theta (deg)</label><input id="ex-th" type="number" step="1" value="${{ex.theta_deg ?? 90}}"/></div><div style="flex:1"><label>Phi (deg)</label><input id="ex-ph" type="number" step="1" value="${{ex.phi_deg ?? 0}}"/></div></div>
      <div class="row"><div style="flex:1"><label>Eta Pol (deg)</label><input id="ex-eta" type="number" step="1" value="${{ex.eta_deg ?? 0}}"/></div><div style="flex:1"><label>Axial Ratio</label><input id="ex-ar" type="number" step="0.1" value="${{ex.axial_ratio ?? 0}}"/></div></div>`;
  }} else {{
    const pos = ex.position || [0, 0, 0];
    box.innerHTML = `
      <label>Position (x, y, z)</label>
      <div class="row"><input id="ex-px" type="number" step="0.05" value="${{pos[0]}}"/><input id="ex-py" type="number" step="0.05" value="${{pos[1]}}"/><input id="ex-pz" type="number" step="0.05" value="${{pos[2]}}"/></div>
      <div class="row"><div style="flex:1"><label>Theta (deg)</label><input id="ex-th" type="number" step="1" value="${{ex.theta_deg ?? 0}}"/></div><div style="flex:1"><label>Phi (deg)</label><input id="ex-ph" type="number" step="1" value="${{ex.phi_deg ?? 0}}"/></div><div style="flex:1"><label>Moment (A·m)</label><input id="ex-mom" type="number" step="0.1" value="${{ex.moment ?? 1.0}}"/></div></div>`;
  }}
}}
function saveExcitationEditor(){{
  const type = document.getElementById('ex-type').value;
  let ex;
  if(type === 'voltage_source' || type === 'current_slope_source'){{
    ex = {{
      type,
      tag: Math.max(0, Number(document.getElementById('ex-tag').value) || 0),
      segment: Math.max(1, Number(document.getElementById('ex-seg').value) || 1),
      voltage: [Number(document.getElementById('ex-vre').value) || 0, Number(document.getElementById('ex-vim').value) || 0]
    }};
  }} else if(type === 'plane_wave'){{
    ex = {{
      type,
      theta_deg: Number(document.getElementById('ex-th').value) || 0,
      phi_deg: Number(document.getElementById('ex-ph').value) || 0,
      eta_deg: Number(document.getElementById('ex-eta').value) || 0,
      axial_ratio: Number(document.getElementById('ex-ar').value) || 0
    }};
  }} else {{
    ex = {{
      type,
      position: [Number(document.getElementById('ex-px').value) || 0, Number(document.getElementById('ex-py').value) || 0, Number(document.getElementById('ex-pz').value) || 0],
      theta_deg: Number(document.getElementById('ex-th').value) || 0,
      phi_deg: Number(document.getElementById('ex-ph').value) || 0,
      moment: Number(document.getElementById('ex-mom').value) || 1.0
    }};
  }}
  pushUndo();
  if(!currentProject.excitations) currentProject.excitations = [];
  if(editingExcitationIdx < 0 || editingExcitationIdx >= currentProject.excitations.length){{
    currentProject.excitations.push(ex);
    logMessage('info', `Added excitation (${{type}})`);
  }} else {{
    currentProject.excitations[editingExcitationIdx] = ex;
    logMessage('info', `Updated excitation #${{editingExcitationIdx + 1}} (${{type}})`);
  }}
  closeModals(); renderExcitations(); draw();
}}
function removeExcitation(idx){{
  pushUndo();
  currentProject.excitations.splice(idx, 1);
  renderExcitations(); draw();
  logMessage('info', `Removed excitation #${{idx + 1}}`);
}}
function renderVariablesPanel(){{
  const pl = document.getElementById('param-list'); if(!pl) return;
  pl.innerHTML = '';
  const env = evaluateVariablesLocal();
  const entries = Object.entries(currentProject.parameters || {{}});
  if(!entries.length){{
    pl.innerHTML = '<div style="font-size:12px;color:var(--text-muted);padding:4px 0;">No variables defined</div>';
    return;
  }}
  for(const [k, raw] of entries){{
    const v = normalizeVariable(raw);
    currentProject.parameters[k] = v;
    const card = document.createElement('div'); card.className = 'var-card';
    const units = v.units ? ` <span style="color:var(--text-muted)">${{v.units}}</span>` : '';
    const desc = v.description ? `<div class="var-desc">${{String(v.description).replace(/</g,'&lt;')}}</div>` : '';
    const evalVal = Number.isFinite(env[k]) ? env[k].toPrecision(4) : '?';
    if(v.kind === 'parameter'){{
      const step = Math.max(1e-5, ((Number(v.max) - Number(v.min)) / 100) || 0.001);
      const lockBtn = `<button style="padding:2px 6px;font-size:10px" onclick="toggleVariableLock('${{k}}')" title="${{v.locked ? 'Unlock for Sweep/Optimize' : 'Lock parameter'}}">${{v.locked ? 'Locked' : 'Free'}}</button>`;
      card.innerHTML = `<div class="var-head"><span><span class="var-tag var-tag-parameter">PARAM</span> <strong>${{k}}</strong>${{units}}</span><span style="display:flex;gap:3px">${{lockBtn}}<button style="padding:2px 6px;font-size:10px" onclick="openVariableEditor('${{k}}')">Edit</button><button style="padding:2px 6px;font-size:10px" onclick="removeVariable('${{k}}')">x</button></span></div><input class="var-slider" type="range" min="${{v.min}}" max="${{v.max}}" step="${{step}}" value="${{v.value}}" ${{v.locked ? 'disabled' : ''}} oninput="setParameterSlider('${{k}}', this.value)"/><div class="row" style="margin:0;font-size:11px"><span style="color:var(--text-muted)">${{v.min}}</span><input type="number" step="${{step}}" value="${{v.value}}" style="padding:2px 6px;font-size:11px" ${{v.locked ? 'disabled' : ''}} onchange="setParameterValue('${{k}}', this.value)"/><span style="color:var(--text-muted)">${{v.max}}</span></div>${{desc}}`;
    }} else if(v.kind === 'constant'){{
      card.innerHTML = `<div class="var-head"><span><span class="var-tag var-tag-constant">CONST</span> <strong>${{k}}</strong>${{units}}</span><span style="display:flex;gap:3px"><button style="padding:2px 6px;font-size:10px" onclick="openVariableEditor('${{k}}')">Edit</button><button style="padding:2px 6px;font-size:10px" onclick="removeVariable('${{k}}')">x</button></span></div><div style="margin-top:4px;font-family:monospace;color:var(--text-secondary)">= ${{v.value}}</div>${{desc}}`;
    }} else {{
      card.innerHTML = `<div class="var-head"><span><span class="var-tag var-tag-equation">EQ</span> <strong>${{k}}</strong>${{units}}</span><span style="display:flex;gap:3px"><button style="padding:2px 6px;font-size:10px" onclick="openVariableEditor('${{k}}')">Edit</button><button style="padding:2px 6px;font-size:10px" onclick="removeVariable('${{k}}')">x</button></span></div><div style="margin-top:4px;font-family:monospace;font-size:11px;color:var(--text-secondary)">${{String(v.expr).replace(/</g,'&lt;')}} &rarr; <strong style="color:var(--text-primary)">${{evalVal}}</strong></div>${{desc}}`;
    }}
    pl.appendChild(card);
  }}
}}
function toggleVariableLock(k){{
  const v = currentProject.parameters[k]; if(!v || v.kind !== 'parameter') return;
  pushUndo(); v.locked = !v.locked; renderVariablesPanel();
  logMessage('info', `${{v.locked ? 'Locked' : 'Unlocked'}} parameter '${{k}}'`);
}}
function setParameterSlider(k, val){{
  const v = currentProject.parameters[k]; if(!v || v.kind !== 'parameter' || v.locked) return;
  v.value = Math.max(v.min, Math.min(v.max, Number(val) || 0));
  invalidateInspect(); renderVariablesPanel(); draw();
}}
function setParameterValue(k, val){{
  const v = currentProject.parameters[k]; if(!v || v.kind !== 'parameter' || v.locked) return;
  pushUndo(); v.value = Math.max(v.min, Math.min(v.max, Number(val) || 0));
  renderVariablesPanel(); draw();
}}
function removeVariable(k){{
  pushUndo(); delete currentProject.parameters[k]; renderVariablesPanel(); draw();
  logMessage('info', `Removed variable '${{k}}'`);
}}
function openVariableEditor(name){{
  editingVariableName = name;
  const existing = name && currentProject.parameters[name] ? normalizeVariable(currentProject.parameters[name]) : null;
  document.getElementById('var-modal-title').textContent = existing ? `Edit Variable '${{name}}'` : 'Add Variable';
  document.getElementById('var-name').value = name || '';
  document.getElementById('var-name').disabled = !!existing;
  document.getElementById('var-kind').value = existing ? existing.kind : 'parameter';
  document.getElementById('var-units').value = (existing && existing.units) || '';
  document.getElementById('var-desc').value = (existing && existing.description) || '';
  renderVariableKindFields(existing);
  openModal('modal-variable-editor');
}}
function renderVariableKindFields(existing){{
  const kind = document.getElementById('var-kind').value;
  const v = existing || (editingVariableName && currentProject.parameters[editingVariableName]) || {{}};
  const box = document.getElementById('var-kind-fields');
  if(kind === 'constant'){{
    box.innerHTML = `<label>Value</label><input id="var-val" type="number" step="any" style="width:100%" value="${{v.value ?? 0}}"/>`;
  }} else if(kind === 'parameter'){{
    box.innerHTML = `<div class="row"><div style="flex:1"><label>Min</label><input id="var-min" type="number" step="any" value="${{v.min ?? 0}}"/></div><div style="flex:1"><label>Value</label><input id="var-val" type="number" step="any" value="${{v.value ?? 0.5}}"/></div><div style="flex:1"><label>Max</label><input id="var-max" type="number" step="any" value="${{v.max ?? 1}}"/></div></div><label style="display:flex;align-items:center;gap:6px;margin-top:6px;"><input id="var-locked" type="checkbox" ${{v.locked ? 'checked' : ''}}/> Lock parameter (exclude from Sweep &amp; Optimize)</label>`;
  }} else {{
    box.innerHTML = `<label>JavaScript Equation (uses other variables, Math.*, lambda, freq_mhz)</label><input id="var-expr" style="width:100%;font-family:monospace" value="${{String(v.expr ?? '0.25 * lambda').replace(/"/g,'&quot;')}}"/>`;
  }}
}}
function saveVariableEditor(){{
  const name = (editingVariableName || document.getElementById('var-name').value || '').trim();
  if(!name || !/^[A-Za-z_][A-Za-z0-9_]*$/.test(name)){{ logMessage('warn', 'Variable name must be a valid identifier'); return; }}
  const kind = document.getElementById('var-kind').value;
  const units = document.getElementById('var-units').value.trim() || null;
  const description = document.getElementById('var-desc').value.trim() || null;
  let v;
  if(kind === 'constant'){{ v = {{ kind: 'constant', value: Number(document.getElementById('var-val').value) || 0 }}; }}
  else if(kind === 'parameter'){{ const min = Number(document.getElementById('var-min').value) || 0, max = Number(document.getElementById('var-max').value) || 1, lo = Math.min(min, max), hi = Math.max(min, max), val = Math.max(lo, Math.min(hi, Number(document.getElementById('var-val').value) || lo)); v = {{ kind: 'parameter', value: val, min: lo, max: hi, locked: document.getElementById('var-locked').checked }}; }}
  else {{ v = {{ kind: 'equation', expr: document.getElementById('var-expr').value.trim() || '0' }}; }}
  if(units) v.units = units;
  if(description) v.description = description;
  pushUndo();
  if(!currentProject.parameters) currentProject.parameters = {{}};
  currentProject.parameters[name] = v;
  closeModals(); renderVariablesPanel(); draw();
  logMessage('info', `Saved ${{kind}} variable '${{name}}'`);
}}
function removeGeom(idx){{ pushUndo(); currentProject.geometry.splice(idx, 1); renderInspector(); draw(); logMessage('info', `Removed element #${{idx + 1}}`); }}
function addWire(){{
  pushUndo(); const tag = currentProject.geometry.length + 1;
  const parseV = s => {{ const n = Number(s); return Number.isFinite(n) ? n : s; }};
  currentProject.geometry.push({{ type: 'wire', tag, segments: Number(document.getElementById('w-segs').value) || 11, start: {{ x: parseV(document.getElementById('w-x1').value), y: parseV(document.getElementById('w-y1').value), z: parseV(document.getElementById('w-z1').value) }}, end: {{ x: parseV(document.getElementById('w-x2').value), y: parseV(document.getElementById('w-y2').value), z: parseV(document.getElementById('w-z2').value) }}, radius: 0.001 }});
  renderInspector(); draw();
  logMessage('info', `Added wire tag ${{tag}}`);
}}
async function loadTemplates(){{
  const list = await (await fetch('/api/v1/templates')).json();
  const menu = document.getElementById('menu-templates'); menu.innerHTML = '';
  list.forEach(t => {{
    const btn = document.createElement('button'); btn.className = 'menu-action';
    btn.textContent = t.name;
    btn.onclick = () => loadTemplateById(t.id);
    menu.appendChild(btn);
  }});
}}
async function loadTemplateById(id){{
  closeMenus();
  const freq = Number(document.getElementById('freq-input').value) || 146.0;
  const proj = await (await fetch('/api/v1/templates/build', {{ method:'POST', headers:{{'Content-Type':'application/json'}}, body: JSON.stringify({{ template: id, freq_mhz: freq }}) }})).json();
  loadProjectState(proj, `Loaded template: ${{proj.name}}`);
}}
function syncFreq(){{
  currentProject.frequency.start_mhz = Number(document.getElementById('freq-input').value) || 300.0;
  currentProject.frequency.step_mhz = Number(document.getElementById('step-input').value) || 5.0;
  currentProject.frequency.count = Math.max(1, Number(document.getElementById('count-input').value) || 1);
}}
const DEFAULT_SOLVE_STAGES = [
  {{ key: 'compile', label: 'Geometry', status: 'queued', progress: 0 }},
  {{ key: 'solve', label: 'MoM Solve', status: 'queued', progress: 0 }},
  {{ key: 'far_field', label: 'Far-Field', status: 'queued', progress: 0 }},
  {{ key: 'finalize', label: 'Finalize', status: 'queued', progress: 0 }}
];
function fmtDuration(sec){{
  if(sec === null || sec === undefined || !Number.isFinite(sec)) return '--';
  if(sec < 1.0) return `${{(sec * 1000).toFixed(0)}}ms`;
  if(sec < 60.0) return `${{sec.toFixed(1)}}s`;
  const m = Math.floor(sec / 60), s = Math.round(sec % 60);
  return `${{m}}m ${{s}}s`;
}}
function renderSolverStatus(status){{
  const stages = (status.stages && status.stages.length) ? status.stages : DEFAULT_SOLVE_STAGES;
  const pct = Math.round(Math.max(0, Math.min(1, status.progress || 0)) * 100);
  document.getElementById('solver-stage-msg').textContent = status.message || 'Idle';
  document.getElementById('solver-pct').textContent = `${{pct}}%`;
  document.getElementById('solver-eta').textContent = status.status === 'completed' ? '0ms' : fmtDuration(status.eta_secs);
  document.getElementById('solver-elapsed').textContent = fmtDuration(status.elapsed_secs || 0);
  const bar = document.getElementById('solver-stage-bar');
  bar.innerHTML = '';
  stages.forEach(st => {{
    const seg = document.createElement('div'); seg.className = 'stage-seg';
    const p = Math.round(Math.max(0, Math.min(1, st.progress || 0)) * 100);
    const isDone = st.status === 'completed';
    const isAct = st.status === 'running';
    seg.innerHTML = `<div class="stage-track"><div class="stage-fill ${{isDone ? 'done' : ''}}" style="width:${{p}}%"></div></div><div class="stage-lbl ${{isAct ? 'active' : ''}}"><span>${{st.label}}</span><span>${{p}}%</span></div>`;
    bar.appendChild(seg);
  }});
}}
async function pollSystemMetrics(){{
  try {{
    const m = await (await fetch('/api/v1/system/metrics')).json();
    const cpu = Math.round(m.cpu_percent || 0);
    const gpu = Math.round(m.gpu_percent || 0);
    const ram = Math.round(m.ram_percent || 0);
    document.getElementById('cpu-pct').textContent = `${{cpu}}%`;
    document.getElementById('cpu-bar').style.width = `${{cpu}}%`;
    document.getElementById('gpu-pct').textContent = m.gpu_available ? `${{gpu}}%` : 'N/A';
    document.getElementById('gpu-bar').style.width = `${{m.gpu_available ? gpu : 0}}%`;
    document.getElementById('gpu-sub').textContent = m.gpu_name || 'CPU Fallback';
    document.getElementById('sys-gpu-name').textContent = m.gpu_available ? m.gpu_name : 'CPU Mode';
    document.getElementById('ram-pct').textContent = `${{ram}}%`;
    document.getElementById('ram-bar').style.width = `${{ram}}%`;
    const usedGb = ((m.ram_used_mb || 0) / 1024).toFixed(1);
    const totGb = ((m.ram_total_mb || 0) / 1024).toFixed(1);
    document.getElementById('ram-sub').textContent = `${{usedGb}} / ${{totGb}} GB`;
  }} catch {{ }}
}}
function connectStatusWs(){{
  try {{
    const proto = location.protocol === 'https:' ? 'wss:' : 'ws:';
    const ws = new WebSocket(`${{proto}}//${{location.host}}/api/v1/ws`);
    ws.onmessage = ev => {{
      try {{
        const msg = JSON.parse(ev.data);
        if(msg.event === 'job_progress') renderSolverStatus(msg);
      }} catch {{ }}
    }};
  }} catch {{ }}
}}
async function pollJob(job_id){{
  for(let k=0;k<200;k++){{
    const jr = await (await fetch('/api/v1/jobs/' + job_id)).json();
    renderSolverStatus(jr);
    if(jr.status === 'completed' || jr.status === 'failed' || jr.status === 'cancelled') return jr;
    await new Promise(r => setTimeout(r, 30));
  }}
  return null;
}}
async function runInspect(){{
  syncFreq();
  logMessage('info', 'Inspecting geometry rules...');
  try {{
    const resp = await fetch('/api/v1/lint', {{ method:'POST', headers:{{'Content-Type':'application/json'}}, body: JSON.stringify(currentProject) }});
    if(!resp.ok) throw new Error(await resp.text());
    const lint = await resp.json();
    const errs = lint.diagnostics.filter(d => d.severity === 'error').length;
    const warns = lint.diagnostics.filter(d => d.severity === 'warning').length;
    if(!lint.diagnostics.length || (errs === 0 && warns === 0)){{
      inspectPassed = true;
      updateSolveLockout();
      logMessage('ok', `Inspect passed: ${{lint.segment_count}} segments at ${{lint.frequency_mhz.toFixed(1)}} MHz (0 warnings, 0 errors — Solve unlocked)`);
    }} else {{
      inspectPassed = false;
      updateSolveLockout();
      logMessage(errs > 0 ? 'error' : 'warn', `Inspect failed (Solve locked): ${{lint.segment_count}} segs — ${{errs}} error(s), ${{warns}} warning(s)`);
      lint.diagnostics.forEach(d => {{
        const lvl = d.severity === 'error' ? 'error' : (d.severity === 'warning' ? 'warn' : 'info');
        logMessage(lvl, `[${{d.code}}] ${{d.message}}`);
      }});
    }}
  }} catch(err) {{
    inspectPassed = false;
    updateSolveLockout();
    logMessage('error', `Inspect failed: ${{err.message}}`);
  }}
}}
async function runSolve(){{
  if(!inspectPassed){{ logMessage('warn', 'Solve locked out: run Inspect with 0 warnings/errors first'); return; }}
  syncFreq(); logMessage('info', `Solving at ${{currentProject.frequency.start_mhz}} MHz...`);
  const prec = document.getElementById('precision-select').value || prefs.precision;
  const resp = await fetch('/api/v1/jobs/solve', {{ method:'POST', headers:{{'Content-Type':'application/json'}}, body: JSON.stringify({{ project: currentProject, freq_mhz: currentProject.frequency.start_mhz, include_far_field: true, precision: prec }}) }});
  if(!resp.ok){{
    const errData = await resp.json().catch(() => ({{ error: resp.statusText }}));
    inspectPassed = false; updateSolveLockout();
    logMessage('error', errData.error || 'Solve rejected by server');
    return;
  }}
  const {{ job_id }} = await resp.json();
  const jr = await pollJob(job_id);
  if(jr && jr.status === 'completed'){{ const r = jr.output.result; lastSolve = r; const z = cx(r.feedpoints[0].impedance); lastFarField = jr.output.far_field;
    const z0 = prefs.z0 || 50;
    document.getElementById('res-z').textContent = `${{z.re.toFixed(2)}} ${{z.im>=0?'+':'-'}} j${{Math.abs(z.im).toFixed(2)}} Ω`;
    const gr = ((z.re-z0)*(z.re+z0)+z.im*z.im)/((z.re+z0)**2+z.im**2), gi = (2*z0*z.im)/((z.re+z0)**2+z.im**2);
    const g = Math.min(0.9999, Math.hypot(gr, gi));
    const swr = ((1+g)/(1-g)).toFixed(2);
    document.getElementById('res-swr').textContent = swr;
    document.getElementById('res-backend').textContent = `${{r.backend}} / ${{r.precision}}`;
    document.getElementById('res-res').textContent = r.linear_residual.toExponential(2);
    if(lastFarField){{
      document.getElementById('res-gain').textContent = `${{lastFarField.peak_gain_dbi.toFixed(2)}} dBi`;
      document.getElementById('res-peak-dir').textContent = `${{lastFarField.peak_theta_deg.toFixed(0)}}°, ${{lastFarField.peak_phi_deg.toFixed(0)}}°`;
      document.getElementById('res-eff').textContent = `${{(lastFarField.radiation_efficiency * 100).toFixed(1)}}%`;
      document.getElementById('res-prad').textContent = `${{lastFarField.radiated_power_watts.toExponential(2)}} W`;
    }}
    logMessage('ok', `Solve complete: Z=${{z.re.toFixed(1)}}${{z.im>=0?'+':'-'}}j${{Math.abs(z.im).toFixed(1)}} Ω, SWR ${{swr}}`);
    draw(); drawPolar();
  }} else if(jr && jr.status === 'failed') {{
    logMessage('error', `Solve failed: ${{jr.error || 'unknown error'}}`);
  }}
}}
async function runSweep(z0Override){{
  if(!inspectPassed){{ logMessage('warn', 'Sweep locked out: run Inspect with 0 warnings/errors first'); return; }}
  syncFreq(); logMessage('info', `Running frequency sweep (${{currentProject.frequency.count}} pts)...`);
  const z0 = z0Override || prefs.z0 || 50.0;
  const resp = await fetch('/api/v1/jobs/sweep', {{ method:'POST', headers:{{'Content-Type':'application/json'}}, body: JSON.stringify({{ project: currentProject, z0_ohm: z0 }}) }});
  if(!resp.ok){{
    const errData = await resp.json().catch(() => ({{ error: resp.statusText }}));
    inspectPassed = false; updateSolveLockout();
    logMessage('error', errData.error || 'Sweep rejected by server');
    return;
  }}
  const {{ job_id }} = await resp.json();
  const jr = await pollJob(job_id);
  if(jr && jr.status === 'completed'){{ lastSweep = jr.output.result; drawSmith(); logMessage('ok', `Sweep complete (${{lastSweep.points.length}} pts)`); }}
  else if(jr && jr.status === 'failed'){{ logMessage('error', `Sweep failed: ${{jr.error || 'unknown error'}}`); }}
}}
async function runParameterSweep(paramName, start, end, count, z0Override){{
  if(!inspectPassed){{ logMessage('warn', 'Parameter sweep locked out: run Inspect with 0 warnings/errors first'); return; }}
  syncFreq(); logMessage('info', `Sweeping parameter ${{paramName}} (${{count}} pts)...`);
  const z0 = z0Override || prefs.z0 || 50.0;
  const resp = await fetch('/api/v1/jobs/param-sweep', {{ method:'POST', headers:{{'Content-Type':'application/json'}}, body: JSON.stringify({{ project: currentProject, param_name: paramName, start, end, count, freq_mhz: currentProject.frequency.start_mhz, z0_ohm: z0 }}) }});
  if(!resp.ok){{
    const errData = await resp.json().catch(() => ({{ error: resp.statusText }}));
    logMessage('error', errData.error || 'Parameter sweep rejected by server');
    return;
  }}
  const {{ job_id }} = await resp.json();
  const jr = await pollJob(job_id);
  if(jr && jr.status === 'completed'){{ lastSweep = jr.output.result; drawSmith(); const best = lastSweep.points.reduce((a, b) => a.swr < b.swr ? a : b); logMessage('ok', `Parameter sweep complete (${{lastSweep.points.length}} pts, min SWR ${{best.swr.toFixed(2)}} at ${{paramName}}=${{best.param_value.toFixed(4)}})`); }}
  else if(jr && jr.status === 'failed'){{ logMessage('error', `Parameter sweep failed: ${{jr.error || 'unknown error'}}`); }}
}}
async function runOptimize(configOverride){{
  let config = configOverride;
  if(!config){{
    const unlocked = getUnlockedParameters();
    if(!unlocked.length){{ logMessage('warn', 'Unlock at least one Parameter variable to optimize'); return; }}
    const bounds = unlocked.map(p => ({{ name: p.name, min: p.min, max: p.max, initial: p.value }}));
    config = {{ algorithm: 'nelder_mead', bounds, frequencies_mhz: [currentProject.frequency.start_mhz], max_iterations: 15, population_size: 8, seed: 42, precision: 'fast_f32' }};
  }}
  syncFreq(); logMessage('info', `Optimizing ${{config.bounds.map(b => b.name).join(', ')}} (${{config.algorithm}})...`);
  const {{ job_id }} = await (await fetch('/api/v1/jobs/optimize', {{ method:'POST', headers:{{'Content-Type':'application/json'}}, body: JSON.stringify({{ project: currentProject, config }}) }})).json();
  const jr = await pollJob(job_id);
  if(jr && jr.status === 'completed'){{ const res = jr.output.result; currentProject = normalizeProject(res.best_project); renderInspector(); draw(); const summary = Object.entries(res.best_params).map(([k, v]) => `${{k}}=${{Number(v).toFixed(4)}}`).join(', '); logMessage('ok', `Optimized ${{summary}} (SWR ${{res.best_swr.toFixed(2)}})`); }}
  else if(jr && jr.status === 'failed'){{ logMessage('error', `Optimize failed: ${{jr.error || 'unknown error'}}`); }}
}}
async function toggleNearField(){{
  if(!document.getElementById('toggle-nf').checked){{ draw(); return; }}
  syncFreq(); logMessage('info', 'Computing near-field slice...');
  lastNearField = await (await fetch('/api/v1/near-field', {{ method:'POST', headers:{{'Content-Type':'application/json'}}, body: JSON.stringify({{ project: currentProject, freq_mhz: currentProject.frequency.start_mhz }}) }})).json();
  logMessage('ok', `Near-field slice ready (${{lastNearField.length}} pts)`);
  draw();
}}
document.getElementById('precision-select').value = prefs.precision;
document.getElementById('z0-label').textContent = String(prefs.z0);
updateViewportHud();
renderSolverStatus({{ status: 'queued', progress: 0, message: 'Idle', stages: DEFAULT_SOLVE_STAGES, elapsed_secs: 0, eta_secs: null }});
pollSystemMetrics();
setInterval(pollSystemMetrics, 1500);
connectStatusWs();
loadTemplates(); renderRecentsMenu(); renderInspector(); applyPaneLayout(); updateSolveLockout();
logMessage('info', 'Red_Nec Studio ready (run Inspect to unlock Solve)');
</script>
</body>
</html>"#
    )
}
