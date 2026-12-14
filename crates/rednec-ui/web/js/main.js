import { state, WORKFLOW_SUBTABS, DEFAULT_SOLVE_STAGES, onState, updateSolveLockout, undoEdit, redoEdit } from './state.js';
import { initConsole, logMessage } from './console.js';
import { initViewport, resizeViewport, draw, resetCamera, updateViewportHud } from './viewport3d.js';
import { drawPolar, drawSmith, renderNetworkParams, exportTouchstoneSnp } from './plots_net.js';
import { renderSolverStatus, pollSystemMetrics, connectStatusWs, runInspect, runSolve, runSParams, runMonitors, toggleNearField } from './api.js';
import {
  closeModals, openModal, toggleSweepModeFields, syncSweepParamBounds,
  openSweepModal, confirmRunSweep, openOptimizeModal, confirmRunOptimize
} from './files.js';
import { initProjectTab, addRecent, triggerFileOpen } from './tabs/project.js';
import { renderVariablesPanel, openVariableEditor, renderVariableKindFields, saveVariableEditor } from './variables.js';
import {
  renderElementTree, saveElementEditor, renderExcitationTypeFields, saveExcitationEditor,
  openPrimitiveWizard, closePrimitiveWizard, wizardBack, wizardNext
} from './editor_tree.js';

function resizeVisibleCanvases() {
  resizeViewport();
  if (state.activeWorkflow === 'visualize' && state.activeSubtab.visualize === 'v-plots') {
    drawPolar();
    drawSmith();
  }
  if (state.activeWorkflow === 'visualize' && state.activeSubtab.visualize === 'v-network') {
    renderNetworkParams();
  }
}

export function selectWorkflow(wf, subOverride) {
  state.activeWorkflow = wf;
  const subs = WORKFLOW_SUBTABS[wf] || [];
  if (subOverride && subs.some(s => s.id === subOverride)) {
    state.activeSubtab[wf] = subOverride;
  }
  const curSub = state.activeSubtab[wf] || (subs[0] && subs[0].id);
  document.querySelectorAll('.wf-tab').forEach(b => b.classList.toggle('active', b.dataset.wf === wf));
  const list = document.getElementById('subtab-list');
  if (list) {
    list.innerHTML = '';
    subs.forEach(s => {
      const btn = document.createElement('button');
      btn.className = 'sub-tab' + (s.id === curSub ? ' active' : '');
      btn.dataset.sub = s.id;
      btn.textContent = s.label;
      btn.addEventListener('click', () => selectSubtab(wf, s.id));
      list.appendChild(btn);
    });
  }
  selectSubtab(wf, curSub);
}

export function selectSubtab(wf, subId) {
  state.activeSubtab[wf] = subId;
  document.querySelectorAll('.sub-tab').forEach(b => b.classList.toggle('active', b.dataset.sub === subId));
  const showViewport = (wf === 'model') || (wf === 'visualize' && subId === 'v-3d');
  document.getElementById('left-pane')?.classList.toggle('hidden', !showViewport);
  document.getElementById('pane-viewport')?.classList.toggle('hidden', !showViewport);
  document.getElementById('full-pane')?.classList.toggle('hidden', showViewport);
  document.querySelectorAll('.sub-view').forEach(el => el.classList.add('hidden'));
  const target = document.getElementById('view-' + subId);
  if (target) target.classList.remove('hidden');
  if (subId === 'v-plots') requestAnimationFrame(() => { drawPolar(); drawSmith(); });
  if (subId === 'v-network') requestAnimationFrame(() => renderNetworkParams());
  if (showViewport) requestAnimationFrame(() => resizeViewport());
}

function renderInspector() {
  const badge = document.getElementById('project-name-badge');
  if (badge) badge.textContent = state.currentProject.name || 'Untitled';
  const pmn = document.getElementById('pm-proj-name');
  if (pmn) pmn.value = state.currentProject.name || 'Untitled';
  const fi = document.getElementById('freq-input');
  if (fi) fi.value = state.currentProject.frequency.start_mhz;
  const si = document.getElementById('step-input');
  if (si) si.value = state.currentProject.frequency.step_mhz;
  const ci = document.getElementById('count-input');
  if (ci) ci.value = state.currentProject.frequency.count;
  renderVariablesPanel();
  renderElementTree();
}

