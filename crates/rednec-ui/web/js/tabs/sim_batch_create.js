import { state, getUnlockedParameters, emitState } from '../state.js';
import { logMessage } from '../console.js';
import { executeBatch } from './sim_batch_exec.js';

const MAX_SWEEP_POINTS = 500;
let nextBatchJobId = 1;

function fmtNum(v) {
  if (!Number.isFinite(v)) return '--';
  return Number(v.toPrecision(6)).toString();
}

function setInput(id, val) {
  const el = document.getElementById(id);
  if (el && Number.isFinite(val)) el.value = fmtNum(val);
}

function currentJobType() {
  return document.getElementById('batch-job-type')?.value || 'single';
}

function currentUnitLabel() {
  const type = currentJobType();
  if (type === 'freq_sweep' || type === 'sparams') return '(MHz)';
  if (type === 'param_sweep') {
    const name = document.getElementById('sw-param-name')?.value;
    const v = state.currentProject.parameters && state.currentProject.parameters[name];
    return v && v.units ? `(${v.units})` : '';
  }
  return '(MHz)';
}

function updateUnitLabels() {
  const unit = currentUnitLabel();
  document.querySelectorAll('.sw-unit-lbl').forEach(el => { el.textContent = unit; });
}

export function resolveSweepSpec() {
  const rangeMode = document.getElementById('sw-range-mode')?.value || 'start_stop';
  const spacingMode = document.getElementById('sw-spacing-mode')?.value || 'points';
  let start, stop;
  if (rangeMode === 'center_span') {
    const center = Number(document.getElementById('sw-center')?.value);
    const span = Math.abs(Number(document.getElementById('sw-span')?.value));
    start = center - span * 0.5;
    stop = center + span * 0.5;
  } else {
    start = Number(document.getElementById('sw-start')?.value);
    stop = Number(document.getElementById('sw-stop')?.value);
  }
  const span = stop - start;
  let count, step, effectiveStop;
  if (spacingMode === 'step') {
    const rawStep = Number(document.getElementById('sw-step')?.value);
    if (!Number.isFinite(start) || !Number.isFinite(stop) || !Number.isFinite(rawStep) || rawStep <= 0) {
      return { valid: false, error: 'Enter valid range bounds and a positive step size' };
    }
    if (Math.abs(span) < 1e-12) {
      return { valid: false, error: 'Sweep span must be greater than zero' };
    }
    const sign = span >= 0 ? 1 : -1;
    count = Math.max(2, Math.min(MAX_SWEEP_POINTS, Math.floor(Math.abs(span) / rawStep + 1e-9) + 1));
    step = sign * rawStep;
    effectiveStop = start + step * (count - 1);
  } else {
    const rawCount = Math.round(Number(document.getElementById('sw-count')?.value));
    if (!Number.isFinite(start) || !Number.isFinite(stop) || !Number.isFinite(rawCount) || rawCount < 2) {
      return { valid: false, error: 'Enter valid range bounds and at least 2 points' };
    }
    if (Math.abs(span) < 1e-12) {
      return { valid: false, error: 'Sweep span must be greater than zero' };
    }
    count = Math.max(2, Math.min(MAX_SWEEP_POINTS, rawCount));
    step = span / (count - 1);
    effectiveStop = stop;
  }
  return { valid: true, start, stop: effectiveStop, center: (start + effectiveStop) * 0.5, span: effectiveStop - start, count, step };
}

export function updateSweepSummary() {
  const el = document.getElementById('sw-summary');
  if (!el) return;
  const spec = resolveSweepSpec();
  if (!spec.valid) {
    el.textContent = spec.error;
    return;
  }
  const unitRaw = currentUnitLabel().replace(/[()]/g, '');
  const u = unitRaw ? ` ${unitRaw}` : '';
  el.textContent = `${fmtNum(spec.start)} → ${fmtNum(spec.stop)}${u} · ${spec.count} pts · Δ=${fmtNum(Math.abs(spec.step))}${u}`;
}

function applyRangeInputs(start, stop, count, stepOverride) {
  const safeCount = Math.max(2, Math.min(MAX_SWEEP_POINTS, Math.round(count) || 5));
  const span = stop - start;
  const step = Number.isFinite(stepOverride) && stepOverride > 0 ? stepOverride : Math.abs(span) / (safeCount - 1);
  setInput('sw-start', start);
  setInput('sw-stop', stop);
  setInput('sw-center', (start + stop) * 0.5);
  setInput('sw-span', Math.abs(span));
  const cEl = document.getElementById('sw-count');
  if (cEl) cEl.value = String(safeCount);
  setInput('sw-step', step);
  updateSweepSummary();
}

