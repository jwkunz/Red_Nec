import { state, DEFAULT_SOLVE_STAGES, onState, updateSolveLockout, undoEdit, redoEdit } from './state.js';
import { logMessage, clearMessages } from './console.js';
import { initViewport, resizeViewport, draw, resetCamera, updateViewportHud } from './viewport3d.js';
import { drawPolar, drawSmith, renderNetworkParams, exportTouchstoneSnp } from './plots_net.js';
import { renderSolverStatus, pollSystemMetrics, connectStatusWs, runInspect, runSolve, runSParams, runMonitors, toggleNearField } from './api.js';
import {
  closeMenus, toggleMenu, closeModals, openModal, addRecent, renderRecentsMenu,
  fileSave, confirmSaveAs, triggerFileOpen, handleFileOpen, loadTemplates,
  openPreferencesModal, savePreferences, toggleSweepModeFields, syncSweepParamBounds,
  openSweepModal, confirmRunSweep, openOptimizeModal, confirmRunOptimize
} from './files.js';
import { renderVariablesPanel, openVariableEditor, renderVariableKindFields, saveVariableEditor } from './variables.js';
import {
  renderElementTree, saveElementEditor, renderExcitationTypeFields, saveExcitationEditor,
  openPrimitiveWizard, closePrimitiveWizard, wizardBack, wizardNext
} from './editor_tree.js';

const PANE_MAP = [
  ['freq', 'pane-freq'], ['overlay', 'pane-overlay'], ['variables', 'pane-variables'],
  ['elements', 'pane-elements'], ['viewport', 'pane-viewport'],
  ['feedpoint', 'pane-feedpoint'], ['networkParams', 'pane-network-params'],
  ['patternAnalysis', 'pane-pattern-analysis'],
  ['plots', 'pane-plots'], ['messages', 'pane-messages'], ['status', 'pane-status']
];

function resizeAll() {
  resizeViewport();
  drawPolar();
  drawSmith();
  renderNetworkParams();
}

function applyPaneLayout() {
  for (const [key, domId] of PANE_MAP) {
    const vis = !!state.paneVisibility[key];
    const el = document.getElementById(domId);
    if (el) el.classList.toggle('pane-hidden', !vis);
    const chk = document.getElementById('chk-pane-' + key);
    if (chk) chk.innerHTML = vis ? '&#10003;' : '';
  }
  const v = state.paneVisibility;
  const leftVis = v.freq || v.overlay || v.variables || v.elements;
  const midVis = v.viewport;
  const rightVis = v.feedpoint || v.networkParams || v.patternAnalysis || v.plots || v.messages;
  document.getElementById('col-left')?.classList.toggle('pane-hidden', !leftVis);
  document.getElementById('col-right')?.classList.toggle('pane-hidden', !rightVis);
  const cols = [];
  if (leftVis) cols.push('310px');
  if (midVis) cols.push('1fr');
  if (rightVis) cols.push(midVis ? '360px' : '1fr');
  const grid = document.getElementById('app-grid');
  if (grid) grid.style.gridTemplateColumns = cols.length ? cols.join(' ') : '1fr';
  resizeAll();
}

function togglePane(key) {
  state.paneVisibility[key] = !state.paneVisibility[key];
  applyPaneLayout();
}

function resetLayout() {
  for (const [key] of PANE_MAP) state.paneVisibility[key] = true;
  applyPaneLayout();
}

function renderInspector() {
  document.getElementById('project-name-badge').textContent = state.currentProject.name || 'Untitled';
  document.getElementById('freq-input').value = state.currentProject.frequency.start_mhz;
  document.getElementById('step-input').value = state.currentProject.frequency.step_mhz;
  document.getElementById('count-input').value = state.currentProject.frequency.count;
  renderVariablesPanel();
  renderElementTree();
}

function handleAction(action) {
  if (action === 'file-save') fileSave();
  else if (action === 'file-open') triggerFileOpen();
  else if (action === 'undo') { closeMenus(); undoEdit(); }
  else if (action === 'redo') { closeMenus(); redoEdit(); }
  else if (action === 'open-preferences') openPreferencesModal();
  else if (action === 'inspect') { closeMenus(); runInspect(); }
  else if (action === 'solve') { closeMenus(); runSolve(); }
  else if (action === 'open-sweep') openSweepModal();
  else if (action === 'sparams') { closeMenus(); runSParams(); }
  else if (action === 'monitors') { closeMenus(); runMonitors(); }
  else if (action === 'open-optimize') openOptimizeModal();
  else if (action === 'reset-camera') { closeMenus(); resetCamera(); }
  else if (action === 'reset-layout') { closeMenus(); resetLayout(); }
  else if (action === 'export-snp') exportTouchstoneSnp();
}

