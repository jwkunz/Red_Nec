import { state, pushUndo, invalidateInspect, syncFreq, emitState } from '../state.js';
import { draw } from '../viewport3d.js';
import { logMessage } from '../console.js';

export function syncMeshTabUI() {
  const p = state.currentProject;
  const fi = document.getElementById('freq-input');
  const si = document.getElementById('step-input');
  const ci = document.getElementById('count-input');
  if (fi) fi.value = p.frequency.start_mhz;
  if (si) si.value = p.frequency.step_mhz;
  if (ci) ci.value = p.frequency.count;

  const g = p.ground || { type: 'free_space' };
  const gt = document.getElementById('mesh-ground-type');
  if (gt) gt.value = g.type || 'free_space';
  const eps = document.getElementById('mesh-eps-r');
  if (eps && g.eps_r !== undefined) eps.value = g.eps_r;
  const sig = document.getElementById('mesh-sigma');
  if (sig && g.sigma_s_per_m !== undefined) sig.value = g.sigma_s_per_m;
  const gp = document.getElementById('mesh-ground-params');
  if (gp) {
    const needsParams = g.type === 'sommerfeld_norton' || g.type === 'reflection_coefficient';
    gp.style.display = needsParams ? '' : 'none';
  }
  const ek = document.getElementById('mesh-ek');
  if (ek) ek.checked = !!p.extended_kernel;
}

export function applyGroundSettings() {
  const gt = document.getElementById('mesh-ground-type')?.value || 'free_space';
  const eps = Number(document.getElementById('mesh-eps-r')?.value) || 13.0;
  const sig = Number(document.getElementById('mesh-sigma')?.value) || 0.005;
  pushUndo();
  if (gt === 'free_space') state.currentProject.ground = { type: 'free_space' };
  else if (gt === 'perfect') state.currentProject.ground = { type: 'perfect' };
  else if (gt === 'sommerfeld_norton') state.currentProject.ground = { type: 'sommerfeld_norton', eps_r: eps, sigma_s_per_m: sig };
  else state.currentProject.ground = { type: 'reflection_coefficient', eps_r: eps, sigma_s_per_m: sig };
  syncMeshTabUI();
  emitState('projectChanged');
  draw();
  logMessage('info', `Ground model set to ${gt}`);
}

export function initSimMeshTab() {
  ['freq-input', 'step-input', 'count-input'].forEach(id => {
    document.getElementById(id)?.addEventListener('change', () => {
      syncFreq();
      invalidateInspect();
      emitState('freqChanged');
      draw();
    });
  });
  document.getElementById('mesh-ground-type')?.addEventListener('change', applyGroundSettings);
  document.getElementById('mesh-eps-r')?.addEventListener('change', applyGroundSettings);
  document.getElementById('mesh-sigma')?.addEventListener('change', applyGroundSettings);
  document.getElementById('mesh-ek')?.addEventListener('change', e => {
    pushUndo();
    state.currentProject.extended_kernel = !!e.target.checked;
    invalidateInspect();
    logMessage('info', `Extended thin-wire kernel (EK) ${state.currentProject.extended_kernel ? 'enabled' : 'disabled'}`);
  });
  syncMeshTabUI();
}