export function syncSweepFreqBounds() {
  const f = state.currentProject.frequency;
  const start = Number(f.start_mhz) || 300.0;
  const count = Math.max(2, Number(f.count) || 5);
  const rawStep = Number(f.step_mhz);
  const step = Number.isFinite(rawStep) && rawStep !== 0 ? rawStep : 5.0;
  const stop = start + step * (count - 1);
  applyRangeInputs(start, stop, count, Math.abs(step));
}

export function syncSweepParamBounds() {
  const name = document.getElementById('sw-param-name')?.value;
  const v = state.currentProject.parameters && state.currentProject.parameters[name];
  updateUnitLabels();
  if (v && v.kind === 'parameter') {
    const count = Math.max(2, Math.round(Number(document.getElementById('sw-count')?.value) || 5));
    applyRangeInputs(Number(v.min), Number(v.max), count, NaN);
  }
}

export function toggleBatchJobFields(syncValues = false) {
  const type = currentJobType();
  const showSingle = type === 'single' || type === 'monitors';
  const showSweep = type === 'freq_sweep' || type === 'param_sweep' || type === 'sparams';
  const showParamSel = type === 'param_sweep';
  const showOpt = type === 'optimize';

  const setDisp = (id, show) => { const e = document.getElementById(id); if (e) e.style.display = show ? '' : 'none'; };
  setDisp('batch-single-fields', showSingle);
  setDisp('batch-sweep-fields', showSweep);
  setDisp('sw-param-selector', showParamSel);
  setDisp('batch-opt-fields', showOpt);
  setDisp('batch-single-ff-row', type === 'single');

  updateUnitLabels();
  if (syncValues) {
    if (type === 'param_sweep') syncSweepParamBounds();
    else if (showSweep) syncSweepFreqBounds();
  } else if (showSweep) {
    updateSweepSummary();
  }
}

export function toggleRangeModeFields() {
  const rangeMode = document.getElementById('sw-range-mode')?.value || 'start_stop';
  const ss = document.getElementById('sw-range-start-stop');
  const cs = document.getElementById('sw-range-center-span');
  if (rangeMode === 'center_span') {
    const start = Number(document.getElementById('sw-start')?.value);
    const stop = Number(document.getElementById('sw-stop')?.value);
    if (Number.isFinite(start) && Number.isFinite(stop)) {
      setInput('sw-center', (start + stop) * 0.5);
      setInput('sw-span', Math.abs(stop - start));
    }
  } else {
    const center = Number(document.getElementById('sw-center')?.value);
    const span = Math.abs(Number(document.getElementById('sw-span')?.value));
    if (Number.isFinite(center) && Number.isFinite(span)) {
      setInput('sw-start', center - span * 0.5);
      setInput('sw-stop', center + span * 0.5);
    }
  }
  if (ss) ss.style.display = rangeMode === 'start_stop' ? '' : 'none';
  if (cs) cs.style.display = rangeMode === 'center_span' ? '' : 'none';
  updateSweepSummary();
}

export function toggleSpacingModeFields() {
  const spacingMode = document.getElementById('sw-spacing-mode')?.value || 'points';
  const rangeMode = document.getElementById('sw-range-mode')?.value || 'start_stop';
  const span = rangeMode === 'center_span'
    ? Math.abs(Number(document.getElementById('sw-span')?.value))
    : Math.abs(Number(document.getElementById('sw-stop')?.value) - Number(document.getElementById('sw-start')?.value));
  if (spacingMode === 'step') {
    const count = Math.max(2, Math.round(Number(document.getElementById('sw-count')?.value) || 5));
    if (Number.isFinite(span) && span > 0) setInput('sw-step', span / (count - 1));
  } else {
    const step = Number(document.getElementById('sw-step')?.value);
    if (Number.isFinite(span) && Number.isFinite(step) && step > 0) {
      const cEl = document.getElementById('sw-count');
      if (cEl) cEl.value = String(Math.max(2, Math.min(MAX_SWEEP_POINTS, Math.floor(span / step + 1e-9) + 1)));
    }
  }
  const ptEl = document.getElementById('sw-spacing-points');
  const stEl = document.getElementById('sw-spacing-step');
  if (ptEl) ptEl.style.display = spacingMode === 'points' ? '' : 'none';
  if (stEl) stEl.style.display = spacingMode === 'step' ? '' : 'none';
  updateSweepSummary();
}

