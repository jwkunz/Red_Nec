import { state, cx, normalizeProject, emitState } from '../state.js';
import { logMessage, downloadBlob } from '../console.js';
import { renderSolveReadouts, populateSParamFreqSelect } from '../api.js';
import { exportTouchstoneSnp } from './vis_network.js';

export function refreshBundleSummary() {
  const setT = (id, v) => { const el = document.getElementById(id); if (el) el.textContent = v; };
  setT('io-has-solve', state.lastSolve ? `${state.lastSolve.frequency_mhz} MHz (${state.lastSolve.segment_count} segs)` : 'None');
  setT('io-has-sweep', state.lastSweep && state.lastSweep.points ? `${state.lastSweep.points.length} pts` : 'None');
  setT('io-has-sparams', state.lastSParams ? `${state.lastSParams.n_ports}-port (${state.lastSParams.points.length} freqs)` : 'None');
  setT('io-has-monitors', String((state.monitorResults || []).length));
}

export function saveResultBundle() {
  const bundle = {
    schema_version: 1,
    saved_at: new Date().toISOString(),
    project: state.currentProject,
    solve: state.lastSolve,
    far_field: state.lastFarField,
    sweep: state.lastSweep,
    sparams: state.lastSParams,
    touchstone: state.lastTouchstone,
    optimization: state.lastOptimization,
    monitors: state.monitorResults
  };
  const fname = `${(state.currentProject.name || 'rednec').replace(/[^a-zA-Z0-9_-]/g, '_')}_results.json`;
  downloadBlob(fname, JSON.stringify(bundle, null, 2), 'application/json');
  logMessage('ok', `Saved results bundle ${fname}`);
}

export async function handleBundleLoad(ev) {
  const file = ev.target.files && ev.target.files[0];
  if (!file) return;
  try {
    const b = JSON.parse(await file.text());
    if (!b || typeof b !== 'object' || (!b.project && !b.solve && !b.sweep && !b.sparams && !b.monitors)) {
      throw new Error('Unrecognized simulation result bundle JSON');
    }
    if (b.project) state.currentProject = normalizeProject(b.project);
    state.lastSolve = b.solve || null;
    state.lastFarField = b.far_field || null;
    state.lastSweep = b.sweep || null;
    state.lastSParams = b.sparams || null;
    state.lastTouchstone = b.touchstone || null;
    state.lastOptimization = b.optimization || null;
    state.optConvergence = (b.optimization && Array.isArray(b.optimization.history)) ? b.optimization.history : [];
    state.monitorResults = Array.isArray(b.monitors) ? b.monitors : [];
    state.monitorVisible = {};
    state.monitorResults.forEach((_, idx) => { state.monitorVisible[idx] = true; });
    state.selectedNetCell = [0, 0];
    populateSParamFreqSelect();
    renderSolveReadouts();
    refreshBundleSummary();
    renderPostMonitors();
    emitState('projectChanged');
    emitState('simUpdated');
    logMessage('ok', `Loaded results bundle ${file.name}`);
  } catch (err) {
    logMessage('error', `Bundle load failed: ${err.message}`);
  }
  ev.target.value = '';
}

export function renderPostMonitors() {
  const box = document.getElementById('post-monitor-list');
  if (!box) return;
  box.innerHTML = '';
  if (!state.monitorResults.length) {
    box.innerHTML = '<div class="tree-empty">No monitors evaluated yet</div>';
    return;
  }
  state.monitorResults.forEach(entry => {
    const o = entry.output;
    const div = document.createElement('div');
    div.className = 'wire-item';
    const main = document.createElement('div');
    main.className = 'wire-item-main';
    main.innerHTML = `<strong>${String(o.name || 'Monitor').replace(/</g, '&lt;')}</strong><span class="wire-item-sub">${o.kind}</span>`;
    const csvBtn = document.createElement('button');
    csvBtn.textContent = 'CSV';
    csvBtn.addEventListener('click', () => downloadBlob(`${(o.name || 'monitor').replace(/[^a-zA-Z0-9_-]/g, '_')}.csv`, entry.csv || '', 'text/csv'));
    const jsonBtn = document.createElement('button');
    jsonBtn.textContent = 'JSON';
    jsonBtn.addEventListener('click', () => downloadBlob(`${(o.name || 'monitor').replace(/[^a-zA-Z0-9_-]/g, '_')}.json`, JSON.stringify(o, null, 2), 'application/json'));
    div.appendChild(main);
    div.appendChild(csvBtn);
    div.appendChild(jsonBtn);
    box.appendChild(div);
  });
}

export function exportSweepCsv() {
  if (!state.lastSweep || !state.lastSweep.points || !state.lastSweep.points.length) {
    logMessage('warn', 'No sweep data to export');
    return;
  }
  let csv = 'x,r_ohm,x_ohm,swr,gamma_re,gamma_im\n';
  state.lastSweep.points.forEach(p => {
    const x = p.param_value !== undefined ? p.param_value : p.frequency_mhz;
    const z = cx(p.feedpoint_impedance || [0, 0]);
    const gm = cx(p.gamma || [0, 0]);
    csv += `${x},${z.re},${z.im},${p.swr ?? ''},${gm.re},${gm.im}\n`;
  });
  downloadBlob('rednec_sweep.csv', csv, 'text/csv');
  logMessage('ok', 'Exported rednec_sweep.csv');
}

export function exportFarFieldCsv() {
  if (!state.lastFarField || !state.lastFarField.points || !state.lastFarField.points.length) {
    logMessage('warn', 'No far-field data to export');
    return;
  }
  let csv = 'theta_deg,phi_deg,gain_total_dbi\n';
  state.lastFarField.points.forEach(p => {
    csv += `${p.theta_deg},${p.phi_deg},${p.gain_total_dbi}\n`;
  });
  downloadBlob('rednec_far_field.csv', csv, 'text/csv');
  logMessage('ok', 'Exported rednec_far_field.csv');
}

export function initSimIoPostTab() {
  document.getElementById('btn-bundle-save')?.addEventListener('click', saveResultBundle);
  document.getElementById('btn-bundle-load')?.addEventListener('click', () => {
    document.getElementById('bundle-open-input')?.click();
  });
  document.getElementById('bundle-open-input')?.addEventListener('change', handleBundleLoad);
  document.getElementById('btn-post-snp')?.addEventListener('click', exportTouchstoneSnp);
  document.getElementById('btn-post-sweep-csv')?.addEventListener('click', exportSweepCsv);
  document.getElementById('btn-post-ff-csv')?.addEventListener('click', exportFarFieldCsv);
  refreshBundleSummary();
  renderPostMonitors();
}