function handleAction(action) {
  if (action === 'file-open') triggerFileOpen();
  else if (action === 'undo') undoEdit();
  else if (action === 'redo') redoEdit();
  else if (action === 'inspect') runInspect();
  else if (action === 'solve') runSolve();
  else if (action === 'open-sweep') openSweepModal();
  else if (action === 'sparams') runSParams();
  else if (action === 'monitors') runMonitors();
  else if (action === 'open-optimize') openOptimizeModal();
  else if (action === 'reset-camera') resetCamera();
  else if (action === 'export-snp') exportTouchstoneSnp();
}

function wireEvents() {
  document.addEventListener('click', e => {
    const wfBtn = e.target.closest('.wf-tab[data-wf]');
    if (wfBtn) { selectWorkflow(wfBtn.dataset.wf); return; }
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

  document.getElementById('toggle-pattern')?.addEventListener('change', draw);
  document.getElementById('toggle-currents')?.addEventListener('change', draw);
  document.getElementById('toggle-nf')?.addEventListener('change', toggleNearField);
  document.getElementById('phase-slider')?.addEventListener('input', e => {
    const lbl = document.getElementById('phase-val-lbl');
    if (lbl) lbl.textContent = e.target.value;
    draw();
  });
  document.getElementById('btn-add-variable')?.addEventListener('click', () => openVariableEditor(null));
  document.getElementById('wiz-cancel-btn')?.addEventListener('click', closePrimitiveWizard);
  document.getElementById('wiz-back-btn')?.addEventListener('click', wizardBack);
  document.getElementById('wiz-next-btn')?.addEventListener('click', wizardNext);

  document.getElementById('net-matrix-type')?.addEventListener('change', renderNetworkParams);
  document.getElementById('net-display-fmt')?.addEventListener('change', renderNetworkParams);
  document.getElementById('net-freq-idx')?.addEventListener('change', renderNetworkParams);

  document.getElementById('sw-mode')?.addEventListener('change', toggleSweepModeFields);
  document.getElementById('sw-param-name')?.addEventListener('change', syncSweepParamBounds);
  document.getElementById('btn-confirm-sweep')?.addEventListener('click', confirmRunSweep);
  document.getElementById('btn-confirm-optimize')?.addEventListener('click', confirmRunOptimize);
  document.getElementById('var-kind')?.addEventListener('change', () => renderVariableKindFields());
  document.getElementById('btn-save-variable')?.addEventListener('click', saveVariableEditor);
  document.getElementById('btn-save-element')?.addEventListener('click', saveElementEditor);
  document.getElementById('ex-type')?.addEventListener('change', () => renderExcitationTypeFields());
  document.getElementById('btn-save-excitation')?.addEventListener('click', saveExcitationEditor);

  window.addEventListener('resize', resizeVisibleCanvases);
  document.addEventListener('keydown', e => {
    if (e.key === 'Escape' && state.activeWizard) { closePrimitiveWizard(); return; }
    const tag = (document.activeElement && document.activeElement.tagName || '').toLowerCase();
    if (tag === 'input' || tag === 'textarea' || tag === 'select' || e.ctrlKey || e.metaKey || e.altKey) return;
    if (document.querySelector('.modal-backdrop.open')) return;
    if (state.activeWorkflow !== 'model') return;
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
onState('navigate', ({ wf, sub }) => selectWorkflow(wf, sub));
onState('simCleared', () => {
  renderNetworkParams();
  renderSolverStatus({ status: 'queued', progress: 0, message: 'Idle', stages: DEFAULT_SOLVE_STAGES, elapsed_secs: 0, eta_secs: null });
});
onState('monitorsEvaluated', () => renderElementTree());

initViewport();
initConsole(resizeVisibleCanvases);
initProjectTab();
wireEvents();
updateViewportHud();
renderSolverStatus({ status: 'queued', progress: 0, message: 'Idle', stages: DEFAULT_SOLVE_STAGES, elapsed_secs: 0, eta_secs: null });
pollSystemMetrics();
setInterval(pollSystemMetrics, 1500);
connectStatusWs();
renderInspector();
updateSolveLockout();
selectWorkflow('model', 'm-editor');
logMessage('info', 'Red_Nec Studio ready (run Inspect to unlock Solve)');