export function buildBatchJobFromForm() {
  const type = currentJobType();
  const z0 = state.prefs.z0 || 50;
  if (type === 'single') {
    const freq = Number(document.getElementById('batch-single-freq')?.value) || state.currentProject.frequency.start_mhz;
    if (!Number.isFinite(freq) || freq <= 0) { logMessage('warn', 'Enter a positive solve frequency (MHz)'); return null; }
    const includeFF = document.getElementById('batch-single-ff')?.checked !== false;
    return {
      id: nextBatchJobId++,
      type: 'single',
      label: `Single Solve @ ${fmtNum(freq)} MHz`,
      detail: `${includeFF ? 'With far-field' : 'Feedpoint only'} · ${state.prefs.precision || 'strict_f64'}`,
      status: 'queued',
      config: { freq_mhz: freq, include_far_field: includeFF }
    };
  }
  if (type === 'monitors') {
    const freq = Number(document.getElementById('batch-single-freq')?.value) || state.currentProject.frequency.start_mhz;
    if (!(state.currentProject.field_monitors || []).length) {
      logMessage('warn', 'Add at least one Field Monitor under Model → Interactive Editor first');
      return null;
    }
    return {
      id: nextBatchJobId++,
      type: 'monitors',
      label: `Evaluate Field Monitors @ ${fmtNum(freq)} MHz`,
      detail: `${state.currentProject.field_monitors.length} monitor(s)`,
      status: 'queued',
      config: { freq_mhz: freq }
    };
  }
  if (type === 'freq_sweep' || type === 'sparams') {
    const spec = resolveSweepSpec();
    if (!spec.valid) { logMessage('warn', spec.error); return null; }
    if (spec.start <= 0 || spec.stop <= 0) {
      logMessage('warn', 'Frequency sweep start and stop must be positive (MHz)');
      return null;
    }
    const isSp = type === 'sparams';
    return {
      id: nextBatchJobId++,
      type,
      label: `${isSp ? 'S-Parameters' : 'Frequency Sweep'} ${fmtNum(spec.start)} → ${fmtNum(spec.stop)} MHz`,
      detail: `${spec.count} pts · Δ=${fmtNum(Math.abs(spec.step))} MHz · Z0=${z0} Ω`,
      status: 'queued',
      config: { start_mhz: spec.start, step_mhz: spec.step, count: spec.count, z0_ohm: z0 }
    };
  }
  if (type === 'param_sweep') {
    const name = document.getElementById('sw-param-name')?.value;
    if (!name) { logMessage('warn', 'Unlock a Parameter variable in Model → Variables first'); return null; }
    const spec = resolveSweepSpec();
    if (!spec.valid) { logMessage('warn', spec.error); return null; }
    const freq = state.currentProject.frequency.start_mhz;
    return {
      id: nextBatchJobId++,
      type: 'param_sweep',
      label: `Param Sweep: ${name} (${fmtNum(spec.start)} → ${fmtNum(spec.stop)})`,
      detail: `${spec.count} pts @ ${fmtNum(freq)} MHz · Z0=${z0} Ω`,
      status: 'queued',
      config: { param_name: name, start: spec.start, end: spec.stop, count: spec.count, freq_mhz: freq, z0_ohm: z0 }
    };
  }
  if (type === 'optimize') {
    const checked = Array.from(document.querySelectorAll('.opt-param-chk:checked')).map(el => el.value);
    const unlockedMap = Object.fromEntries(getUnlockedParameters().map(p => [p.name, p]));
    const bounds = checked.filter(n => unlockedMap[n]).map(n => ({
      name: n,
      min: unlockedMap[n].min,
      max: unlockedMap[n].max,
      initial: unlockedMap[n].value
    }));
    if (!bounds.length) { logMessage('warn', 'Select at least one unlocked Parameter variable to optimize'); return null; }
    const alg = document.getElementById('opt-alg')?.value || 'nelder_mead';
    const iters = Math.max(1, Number(document.getElementById('opt-iters')?.value) || 15);
    const pop = Math.max(4, Number(document.getElementById('opt-pop')?.value) || 8);
    const targetSwr = Math.max(1.0, Number(document.getElementById('opt-target-swr')?.value) || 1.5);
    const freq = state.currentProject.frequency.start_mhz;
    return {
      id: nextBatchJobId++,
      type: 'optimize',
      label: `Optimize (${alg.replace('_', ' ')})`,
      detail: `${bounds.map(b => b.name).join(', ')} · ${iters} iters · target SWR ${targetSwr}`,
      status: 'queued',
      config: {
        algorithm: alg,
        bounds,
        weights: { z0_ohm: z0, target_swr: targetSwr },
        frequencies_mhz: [freq],
        max_iterations: iters,
        population_size: pop,
        seed: 42,
        precision: state.prefs.optPrecision || 'fast_f32'
      }
    };
  }
  return null;
}

export function addCurrentJobToBatch() {
  const job = buildBatchJobFromForm();
  if (!job) return null;
  state.batchQueue.push(job);
  renderBatchQueue();
  emitState('batchChanged');
  logMessage('info', `Queued batch job: ${job.label}`);
  return job;
}

