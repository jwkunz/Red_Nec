import { state, syncFreq, getUnlockedParameters, emitState } from './state.js';
import { logMessage } from './console.js';
import { runSweep, runParameterSweep, runOptimize } from './api.js';

export function closeModals() {
  document.querySelectorAll('.modal-backdrop.open').forEach(el => el.classList.remove('open'));
}

export function openModal(id) {
  closeModals();
  const el = document.getElementById(id);
  if (el) el.classList.add('open');
}

export function toggleSweepModeFields() {
  const mode = document.getElementById('sw-mode')?.value || 'frequency';
  const ff = document.getElementById('sw-freq-fields');
  const pf = document.getElementById('sw-param-fields');
  if (ff) ff.style.display = mode === 'frequency' ? '' : 'none';
  if (pf) pf.style.display = mode === 'parameter' ? '' : 'none';
}

export function syncSweepParamBounds() {
  const name = document.getElementById('sw-param-name')?.value;
  const v = state.currentProject.parameters && state.currentProject.parameters[name];
  if (v && v.kind === 'parameter') {
    document.getElementById('sw-pstart').value = v.min;
    document.getElementById('sw-pend').value = v.max;
  }
}

export function openSweepModal() {
  syncFreq();
  document.getElementById('sw-start').value = state.currentProject.frequency.start_mhz;
  document.getElementById('sw-step').value = state.currentProject.frequency.step_mhz;
  document.getElementById('sw-count').value = Math.max(2, state.currentProject.frequency.count);
  document.getElementById('sw-z0').value = state.prefs.z0;
  const sel = document.getElementById('sw-param-name');
  sel.innerHTML = '';
  const unlocked = getUnlockedParameters();
  if (!unlocked.length) {
    const o = document.createElement('option');
    o.value = '';
    o.textContent = '(No unlocked parameters)';
    sel.appendChild(o);
  } else {
    unlocked.forEach(p => {
      const o = document.createElement('option');
      o.value = p.name;
      o.textContent = `${p.name} [${p.min} .. ${p.max}]${p.units ? ' ' + p.units : ''}`;
      sel.appendChild(o);
    });
    syncSweepParamBounds();
  }
  toggleSweepModeFields();
  openModal('modal-sweep');
}

export async function confirmRunSweep() {
  const mode = document.getElementById('sw-mode').value;
  const count = Math.max(2, Number(document.getElementById('sw-count').value) || 5);
  const z0 = Math.max(1, Number(document.getElementById('sw-z0').value) || state.prefs.z0);
  if (mode === 'parameter') {
    const name = document.getElementById('sw-param-name').value;
    if (!name) { closeModals(); logMessage('warn', 'Unlock a parameter variable first to run a parameter sweep'); return; }
    const start = Number(document.getElementById('sw-pstart').value);
    const end = Number(document.getElementById('sw-pend').value);
    closeModals();
    await runParameterSweep(name, start, end, count, z0);
  } else {
    state.currentProject.frequency.start_mhz = Number(document.getElementById('sw-start').value) || 300.0;
    state.currentProject.frequency.step_mhz = Number(document.getElementById('sw-step').value) || 5.0;
    state.currentProject.frequency.count = count;
    emitState('projectChanged');
    closeModals();
    await runSweep(z0);
  }
}

export function openOptimizeModal() {
  const box = document.getElementById('opt-unlocked-list');
  box.innerHTML = '';
  const unlocked = getUnlockedParameters();
  if (!unlocked.length) {
    box.innerHTML = '<div style="color:var(--text-muted);padding:4px;">No unlocked Parameter variables available. Unlock a parameter in Model &rarr; Variables first.</div>';
  } else {
    unlocked.forEach(p => {
      const row = document.createElement('label');
      row.style.cssText = 'display:flex;justify-content:space-between;align-items:center;padding:3px 2px;margin:0;cursor:pointer;';
      row.innerHTML = `<span><input type="checkbox" class="opt-param-chk" value="${p.name}" checked/> <strong>${p.name}</strong></span><span style="color:var(--text-muted);font-family:monospace">[${p.min} .. ${p.max}]${p.units ? ' ' + p.units : ''}</span>`;
      box.appendChild(row);
    });
  }
  openModal('modal-optimize');
}

export async function confirmRunOptimize() {
  const checked = Array.from(document.querySelectorAll('.opt-param-chk:checked')).map(el => el.value);
  const unlockedMap = Object.fromEntries(getUnlockedParameters().map(p => [p.name, p]));
  const bounds = checked.filter(n => unlockedMap[n]).map(n => ({ name: n, min: unlockedMap[n].min, max: unlockedMap[n].max, initial: unlockedMap[n].value }));
  if (!bounds.length) { closeModals(); logMessage('warn', 'Select at least one unlocked Parameter variable to optimize'); return; }
  const alg = document.getElementById('opt-alg').value;
  const iters = Math.max(1, Number(document.getElementById('opt-iters').value) || 15);
  const pop = Math.max(4, Number(document.getElementById('opt-pop').value) || 8);
  closeModals();
  await runOptimize({ algorithm: alg, bounds, frequencies_mhz: [state.currentProject.frequency.start_mhz], max_iterations: iters, population_size: pop, seed: 42, precision: 'fast_f32' });
}