function wireEvents() {
  document.addEventListener('click', e => {
    if (!e.target.closest('#menubar')) closeMenus();
    const menuBtn = e.target.closest('[data-toggle-menu]');
    if (menuBtn) { toggleMenu(menuBtn.dataset.toggleMenu); return; }
    const paneBtn = e.target.closest('[data-toggle-pane]');
    if (paneBtn) { togglePane(paneBtn.dataset.togglePane); return; }
    const modalBtn = e.target.closest('[data-open-modal]');
    if (modalBtn) { openModal(modalBtn.dataset.openModal); return; }
    if (e.target.closest('[data-close-modals]')) { closeModals(); return; }
    const primBtn = e.target.closest('[data-prim]');
    if (primBtn) { openPrimitiveWizard(primBtn.dataset.prim); return; }
    const actBtn = e.target.closest('[data-action]');
    if (actBtn) { handleAction(actBtn.dataset.action); return; }
  });

  document.querySelectorAll('.modal-backdrop').forEach(el => {
    el.addEventListener('click', e => { if (e.target === el) closeModals(); });
  });

  document.getElementById('file-open-input')?.addEventListener('change', handleFileOpen);
  document.getElementById('toggle-pattern')?.addEventListener('change', draw);
  document.getElementById('toggle-currents')?.addEventListener('change', draw);
  document.getElementById('toggle-nf')?.addEventListener('change', toggleNearField);
  document.getElementById('phase-slider')?.addEventListener('input', draw);
  document.getElementById('btn-add-variable')?.addEventListener('click', () => openVariableEditor(null));
  document.getElementById('btn-clear-messages')?.addEventListener('click', clearMessages);
  document.getElementById('wiz-cancel-btn')?.addEventListener('click', closePrimitiveWizard);
  document.getElementById('wiz-back-btn')?.addEventListener('click', wizardBack);
  document.getElementById('wiz-next-btn')?.addEventListener('click', wizardNext);

  document.getElementById('net-matrix-type')?.addEventListener('change', renderNetworkParams);
  document.getElementById('net-display-fmt')?.addEventListener('change', renderNetworkParams);
  document.getElementById('net-freq-idx')?.addEventListener('change', renderNetworkParams);

  document.getElementById('btn-confirm-save-as')?.addEventListener('click', confirmSaveAs);
  document.getElementById('btn-save-prefs')?.addEventListener('click', savePreferences);
  document.getElementById('sw-mode')?.addEventListener('change', toggleSweepModeFields);
  document.getElementById('sw-param-name')?.addEventListener('change', syncSweepParamBounds);
  document.getElementById('btn-confirm-sweep')?.addEventListener('click', confirmRunSweep);
  document.getElementById('btn-confirm-optimize')?.addEventListener('click', confirmRunOptimize);
  document.getElementById('var-kind')?.addEventListener('change', () => renderVariableKindFields());
  document.getElementById('btn-save-variable')?.addEventListener('click', saveVariableEditor);
  document.getElementById('btn-save-element')?.addEventListener('click', saveElementEditor);
  document.getElementById('ex-type')?.addEventListener('change', () => renderExcitationTypeFields());
  document.getElementById('btn-save-excitation')?.addEventListener('click', saveExcitationEditor);

  window.addEventListener('resize', resizeAll);
  document.addEventListener('keydown', e => {
    if (e.key === 'Escape' && state.activeWizard) { closePrimitiveWizard(); return; }
    const tag = (document.activeElement && document.activeElement.tagName || '').toLowerCase();
    if (tag === 'input' || tag === 'textarea' || tag === 'select' || e.ctrlKey || e.metaKey || e.altKey) return;
    if (document.querySelector('.modal-backdrop.open')) return;
    const map = { w: 'wire', a: 'arc', h: 'helix', p: 'patch', t: 'transform', r: 'reflect', l: 'load', c: 'conductor', i: 'sheath', b: 'slab', m: 'material', o: 'port', e: 'excitation', n: 'monitor' };
    const prim = map[e.key.toLowerCase()];
    if (prim) { e.preventDefault(); openPrimitiveWizard(prim); }
  });
}

onState('projectChanged', () => {
  renderInspector();
  draw();
  drawPolar();
  drawSmith();
});
onState('projectLoaded', proj => addRecent(proj));
onState('simCleared', () => {
  renderNetworkParams();
  renderSolverStatus({ status: 'queued', progress: 0, message: 'Idle', stages: DEFAULT_SOLVE_STAGES, elapsed_secs: 0, eta_secs: null });
});
onState('monitorsEvaluated', () => renderElementTree());

initViewport();
wireEvents();
const zl = document.getElementById('z0-label');
if (zl) zl.textContent = String(state.prefs.z0);
updateViewportHud();
renderSolverStatus({ status: 'queued', progress: 0, message: 'Idle', stages: DEFAULT_SOLVE_STAGES, elapsed_secs: 0, eta_secs: null });
pollSystemMetrics();
setInterval(pollSystemMetrics, 1500);
connectStatusWs();
loadTemplates();
renderRecentsMenu();
renderInspector();
applyPaneLayout();
updateSolveLockout();
logMessage('info', 'Red_Nec Studio ready (run Inspect to unlock Solve)');