export async function addAndExecuteBatch() {
  const job = addCurrentJobToBatch();
  if (!job) return;
  emitState('navigate', { wf: 'simulate', sub: 's-batch-exec' });
  await executeBatch();
}

function moveBatchJob(idx, delta) {
  if (state.batchRunning) return;
  const ni = idx + delta;
  if (ni < 0 || ni >= state.batchQueue.length) return;
  const [item] = state.batchQueue.splice(idx, 1);
  state.batchQueue.splice(ni, 0, item);
  renderBatchQueue();
  emitState('batchChanged');
}

function removeBatchJob(id) {
  if (state.batchRunning) return;
  state.batchQueue = state.batchQueue.filter(j => j.id !== id);
  renderBatchQueue();
  emitState('batchChanged');
}

export function clearBatchQueue() {
  if (state.batchRunning) { logMessage('warn', 'Cannot clear batch while executing'); return; }
  state.batchQueue = [];
  renderBatchQueue();
  emitState('batchChanged');
  logMessage('info', 'Cleared batch queue');
}

export function renderBatchQueue() {
  const box = document.getElementById('batch-queue-list');
  const cnt = document.getElementById('batch-queue-count');
  if (cnt) cnt.textContent = `${state.batchQueue.length} job(s)`;
  if (!box) return;
  box.innerHTML = '';
  if (!state.batchQueue.length) {
    box.innerHTML = '<div class="tree-empty">No jobs queued. Configure a Single Solve, Sweep, S-Parameters, Monitors, or Optimization job on the left and click Add to Batch.</div>';
    return;
  }
  state.batchQueue.forEach((job, idx) => {
    const div = document.createElement('div');
    div.className = 'batch-item';
    const badge = `<span class="batch-badge batch-${job.status || 'queued'}">${job.status || 'queued'}</span>`;
    const main = document.createElement('div');
    main.className = 'batch-item-main';
    main.innerHTML = `<div>${badge}<strong>#${idx + 1} ${String(job.label).replace(/</g, '&lt;')}</strong></div><span class="batch-item-sub">${String(job.detail || '').replace(/</g, '&lt;')}</span>`;
    div.appendChild(main);

    const acts = document.createElement('div');
    acts.className = 'batch-item-actions';
    const mkBtn = (txt, tip, fn, disabled = false) => {
      const b = document.createElement('button');
      b.textContent = txt;
      b.title = tip;
      b.disabled = disabled || state.batchRunning;
      b.addEventListener('click', fn);
      return b;
    };
    acts.appendChild(mkBtn('↑', 'Move up', () => moveBatchJob(idx, -1), idx === 0));
    acts.appendChild(mkBtn('↓', 'Move down', () => moveBatchJob(idx, 1), idx === state.batchQueue.length - 1));
    acts.appendChild(mkBtn('×', 'Remove job', () => removeBatchJob(job.id), false));
    div.appendChild(acts);
    box.appendChild(div);
  });
}

export function refreshBatchCreationUI() {
  const sf = document.getElementById('batch-single-freq');
  if (sf) sf.value = String(state.currentProject.frequency.start_mhz || 300.0);
  const sff = document.getElementById('batch-single-ff');
  if (sff) sff.checked = state.prefs.includeFarField !== false;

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
    }
  }

  const type = currentJobType();
  if (type === 'param_sweep') syncSweepParamBounds();
  else syncSweepFreqBounds();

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
  toggleBatchJobFields(false);
  renderBatchQueue();
}

export function initSimBatchCreateTab() {
  document.getElementById('batch-job-type')?.addEventListener('change', () => toggleBatchJobFields(true));
  document.getElementById('sw-range-mode')?.addEventListener('change', toggleRangeModeFields);
  document.getElementById('sw-spacing-mode')?.addEventListener('change', toggleSpacingModeFields);
  document.getElementById('sw-param-name')?.addEventListener('change', syncSweepParamBounds);
  ['sw-start', 'sw-stop', 'sw-center', 'sw-span', 'sw-count', 'sw-step'].forEach(id => {
    document.getElementById(id)?.addEventListener('input', updateSweepSummary);
  });
  document.getElementById('btn-batch-add')?.addEventListener('click', addCurrentJobToBatch);
  document.getElementById('btn-batch-add-run')?.addEventListener('click', addAndExecuteBatch);
  document.getElementById('btn-batch-clear')?.addEventListener('click', clearBatchQueue);
  document.getElementById('btn-batch-execute')?.addEventListener('click', async () => {
    emitState('navigate', { wf: 'simulate', sub: 's-batch-exec' });
    await executeBatch();
  });
  refreshBatchCreationUI();
}
