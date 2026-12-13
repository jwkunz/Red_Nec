//! Embedded web application shell with dark logo theme, File/Edit/Run/View/Help ribbon,
//! 3D wire editor, templates, 3D radiation pattern overlay, 2D polar plot, Smith chart,
//! frequency sweeps, and optimizer dialogs.

use crate::theme::theme_css_vars;

/// Renders the embedded single-binary web UI HTML shell.
pub fn render_app_shell_html() -> String {
    let css_vars = theme_css_vars();
    let ver = rednec_core::VERSION;
    format!(
        r##"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8"/>
<meta name="viewport" content="width=device-width,initial-scale=1"/>
<title>Red_Nec v{ver} — Electromagnetic Studio</title>
<style>
{css_vars}
* {{ box-sizing: border-box; }}
html, body {{ margin: 0; padding: 0; height: 100%; background: var(--bg-primary); color: var(--text-primary); font-family: system-ui, -apple-system, Segoe UI, Roboto, sans-serif; overflow: hidden; }}
.app {{ display: grid; grid-template-rows: 34px 54px 1fr auto 28px; grid-template-columns: 310px 1fr 360px; height: 100vh; }}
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
header {{ grid-column: 1 / -1; background: var(--bg-surface); border-bottom: 1px solid var(--border-umber); display: flex; align-items: center; justify-content: space-between; padding: 0 12px; gap: 10px; overflow-x: auto; }}
.brand {{ display: flex; align-items: center; gap: 8px; font-weight: 700; letter-spacing: 0.4px; flex-shrink: 0; }}
.brand img {{ height: 28px; width: auto; border-radius: 4px; border: 1px solid var(--border-bronze); }}
.badge {{ background: var(--accent-crimson-pressed); color: var(--text-primary); font-size: 11px; padding: 2px 7px; border-radius: 999px; }}
.draw-ribbon {{ display: flex; align-items: center; gap: 4px; background: var(--bg-primary); border: 1px solid var(--border-umber); border-radius: 7px; padding: 3px 6px; flex-shrink: 0; }}
.ribbon-group {{ display: flex; align-items: center; gap: 3px; }}
.ribbon-sep {{ width: 1px; height: 26px; background: var(--border-umber); margin: 0 3px; }}
.prim-btn {{ display: inline-flex; flex-direction: column; align-items: center; justify-content: center; gap: 1px; min-width: 44px; height: 38px; padding: 2px 5px; background: var(--bg-elevated); border: 1px solid var(--border-umber); border-radius: 5px; color: var(--text-primary); font-size: 9px; font-weight: 600; position: relative; }}
.prim-btn svg {{ width: 16px; height: 16px; stroke: var(--text-primary); fill: none; stroke-width: 1.7; stroke-linecap: round; stroke-linejoin: round; }}
.prim-btn:hover, .prim-btn.active {{ border-color: var(--accent-crimson-hover); background: #2a1817; }}
.prim-btn .hk {{ position: absolute; top: 1px; right: 3px; font-size: 8px; color: var(--text-muted); font-family: ui-monospace, SFMono-Regular, monospace; }}
.toolbar {{ display: flex; gap: 6px; align-items: center; flex-shrink: 0; }}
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
.tree-node {{ margin-bottom: 3px; }}
.tree-folder-head {{ display: flex; align-items: center; justify-content: space-between; gap: 6px; padding: 4px 6px; background: #1a1312; border: 1px solid var(--border-umber); border-radius: 5px; cursor: pointer; font-size: 12px; font-weight: 600; color: var(--text-primary); user-select: none; }}
.tree-folder-head:hover {{ border-color: var(--border-bronze); }}
.tree-folder-sub {{ background: var(--bg-primary); font-weight: 500; font-size: 11px; color: var(--text-secondary); }}
.tree-children {{ padding-left: 12px; margin-top: 3px; border-left: 1px solid var(--border-umber); margin-left: 6px; }}
.tree-children.collapsed {{ display: none; }}
.tree-count {{ font-size: 10px; color: var(--text-muted); font-family: ui-monospace, SFMono-Regular, monospace; }}
.tree-empty {{ font-size: 11px; color: var(--text-muted); padding: 3px 6px; font-style: italic; }}
.port-badge {{ font-size: 9px; font-weight: 700; text-transform: uppercase; padding: 1px 4px; border-radius: 3px; margin-right: 4px; }}
.port-driving {{ background: #991b1b; color: #f2e2c4; }}
.port-absorbing {{ background: #78350f; color: #f0d0a0; }}
.port-short {{ background: #1e3a8a; color: #dbeafe; }}
.port-open {{ background: #3b271e; color: #d8bc90; }}
.port-complex_load {{ background: #581c87; color: #f3e8ff; }}
.port-term-bar {{ display: flex; flex-wrap: wrap; gap: 3px; margin: 4px 0 6px; padding: 4px; background: var(--bg-primary); border: 1px solid var(--border-umber); border-radius: 5px; align-items: center; }}
.port-term-bar button {{ padding: 2px 5px; font-size: 10px; font-weight: 600; }}
.port-term-sel {{ padding: 1px 4px; font-size: 10px; max-width: 82px; }}
.net-controls {{ display: flex; gap: 4px; margin-bottom: 6px; }}
.net-controls select {{ padding: 3px 6px; font-size: 11px; flex: 1; }}
.net-matrix-wrap {{ overflow-x: auto; background: var(--bg-primary); border: 1px solid var(--border-umber); border-radius: 6px; padding: 4px; }}
.net-matrix {{ width: 100%; border-collapse: collapse; font-family: ui-monospace, SFMono-Regular, monospace; font-size: 10px; }}
.net-matrix th {{ color: var(--text-muted); padding: 3px 4px; text-align: center; border-bottom: 1px solid var(--border-umber); font-weight: 600; }}
.net-matrix td {{ padding: 4px 5px; text-align: center; border: 1px solid rgba(59,39,30,0.45); cursor: pointer; transition: outline 0.12s ease; }}
.net-matrix td:hover {{ outline: 1px solid var(--text-primary); }}
.net-matrix td.selected-cell {{ outline: 2px solid #f2e2c4; }}
.net-cell-val {{ display: block; color: var(--text-primary); font-weight: 600; }}
.net-cell-sub {{ display: block; font-size: 9px; color: var(--text-secondary); }}
.net-meta {{ display: flex; justify-content: space-between; font-size: 10px; color: var(--text-muted); margin-top: 5px; font-family: ui-monospace, SFMono-Regular, monospace; }}
.wizard-overlay {{ display: none; position: absolute; top: 12px; right: 12px; width: 320px; max-width: calc(100% - 24px); background: rgba(20, 16, 16, 0.95); border: 1px solid var(--border-bronze); border-radius: 9px; padding: 12px 14px; box-shadow: 0 12px 32px rgba(0,0,0,0.8); z-index: 30; }}
.wizard-overlay.open {{ display: block; }}
.wizard-head {{ display: flex; justify-content: space-between; align-items: center; border-bottom: 1px solid var(--border-umber); padding-bottom: 6px; margin-bottom: 8px; }}
.wizard-title {{ font-size: 13px; font-weight: 700; color: var(--text-primary); }}
.wizard-step-tag {{ font-size: 10px; color: var(--text-muted); font-family: ui-monospace, SFMono-Regular, monospace; }}
.wizard-hint {{ font-size: 11px; color: var(--text-secondary); margin-bottom: 8px; }}
.wizard-body label {{ display: block; font-size: 11px; color: var(--text-secondary); margin: 6px 0 3px; }}
.wizard-foot {{ display: flex; justify-content: space-between; align-items: center; margin-top: 10px; padding-top: 8px; border-top: 1px solid var(--border-umber); gap: 6px; }}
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
        <button class="menu-action" id="menu-sparams" onclick="closeMenus(); runSParams()" disabled><span>Extract S-Parameters (.sNp)</span></button>
        <button class="menu-action" id="menu-monitors" onclick="closeMenus(); runMonitors()" disabled><span>Evaluate Field Monitors</span></button>
        <button class="menu-action" onclick="openOptimizeModal()"><span>Optimize...</span></button>
      </div>
    </div>
    <div class="menu-item" data-menu="view">
      <button class="menu-trigger" onclick="toggleMenu('view')">View</button>
      <div class="menu-dropdown">
        <button class="menu-action" onclick="togglePane('freq')"><span>Project &amp; Frequency</span><span id="chk-pane-freq">&#10003;</span></button>
        <button class="menu-action" onclick="togglePane('overlay')"><span>Overlay Settings</span><span id="chk-pane-overlay">&#10003;</span></button>
        <button class="menu-action" onclick="togglePane('variables')"><span>Variables</span><span id="chk-pane-variables">&#10003;</span></button>
        <button class="menu-action" onclick="togglePane('elements')"><span>Element Table</span><span id="chk-pane-elements">&#10003;</span></button>
        <div class="menu-sep"></div>
        <button class="menu-action" onclick="togglePane('viewport')"><span>Viewport</span><span id="chk-pane-viewport">&#10003;</span></button>
        <div class="menu-sep"></div>
        <button class="menu-action" onclick="togglePane('feedpoint')"><span>Feedpoint Analysis</span><span id="chk-pane-feedpoint">&#10003;</span></button>
        <button class="menu-action" onclick="togglePane('networkParams')"><span>Network Parameters</span><span id="chk-pane-networkParams">&#10003;</span></button>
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
    <div class="draw-ribbon" id="draw-toolbar" aria-label="NEC Primitive Draw Toolbar">
      <div class="ribbon-group">
        <button class="prim-btn" data-prim="wire" onclick="openPrimitiveWizard('wire')" title="Draw Wire (GW) [W]"><span class="hk">W</span><svg viewBox="0 0 24 24"><line x1="4" y1="20" x2="20" y2="4"/><circle cx="4" cy="20" r="2"/><circle cx="20" cy="4" r="2"/></svg><span>Wire</span></button>
        <button class="prim-btn" data-prim="arc" onclick="openPrimitiveWizard('arc')" title="Draw Wire Arc (GA) [A]"><span class="hk">A</span><svg viewBox="0 0 24 24"><path d="M4 18 A 10 10 0 0 1 20 18"/><circle cx="4" cy="18" r="1.8"/><circle cx="20" cy="18" r="1.8"/></svg><span>Arc</span></button>
        <button class="prim-btn" data-prim="helix" onclick="openPrimitiveWizard('helix')" title="Draw Helix (GH) [H]"><span class="hk">H</span><svg viewBox="0 0 24 24"><path d="M6 19 C 18 19, 18 14, 6 14 C 18 14, 18 9, 6 9 C 18 9, 18 4, 6 4"/></svg><span>Helix</span></button>
        <button class="prim-btn" data-prim="patch" onclick="openPrimitiveWizard('patch')" title="Add Surface Patch (SP) [P]"><span class="hk">P</span><svg viewBox="0 0 24 24"><polygon points="5,16 12,5 19,16"/></svg><span>Patch</span></button>
        <button class="prim-btn" data-prim="transform" onclick="openPrimitiveWizard('transform')" title="Transform / Array (GM) [T]"><span class="hk">T</span><svg viewBox="0 0 24 24"><rect x="4" y="11" width="7" height="7"/><rect x="13" y="5" width="7" height="7" stroke-dasharray="2 2"/><path d="M9 11 L13 8"/></svg><span>Move</span></button>
        <button class="prim-btn" data-prim="reflect" onclick="openPrimitiveWizard('reflect')" title="Reflect Symmetry (GX) [R]"><span class="hk">R</span><svg viewBox="0 0 24 24"><line x1="12" y1="3" x2="12" y2="21" stroke-dasharray="2 2"/><polygon points="4,17 9,7 9,17"/><polygon points="20,17 15,7 15,17"/></svg><span>Mirror</span></button>
        <button class="prim-btn" data-prim="load" onclick="openPrimitiveWizard('load')" title="Add Impedance Load (LD) [L]"><span class="hk">L</span><svg viewBox="0 0 24 24"><polyline points="2,12 6,12 8,7 11,17 14,7 17,17 19,12 22,12"/></svg><span>Load</span></button>
        <button class="prim-btn" data-prim="conductor" onclick="openPrimitiveWizard('conductor')" title="Assign Conductor Metal / Roughness [C]"><span class="hk">C</span><svg viewBox="0 0 24 24"><rect x="4" y="6" width="16" height="12" rx="2"/><line x1="8" y1="10" x2="16" y2="10"/><line x1="8" y1="14" x2="14" y2="14"/></svg><span>Metal</span></button>
      </div>
      <div class="ribbon-sep"></div>
      <div class="ribbon-group">
        <button class="prim-btn" data-prim="sheath" onclick="openPrimitiveWizard('sheath')" title="Add Dielectric Sheath (IS) [I]"><span class="hk">I</span><svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="8"/><circle cx="12" cy="12" r="3.5"/></svg><span>Sheath</span></button>
        <button class="prim-btn" data-prim="slab" onclick="openPrimitiveWizard('slab')" title="Add 3D Dielectric Slab [B]"><span class="hk">B</span><svg viewBox="0 0 24 24"><polygon points="4,8 12,4 20,8 12,12"/><polyline points="4,8 4,16 12,20 20,16 20,8"/><line x1="12" y1="12" x2="12" y2="20"/></svg><span>Slab</span></button>
        <button class="prim-btn" data-prim="material" onclick="openPrimitiveWizard('material')" title="Define Custom Material [M]"><span class="hk">M</span><svg viewBox="0 0 24 24"><polygon points="12,3 21,8 12,13 3,8"/><polyline points="3,13 12,18 21,13"/></svg><span>Matl</span></button>
      </div>
      <div class="ribbon-sep"></div>
      <div class="ribbon-group">
        <button class="prim-btn" data-prim="port" onclick="openPrimitiveWizard('port')" title="Add Network Port [O]"><span class="hk">O</span><svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="6" stroke="#ef4444"/><line x1="2" y1="12" x2="6" y2="12"/><line x1="18" y1="12" x2="22" y2="12"/></svg><span>Port</span></button>
        <button class="prim-btn" data-prim="excitation" onclick="openPrimitiveWizard('excitation')" title="Add Excitation Source (EX) [E]"><span class="hk">E</span><svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="7" stroke="#ef4444"/><path d="M9 12 Q10.5 8 12 12 T15 12"/></svg><span>Source</span></button>
        <button class="prim-btn" data-prim="monitor" onclick="openPrimitiveWizard('monitor')" title="Add Field Monitor [N]"><span class="hk">N</span><svg viewBox="0 0 24 24"><rect x="4" y="4" width="16" height="16" stroke-dasharray="3 2"/><circle cx="12" cy="12" r="2.5"/></svg><span>Monitor</span></button>
      </div>
    </div>
    <div class="toolbar">
      <button onclick="undoEdit()">Undo</button>
      <button onclick="redoEdit()">Redo</button>
      <button onclick="resetCamera()">Reset View</button>
      <button id="btn-sweep" onclick="openSweepModal()" disabled>Sweep</button>
      <button id="btn-sparams" onclick="runSParams()" disabled>S-Params</button>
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
    <section class="panel-card" id="pane-elements">
      <div class="panel-title"><span>Element Table</span><span style="font-size:10px;text-transform:none;font-weight:400;">Tree View</span></div>
      <div id="element-tree"></div>
    </section>
  </aside>
  <main id="pane-viewport">
    <canvas id="viewport"></canvas>
    <div class="wizard-overlay" id="primitive-wizard">
      <div class="wizard-head">
        <span class="wizard-title" id="wiz-title">Primitive Wizard</span>
        <span class="wizard-step-tag" id="wiz-step-tag">Step 1 / 1</span>
      </div>
      <div class="wizard-hint" id="wiz-hint"></div>
      <div class="wizard-body" id="wiz-body"></div>
      <div class="wizard-foot">
        <button onclick="closePrimitiveWizard()">Cancel</button>
        <div style="display:flex;gap:6px">
          <button id="wiz-back-btn" onclick="wizardBack()">Back</button>
          <button class="primary" id="wiz-next-btn" onclick="wizardNext()">Next</button>
        </div>
      </div>
    </div>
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
    <section class="panel-card" id="pane-network-params">
      <div class="panel-title"><span>Network Parameters</span><span style="display:flex;gap:4px"><button id="btn-extract-sparams" onclick="runSParams()" disabled>Extract</button><button id="btn-export-snp" onclick="exportTouchstoneSnp()" disabled>.sNp</button></span></div>
      <div class="net-controls">
        <select id="net-matrix-type" onchange="renderNetworkParams()" title="Matrix Type"><option value="s">S-Matrix</option><option value="z">Z-Matrix (&Omega;)</option><option value="y">Y-Matrix (S)</option></select>
        <select id="net-display-fmt" onchange="renderNetworkParams()" title="Number Format"><option value="db_deg">dB / &ang;&deg;</option><option value="mag_deg">Mag / &ang;&deg;</option><option value="re_im">Re + jIm</option></select>
        <select id="net-freq-idx" onchange="renderNetworkParams()" title="Frequency Point"><option value="0">-- MHz</option></select>
      </div>
      <div class="net-matrix-wrap" id="net-matrix-container"><div class="tree-empty">Run S-Params to compute N&times;N matrix</div></div>
      <div class="net-meta"><span id="net-selected-lbl">Trace: S11</span><span id="net-health-lbl">Passivity: --</span></div>
      <div class="plot-box"><canvas id="sparam-canvas" class="plot-canvas" style="height:130px"></canvas></div>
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
let activeWizard = null;
let treeCollapsed = {{}};
let monitorResults = [];
let monitorVisible = {{}};
let lastSParams = null;
let lastTouchstone = null;
let selectedNetCell = [0, 0];
let selectedPortIndices = new Set();
let paneVisibility = {{
  freq: true, overlay: true, variables: true, elements: true,
  viewport: true,
  feedpoint: true, networkParams: true, patternAnalysis: true, plots: true, messages: true,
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
  if(p){{
    if(!Array.isArray(p.geometry)) p.geometry = [];
    if(!Array.isArray(p.patches)) p.patches = [];
    if(!Array.isArray(p.meshes)) p.meshes = [];
    if(!Array.isArray(p.excitations)) p.excitations = [];
    if(!Array.isArray(p.loads)) p.loads = [];
    if(!Array.isArray(p.sheaths)) p.sheaths = [];
    if(!Array.isArray(p.dielectric_slabs)) p.dielectric_slabs = [];
    if(!Array.isArray(p.custom_materials)) p.custom_materials = [];
    if(!Array.isArray(p.conductor_materials)) p.conductor_materials = [];
    if(!Array.isArray(p.conductor_assignments)) p.conductor_assignments = [];
    if(!Array.isArray(p.ports)) p.ports = [];
    if(!Array.isArray(p.field_monitors)) p.field_monitors = [];
    if(!Array.isArray(p.transmission_lines)) p.transmission_lines = [];
    if(!Array.isArray(p.networks)) p.networks = [];
    p.ports.forEach(pt => {{
      if(pt.voltage && !Array.isArray(pt.voltage)){{ const v = cx(pt.voltage); pt.voltage = [v.re, v.im]; }}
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
  excitations: [],
  ports: [{{ name: 'Port 1', tag: 1, segment: 11, mode: 'driving', z0_ohm: 50.0, voltage: [1.0, 0.0] }}],
  field_monitors: [],
  loads: [], sheaths: [], dielectric_slabs: [], custom_materials: [], conductor_materials: [], conductor_assignments: [], patches: [], meshes: [], transmission_lines: [], networks: [], ground: {{ type: 'free_space' }}, extended_kernel: false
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
  ['elements', 'pane-elements'], ['viewport', 'pane-viewport'],
  ['feedpoint', 'pane-feedpoint'], ['networkParams', 'pane-network-params'],
  ['patternAnalysis', 'pane-pattern-analysis'],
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
  const leftVis = paneVisibility.freq || paneVisibility.overlay || paneVisibility.variables || paneVisibility.elements;
  const midVis = paneVisibility.viewport;
  const rightVis = paneVisibility.feedpoint || paneVisibility.networkParams || paneVisibility.patternAnalysis || paneVisibility.plots || paneVisibility.messages;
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
  monitorResults = [];
  monitorVisible = {{}};
  lastSParams = null;
  lastTouchstone = null;
  selectedNetCell = [0, 0];
  selectedPortIndices = new Set();
  inspectPassed = false;
  updateSolveLockout();
  renderNetworkParams();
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
  ['btn-solve', 'btn-sweep', 'btn-sparams', 'btn-extract-sparams', 'menu-solve', 'menu-sweep', 'menu-sparams', 'menu-monitors'].forEach(id => {{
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
  for(const sl of (currentProject.dielectric_slabs || [])){{ 
    const c = sl.center || [0,0,0], sz = sl.size || [0.2,0.2,0.05];
    const hx = Math.abs(sz[0])*0.5, hy = Math.abs(sz[1])*0.5, hz = Math.abs(sz[2])*0.5;
    const corners = [
      [c[0]-hx,c[1]-hy,c[2]-hz],[c[0]+hx,c[1]-hy,c[2]-hz],[c[0]+hx,c[1]+hy,c[2]-hz],[c[0]-hx,c[1]+hy,c[2]-hz],
      [c[0]-hx,c[1]-hy,c[2]+hz],[c[0]+hx,c[1]-hy,c[2]+hz],[c[0]+hx,c[1]+hy,c[2]+hz],[c[0]-hx,c[1]+hy,c[2]+hz]
    ];
    const edges = [[0,1],[1,2],[2,3],[3,0],[4,5],[5,6],[6,7],[7,4],[0,4],[1,5],[2,6],[3,7]];
    edges.forEach(([a,b]) => line3d(corners[a], corners[b], 'rgba(56,189,248,0.45)', 1.2));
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
  for(const pt of (currentProject.ports || [])){{ 
    const tag = Number(pt.tag) || 0, segNum = Number(pt.segment) || 0;
    const match = tag === 0 ? segs[segNum - 1] : segs.find(s => s.tag === tag && s.segInTag === segNum);
    if(match){{
      const fp = project3d(match.c);
      const col = pt.mode === 'driving' ? '#e01e1e' : (pt.mode === 'absorbing' ? '#d97706' : (pt.mode === 'short' ? '#3b82f6' : '#a8a29e'));
      ctx.fillStyle = col; ctx.beginPath(); ctx.arc(fp[0], fp[1], 5.5, 0, Math.PI*2); ctx.fill();
      ctx.strokeStyle = '#f2e2c4'; ctx.lineWidth = 1.2; ctx.stroke();
    }}
  }}
  for(const m of (currentProject.field_monitors || [])){{ 
    if(m.type === 'near_field_point' && Array.isArray(m.position)){{ 
      const mp = project3d(m.position);
      ctx.strokeStyle = '#38bdf8'; ctx.lineWidth = 1.5; ctx.strokeRect(mp[0]-4, mp[1]-4, 8, 8);
    }} else if(m.type === 'near_field_box' && Array.isArray(m.center) && Array.isArray(m.size)){{ 
      const c = m.center, sz = m.size;
      const hx = Math.abs(sz[0])*0.5, hy = Math.abs(sz[1])*0.5, hz = Math.abs(sz[2])*0.5;
      const corners = [
        [c[0]-hx,c[1]-hy,c[2]-hz],[c[0]+hx,c[1]-hy,c[2]-hz],[c[0]+hx,c[1]+hy,c[2]-hz],[c[0]-hx,c[1]+hy,c[2]-hz],
        [c[0]-hx,c[1]-hy,c[2]+hz],[c[0]+hx,c[1]-hy,c[2]+hz],[c[0]+hx,c[1]+hy,c[2]+hz],[c[0]-hx,c[1]+hy,c[2]+hz]
      ];
      [[0,1],[1,2],[2,3],[3,0],[4,5],[5,6],[6,7],[7,4],[0,4],[1,5],[2,6],[3,7]].forEach(([a,b]) => line3d(corners[a], corners[b], 'rgba(56,189,248,0.65)', 1.2));
    }}
  }}
  monitorResults.forEach((entry, idx) => {{
    if(monitorVisible[idx] === false) return;
    const out = entry.output;
    if(out.kind === 'near_field_slice' || out.kind === 'near_field_box'){{
      const maxE = Math.max(1e-6, out.max_e_v_per_m || 1);
      const lim = out.exposure_limit_w_per_m2 || 10.0;
      for(const p of (out.points || [])){{ 
        const norm = Math.min(1, p.e_mag_v_per_m / maxE);
        const s = project3d(p.position);
        ctx.fillStyle = p.power_density_w_per_m2 >= lim ? 'rgba(242,226,196,0.92)' : `rgba(56,189,248,${{(0.15 + 0.65 * norm).toFixed(2)}})`;
        ctx.fillRect(s[0]-2.5, s[1]-2.5, 5, 5);
      }}
    }}
  }});
  drawWizardGhost(env, segs);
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
  renderElementTree();
}}
function toggleTreeFolder(id){{
  treeCollapsed[id] = !treeCollapsed[id];
  renderElementTree();
}}
function makeTreeFolder(id, label, count, isSub, addPrim){{
  const collapsed = !!treeCollapsed[id];
  const wrap = document.createElement('div'); wrap.className = 'tree-node';
  const head = document.createElement('div');
  head.className = 'tree-folder-head' + (isSub ? ' tree-folder-sub' : '');
  const arrow = collapsed ? '&#9656;' : '&#9662;';
  const addBtn = addPrim ? `<button style="padding:1px 5px;font-size:10px" onclick="event.stopPropagation();openPrimitiveWizard('${{addPrim}}')">+</button>` : '';
  head.innerHTML = `<span>${{arrow}} ${{label}}</span><span style="display:flex;align-items:center;gap:5px"><span class="tree-count">${{count}}</span>${{addBtn}}</span>`;
  head.onclick = () => toggleTreeFolder(id);
  const body = document.createElement('div');
  body.className = 'tree-children' + (collapsed ? ' collapsed' : '');
  wrap.appendChild(head); wrap.appendChild(body);
  return {{ wrap, body }};
}}
function makeTreeItem(title, sub, onEdit, onRemove, badgeHtml = ''){{
  const div = document.createElement('div'); div.className = 'wire-item';
  const main = document.createElement('div'); main.className = 'wire-item-main';
  main.innerHTML = `${{badgeHtml}}<strong>${{title}}</strong><span class="wire-item-sub">${{sub}}</span>`;
  if(onEdit) main.onclick = onEdit;
  div.appendChild(main);
  if(onEdit){{ const eb = document.createElement('button'); eb.textContent = 'Edit'; eb.style.cssText = 'padding:2px 6px;font-size:10px'; eb.onclick = onEdit; div.appendChild(eb); }}
  if(onRemove){{ const rb = document.createElement('button'); rb.textContent = 'x'; rb.style.cssText = 'padding:2px 6px;font-size:10px'; rb.onclick = onRemove; div.appendChild(rb); }}
  return div;
}}
function renderElementTree(){{
  const root = document.getElementById('element-tree'); if(!root) return;
  root.innerHTML = '';
  const sheaths = currentProject.sheaths || [];
  const slabs = currentProject.dielectric_slabs || [];
  const geom = currentProject.geometry || [];
  const patches = currentProject.patches || [];
  const loads = currentProject.loads || [];
  const tls = currentProject.transmission_lines || [];
  const condAsns = currentProject.conductor_assignments || [];
  const condMats = currentProject.conductor_materials || [];
  const customMats = currentProject.custom_materials || [];
  const ports = currentProject.ports || [];
  const exs = currentProject.excitations || [];
  const monitors = currentProject.field_monitors || [];

  const condCount = geom.length + patches.length + loads.length + tls.length + condAsns.length;
  const dielCount = sheaths.length + slabs.length + (currentProject.ground && currentProject.ground.type !== 'free_space' ? 1 : 0);
  const matTotal = dielCount + condCount + customMats.length + condMats.length;
  const bcTotal = ports.length + exs.length + monitors.length;

  // 1. Materials
  const matFolder = makeTreeFolder('materials', 'Materials', matTotal, false, null);

  // 1a. Materials \ Dielectrics
  const dielFolder = makeTreeFolder('mat_dielectrics', 'Dielectrics', dielCount, true, 'sheath');
  if(currentProject.ground && currentProject.ground.type !== 'free_space'){{ 
    const g = currentProject.ground;
    dielFolder.body.appendChild(makeTreeItem(`Ground (${{g.type}})`, g.eps_r ? `εr=${{g.eps_r}}, σ=${{g.sigma_s_per_m}} S/m` : 'Boundary plane', null, null));
  }}
  sheaths.forEach((sh, i) => {{
    const matTxt = sh.material_name ? `${{sh.material_name}} · ` : `εr=${{sh.eps_r}}, tanδ=${{sh.tan_delta ?? 0}} · `;
    dielFolder.body.appendChild(makeTreeItem(
      `Sheath #${{i+1}} (Tag ${{sh.tag}})`,
      `${{matTxt}}segs ${{sh.seg_start}}..${{sh.seg_end}}, r_out=${{sh.outer_radius_m}}m`,
      () => openPrimitiveWizard('sheath', i),
      () => {{ pushUndo(); currentProject.sheaths.splice(i, 1); renderElementTree(); draw(); logMessage('info', `Removed sheath #${{i+1}}`); }}
    ));
  }});
  slabs.forEach((sl, i) => {{
    const matTxt = sl.material_name || `εr=${{sl.eps_r}}, μr=${{sl.mu_r ?? 1}}`;
    dielFolder.body.appendChild(makeTreeItem(
      sl.name || `Slab #${{i+1}}`,
      `${{matTxt}} · size (${{sl.size.join('×')}})m`,
      () => openPrimitiveWizard('slab', i),
      () => {{ pushUndo(); currentProject.dielectric_slabs.splice(i, 1); renderElementTree(); draw(); logMessage('info', `Removed slab '${{sl.name}}'`); }}
    ));
  }});
  if(!dielFolder.body.children.length) dielFolder.body.innerHTML = '<div class="tree-empty">Free space (no dielectrics)</div>';
  matFolder.body.appendChild(dielFolder.wrap);

  // 1b. Materials \ Conductors
  const condFolder = makeTreeFolder('mat_conductors', 'Conductors', condCount, true, 'wire');
  geom.forEach((g, idx) => {{
    condFolder.body.appendChild(makeTreeItem(
      `#${{idx+1}} ${{g.type}} (tag ${{g.tag ?? '-'}})`,
      formatElementSummary(g),
      () => openElementEditor(idx),
      () => removeGeom(idx)
    ));
  }});
  patches.forEach((p, idx) => {{
    condFolder.body.appendChild(makeTreeItem(
      `Patch #${{idx+1}}`,
      `area=${{p.area_m2}} m² at (${{p.center.x}}, ${{p.center.y}}, ${{p.center.z}})`,
      () => openPrimitiveWizard('patch', idx),
      () => {{ pushUndo(); currentProject.patches.splice(idx, 1); renderElementTree(); draw(); logMessage('info', `Removed patch #${{idx+1}}`); }}
    ));
  }});
  loads.forEach((ld, idx) => {{
    condFolder.body.appendChild(makeTreeItem(
      `Load #${{idx+1}} (${{ld.type}})`,
      `tag ${{ld.tag}}, segs ${{ld.seg_start}}..${{ld.seg_end}}`,
      () => openPrimitiveWizard('load', idx),
      () => {{ pushUndo(); currentProject.loads.splice(idx, 1); renderElementTree(); draw(); logMessage('info', `Removed load #${{idx+1}}`); }}
    ));
  }});
  tls.forEach((tl, idx) => {{
    condFolder.body.appendChild(makeTreeItem(
      `TL #${{idx+1}} (Z0=${{tl.z0_ohm}} Ω)`,
      `(${{tl.tag1}}:${{tl.seg1}}) ↔ (${{tl.tag2}}:${{tl.seg2}})`,
      null,
      () => {{ pushUndo(); currentProject.transmission_lines.splice(idx, 1); renderElementTree(); draw(); }}
    ));
  }});
  condAsns.forEach((ca, idx) => {{
    const segTxt = ca.seg_start > 0 ? `segs ${{ca.seg_start}}..${{ca.seg_end || ca.seg_start}}` : 'all segs';
    condFolder.body.appendChild(makeTreeItem(
      `Metal: ${{ca.material_name}} (Tag ${{ca.tag}})`,
      segTxt,
      () => openPrimitiveWizard('conductor', idx),
      () => {{ pushUndo(); currentProject.conductor_assignments.splice(idx, 1); renderElementTree(); logMessage('info', `Removed conductor '${{ca.material_name}}'`); }}
    ));
  }});
  if(!condFolder.body.children.length) condFolder.body.innerHTML = '<div class="tree-empty">No conductors</div>';
  matFolder.body.appendChild(condFolder.wrap);

  // 1c. Materials \ Custom
  const custFolder = makeTreeFolder('mat_custom', 'Custom', customMats.length + condMats.length, true, 'material');
  customMats.forEach((m, i) => {{
    custFolder.body.appendChild(makeTreeItem(
      m.name,
      `εr=${{m.eps_r}}, μr=${{m.mu_r}}, σ=${{m.sigma_s_per_m}} S/m`,
      () => openPrimitiveWizard('material', i),
      () => {{ pushUndo(); currentProject.custom_materials.splice(i, 1); renderElementTree(); logMessage('info', `Removed material '${{m.name}}'`); }}
    ));
  }});
  condMats.forEach((cm, i) => {{
    custFolder.body.appendChild(makeTreeItem(
      `Metal: ${{cm.name}}`,
      `σ=${{cm.sigma_s_per_m}} S/m, roughness=${{(cm.roughness && cm.roughness.type) || 'smooth'}}`,
      null,
      () => {{ pushUndo(); currentProject.conductor_materials.splice(i, 1); renderElementTree(); logMessage('info', `Removed custom metal '${{cm.name}}'`); }}
    ));
  }});
  if(!custFolder.body.children.length) custFolder.body.innerHTML = '<div class="tree-empty">No custom materials</div>';
  matFolder.body.appendChild(custFolder.wrap);

  root.appendChild(matFolder.wrap);

  // 2. Boundary Conditions
  const bcFolder = makeTreeFolder('boundary_conditions', 'Boundary Conditions', bcTotal, false, null);

  // 2a. Boundary Conditions \ Ports
  const portsFolder = makeTreeFolder('bc_ports', 'Ports', ports.length + exs.length, true, 'port');
  if(ports.length){{
    const termBar = document.createElement('div'); termBar.className = 'port-term-bar';
    termBar.innerHTML = `<span style="font-size:10px;color:var(--text-muted);margin-right:2px">Terminate:</span><button onclick="terminateSelectedPorts('driving')" title="Set selected ports to Driving">Drive</button><button onclick="terminateSelectedPorts('absorbing')" title="Terminate selected ports with matched Z0">Match Z0</button><button onclick="terminateSelectedPorts('short')" title="Short-circuit selected ports">Short</button><button onclick="terminateSelectedPorts('open')" title="Open-circuit selected ports">Open</button><button onclick="terminateSelectedPorts('complex_load')" title="Terminate selected ports with Complex Load">Load</button>`;
    portsFolder.body.appendChild(termBar);
  }}
  ports.forEach((pt, i) => {{
    const mode = pt.mode || 'driving';
    const pkind = pt.kind || 'lumped_delta_gap';
    const v = cx(pt.voltage ?? [1, 0]);
    const badge = `<span class="port-badge port-${{mode}}">${{mode.replace('_',' ')}}</span>`;
    const diffTxt = pkind === 'differential_pair' ? ` / -(${{pt.neg_tag ?? '?'}}:${{pt.neg_segment ?? '?'}})` : '';
    const ampPh = (Number(pt.amplitude ?? 1) !== 1 || Number(pt.phase_deg ?? 0) !== 0) ? ` · ${{Number(pt.amplitude ?? 1).toFixed(2)}}∠${{Number(pt.phase_deg ?? 0).toFixed(0)}}°` : '';
    const sub = mode === 'driving'
      ? `Tag ${{pt.tag}}:${{pt.segment}}${{diffTxt}} · ${{pkind.replace(/_/g,' ')}} · Z0=${{pt.z0_ohm}}Ω · V=${{v.re.toFixed(1)}}${{v.im>=0?'+':'-'}}j${{Math.abs(v.im).toFixed(1)}}V${{ampPh}}`
      : (mode === 'complex_load' ? `Tag ${{pt.tag}}:${{pt.segment}}${{diffTxt}} · Z_L=${{cx(pt.load_impedance ?? [0,0]).re}}+j${{cx(pt.load_impedance ?? [0,0]).im}}Ω` : `Tag ${{pt.tag}}:${{pt.segment}}${{diffTxt}} · Z0=${{pt.z0_ohm}}Ω`);
    const item = makeTreeItem(
      pt.name || `Port ${{i+1}}`,
      sub,
      () => openPrimitiveWizard('port', i),
      () => {{ pushUndo(); currentProject.ports.splice(i, 1); selectedPortIndices.delete(i); renderElementTree(); draw(); logMessage('info', `Removed port '${{pt.name}}'`); }},
      badge
    );
    const chk = document.createElement('input');
    chk.type = 'checkbox';
    chk.checked = selectedPortIndices.has(i);
    chk.title = 'Select port for termination';
    chk.style.width = 'auto';
    chk.onchange = () => {{ if(chk.checked) selectedPortIndices.add(i); else selectedPortIndices.delete(i); }};
    item.insertBefore(chk, item.firstChild);
    const sel = document.createElement('select');
    sel.className = 'port-term-sel';
    sel.title = 'Port Termination Mode';
    [['driving','Driving'],['absorbing','Match Z0'],['short','Short'],['open','Open'],['complex_load','Load']].forEach(([mv, ml]) => {{
      const o = document.createElement('option'); o.value = mv; o.textContent = ml; if(mv === mode) o.selected = true; sel.appendChild(o);
    }});
    sel.onchange = () => setPortMode(i, sel.value);
    item.insertBefore(sel, item.children[item.children.length - 2]);
    portsFolder.body.appendChild(item);
  }});
  exs.forEach((ex, idx) => {{
    let title = ex.type, detail = '';
    if(ex.type === 'voltage_source' || ex.type === 'current_slope_source'){{
      const v = cx(ex.voltage ?? [1, 0]);
      title = ex.type === 'voltage_source' ? `V-Source (Tag ${{ex.tag}}, Seg ${{ex.segment}})` : `I-Slope (Tag ${{ex.tag}}, Seg ${{ex.segment}})`;
      detail = `V = ${{v.re.toFixed(2)}} ${{v.im >= 0 ? '+' : '-'}} j${{Math.abs(v.im).toFixed(2)}} V`;
    }} else if(ex.type === 'plane_wave'){{ title = 'Plane Wave'; detail = `θ=${{ex.theta_deg}}° φ=${{ex.phi_deg}}°`; }}
    else {{ title = 'Elementary Current'; detail = `M=${{ex.moment}} A·m`; }}
    portsFolder.body.appendChild(makeTreeItem(
      title,
      detail,
      () => openExcitationEditor(idx),
      () => removeExcitation(idx),
      '<span class="port-badge port-driving">EX</span>'
    ));
  }});
  if(!portsFolder.body.children.length) portsFolder.body.innerHTML = '<div class="tree-empty">No ports or excitations</div>';
  bcFolder.body.appendChild(portsFolder.wrap);

  // 2b. Boundary Conditions \ Field Monitors
  const monFolder = makeTreeFolder('bc_monitors', 'Field Monitors', monitors.length, true, 'monitor');
  monitors.forEach((m, i) => {{
    let sub = '';
    if(m.type === 'near_field_slice') sub = `${{(m.plane||'xz').toUpperCase()}} slice @ ${{m.offset_m}}m (span ${{m.span_m}}m, lim ${{m.exposure_limit_w_per_m2 ?? 10}} W/m²)`;
    else if(m.type === 'near_field_box') sub = `3D Box (${{(m.size||[]).join('×')}})m · res (${{(m.resolution||[]).join('×')}})`;
    else if(m.type === 'near_field_point') sub = `Point (${{(m.position||[]).join(', ')}})`;
    else if(m.type === 'far_field_cut') sub = `Far-Field ${{m.cut_plane}} @ ${{m.fixed_angle_deg}}° (step ${{m.step_deg}}°)`;
    else if(m.type === 'far_field_sphere') sub = `3D Sphere (Δθ=${{m.theta_step_deg}}°, Δφ=${{m.phi_step_deg}}°)`;
    else if(m.type === 'rcs_monitor') sub = `RCS ${{m.cut_plane}} (inc θ=${{m.incident_theta_deg}}°, φ=${{m.incident_phi_deg}}°)`;
    else if(m.type === 'current_monitor') sub = `Wire Current (Tag ${{m.tag}}, segs ${{m.seg_start || 'all'}}..${{m.seg_end || 'end'}})`;
    const resEntry = monitorResults[i];
    const item = makeTreeItem(
      m.name || `Monitor ${{i+1}}`,
      sub,
      () => openPrimitiveWizard('monitor', i),
      () => {{ pushUndo(); currentProject.field_monitors.splice(i, 1); monitorResults.splice(i, 1); renderElementTree(); draw(); logMessage('info', `Removed monitor '${{m.name}}'`); }}
    );
    if(resEntry){{
      const visBtn = document.createElement('button');
      visBtn.textContent = monitorVisible[i] === false ? 'Show' : 'Hide';
      visBtn.style.cssText = 'padding:2px 5px;font-size:9px';
      visBtn.onclick = () => {{ monitorVisible[i] = monitorVisible[i] === false; renderElementTree(); draw(); }};
      const csvBtn = document.createElement('button');
      csvBtn.textContent = 'CSV';
      csvBtn.style.cssText = 'padding:2px 5px;font-size:9px';
      csvBtn.onclick = () => downloadBlob(`${{(m.name||'monitor').replace(/[^a-zA-Z0-9_-]/g,'_')}}.csv`, resEntry.csv, 'text/csv');
      const jsonBtn = document.createElement('button');
      jsonBtn.textContent = 'JSON';
      jsonBtn.style.cssText = 'padding:2px 5px;font-size:9px';
      jsonBtn.onclick = () => downloadBlob(`${{(m.name||'monitor').replace(/[^a-zA-Z0-9_-]/g,'_')}}.json`, JSON.stringify(resEntry.output, null, 2), 'application/json');
      item.appendChild(visBtn); item.appendChild(csvBtn); item.appendChild(jsonBtn);
    }}
    monFolder.body.appendChild(item);
  }});
  if(monitors.length){{
    const runBtn = document.createElement('button');
    runBtn.textContent = 'Evaluate All Monitors';
    runBtn.style.cssText = 'width:100%;margin-top:4px;padding:4px 8px;font-size:11px';
    runBtn.onclick = () => runMonitors();
    monFolder.body.appendChild(runBtn);
  }}
  if(!monFolder.body.children.length) monFolder.body.innerHTML = '<div class="tree-empty">No field monitors</div>';
  bcFolder.body.appendChild(monFolder.wrap);

  root.appendChild(bcFolder.wrap);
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
  closeModals(); renderElementTree(); draw();
}}
function removeExcitation(idx){{
  pushUndo();
  currentProject.excitations.splice(idx, 1);
  renderElementTree(); draw();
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
function nextAvailableTag(){{
  let maxTag = 0;
  (currentProject.geometry || []).forEach(g => {{ if(Number(g.tag) > maxTag) maxTag = Number(g.tag); }});
  return maxTag + 1;
}}
function getWizardSteps(kind){{
  const defs = {{
    wire: [
      {{ title: 'Wire (GW) — Endpoints', hint: 'Define start and end coordinates. Variables and JS expressions (e.g. -half_len, 0.25*lambda) are supported.', fields: [
        {{ id: 'tag', label: 'Element Tag', type: 'number', row: 'meta' }},
        {{ id: 'x1', label: 'Start X', row: 'p1' }}, {{ id: 'y1', label: 'Start Y', row: 'p1' }}, {{ id: 'z1', label: 'Start Z', row: 'p1' }},
        {{ id: 'x2', label: 'End X', row: 'p2' }}, {{ id: 'y2', label: 'End Y', row: 'p2' }}, {{ id: 'z2', label: 'End Z', row: 'p2' }}
      ]}},
      {{ title: 'Wire (GW) — Segmentation & Radius', hint: 'Choose segment count (odd recommended for center feed) and wire radius.', fields: [
        {{ id: 'segments', label: 'Segments', type: 'number', row: 's1' }},
        {{ id: 'radius', label: 'Wire Radius (m or expr)', row: 's1' }}
      ]}}
    ],
    arc: [
      {{ title: 'Wire Arc (GA) — Geometry', hint: 'Circular arc in the X-Z plane. Expressions allowed.', fields: [
        {{ id: 'tag', label: 'Element Tag', type: 'number', row: 'a0' }},
        {{ id: 'arc_radius', label: 'Arc Radius', row: 'a0' }},
        {{ id: 'start_angle_deg', label: 'Start Angle (deg)', row: 'a1' }},
        {{ id: 'end_angle_deg', label: 'End Angle (deg)', row: 'a1' }}
      ]}},
      {{ title: 'Wire Arc (GA) — Segmentation', hint: 'Set segment count and conductor wire radius.', fields: [
        {{ id: 'segments', label: 'Segments', type: 'number', row: 'a2' }},
        {{ id: 'wire_radius', label: 'Wire Radius', row: 'a2' }}
      ]}}
    ],
    helix: [
      {{ title: 'Helix (GH) — Pitch & Length', hint: 'Helix along the Z axis. Supports variable expressions.', fields: [
        {{ id: 'tag', label: 'Element Tag', type: 'number', row: 'h0' }},
        {{ id: 'segments', label: 'Segments', type: 'number', row: 'h0' }},
        {{ id: 'spacing', label: 'Turn Spacing', row: 'h1' }},
        {{ id: 'total_length', label: 'Total Length', row: 'h1' }}
      ]}},
      {{ title: 'Helix (GH) — Radii', hint: 'Set start/end helix radii and conductor radius.', fields: [
        {{ id: 'radius_x_start', label: 'Rx Start', row: 'h2' }}, {{ id: 'radius_y_start', label: 'Ry Start', row: 'h2' }},
        {{ id: 'radius_x_end', label: 'Rx End', row: 'h3' }}, {{ id: 'radius_y_end', label: 'Ry End', row: 'h3' }},
        {{ id: 'wire_radius', label: 'Wire Radius', row: 'h4' }}
      ]}}
    ],
    patch: [
      {{ title: 'Surface Patch (SP) — Center & Area', hint: 'Define conducting patch center coordinates and area (m²).', fields: [
        {{ id: 'cx', label: 'Center X', row: 'pc' }}, {{ id: 'cy', label: 'Center Y', row: 'pc' }}, {{ id: 'cz', label: 'Center Z', row: 'pc' }},
        {{ id: 'area_m2', label: 'Area (m²)', row: 'pa' }}
      ]}},
      {{ title: 'Surface Patch (SP) — Normal Vector', hint: 'Outward unit normal vector (nx, ny, nz).', fields: [
        {{ id: 'nx', label: 'Normal X', row: 'pn' }}, {{ id: 'ny', label: 'Normal Y', row: 'pn' }}, {{ id: 'nz', label: 'Normal Z', row: 'pn' }}
      ]}}
    ],
    transform: [
      {{ title: 'Transform / Array (GM) — Translation & Rotation', hint: 'Move existing geometry or generate array copies.', fields: [
        {{ id: 'tx', label: 'Translate X', row: 'tr1' }}, {{ id: 'ty', label: 'Translate Y', row: 'tr1' }}, {{ id: 'tz', label: 'Translate Z', row: 'tr1' }},
        {{ id: 'rx', label: 'Rotate X (deg)', row: 'tr2' }}, {{ id: 'ry', label: 'Rotate Y (deg)', row: 'tr2' }}, {{ id: 'rz', label: 'Rotate Z (deg)', row: 'tr2' }}
      ]}},
      {{ title: 'Transform / Array (GM) — Copies', hint: 'repeat=0 moves in place; repeat>0 creates array copies.', fields: [
        {{ id: 'repeat_count', label: 'Repeat Count', type: 'number', row: 'tr3' }},
        {{ id: 'tag_increment', label: 'Tag Increment', type: 'number', row: 'tr3' }},
        {{ id: 'start_tag', label: 'Start Tag (0=all)', type: 'number', row: 'tr3' }}
      ]}}
    ],
    reflect: [
      {{ title: 'Reflect Symmetry (GX)', hint: 'Mirror existing geometry across coordinate planes.', fields: [
        {{ id: 'tag_increment', label: 'Tag Increment', type: 'number', row: 'rf0' }},
        {{ id: 'reflect_x', label: 'Reflect X (Y-Z plane)', type: 'checkbox', row: 'rf1' }},
        {{ id: 'reflect_y', label: 'Reflect Y (X-Z plane)', type: 'checkbox', row: 'rf1' }},
        {{ id: 'reflect_z', label: 'Reflect Z (X-Y plane)', type: 'checkbox', row: 'rf1' }}
      ]}}
    ],
    load: [
      {{ title: 'Impedance Load (LD) — Placement', hint: 'Select target tag and 1-based segment range.', fields: [
        {{ id: 'load_type', label: 'Load Type', type: 'select', options: [['series_rlc','Series RLC (LD 0)'],['parallel_rlc','Parallel RLC (LD 1)'],['fixed_impedance','Fixed Z (LD 4)'],['conductivity','Conductivity (LD 5)']], row: 'ld0' }},
        {{ id: 'tag', label: 'Tag (0=all)', type: 'number', row: 'ld1' }},
        {{ id: 'seg_start', label: 'Seg Start', type: 'number', row: 'ld1' }},
        {{ id: 'seg_end', label: 'Seg End', type: 'number', row: 'ld1' }}
      ]}},
      {{ title: 'Impedance Load (LD) — Values', hint: 'Enter R/L/C, fixed R+jX, or conductivity σ (S/m).', fields: [
        {{ id: 'r_ohm', label: 'R (Ω) / σ (S/m)', row: 'ld2' }},
        {{ id: 'l_henry', label: 'L (H) / X (Ω)', row: 'ld2' }},
        {{ id: 'c_farad', label: 'C (F)', row: 'ld2' }}
      ]}}
    ],
    conductor: [
      {{ title: 'Conductor Metal — Assignment', hint: 'Assign a standard metal preset or custom conductor to wire elements.', fields: [
        {{ id: 'material_name', label: 'Metal Preset / Custom Name', type: 'select', options: [['Copper','Copper (5.8e7 S/m)'],['Aluminum','Aluminum (3.5e7 S/m)'],['Silver','Silver (6.3e7 S/m)'],['Gold','Gold (4.1e7 S/m)'],['Brass','Brass (1.5e7 S/m)'],['Stainless Steel (304)','Stainless Steel 304'],['Copper-Clad Steel (CCS)','Copper-Clad Steel (CCS)'],['Silver-Plated Copper','Silver-Plated Copper'],['Litz Wire (660/46)','Litz Wire (660/46)'],['PEC','PEC (Lossless)'],['__custom__','Define Custom Metal...']], row: 'cm0' }},
        {{ id: 'tag', label: 'Tag (0=all)', type: 'number', row: 'cm1' }},
        {{ id: 'seg_start', label: 'Seg Start (0=all)', type: 'number', row: 'cm1' }},
        {{ id: 'seg_end', label: 'Seg End', type: 'number', row: 'cm1' }}
      ]}},
      {{ title: 'Conductor Metal — Roughness, Plating & Litz (Custom)', hint: 'Used when defining a custom metal (Hammerstad-Jensen/Groiss roughness, plating, Litz, or sheet R).', fields: [
        {{ id: 'custom_name', label: 'Custom Name', row: 'cm2' }},
        {{ id: 'sigma', label: 'Conductivity σ (S/m)', row: 'cm2' }},
        {{ id: 'roughness_type', label: 'Roughness Model', type: 'select', options: [['smooth','Smooth'],['hammerstad_jensen','Hammerstad-Jensen'],['groiss','Groiss']], row: 'cm3' }},
        {{ id: 'rq_um', label: 'RMS Roughness Rq (μm)', row: 'cm3' }},
        {{ id: 'litz_strands', label: 'Litz Strands', type: 'number', row: 'cm4' }},
        {{ id: 'sheet_r', label: 'Sheet R (Ω/sq, opt)', row: 'cm4' }}
      ]}}
    ],
    sheath: [
      {{ title: 'Dielectric Sheath (IS) — Target', hint: 'Attach a NEC-4 dielectric/ferrite jacket to wire segments.', fields: [
        {{ id: 'tag', label: 'Tag', type: 'number', row: 'sh0' }},
        {{ id: 'seg_start', label: 'Seg Start', type: 'number', row: 'sh0' }},
        {{ id: 'seg_end', label: 'Seg End', type: 'number', row: 'sh0' }}
      ]}},
      {{ title: 'Dielectric Sheath (IS) — Material & Radius', hint: 'Choose a preset/custom material name or set εr, tanδ, σ, and outer radius.', fields: [
        {{ id: 'material_name', label: 'Material Preset (opt, e.g. PTFE (Teflon), FR4, NiZn Ferrite (Mix 43))', row: 'sh1' }},
        {{ id: 'eps_r', label: 'εr', row: 'sh2' }}, {{ id: 'tan_delta', label: 'tan δ', row: 'sh2' }}, {{ id: 'sigma_s_per_m', label: 'σ (S/m)', row: 'sh2' }},
        {{ id: 'outer_radius_m', label: 'Outer Radius (m)', row: 'sh3' }}
      ]}}
    ],
    slab: [
      {{ title: '3D Dielectric Slab — Geometry', hint: 'Axis-aligned 3D dielectric/magnetic substrate volume.', fields: [
        {{ id: 'name', label: 'Slab Name', row: 'sl0' }},
        {{ id: 'cx', label: 'Center X', row: 'sl1' }}, {{ id: 'cy', label: 'Center Y', row: 'sl1' }}, {{ id: 'cz', label: 'Center Z', row: 'sl1' }},
        {{ id: 'sx', label: 'Size X (m)', row: 'sl2' }}, {{ id: 'sy', label: 'Size Y (m)', row: 'sl2' }}, {{ id: 'sz', label: 'Size Z (m)', row: 'sl2' }}
      ]}},
      {{ title: '3D Dielectric Slab — Material', hint: 'Assign a preset/custom material or enter εr, tanδ, μr, μr″.', fields: [
        {{ id: 'material_name', label: 'Material Preset (opt, e.g. FR4, Rogers RO4350B)', row: 'sl3' }},
        {{ id: 'eps_r', label: 'εr', row: 'sl4' }}, {{ id: 'tan_delta', label: 'tan δ', row: 'sl4' }},
        {{ id: 'mu_r', label: 'μr′', row: 'sl5' }}, {{ id: 'mu_r_imag', label: 'μr″ (Ferrite Loss)', row: 'sl5' }}
      ]}}
    ],
    material: [
      {{ title: 'Custom Material — Base Properties', hint: 'Define a dielectric, lossy, dispersive, or ferrite material under Materials \\ Custom.', fields: [
        {{ id: 'name', label: 'Material Name', row: 'm0' }},
        {{ id: 'eps_r', label: 'εr', row: 'm1' }}, {{ id: 'tan_delta', label: 'tan δ', row: 'm1' }}, {{ id: 'sigma_s_per_m', label: 'σ (S/m)', row: 'm1' }},
        {{ id: 'mu_r', label: 'μr′', row: 'm2' }}, {{ id: 'mu_r_imag', label: 'μr″ (Magnetic Loss)', row: 'm2' }},
        {{ id: 'description', label: 'Description', row: 'm3' }}
      ]}},
      {{ title: 'Custom Material — Dispersion & Anisotropy', hint: 'Optional Debye/Lorentz dispersion and diagonal εr tensor.', fields: [
        {{ id: 'disp_type', label: 'Dispersion', type: 'select', options: [['constant','Constant (Non-Dispersive)'],['debye','Debye Relaxation'],['lorentz','Lorentz Resonance']], row: 'm4' }},
        {{ id: 'disp_p1', label: 'eps_inf', row: 'm5' }}, {{ id: 'disp_p2', label: 'delta_eps', row: 'm5' }},
        {{ id: 'disp_p3', label: 'tau (s) / f0 (GHz)', row: 'm6' }}, {{ id: 'disp_p4', label: 'gamma (GHz, Lorentz)', row: 'm6' }},
        {{ id: 'aniso_eps', label: 'Anisotropic diag εr (opt: ex,ey,ez)', row: 'm7' }}
      ]}}
    ],
    port: [
      {{ title: 'Network Port — Feed & Attachment', hint: 'Choose port type (Lumped, Current-Slope, Coax, Differential Pair) and wire segment(s).', fields: [
        {{ id: 'name', label: 'Port Name', row: 'pt0' }},
        {{ id: 'port_kind', label: 'Port Type', type: 'select', options: [['lumped_delta_gap','Lumped Delta-Gap (EX 0)'],['current_slope','Current-Slope (EX 5)'],['coaxial_feed','Coaxial / Waveguide Feed'],['differential_pair','Differential Pair (+/-)']], row: 'pt0' }},
        {{ id: 'tag', label: '+Tag', type: 'number', row: 'pt1' }},
        {{ id: 'segment', label: '+Segment', type: 'number', row: 'pt1' }},
        {{ id: 'neg_tag', label: '-Tag (Diff)', type: 'number', row: 'pt2' }},
        {{ id: 'neg_segment', label: '-Seg (Diff)', type: 'number', row: 'pt2' }}
      ]}},
      {{ title: 'Network Port — Mode, Weighting & Load', hint: 'Configure Driving/Absorbing/Short/Open/Complex Load, Z0, phase/amplitude, or RLC load.', fields: [
        {{ id: 'mode', label: 'Port Mode', type: 'select', options: [['driving','Driving (Voltage Source)'],['absorbing','Absorbing (Matched Z0)'],['short','Short Circuit (0 Ω)'],['open','Open Circuit (∞ Ω)'],['complex_load','Complex Load (R+jX / RLC)']], row: 'pt3' }},
        {{ id: 'z0_ohm', label: 'Z0 (Ω)', row: 'pt3' }},
        {{ id: 'v_re', label: 'V Real (V)', row: 'pt4' }}, {{ id: 'v_im', label: 'V Imag (V)', row: 'pt4' }},
        {{ id: 'amplitude', label: 'Amplitude', row: 'pt5' }}, {{ id: 'phase_deg', label: 'Phase (deg)', row: 'pt5' }},
        {{ id: 'load_r', label: 'Load R (Ω)', row: 'pt6' }}, {{ id: 'load_x', label: 'Load X (Ω)', row: 'pt6' }},
        {{ id: 'load_l', label: 'Load L (H)', row: 'pt7' }}, {{ id: 'load_c', label: 'Load C (F)', row: 'pt7' }}
      ]}}
    ],
    monitor: [
      {{ title: 'Field Monitor — Type', hint: 'Select Near-Field Slice/3D Box/Point, Far-Field Cut/Sphere, RCS, or Current Monitor.', fields: [
        {{ id: 'name', label: 'Monitor Name', row: 'mn0' }},
        {{ id: 'mon_type', label: 'Monitor Type', type: 'select', options: [['near_field_slice','Near-Field Planar Slice (E/H/Exposure)'],['near_field_box','Near-Field 3D Volume Box'],['near_field_point','Near-Field Point Probe'],['far_field_cut','Far-Field Polar Cut'],['far_field_sphere','Far-Field 3D Sphere'],['rcs_monitor','Radar Cross Section (RCS)'],['current_monitor','Wire Current Monitor']], row: 'mn1' }}
      ]}},
      {{ title: 'Field Monitor — Geometry & Limits', hint: 'Plane (xy/xz/yz), Cut (az/el), Point (x,y,z), Box size, Tag, or Exposure limit (W/m²).', fields: [
        {{ id: 'plane', label: 'Plane / Cut / Point (x,y,z) / Tag', row: 'mn2' }},
        {{ id: 'offset_m', label: 'Offset (m) / Fixed Deg / Seg Start', row: 'mn2' }},
        {{ id: 'span_m', label: 'Span (m) / Step Deg / Seg End', row: 'mn3' }},
        {{ id: 'resolution', label: 'Grid Res / Incident θ (RCS)', row: 'mn3' }},
        {{ id: 'exposure_limit', label: 'FCC/ICNIRP Limit (W/m²) / Inc φ', row: 'mn4' }}
      ]}}
    ]
  }};
  return defs[kind] || [];
}}
function defaultWizardData(kind, editIdx){{
  const hasEdit = typeof editIdx === 'number' && editIdx >= 0;
  if(kind === 'wire') return {{ tag: nextAvailableTag(), x1: '0', y1: '0', z1: '-0.25 * lambda', x2: '0', y2: '0', z2: '0.25 * lambda', segments: 11, radius: '0.001 * lambda' }};
  if(kind === 'arc') return {{ tag: nextAvailableTag(), arc_radius: '0.25 * lambda', start_angle_deg: '0', end_angle_deg: '180', segments: 12, wire_radius: '0.001 * lambda' }};
  if(kind === 'helix') return {{ tag: nextAvailableTag(), segments: 32, spacing: '0.24 * lambda', total_length: '0.96 * lambda', radius_x_start: '0.16 * lambda', radius_y_start: '0.16 * lambda', radius_x_end: '0.16 * lambda', radius_y_end: '0.16 * lambda', wire_radius: '0.002 * lambda' }};
  if(kind === 'patch'){{ const p = hasEdit ? currentProject.patches[editIdx] : null; return p ? {{ cx: p.center.x, cy: p.center.y, cz: p.center.z, area_m2: p.area_m2, nx: p.normal.x, ny: p.normal.y, nz: p.normal.z }} : {{ cx: '0', cy: '0', cz: '0', area_m2: '0.02', nx: '0', ny: '0', nz: '1' }}; }}
  if(kind === 'transform') return {{ tx: '0.5 * lambda', ty: '0', tz: '0', rx: '0', ry: '0', rz: '0', repeat_count: 1, tag_increment: 10, start_tag: 0 }};
  if(kind === 'reflect') return {{ tag_increment: 10, reflect_x: true, reflect_y: false, reflect_z: false }};
  if(kind === 'load'){{ const ld = hasEdit ? currentProject.loads[editIdx] : null; return ld ? {{ load_type: ld.type, tag: ld.tag, seg_start: ld.seg_start, seg_end: ld.seg_end, r_ohm: ld.r_ohm ?? ld.sigma_s_per_m ?? (ld.z_ohm ? cx(ld.z_ohm).re : 50), l_henry: ld.l_henry ?? (ld.z_ohm ? cx(ld.z_ohm).im : 0), c_farad: ld.c_farad ?? 0 }} : {{ load_type: 'series_rlc', tag: 1, seg_start: 1, seg_end: 1, r_ohm: '50', l_henry: '0', c_farad: '0' }}; }}
  if(kind === 'conductor'){{ const ca = hasEdit ? currentProject.conductor_assignments[editIdx] : null; return ca ? {{ material_name: ca.material_name, tag: ca.tag, seg_start: ca.seg_start, seg_end: ca.seg_end, custom_name: ca.material_name, sigma: '5.8e7', roughness_type: 'smooth', rq_um: '0', litz_strands: 1, sheet_r: '' }} : {{ material_name: 'Copper', tag: 0, seg_start: 0, seg_end: 0, custom_name: 'RoughCopper', sigma: '5.8e7', roughness_type: 'hammerstad_jensen', rq_um: '1.5', litz_strands: 1, sheet_r: '' }}; }}
  if(kind === 'sheath'){{ const sh = hasEdit ? currentProject.sheaths[editIdx] : null; return sh ? {{ tag: sh.tag, seg_start: sh.seg_start, seg_end: sh.seg_end, material_name: sh.material_name || '', eps_r: sh.eps_r, tan_delta: sh.tan_delta ?? 0, sigma_s_per_m: sh.sigma_s_per_m, outer_radius_m: sh.outer_radius_m }} : {{ tag: 1, seg_start: 1, seg_end: 21, material_name: 'PTFE (Teflon)', eps_r: '2.1', tan_delta: '0.0002', sigma_s_per_m: '0', outer_radius_m: '0.003' }}; }}
  if(kind === 'slab'){{ const sl = hasEdit ? currentProject.dielectric_slabs[editIdx] : null; return sl ? {{ name: sl.name, cx: sl.center[0], cy: sl.center[1], cz: sl.center[2], sx: sl.size[0], sy: sl.size[1], sz: sl.size[2], material_name: sl.material_name || '', eps_r: sl.eps_r, tan_delta: sl.tan_delta ?? 0, mu_r: sl.mu_r ?? 1, mu_r_imag: sl.mu_r_imag ?? 0 }} : {{ name: `Slab ${{(currentProject.dielectric_slabs || []).length + 1}}`, cx: '0', cy: '0', cz: '-0.02', sx: '0.4', sy: '0.4', sz: '0.016', material_name: 'FR4', eps_r: '4.4', tan_delta: '0.02', mu_r: '1', mu_r_imag: '0' }}; }}
  if(kind === 'material'){{ const m = hasEdit ? currentProject.custom_materials[editIdx] : null; return m ? {{ name: m.name, eps_r: m.eps_r, tan_delta: m.tan_delta ?? 0, sigma_s_per_m: m.sigma_s_per_m ?? 0, mu_r: m.mu_r ?? 1, mu_r_imag: m.mu_r_imag ?? 0, description: m.description || '', disp_type: (m.dispersion && m.dispersion.type) || 'constant', disp_p1: (m.dispersion && m.dispersion.eps_inf) ?? 2.0, disp_p2: (m.dispersion && m.dispersion.delta_eps) ?? 0.0, disp_p3: (m.dispersion && (m.dispersion.tau_s ?? m.dispersion.f0_ghz)) ?? 1e-11, disp_p4: (m.dispersion && m.dispersion.gamma_ghz) ?? 0.5, aniso_eps: m.anisotropy ? m.anisotropy.diag_eps_r.join(',') : '' }} : {{ name: 'CustomSub', eps_r: '4.4', tan_delta: '0.02', sigma_s_per_m: '0', mu_r: '1.0', mu_r_imag: '0', description: 'Custom RF dielectric', disp_type: 'constant', disp_p1: '2.0', disp_p2: '0', disp_p3: '1e-11', disp_p4: '0.5', aniso_eps: '' }}; }}
  if(kind === 'port'){{ const pt = hasEdit ? currentProject.ports[editIdx] : null; if(pt){{ const v = cx(pt.voltage ?? [1,0]); const zl = cx(pt.load_impedance ?? [0,0]); return {{ name: pt.name, port_kind: pt.kind || 'lumped_delta_gap', tag: pt.tag, segment: pt.segment, neg_tag: pt.neg_tag ?? '', neg_segment: pt.neg_segment ?? '', mode: pt.mode || 'driving', z0_ohm: pt.z0_ohm ?? 50, v_re: v.re, v_im: v.im, amplitude: pt.amplitude ?? 1.0, phase_deg: pt.phase_deg ?? 0.0, load_r: zl.re, load_x: zl.im, load_l: pt.load_l_henry ?? 0, load_c: pt.load_c_farad ?? 0 }}; }} return {{ name: `Port ${{(currentProject.ports || []).length + 1}}`, port_kind: 'lumped_delta_gap', tag: 1, segment: 1, neg_tag: '', neg_segment: '', mode: 'driving', z0_ohm: String(prefs.z0 || 50), v_re: '1', v_im: '0', amplitude: '1', phase_deg: '0', load_r: '50', load_x: '0', load_l: '0', load_c: '0' }}; }}
  if(kind === 'monitor'){{ const m = hasEdit ? currentProject.field_monitors[editIdx] : null; if(m){{ if(m.type === 'near_field_slice') return {{ name: m.name, mon_type: m.type, plane: m.plane, offset_m: m.offset_m, span_m: m.span_m, resolution: m.resolution, exposure_limit: m.exposure_limit_w_per_m2 ?? 10 }}; if(m.type === 'near_field_box') return {{ name: m.name, mon_type: m.type, plane: m.center.join(','), offset_m: m.size[0], span_m: m.size[1], resolution: m.resolution[0], exposure_limit: m.exposure_limit_w_per_m2 ?? 10 }}; if(m.type === 'near_field_point') return {{ name: m.name, mon_type: m.type, plane: m.position.join(','), offset_m: 0, span_m: 0, resolution: 1, exposure_limit: 10 }}; if(m.type === 'far_field_cut') return {{ name: m.name, mon_type: m.type, plane: m.cut_plane, offset_m: m.fixed_angle_deg, span_m: m.step_deg, resolution: 72, exposure_limit: 0 }}; if(m.type === 'far_field_sphere') return {{ name: m.name, mon_type: m.type, plane: 'sphere', offset_m: m.theta_step_deg, span_m: m.phi_step_deg, resolution: 36, exposure_limit: 0 }}; if(m.type === 'rcs_monitor') return {{ name: m.name, mon_type: m.type, plane: m.cut_plane, offset_m: m.fixed_angle_deg, span_m: m.step_deg, resolution: m.incident_theta_deg, exposure_limit: m.incident_phi_deg }}; if(m.type === 'current_monitor') return {{ name: m.name, mon_type: m.type, plane: String(m.tag), offset_m: m.seg_start, span_m: m.seg_end, resolution: 0, exposure_limit: 0 }}; }} return {{ name: `Monitor ${{(currentProject.field_monitors || []).length + 1}}`, mon_type: 'near_field_slice', plane: 'xz', offset_m: '0', span_m: '2.0', resolution: '15', exposure_limit: '10.0' }}; }}
  return {{}};
}}
function openPrimitiveWizard(kind, editIdx = -1){{
  if(kind === 'excitation'){{ openExcitationEditor(editIdx); return; }}
  const steps = getWizardSteps(kind);
  if(!steps.length) return;
  activeWizard = {{ kind, editIdx, step: 0, steps, data: defaultWizardData(kind, editIdx) }};
  document.querySelectorAll('.prim-btn').forEach(b => b.classList.toggle('active', b.dataset.prim === kind));
  renderWizardStep();
  document.getElementById('primitive-wizard').classList.add('open');
  draw();
}}
function closePrimitiveWizard(){{
  activeWizard = null;
  document.querySelectorAll('.prim-btn.active').forEach(b => b.classList.remove('active'));
  const el = document.getElementById('primitive-wizard');
  if(el) el.classList.remove('open');
  draw();
}}
function captureWizardStep(){{
  if(!activeWizard) return;
  const stepDef = activeWizard.steps[activeWizard.step];
  stepDef.fields.forEach(f => {{
    const el = document.getElementById('wiz-f-' + f.id);
    if(!el) return;
    activeWizard.data[f.id] = f.type === 'checkbox' ? el.checked : el.value;
  }});
}}
function renderWizardStep(){{
  if(!activeWizard) return;
  const {{ step, steps, data }} = activeWizard;
  const def = steps[step];
  document.getElementById('wiz-title').textContent = def.title;
  document.getElementById('wiz-step-tag').textContent = `Step ${{step + 1}} / ${{steps.length}}`;
  document.getElementById('wiz-hint').textContent = def.hint;
  const rows = new Map();
  def.fields.forEach(f => {{
    const r = f.row || f.id;
    if(!rows.has(r)) rows.set(r, []);
    rows.get(r).push(f);
  }});
  let html = '';
  for(const fields of rows.values()){{
    html += '<div class="row">';
    fields.forEach(f => {{
      const val = data[f.id] ?? '';
      if(f.type === 'checkbox'){{ html += `<label style="display:flex;align-items:center;gap:5px;flex:1"><input id="wiz-f-${{f.id}}" type="checkbox" ${{val ? 'checked' : ''}} onchange="onWizardInput()"/> ${{f.label}}</label>`; }}
      else if(f.type === 'select'){{ const opts = f.options.map(([ov, ol]) => `<option value="${{ov}}" ${{String(val) === ov ? 'selected' : ''}}>${{ol}}</option>`).join(''); html += `<div style="flex:1"><label>${{f.label}}</label><select id="wiz-f-${{f.id}}" onchange="onWizardInput()">${{opts}}</select></div>`; }}
      else {{ html += `<div style="flex:1"><label>${{f.label}}</label><input id="wiz-f-${{f.id}}" type="${{f.type || 'text'}}" value="${{String(val).replace(/"/g,'&quot;')}}" oninput="onWizardInput()"/></div>`; }}
    }});
    html += '</div>';
  }}
  document.getElementById('wiz-body').innerHTML = html;
  document.getElementById('wiz-back-btn').style.display = step > 0 ? '' : 'none';
  document.getElementById('wiz-next-btn').textContent = step === steps.length - 1 ? 'Finish' : 'Next';
}}
function onWizardInput(){{ captureWizardStep(); draw(); }}
function wizardBack(){{ if(!activeWizard || activeWizard.step === 0) return; captureWizardStep(); activeWizard.step--; renderWizardStep(); draw(); }}
function wizardNext(){{
  if(!activeWizard) return;
  captureWizardStep();
  if(activeWizard.step < activeWizard.steps.length - 1){{
    activeWizard.step++; renderWizardStep(); draw();
  }} else {{
    commitPrimitiveWizard();
  }}
}}
function commitPrimitiveWizard(){{
  if(!activeWizard) return;
  const {{ kind, editIdx, data }} = activeWizard;
  const env = evaluateVariablesLocal();
  const numEval = (v, fb = 0) => evalExprLocal(parseExprOrNum(v), env, fb);
  pushUndo();
  if(kind === 'wire'){{
    currentProject.geometry.push({{ type: 'wire', tag: Math.max(1, Number(data.tag) || nextAvailableTag()), segments: Math.max(1, Number(data.segments) || 11), start: {{ x: parseExprOrNum(data.x1), y: parseExprOrNum(data.y1), z: parseExprOrNum(data.z1) }}, end: {{ x: parseExprOrNum(data.x2), y: parseExprOrNum(data.y2), z: parseExprOrNum(data.z2) }}, radius: parseExprOrNum(data.radius), length_ratio: null, radius_ratio: null }});
  }} else if(kind === 'arc'){{
    currentProject.geometry.push({{ type: 'arc', tag: Math.max(1, Number(data.tag) || nextAvailableTag()), segments: Math.max(1, Number(data.segments) || 12), arc_radius: parseExprOrNum(data.arc_radius), start_angle_deg: parseExprOrNum(data.start_angle_deg), end_angle_deg: parseExprOrNum(data.end_angle_deg), wire_radius: parseExprOrNum(data.wire_radius) }});
  }} else if(kind === 'helix'){{
    currentProject.geometry.push({{ type: 'helix', tag: Math.max(1, Number(data.tag) || nextAvailableTag()), segments: Math.max(4, Number(data.segments) || 32), spacing: parseExprOrNum(data.spacing), total_length: parseExprOrNum(data.total_length), radius_x_start: parseExprOrNum(data.radius_x_start), radius_y_start: parseExprOrNum(data.radius_y_start), radius_x_end: parseExprOrNum(data.radius_x_end), radius_y_end: parseExprOrNum(data.radius_y_end), wire_radius: parseExprOrNum(data.wire_radius) }});
  }} else if(kind === 'patch'){{
    const p = {{ center: {{ x: numEval(data.cx, 0), y: numEval(data.cy, 0), z: numEval(data.cz, 0) }}, normal: {{ x: numEval(data.nx, 0), y: numEval(data.ny, 0), z: numEval(data.nz, 1) }}, area_m2: Math.max(1e-6, numEval(data.area_m2, 0.01)) }};
    if(editIdx >= 0) currentProject.patches[editIdx] = p; else currentProject.patches.push(p);
  }} else if(kind === 'transform'){{
    currentProject.geometry.push({{ type: 'transform', tag_increment: Math.max(0, Number(data.tag_increment) || 0), repeat_count: Math.max(0, Number(data.repeat_count) || 0), rotate_deg: {{ x: parseExprOrNum(data.rx), y: parseExprOrNum(data.ry), z: parseExprOrNum(data.rz) }}, translate: {{ x: parseExprOrNum(data.tx), y: parseExprOrNum(data.ty), z: parseExprOrNum(data.tz) }}, start_tag: Math.max(0, Number(data.start_tag) || 0) }});
  }} else if(kind === 'reflect'){{
    currentProject.geometry.push({{ type: 'reflect', tag_increment: Math.max(0, Number(data.tag_increment) || 0), reflect_x: !!data.reflect_x, reflect_y: !!data.reflect_y, reflect_z: !!data.reflect_z }});
  }} else if(kind === 'load'){{
    const tag = Math.max(0, Number(data.tag) || 0), seg_start = Math.max(0, Number(data.seg_start) || 0), seg_end = Math.max(0, Number(data.seg_end) || 0);
    const r = numEval(data.r_ohm, 50), l = numEval(data.l_henry, 0), c = numEval(data.c_farad, 0);
    const ld = data.load_type === 'conductivity' ? {{ type: 'conductivity', tag, seg_start, seg_end, sigma_s_per_m: r }} : (data.load_type === 'fixed_impedance' ? {{ type: 'fixed_impedance', tag, seg_start, seg_end, z_ohm: [r, l] }} : {{ type: data.load_type, tag, seg_start, seg_end, r_ohm: r, l_henry: l, c_farad: c }});
    if(editIdx >= 0) currentProject.loads[editIdx] = ld; else currentProject.loads.push(ld);
  }} else if(kind === 'conductor'){{
    let matName = data.material_name || 'Copper';
    if(matName === '__custom__'){{
      matName = String(data.custom_name || 'CustomMetal').trim();
      const rt = data.roughness_type || 'smooth';
      const rq = Math.max(0, numEval(data.rq_um, 0));
      const roughness = rt === 'hammerstad_jensen' ? {{ type: 'hammerstad_jensen', rq_um: rq }} : (rt === 'groiss' ? {{ type: 'groiss', rq_um: rq }} : {{ type: 'smooth' }});
      const sr = String(data.sheet_r || '').trim();
      currentProject.conductor_materials.push({{ name: matName, is_pec: false, sigma_s_per_m: Math.max(1, numEval(data.sigma, 5.8e7)), mu_r: 1.0, roughness, plating_sigma_s_per_m: null, plating_thickness_um: null, litz_strands: Math.max(1, Number(data.litz_strands) || 1), sheet_resistance_ohm_per_sq: sr ? Math.max(0, numEval(sr, 0)) : null, description: 'Custom conductor' }});
    }}
    const ca = {{ tag: Math.max(0, Number(data.tag) || 0), seg_start: Math.max(0, Number(data.seg_start) || 0), seg_end: Math.max(0, Number(data.seg_end) || 0), material_name: matName }};
    if(editIdx >= 0) currentProject.conductor_assignments[editIdx] = ca; else currentProject.conductor_assignments.push(ca);
  }} else if(kind === 'sheath'){{
    const mname = String(data.material_name || '').trim() || null;
    const sh = {{ tag: Math.max(0, Number(data.tag) || 1), seg_start: Math.max(1, Number(data.seg_start) || 1), seg_end: Math.max(1, Number(data.seg_end) || 1), eps_r: Math.max(1.0, numEval(data.eps_r, 3.5)), tan_delta: Math.max(0, numEval(data.tan_delta, 0)), sigma_s_per_m: Math.max(0, numEval(data.sigma_s_per_m, 0)), outer_radius_m: Math.max(1e-5, numEval(data.outer_radius_m, 0.003)), material_name: mname }};
    if(editIdx >= 0) currentProject.sheaths[editIdx] = sh; else currentProject.sheaths.push(sh);
  }} else if(kind === 'slab'){{
    const mname = String(data.material_name || '').trim() || null;
    const sl = {{ name: String(data.name || 'Slab').trim(), material_name: mname, center: [numEval(data.cx,0), numEval(data.cy,0), numEval(data.cz,0)], size: [Math.max(1e-4, numEval(data.sx,0.4)), Math.max(1e-4, numEval(data.sy,0.4)), Math.max(1e-4, numEval(data.sz,0.016))], eps_r: Math.max(1.0, numEval(data.eps_r,4.4)), tan_delta: Math.max(0, numEval(data.tan_delta,0)), mu_r: Math.max(1e-3, numEval(data.mu_r,1)), mu_r_imag: Math.max(0, numEval(data.mu_r_imag,0)) }};
    if(editIdx >= 0) currentProject.dielectric_slabs[editIdx] = sl; else currentProject.dielectric_slabs.push(sl);
  }} else if(kind === 'material'){{
    const dt = data.disp_type || 'constant';
    const dispersion = dt === 'debye' ? {{ type: 'debye', eps_inf: numEval(data.disp_p1, 2), delta_eps: numEval(data.disp_p2, 1), tau_s: Math.max(0, numEval(data.disp_p3, 1e-11)) }} : (dt === 'lorentz' ? {{ type: 'lorentz', eps_inf: numEval(data.disp_p1, 2), delta_eps: numEval(data.disp_p2, 1), f0_ghz: Math.max(1e-3, numEval(data.disp_p3, 5)), gamma_ghz: Math.max(1e-3, numEval(data.disp_p4, 0.5)) }} : {{ type: 'constant' }});
    let anisotropy = null;
    const aStr = String(data.aniso_eps || '').trim();
    if(aStr){{ const ps = aStr.split(',').map(s => numEval(s, 1)); if(ps.length === 3) anisotropy = {{ diag_eps_r: ps, diag_mu_r: [1,1,1] }}; }}
    const mat = {{ name: String(data.name || 'Custom').trim(), eps_r: Math.max(1.0, numEval(data.eps_r, 1.0)), mu_r: Math.max(1e-3, numEval(data.mu_r, 1.0)), mu_r_imag: Math.max(0, numEval(data.mu_r_imag, 0)), tan_delta: Math.max(0, numEval(data.tan_delta, 0)), sigma_s_per_m: Math.max(0, numEval(data.sigma_s_per_m, 0)), dispersion, anisotropy, description: String(data.description || '').trim() }};
    if(editIdx >= 0) currentProject.custom_materials[editIdx] = mat; else currentProject.custom_materials.push(mat);
  }} else if(kind === 'port'){{
    const pk = data.port_kind || 'lumped_delta_gap';
    const pt = {{ name: String(data.name || 'Port').trim(), kind: pk, tag: Math.max(0, Number(data.tag) || 1), segment: Math.max(1, Number(data.segment) || 1), neg_tag: pk === 'differential_pair' && String(data.neg_tag).trim() !== '' ? Number(data.neg_tag) : null, neg_segment: pk === 'differential_pair' && String(data.neg_segment).trim() !== '' ? Number(data.neg_segment) : null, mode: data.mode || 'driving', z0_ohm: Math.max(0.1, numEval(data.z0_ohm, 50)), voltage: [numEval(data.v_re, 1), numEval(data.v_im, 0)], amplitude: numEval(data.amplitude, 1), phase_deg: numEval(data.phase_deg, 0), load_impedance: [numEval(data.load_r, 0), numEval(data.load_x, 0)], load_l_henry: Math.max(0, numEval(data.load_l, 0)), load_c_farad: Math.max(0, numEval(data.load_c, 0)) }};
    if(editIdx >= 0) currentProject.ports[editIdx] = pt; else currentProject.ports.push(pt);
  }} else if(kind === 'monitor'){{
    const name = String(data.name || 'Monitor').trim();
    let mon;
    if(data.mon_type === 'near_field_point'){{ const parts = String(data.plane || '0,0,0').split(',').map(s => numEval(s, 0)); mon = {{ type: 'near_field_point', name, position: [parts[0]||0, parts[1]||0, parts[2]||0] }}; }}
    else if(data.mon_type === 'near_field_box'){{ const parts = String(data.plane || '0,0,0').split(',').map(s => numEval(s, 0)); const s0 = Math.max(0.05, numEval(data.offset_m, 0.8)); const s1 = Math.max(0.05, numEval(data.span_m, s0)); const res = Math.max(2, Math.min(11, Math.round(numEval(data.resolution, 5)))); mon = {{ type: 'near_field_box', name, center: [parts[0]||0, parts[1]||0, parts[2]||0], size: [s0, s1, s0], resolution: [res, res, res], exposure_limit_w_per_m2: Math.max(0.1, numEval(data.exposure_limit, 10)) }}; }}
    else if(data.mon_type === 'far_field_cut'){{ mon = {{ type: 'far_field_cut', name, cut_plane: String(data.plane || 'el').trim(), fixed_angle_deg: numEval(data.offset_m, 0), step_deg: Math.max(1, numEval(data.span_m, 5)) }}; }}
    else if(data.mon_type === 'far_field_sphere'){{ mon = {{ type: 'far_field_sphere', name, theta_step_deg: Math.max(2, numEval(data.offset_m, 10)), phi_step_deg: Math.max(2, numEval(data.span_m, 10)) }}; }}
    else if(data.mon_type === 'rcs_monitor'){{ mon = {{ type: 'rcs_monitor', name, cut_plane: String(data.plane || 'el').trim(), fixed_angle_deg: numEval(data.offset_m, 0), step_deg: Math.max(1, numEval(data.span_m, 5)), incident_theta_deg: numEval(data.resolution, 90), incident_phi_deg: numEval(data.exposure_limit, 0) }}; }}
    else if(data.mon_type === 'current_monitor'){{ mon = {{ type: 'current_monitor', name, tag: Math.max(0, Math.round(numEval(data.plane, 1))), seg_start: Math.max(0, Math.round(numEval(data.offset_m, 0))), seg_end: Math.max(0, Math.round(numEval(data.span_m, 0))) }}; }}
    else {{ mon = {{ type: 'near_field_slice', name, plane: ['xy','xz','yz'].includes(String(data.plane).toLowerCase()) ? String(data.plane).toLowerCase() : 'xz', offset_m: numEval(data.offset_m, 0), span_m: Math.max(0.1, numEval(data.span_m, 2.0)), resolution: Math.max(4, Math.round(numEval(data.resolution, 15))), exposure_limit_w_per_m2: Math.max(0.1, numEval(data.exposure_limit, 10)) }}; }}
    if(editIdx >= 0) currentProject.field_monitors[editIdx] = mon; else currentProject.field_monitors.push(mon);
  }}
  const msgKind = kind;
  closePrimitiveWizard();
  renderInspector(); draw();
  logMessage('ok', `${{editIdx >= 0 ? 'Updated' : 'Added'}} ${{msgKind}}`);
}}
function drawWizardGhost(env, segs){{
  if(!activeWizard) return;
  const {{ kind, data }} = activeWizard;
  const ev = (v, fb = 0) => evalExprLocal(parseExprOrNum(v), env, fb);
  ctx.save(); ctx.setLineDash([6, 4]);
  if(kind === 'wire'){{
    const a = [ev(data.x1,0), ev(data.y1,0), ev(data.z1,0)], b = [ev(data.x2,0), ev(data.y2,0), ev(data.z2,0)];
    line3d(a, b, 'rgba(56,189,248,0.9)', 2.5);
    [a, b].forEach(p => {{ const sp = project3d(p); ctx.fillStyle = '#38bdf8'; ctx.beginPath(); ctx.arc(sp[0], sp[1], 4, 0, Math.PI*2); ctx.fill(); }});
  }} else if(kind === 'arc'){{
    const n = Math.max(4, Math.min(64, Number(data.segments) || 12)), ra = ev(data.arc_radius, 0.25);
    const a1 = ev(data.start_angle_deg, 0)*Math.PI/180, a2 = ev(data.end_angle_deg, 180)*Math.PI/180;
    for(let k=0;k<n;k++){{ const t1 = a1+(a2-a1)*k/n, t2 = a1+(a2-a1)*(k+1)/n; line3d([ra*Math.cos(t1),0,ra*Math.sin(t1)], [ra*Math.cos(t2),0,ra*Math.sin(t2)], 'rgba(56,189,248,0.9)', 2.2); }}
  }} else if(kind === 'helix'){{
    const n = Math.max(8, Math.min(96, Number(data.segments) || 32)), sp = ev(data.spacing, 0.1) || 0.1, hl = ev(data.total_length, 0.2);
    const rx1 = ev(data.radius_x_start, 0.1), ry1 = ev(data.radius_y_start, 0.1), rx2 = ev(data.radius_x_end, rx1), ry2 = ev(data.radius_y_end, ry1);
    const angT = 2*Math.PI*(hl/sp);
    const pt = f => [(rx1+(rx2-rx1)*f)*Math.cos(angT*f), (ry1+(ry2-ry1)*f)*Math.sin(angT*f), hl*f];
    for(let k=0;k<n;k++) line3d(pt(k/n), pt((k+1)/n), 'rgba(56,189,248,0.9)', 2.0);
  }} else if(kind === 'patch'){{
    const c = [ev(data.cx,0), ev(data.cy,0), ev(data.cz,0)], s = Math.sqrt(Math.max(1e-4, ev(data.area_m2, 0.02))) * 0.5;
    line3d([c[0]-s,c[1]-s,c[2]], [c[0]+s,c[1]-s,c[2]], 'rgba(56,189,248,0.9)', 2);
    line3d([c[0]+s,c[1]-s,c[2]], [c[0]+s,c[1]+s,c[2]], 'rgba(56,189,248,0.9)', 2);
    line3d([c[0]+s,c[1]+s,c[2]], [c[0]-s,c[1]+s,c[2]], 'rgba(56,189,248,0.9)', 2);
    line3d([c[0]-s,c[1]+s,c[2]], [c[0]-s,c[1]-s,c[2]], 'rgba(56,189,248,0.9)', 2);
  }} else if(kind === 'port'){{
    const tag = Number(data.tag) || 0, segNum = Number(data.segment) || 0;
    const match = tag === 0 ? segs[segNum - 1] : segs.find(s => s.tag === tag && s.segInTag === segNum);
    if(match){{ const fp = project3d(match.c); ctx.strokeStyle = '#38bdf8'; ctx.lineWidth = 2; ctx.beginPath(); ctx.arc(fp[0], fp[1], 8, 0, Math.PI*2); ctx.stroke(); }}
  }}
  ctx.restore();
}}
document.addEventListener('keydown', e => {{
  if(e.key === 'Escape' && activeWizard){{ closePrimitiveWizard(); return; }}
  const tag = (document.activeElement && document.activeElement.tagName || '').toLowerCase();
  if(tag === 'input' || tag === 'textarea' || tag === 'select' || e.ctrlKey || e.metaKey || e.altKey) return;
  if(document.querySelector('.modal-backdrop.open')) return;
  const map = {{ w:'wire', a:'arc', h:'helix', p:'patch', t:'transform', r:'reflect', l:'load', c:'conductor', i:'sheath', b:'slab', m:'material', o:'port', e:'excitation', n:'monitor' }};
  const prim = map[e.key.toLowerCase()];
  if(prim){{ e.preventDefault(); openPrimitiveWizard(prim); }}
}});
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
  const prec = prefs.precision || 'strict_f64';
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
async function runSParams(){{
  if(!inspectPassed){{ logMessage('warn', 'S-parameter extraction locked out: run Inspect with 0 warnings/errors first'); return; }}
  const nPorts = (currentProject.ports || []).length || (currentProject.excitations || []).filter(e => e.type === 'voltage_source' || e.type === 'current_slope_source').length;
  if(!nPorts){{ logMessage('warn', 'Add at least one Port under Boundary Conditions \\ Ports first'); return; }}
  syncFreq(); logMessage('info', `Extracting ${{nPorts}}-port S-parameter matrix...`);
  const resp = await fetch('/api/v1/jobs/sparams', {{ method:'POST', headers:{{'Content-Type':'application/json'}}, body: JSON.stringify({{ project: currentProject }}) }});
  if(!resp.ok){{
    const errData = await resp.json().catch(() => ({{ error: resp.statusText }}));
    logMessage('error', errData.error || 'S-parameter job rejected');
    return;
  }}
  const {{ job_id }} = await resp.json();
  const jr = await pollJob(job_id);
  if(jr && jr.status === 'completed'){{
    const res = jr.output.result;
    lastSParams = res;
    lastTouchstone = jr.output.touchstone;
    selectedNetCell = [0, 0];
    const n = res.n_ports;
    const fSel = document.getElementById('net-freq-idx');
    if(fSel){{
      fSel.innerHTML = '';
      res.points.forEach((pt, idx) => {{ const o = document.createElement('option'); o.value = String(idx); o.textContent = `${{pt.frequency_mhz.toFixed(2)}} MHz`; fSel.appendChild(o); }});
    }}
    renderNetworkParams();
    if(res.points.length){{
      lastSweep = {{ z0_ohm: res.z0_ohms[0] || 50, points: res.points.map(p => ({{ frequency_mhz: p.frequency_mhz, gamma: p.s_matrix[0] }})) }};
      drawSmith();
      const s11 = cx(res.points[0].s_matrix[0]);
      const s11Db = (20 * Math.log10(Math.max(1e-9, Math.hypot(s11.re, s11.im)))).toFixed(2);
      let msg = `${{n}}-port S-params extracted (${{res.points.length}} freqs): S11=${{s11Db}} dB`;
      if(n >= 2){{ const s21 = cx(res.points[0].s_matrix[n]); const s21Db = (20 * Math.log10(Math.max(1e-9, Math.hypot(s21.re, s21.im)))).toFixed(2); msg += `, S21=${{s21Db}} dB`; }}
      logMessage('ok', msg);
    }}
  }} else if(jr && jr.status === 'failed'){{
    logMessage('error', `S-parameter extraction failed: ${{jr.error || 'unknown error'}}`);
  }}
}}
function setPortMode(idx, mode){{
  const pt = currentProject.ports && currentProject.ports[idx];
  if(!pt) return;
  pushUndo();
  pt.mode = mode;
  renderElementTree(); draw();
  logMessage('info', `Port '${{pt.name || ('Port ' + (idx + 1))}}' terminated as ${{mode.replace('_',' ')}}`);
}}
function terminateSelectedPorts(mode){{
  const ports = currentProject.ports || [];
  if(!ports.length) return;
  const targets = selectedPortIndices.size > 0 ? Array.from(selectedPortIndices).filter(i => i >= 0 && i < ports.length) : ports.map((_, i) => i);
  if(!targets.length) return;
  pushUndo();
  targets.forEach(i => {{ ports[i].mode = mode; }});
  renderElementTree(); draw();
  logMessage('info', `Terminated ${{targets.length}} port(s) as ${{mode.replace('_',' ')}}`);
}}
function exportTouchstoneSnp(){{
  if(!lastSParams || !lastTouchstone){{ logMessage('warn', 'Extract S-parameters before exporting Touchstone'); return; }}
  const fname = `${{(currentProject.name || 'antenna').replace(/[^a-zA-Z0-9_-]/g,'_')}}.s${{lastSParams.n_ports}}p`;
  downloadBlob(fname, lastTouchstone, 'text/plain');
  logMessage('ok', `Exported ${{fname}}`);
}}
function selectNetCell(r, c){{
  selectedNetCell = [r, c];
  renderNetworkParams();
  if(lastSParams && lastSParams.points.length && r === c){{
    const n = lastSParams.n_ports;
    lastSweep = {{ z0_ohm: lastSParams.z0_ohms[r] || 50, points: lastSParams.points.map(p => ({{ frequency_mhz: p.frequency_mhz, gamma: p.s_matrix[r * n + c] }})) }};
    drawSmith();
  }}
}}
function renderNetworkParams(){{
  const wrap = document.getElementById('net-matrix-container');
  const expBtn = document.getElementById('btn-export-snp');
  if(expBtn) expBtn.disabled = !lastSParams;
  if(!wrap) return;
  if(!lastSParams || !lastSParams.points.length){{
    wrap.innerHTML = '<div class="tree-empty">Run S-Params to compute N&times;N matrix</div>';
    const hl = document.getElementById('net-health-lbl'); if(hl) hl.textContent = 'Passivity: --';
    drawSParamChart();
    return;
  }}
  const mType = (document.getElementById('net-matrix-type') && document.getElementById('net-matrix-type').value) || 's';
  const fmt = (document.getElementById('net-display-fmt') && document.getElementById('net-display-fmt').value) || 'db_deg';
  const fIdx = Math.max(0, Math.min(lastSParams.points.length - 1, Number(document.getElementById('net-freq-idx')?.value) || 0));
  const pt = lastSParams.points[fIdx];
  const n = lastSParams.n_ports;
  const mat = mType === 'z' ? pt.z_matrix : (mType === 'y' ? pt.y_matrix : pt.s_matrix);
  const prefix = mType.toUpperCase();
  let maxColPwr = 0, maxRecip = 0;
  for(let j = 0; j < n; j++){{
    let colP = 0;
    for(let i = 0; i < n; i++){{
      const s = cx(pt.s_matrix[i * n + j]);
      colP += s.re * s.re + s.im * s.im;
      if(i < j){{ const st = cx(pt.s_matrix[j * n + i]); maxRecip = Math.max(maxRecip, Math.hypot(s.re - st.re, s.im - st.im)); }}
    }}
    maxColPwr = Math.max(maxColPwr, colP);
  }}
  const hl = document.getElementById('net-health-lbl');
  if(hl) hl.textContent = `Pass: ${{maxColPwr <= 1.001 ? 'OK' : 'WARN'}} (${{maxColPwr.toFixed(2)}}) · Recip: ${{maxRecip.toExponential(1)}}`;
  const sl = document.getElementById('net-selected-lbl');
  if(sl) sl.textContent = `Trace: ${{prefix}}${{selectedNetCell[0]+1}}${{selectedNetCell[1]+1}} @ ${{pt.frequency_mhz.toFixed(1)}} MHz`;
  let html = '<table class="net-matrix"><thead><tr><th></th>';
  for(let c = 0; c < n; c++) html += `<th title="${{lastSParams.port_names[c] || ('P'+(c+1))}}">P${{c+1}}</th>`;
  html += '</tr></thead><tbody>';
  for(let r = 0; r < n; r++){{
    html += `<tr><th title="${{lastSParams.port_names[r] || ('P'+(r+1))}}">P${{r+1}}</th>`;
    for(let c = 0; c < n; c++){{
      const val = cx(mat[r * n + c]);
      const mag = Math.hypot(val.re, val.im);
      const ang = Math.atan2(val.im, val.re) * 180 / Math.PI;
      const db = 20 * Math.log10(Math.max(1e-9, mag));
      let topTxt, subTxt;
      if(fmt === 'db_deg'){{ topTxt = mType === 's' ? `${{db.toFixed(1)}} dB` : `${{mag.toFixed(2)}}`; subTxt = `${{ang.toFixed(0)}}°`; }}
      else if(fmt === 'mag_deg'){{ topTxt = mag < 0.01 ? mag.toExponential(1) : mag.toFixed(3); subTxt = `${{ang.toFixed(0)}}°`; }}
      else {{ topTxt = `${{val.re.toFixed(2)}}`; subTxt = `${{val.im >= 0 ? '+' : '-'}}j${{Math.abs(val.im).toFixed(2)}}`; }}
      const heat = mType === 's' ? Math.max(0, Math.min(1, (db + 40) / 40)) : Math.min(1, Math.log10(1 + mag) / 3);
      const bg = `rgba(200, 20, 20, ${{(0.08 + 0.52 * heat).toFixed(2)}})`;
      const selCls = (selectedNetCell[0] === r && selectedNetCell[1] === c) ? 'selected-cell' : '';
      html += `<td class="${{selCls}}" style="background:${{bg}}" onclick="selectNetCell(${{r}},${{c}})" title="${{prefix}}${{r+1}}${{c+1}} = ${{val.re.toFixed(4)}} ${{val.im>=0?'+':'-'}} j${{Math.abs(val.im).toFixed(4)}}"><span class="net-cell-val">${{topTxt}}</span><span class="net-cell-sub">${{subTxt}}</span></td>`;
    }}
    html += '</tr>';
  }}
  html += '</tbody></table>';
  wrap.innerHTML = html;
  drawSParamChart();
}}
function drawSParamChart(){{
  const c = document.getElementById('sparam-canvas'); if(!c || !paneVisibility.networkParams) return;
  c.width = c.clientWidth || 300; c.height = c.clientHeight || 130;
  const g = c.getContext('2d'); g.fillStyle = '#0b0a0a'; g.fillRect(0, 0, c.width, c.height);
  const pad = 22, w = Math.max(10, c.width - pad * 2), h = Math.max(10, c.height - pad * 2);
  g.strokeStyle = '#3b271e'; g.strokeRect(pad, pad, w, h);
  for(let db = -10; db >= -30; db -= 10){{
    const y = pad + h * ((-db) / 40);
    g.strokeStyle = 'rgba(59,39,30,0.5)'; g.beginPath(); g.moveTo(pad, y); g.lineTo(pad + w, y); g.stroke();
  }}
  if(!lastSParams || !lastSParams.points.length) return;
  const pts = lastSParams.points, n = lastSParams.n_ports;
  const [sr, sc] = selectedNetCell;
  const idx = sr * n + sc;
  const fMin = pts[0].frequency_mhz, fMax = pts[pts.length - 1].frequency_mhz, fSpan = Math.max(1e-6, fMax - fMin);
  g.strokeStyle = '#dc2626'; g.lineWidth = 2; g.beginPath();
  pts.forEach((p, k) => {{
    const s = cx(p.s_matrix[idx]);
    const db = Math.max(-40, Math.min(0, 20 * Math.log10(Math.max(1e-9, Math.hypot(s.re, s.im)))));
    const x = pts.length === 1 ? pad + w * 0.5 : pad + w * ((p.frequency_mhz - fMin) / fSpan);
    const y = pad + h * ((-db) / 40);
    if(k === 0) g.moveTo(x, y); else g.lineTo(x, y);
    g.fillStyle = '#f2e2c4'; g.fillRect(x - 2, y - 2, 4, 4);
  }});
  g.stroke();
  g.fillStyle = '#9c8366'; g.font = '10px ui-monospace, monospace';
  g.fillText(`S${{sr+1}}${{sc+1}} (0 to -40 dB)`, pad + 4, pad + 11);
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
async function runMonitors(){{
  if(!(currentProject.field_monitors || []).length){{ logMessage('warn', 'Add at least one Field Monitor under Boundary Conditions \\ Field Monitors first'); return; }}
  syncFreq(); logMessage('info', `Evaluating ${{currentProject.field_monitors.length}} field monitor(s)...`);
  const resp = await fetch('/api/v1/monitors/evaluate', {{ method:'POST', headers:{{'Content-Type':'application/json'}}, body: JSON.stringify({{ project: currentProject, freq_mhz: currentProject.frequency.start_mhz }}) }});
  if(!resp.ok){{ logMessage('error', `Monitor evaluation failed: ${{await resp.text()}}`); return; }}
  monitorResults = await resp.json();
  monitorResults.forEach((entry, idx) => {{
    if(monitorVisible[idx] === undefined) monitorVisible[idx] = true;
    const o = entry.output;
    if(o.kind === 'near_field_slice' || o.kind === 'near_field_box') logMessage('ok', `Monitor '${{o.name}}': max E=${{o.max_e_v_per_m.toFixed(2)}} V/m, max S=${{o.max_power_density_w_per_m2.toFixed(2)}} W/m² (${{o.exceeding_exposure_count}} pts >= limit)`);
    else if(o.kind === 'near_field_point') logMessage('ok', `Probe '${{o.name}}': |E|=${{o.point.e_mag_v_per_m.toFixed(3)}} V/m, |H|=${{o.point.h_mag_a_per_m.toExponential(2)}} A/m`);
    else if(o.kind === 'far_field_cut' || o.kind === 'far_field_sphere'){{ lastFarField = o.grid; drawPolar(); logMessage('ok', `Monitor '${{o.name}}': peak gain ${{o.grid.peak_gain_dbi.toFixed(2)}} dBi`); }}
    else if(o.kind === 'rcs') logMessage('ok', `RCS '${{o.name}}': peak ${{o.peak_rcs_dbsm.toFixed(2)}} dBsm (${{o.angles_deg.length}} angles)`);
    else if(o.kind === 'current') logMessage('ok', `Current '${{o.name}}': ${{o.segments.length}} segs, max |I|=${{o.max_current_amps.toExponential(3)}} A`);
  }});
  renderElementTree(); draw();
}}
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
</html>"##
    )
}
