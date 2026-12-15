import { state, WORKFLOW_SUBTABS, DEFAULT_SOLVE_STAGES, onState, updateSolveLockout, undoEdit, redoEdit } from './state.js';
import { initConsole, logMessage } from './console.js';
import { initViewport, resizeViewport, draw, resetCamera, updateViewportHud } from './viewport3d.js';
import { renderSolverStatus, runInspect, runSolve, runSParams, runMonitors } from './api.js';
import { closeModals, openModal } from './files.js';
import { initProjectTab, addRecent, triggerFileOpen } from './tabs/project.js';
import { initModelNecTab, syncNecFromProject } from './tabs/model_nec.js';
import { initModelVarsTab, renderVariablesPanel } from './tabs/model_vars.js';
import { initModelEditorTab, renderElementTree, openPrimitiveWizard } from './tabs/model_editor.js';
import { initSimMeshTab, syncMeshTabUI } from './tabs/sim_mesh.js';
import { initSimSettingsTab, syncSimSettingsUI } from './tabs/sim_settings.js';
import { initSimBatchCreateTab, refreshBatchCreationUI, renderBatchQueue } from './tabs/sim_batch_create.js';
import { initSimBatchExecTab, renderBatchExecutionLog, drawConvergencePlot } from './tabs/sim_batch_exec.js';
import { initSimIoPostTab, refreshBundleSummary, renderPostMonitors } from './tabs/sim_io_post.js';
import { renderCalculations } from './tabs/vis_calc.js';
import { initVis3dTab, renderOverlayMonitorToggles } from './tabs/vis_3d.js';
import { initVisNetworkTab, renderNetworkParams, exportTouchstoneSnp } from './tabs/vis_network.js';
import { initPlotBuilder, renderPlotBuilder } from './plots/builder.js';

function resizeVisibleCanvases() {
  resizeViewport();
  if (state.activeWorkflow === 'simulate' && state.activeSubtab.simulate === 's-batch-exec') {
    drawConvergencePlot();
  }
  if (state.activeWorkflow === 'visualize' && state.activeSubtab.visualize === 'v-plots') {
    renderPlotBuilder();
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
  document.getElementById('model-tab-actions')?.classList.toggle('hidden', wf !== 'model');
  const showViewport = (wf === 'model') || (wf === 'visualize' && subId === 'v-3d');
  document.getElementById('left-pane')?.classList.toggle('hidden', !showViewport);
  document.getElementById('pane-viewport')?.classList.toggle('hidden', !showViewport);
  document.getElementById('full-pane')?.classList.toggle('hidden', showViewport);
  document.querySelectorAll('.sub-view').forEach(el => el.classList.add('hidden'));
  const target = document.getElementById('view-' + subId);
  if (target) target.classList.remove('hidden');
  if (subId === 'm-nec-write') syncNecFromProject();
  if (subId === 's-mesh') syncMeshTabUI();
  if (subId === 's-settings') syncSimSettingsUI();
  if (subId === 's-batch-create') refreshBatchCreationUI();
  if (subId === 's-batch-exec') {
    renderBatchExecutionLog();
    requestAnimationFrame(() => drawConvergencePlot());
  }
  if (subId === 's-io') refreshBundleSummary();
  if (subId === 's-post') renderPostMonitors();
  if (subId === 'v-calc') renderCalculations();
  if (subId === 'v-3d') renderOverlayMonitorToggles();
  if (subId === 'v-plots') requestAnimationFrame(() => renderPlotBuilder());
  if (subId === 'v-network') requestAnimationFrame(() => renderNetworkParams());
  if (showViewport) requestAnimationFrame(() => resizeViewport());
}

function renderInspector() {
  const badge = document.getElementById('project-name-badge');
  if (badge) badge.textContent = state.currentProject.name || 'Untitled';
  const pmn = document.getElementById('pm-proj-name');
  if (pmn) pmn.value = state.currentProject.name || 'Untitled';
  syncMeshTabUI();
  syncSimSettingsUI();
  renderVariablesPanel();
  renderElementTree();
  refreshBatchCreationUI();
}

function handleAction(action) {
  if (action === 'file-open') triggerFileOpen();
  else if (action === 'undo') undoEdit();
  else if (action === 'redo') redoEdit();
  else if (action === 'inspect') runInspect();
  else if (action === 'solve') runSolve();
  else if (action === 'sparams') runSParams();
  else if (action === 'monitors') runMonitors();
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

  window.addEventListener('resize', resizeVisibleCanvases);
}

onState('projectChanged', () => {
  renderInspector();
  if (state.activeWorkflow === 'model' && state.activeSubtab.model === 'm-nec-write') {
    syncNecFromProject();
  }
  draw();
  if (state.activeWorkflow === 'visualize' && state.activeSubtab.visualize === 'v-plots') {
    renderPlotBuilder();
  }
});
onState('variablesChanged', () => refreshBatchCreationUI());
onState('freqChanged', () => refreshBatchCreationUI());
onState('batchChanged', () => {
  renderBatchQueue();
  renderBatchExecutionLog();
  drawConvergencePlot();
});
onState('optimizerUpdated', () => {
  drawConvergencePlot();
});
onState('prefsChanged', () => {
  syncSimSettingsUI();
  renderCalculations();
  if (state.activeWorkflow === 'visualize' && state.activeSubtab.visualize === 'v-plots') {
    renderPlotBuilder();
  }
});
onState('projectLoaded', proj => addRecent(proj));
onState('navigate', ({ wf, sub }) => selectWorkflow(wf, sub));
onState('simCleared', () => {
  renderCalculations();
  renderNetworkParams();
  renderOverlayMonitorToggles();
  refreshBundleSummary();
  renderPostMonitors();
  renderPlotBuilder();
  drawConvergencePlot();
  renderSolverStatus({ status: 'queued', progress: 0, message: 'Idle', stages: DEFAULT_SOLVE_STAGES, elapsed_secs: 0, eta_secs: null });
});
onState('simUpdated', () => {
  renderCalculations();
  refreshBundleSummary();
  renderPostMonitors();
  renderOverlayMonitorToggles();
  renderNetworkParams();
  renderPlotBuilder();
});
onState('monitorsEvaluated', () => {
  renderElementTree();
  renderPostMonitors();
  renderOverlayMonitorToggles();
});

initViewport();
initConsole(resizeVisibleCanvases);
initProjectTab();
initModelNecTab();
initModelVarsTab();
initModelEditorTab();
initSimMeshTab();
initSimSettingsTab();
initSimBatchCreateTab();
initSimBatchExecTab();
initSimIoPostTab();
initVis3dTab();
initVisNetworkTab();
initPlotBuilder();
wireEvents();
updateViewportHud();
renderInspector();
renderCalculations();
updateSolveLockout();
selectWorkflow('model', 'm-editor');
logMessage('info', 'Red_Nec Studio ready (run Inspect to unlock Solve)');
