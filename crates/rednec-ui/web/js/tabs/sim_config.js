import { state, getUnlockedParameters, emitState } from '../state.js';
import { logMessage } from '../console.js';
import { runSweep, runParameterSweep, runOptimize } from '../api.js';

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
    const ps = document.getElementById('sw-pstart');
    const pe = document.getElementById('sw-pend');
    if (ps) ps.value = v.min;
    if (pe) pe.value = v.max;
  }
}

export function refreshConfigRunSelectors() {
  const swStart = document.getElementById('sw-start');
  if (swStart) swStart.value = state.currentProject.frequency.start_mhz;
  const swStep = document.getElementById('sw-step');
  if (swStep) swStep.value = state.currentProject.frequency.step_mhz;
  const swCount = document.getElementById('sw-count');
  if (swCount) swCount.value = Math.max(2, state.currentProject.frequency.count);
  const swZ0 = document.getElementById('sw-z0');
  if (swZ0) swZ0.value = state.prefs.z0;

  const sel = document.getElementById('sw-param-name');
  const unlocked = getUnlockedParameters();
  if (sel) {
    const prev = sel.value;
    sel.innerHTML = '';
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
        if (p.name === prev) o.selected = true;
        sel.appendChild(o);
      });
      syncSweepParamBounds();
    }
  }

  const box = document.getElementById('opt-unlocked-list');
  if (box) {
    box.innerHTML = '';
    if (!unlocked.length) {
      box.innerHTML = '<div class="tree-empty">Unlock a Parameter in Model &rarr; Variables first</div>';
    } else {
      unlocked.forEach(p => {
        const row = document.createElement('label');
        row.style.cssText = 'display:flex;justify-content:space-between;align-items:center;padding:3px 2px;margin:0;cursor:pointer;';
        row.innerHTML = `<span><input type="checkbox" class="opt-param-chk" value="${p.name}" checked/> <strong>${p.name}</strong></span><span style="color:var(--text-muted);font-family:monospace">[${p.min} .. ${p.max}]${p.units ? ' ' + p.units : ''}</span>`;
        box.appendChild(row);
      });
    }
  }
  toggleSweepModeFields();
}

export async function confirmRunSweep() {
  const mode = document.getElementById('sw-mode')?.value || 'frequency';
  const count = Math.max(2, Number(document.getElementById('sw-count')?.value) || 5);
  const z0 = Math.max(1, Number(document.getElementById('sw-z0')?.value) || state.prefs.z0);
  if (mode === 'parameter') {
    const name = document.getElementById('sw-param-name')?.value;
    if (!name) { logMessage('warn', 'Unlock a parameter variable first to run a parameter sweep'); return; }
    const start = Number(document.getElementById('sw-pstart')?.value);
    const end = Number(document.getElementById('sw-pend')?.value);
    await runParameterSweep(name, start, end, count, z0);
  } else {
    state.currentProject.frequency.start_mhz = Number(document.getElementById('sw-start')?.value) || 300.0;
    state.currentProject.frequency.step_mhz = Number(document.getElementById('sw-step')?.value) || 5.0;
    state.currentProject.frequency.count = count;
    emitState('projectChanged');
    await runSweep(z0);
  }
}

export async function confirmRunOptimize() {
  const checked = Array.from(document.querySelectorAll('.opt-param-chk:checked')).map(el => el.value);
  const unlockedMap = Object.fromEntries(getUnlockedParameters().map(p => [p.name, p]));
  const bounds = checked.filter(n => unlockedMap[n]).map(n => ({ name: n, min: unlockedMap[n].min, max: unlockedMap[n].max, initial: unlockedMap[n].value }));
  if (!bounds.length) { logMessage('warn', 'Select at least one unlocked Parameter variable to optimize'); return; }
  const alg = document.getElementById('opt-alg')?.value || 'nelder_mead';
  const iters = Math.max(1, Number(document.getElementById('opt-iters')?.value) || 15);
  const pop = Math.max(4, Number(document.getElementById('opt-pop')?.value) || 8);
  await runOptimize({
    algorithm: alg,
    bounds,
    frequencies_mhz: [state.currentProject.frequency.start_mhz],
    max_iterations: iters,
    population_size: pop,
    seed: 42,
    precision: 'fast_f32'
  });
}

export function initSimConfigTab() {
  document.getElementById('sw-mode')?.addEventListener('change', toggleSweepModeFields);
  document.getElementById('sw-param-name')?.addEventListener('change', syncSweepParamBounds);
  document.getElementById('btn-sweep')?.addEventListener('click', confirmRunSweep);
  document.getElementById('btn-confirm-optimize')?.addEventListener('click', confirmRunOptimize);
  refreshConfigRunSelectors();
}
