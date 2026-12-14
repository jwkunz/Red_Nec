import { state, cx, DEFAULT_SOLVE_STAGES, normalizeProject, getUnlockedParameters, updateSolveLockout, syncFreq, emitState } from './state.js';
import { logMessage } from './console.js';
import { draw } from './viewport3d.js';
import { drawPolar, drawSmith, renderNetworkParams } from './plots_net.js';

export function fmtDuration(sec) {
  if (sec === null || sec === undefined || !Number.isFinite(sec)) return '--';
  if (sec < 1.0) return `${(sec * 1000).toFixed(0)}ms`;
  if (sec < 60.0) return `${sec.toFixed(1)}s`;
  const m = Math.floor(sec / 60), s = Math.round(sec % 60);
  return `${m}m ${s}s`;
}

function setCancelBtnState(active) {
  const btn = document.getElementById('btn-cancel-job');
  if (btn) btn.disabled = !active;
}

export function renderSolverStatus(status) {
  const stages = (status.stages && status.stages.length) ? status.stages : DEFAULT_SOLVE_STAGES;
  const pct = Math.round(Math.max(0, Math.min(1, status.progress || 0)) * 100);
  const setT = (id, v) => { const e = document.getElementById(id); if (e) e.textContent = v; };
  setT('solver-stage-msg', status.message || 'Idle');
  setT('solver-pct', `${pct}%`);
  setT('solver-eta', status.status === 'completed' ? '0ms' : fmtDuration(status.eta_secs));
  setT('solver-elapsed', fmtDuration(status.elapsed_secs || 0));
  const bar = document.getElementById('solver-stage-bar');
  if (!bar) return;
  bar.innerHTML = '';
  stages.forEach(st => {
    const seg = document.createElement('div');
    seg.className = 'stage-seg';
    const p = Math.round(Math.max(0, Math.min(1, st.progress || 0)) * 100);
    const isDone = st.status === 'completed';
    const isAct = st.status === 'running';
    seg.innerHTML = `<div class="stage-track"><div class="stage-fill ${isDone ? 'done' : ''}" style="width:${p}%"></div></div><div class="stage-lbl ${isAct ? 'active' : ''}"><span>${st.label}</span><span>${p}%</span></div>`;
    bar.appendChild(seg);
  });
}

export function renderSolveReadouts() {
  const setT = (id, v) => { const e = document.getElementById(id); if (e) e.textContent = v; };
  const r = state.lastSolve;
  if (r) {
    const z = cx((r.feedpoints && r.feedpoints[0] && r.feedpoints[0].impedance) || [0, 0]);
    const z0 = state.prefs.z0 || 50;
    setT('res-z', `${z.re.toFixed(2)} ${z.im >= 0 ? '+' : '-'} j${Math.abs(z.im).toFixed(2)} Ω`);
    const denom = (z.re + z0) ** 2 + z.im ** 2 || 1e-12;
    const gr = ((z.re - z0) * (z.re + z0) + z.im * z.im) / denom;
    const gi = (2 * z0 * z.im) / denom;
    const g = Math.min(0.9999, Math.hypot(gr, gi));
    setT('res-swr', ((1 + g) / (1 - g)).toFixed(2));
    if (typeof r.input_power_watts === 'number') setT('res-pin', `${r.input_power_watts.toExponential(2)} W`);
    setT('res-backend', `${r.backend} / ${r.precision}`);
    setT('res-res', r.linear_residual.toExponential(2));
  }
  if (state.lastFarField) {
    const ff = state.lastFarField;
    setT('res-gain', `${ff.peak_gain_dbi.toFixed(2)} dBi`);
    setT('res-peak-dir', `${ff.peak_theta_deg.toFixed(0)}°, ${ff.peak_phi_deg.toFixed(0)}°`);
    setT('res-eff', `${(ff.radiation_efficiency * 100).toFixed(1)}%`);
    setT('res-prad', `${ff.radiated_power_watts.toExponential(2)} W`);
  }
}

export function populateSParamFreqSelect() {
  const fSel = document.getElementById('net-freq-idx');
  if (!fSel) return;
  fSel.innerHTML = '';
  if (!state.lastSParams || !state.lastSParams.points || !state.lastSParams.points.length) {
    const o = document.createElement('option');
    o.value = '0';
    o.textContent = '-- MHz';
    fSel.appendChild(o);
    return;
  }
  state.lastSParams.points.forEach((pt, idx) => {
    const o = document.createElement('option');
    o.value = String(idx);
    o.textContent = `${pt.frequency_mhz.toFixed(2)} MHz`;
    fSel.appendChild(o);
  });
}

export async function pollSystemMetrics() {
  try {
    const m = await (await fetch('/api/v1/system/metrics')).json();
    const cpu = Math.round(m.cpu_percent || 0);
    const gpu = Math.round(m.gpu_percent || 0);
    const ram = Math.round(m.ram_percent || 0);
    const setT = (id, v) => { const e = document.getElementById(id); if (e) e.textContent = v; };
    const setW = (id, w) => { const e = document.getElementById(id); if (e) e.style.width = w; };
    setT('cpu-pct', `${cpu}%`);
    setW('cpu-bar', `${cpu}%`);
    setT('gpu-pct', m.gpu_available ? `${gpu}%` : 'N/A');
    setW('gpu-bar', `${m.gpu_available ? gpu : 0}%`);
    setT('gpu-sub', m.gpu_name || 'CPU Fallback');
    setT('sys-gpu-name', m.gpu_available ? m.gpu_name : 'CPU Mode');
    setT('ram-pct', `${ram}%`);
    setW('ram-bar', `${ram}%`);
    const usedGb = ((m.ram_used_mb || 0) / 1024).toFixed(1);
    const totGb = ((m.ram_total_mb || 0) / 1024).toFixed(1);
    setT('ram-sub', `${usedGb} / ${totGb} GB`);
  } catch { }
}

export function connectStatusWs() {
  try {
    const proto = location.protocol === 'https:' ? 'wss:' : 'ws:';
    const ws = new WebSocket(`${proto}//${location.host}/api/v1/ws`);
    ws.onmessage = ev => {
      try {
        const msg = JSON.parse(ev.data);
        if (msg.event === 'job_progress') renderSolverStatus(msg);
      } catch { }
    };
  } catch { }
}

export async function cancelActiveJob() {
  if (!state.activeJobId) return;
  const id = state.activeJobId;
  try {
    const resp = await fetch(`/api/v1/jobs/${id}/cancel`, { method: 'POST' });
    if (resp.ok) logMessage('warn', `Cancellation requested for job ${id.slice(0, 8)}`);
  } catch (err) {
    logMessage('error', `Cancel failed: ${err.message}`);
  }
}

export async function pollJob(job_id) {
  state.activeJobId = job_id;
  setCancelBtnState(true);
  try {
    for (let k = 0; k < 200; k++) {
      const jr = await (await fetch('/api/v1/jobs/' + job_id)).json();
      renderSolverStatus(jr);
      if (jr.status === 'completed' || jr.status === 'failed' || jr.status === 'cancelled') return jr;
      await new Promise(r => setTimeout(r, 30));
    }
    return null;
  } finally {
    if (state.activeJobId === job_id) state.activeJobId = null;
    setCancelBtnState(false);
  }
}

export async function runInspect() {
  syncFreq();
  logMessage('info', 'Inspecting geometry rules...');
  const setT = (id, v) => { const e = document.getElementById(id); if (e) e.textContent = v; };
  try {
    const resp = await fetch('/api/v1/lint', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(state.currentProject) });
    if (!resp.ok) throw new Error(await resp.text());
    const lint = await resp.json();
    const errs = lint.diagnostics.filter(d => d.severity === 'error').length;
    const warns = lint.diagnostics.filter(d => d.severity === 'warning').length;
    setT('mesh-seg-count', String(lint.segment_count));
    setT('mesh-wl', `${lint.wavelength_m.toFixed(4)} m`);
    setT('mesh-diag-count', `${errs} err, ${warns} warn`);
    if (!lint.diagnostics.length || (errs === 0 && warns === 0)) {
      state.inspectPassed = true;
      updateSolveLockout();
      logMessage('ok', `Inspect passed: ${lint.segment_count} segments at ${lint.frequency_mhz.toFixed(1)} MHz (0 warnings, 0 errors — Solve unlocked)`);
    } else {
      state.inspectPassed = false;
      updateSolveLockout();
      logMessage(errs > 0 ? 'error' : 'warn', `Inspect failed (Solve locked): ${lint.segment_count} segs — ${errs} error(s), ${warns} warning(s)`);
      lint.diagnostics.forEach(d => {
        const lvl = d.severity === 'error' ? 'error' : (d.severity === 'warning' ? 'warn' : 'info');
        logMessage(lvl, `[${d.code}] ${d.message}`);
      });
    }
  } catch (err) {
    state.inspectPassed = false;
    updateSolveLockout();
    logMessage('error', `Inspect failed: ${err.message}`);
  }
}

export async function runSolve() {
  if (!state.inspectPassed) { logMessage('warn', 'Solve locked out: run Inspect with 0 warnings/errors first'); return; }
  syncFreq();
  logMessage('info', `Solving at ${state.currentProject.frequency.start_mhz} MHz...`);
  const prec = state.prefs.precision || 'strict_f64';
  const resp = await fetch('/api/v1/jobs/solve', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ project: state.currentProject, freq_mhz: state.currentProject.frequency.start_mhz, include_far_field: true, precision: prec }) });
  if (!resp.ok) {
    const errData = await resp.json().catch(() => ({ error: resp.statusText }));
    state.inspectPassed = false;
    updateSolveLockout();
    logMessage('error', errData.error || 'Solve rejected by server');
    return;
  }
  const { job_id } = await resp.json();
  const jr = await pollJob(job_id);
  if (jr && jr.status === 'completed') {
    const r = jr.output.result;
    state.lastSolve = r;
    state.lastFarField = jr.output.far_field;
    renderSolveReadouts();
    const z = cx((r.feedpoints && r.feedpoints[0] && r.feedpoints[0].impedance) || [0, 0]);
    const swr = document.getElementById('res-swr')?.textContent || '--';
    logMessage('ok', `Solve complete: Z=${z.re.toFixed(1)}${z.im >= 0 ? '+' : '-'}j${Math.abs(z.im).toFixed(1)} Ω, SWR ${swr}`);
    emitState('simUpdated');
    draw();
    drawPolar();
  } else if (jr && jr.status === 'cancelled') {
    logMessage('warn', 'Solve cancelled');
  } else if (jr && jr.status === 'failed') {
    logMessage('error', `Solve failed: ${jr.error || 'unknown error'}`);
  }
}

export async function runSweep(z0Override) {
  if (!state.inspectPassed) { logMessage('warn', 'Sweep locked out: run Inspect with 0 warnings/errors first'); return; }
  syncFreq();
  logMessage('info', `Running frequency sweep (${state.currentProject.frequency.count} pts)...`);
  const z0 = z0Override || state.prefs.z0 || 50.0;
  const resp = await fetch('/api/v1/jobs/sweep', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ project: state.currentProject, z0_ohm: z0 }) });
  if (!resp.ok) {
    const errData = await resp.json().catch(() => ({ error: resp.statusText }));
    state.inspectPassed = false;
    updateSolveLockout();
    logMessage('error', errData.error || 'Sweep rejected by server');
    return;
  }
  const { job_id } = await resp.json();
  const jr = await pollJob(job_id);
  if (jr && jr.status === 'completed') {
    state.lastSweep = jr.output.result;
    emitState('simUpdated');
    drawSmith();
    logMessage('ok', `Sweep complete (${state.lastSweep.points.length} pts)`);
  } else if (jr && jr.status === 'cancelled') {
    logMessage('warn', 'Sweep cancelled');
  } else if (jr && jr.status === 'failed') {
    logMessage('error', `Sweep failed: ${jr.error || 'unknown error'}`);
  }
}

export async function runParameterSweep(paramName, start, end, count, z0Override) {
  if (!state.inspectPassed) { logMessage('warn', 'Parameter sweep locked out: run Inspect with 0 warnings/errors first'); return; }
  syncFreq();
  logMessage('info', `Sweeping parameter ${paramName} (${count} pts)...`);
  const z0 = z0Override || state.prefs.z0 || 50.0;
  const resp = await fetch('/api/v1/jobs/param-sweep', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ project: state.currentProject, param_name: paramName, start, end, count, freq_mhz: state.currentProject.frequency.start_mhz, z0_ohm: z0 }) });
  if (!resp.ok) {
    const errData = await resp.json().catch(() => ({ error: resp.statusText }));
    logMessage('error', errData.error || 'Parameter sweep rejected by server');
    return;
  }
  const { job_id } = await resp.json();
  const jr = await pollJob(job_id);
  if (jr && jr.status === 'completed') {
    state.lastSweep = jr.output.result;
    emitState('simUpdated');
    drawSmith();
    const best = state.lastSweep.points.reduce((a, b) => a.swr < b.swr ? a : b);
    logMessage('ok', `Parameter sweep complete (${state.lastSweep.points.length} pts, min SWR ${best.swr.toFixed(2)} at ${paramName}=${best.param_value.toFixed(4)})`);
  } else if (jr && jr.status === 'cancelled') {
    logMessage('warn', 'Parameter sweep cancelled');
  } else if (jr && jr.status === 'failed') {
    logMessage('error', `Parameter sweep failed: ${jr.error || 'unknown error'}`);
  }
}

export async function runSParams() {
  if (!state.inspectPassed) { logMessage('warn', 'S-parameter extraction locked out: run Inspect with 0 warnings/errors first'); return; }
  const nPorts = (state.currentProject.ports || []).length || (state.currentProject.excitations || []).filter(e => e.type === 'voltage_source' || e.type === 'current_slope_source').length;
  if (!nPorts) { logMessage('warn', 'Add at least one Port under Boundary Conditions \\ Ports first'); return; }
  syncFreq();
  logMessage('info', `Extracting ${nPorts}-port S-parameter matrix...`);
  const resp = await fetch('/api/v1/jobs/sparams', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ project: state.currentProject }) });
  if (!resp.ok) {
    const errData = await resp.json().catch(() => ({ error: resp.statusText }));
    logMessage('error', errData.error || 'S-parameter job rejected');
    return;
  }
  const { job_id } = await resp.json();
  const jr = await pollJob(job_id);
  if (jr && jr.status === 'completed') {
    const res = jr.output.result;
    state.lastSParams = res;
    state.lastTouchstone = jr.output.touchstone;
    state.selectedNetCell = [0, 0];
    const n = res.n_ports;
    populateSParamFreqSelect();
    renderNetworkParams();
    if (res.points.length) {
      state.lastSweep = {
        z0_ohm: res.z0_ohms[0] || 50,
        points: res.points.map(p => {
          const s = cx(p.s_matrix[0]);
          const m = Math.min(0.9999, Math.hypot(s.re, s.im));
          return { frequency_mhz: p.frequency_mhz, gamma: p.s_matrix[0], swr: (1 + m) / (1 - m) };
        })
      };
      drawSmith();
      const s11 = cx(res.points[0].s_matrix[0]);
      const s11Db = (20 * Math.log10(Math.max(1e-9, Math.hypot(s11.re, s11.im)))).toFixed(2);
      let msg = `${n}-port S-params extracted (${res.points.length} freqs): S11=${s11Db} dB`;
      if (n >= 2) { const s21 = cx(res.points[0].s_matrix[n]); const s21Db = (20 * Math.log10(Math.max(1e-9, Math.hypot(s21.re, s21.im)))).toFixed(2); msg += `, S21=${s21Db} dB`; }
      logMessage('ok', msg);
    }
    emitState('simUpdated');
  } else if (jr && jr.status === 'cancelled') {
    logMessage('warn', 'S-parameter extraction cancelled');
  } else if (jr && jr.status === 'failed') {
    logMessage('error', `S-parameter extraction failed: ${jr.error || 'unknown error'}`);
  }
}

export async function runOptimize(configOverride) {
  let config = configOverride;
  if (!config) {
    const unlocked = getUnlockedParameters();
    if (!unlocked.length) { logMessage('warn', 'Unlock at least one Parameter variable to optimize'); return; }
    const bounds = unlocked.map(p => ({ name: p.name, min: p.min, max: p.max, initial: p.value }));
    config = { algorithm: 'nelder_mead', bounds, frequencies_mhz: [state.currentProject.frequency.start_mhz], max_iterations: 15, population_size: 8, seed: 42, precision: 'fast_f32' };
  }
  syncFreq();
  logMessage('info', `Optimizing ${config.bounds.map(b => b.name).join(', ')} (${config.algorithm})...`);
  const { job_id } = await (await fetch('/api/v1/jobs/optimize', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ project: state.currentProject, config }) })).json();
  const jr = await pollJob(job_id);
  if (jr && jr.status === 'completed') {
    const res = jr.output.result;
    state.currentProject = normalizeProject(res.best_project);
    emitState('projectChanged');
    const summary = Object.entries(res.best_params).map(([k, v]) => `${k}=${Number(v).toFixed(4)}`).join(', ');
    logMessage('ok', `Optimized ${summary} (SWR ${res.best_swr.toFixed(2)})`);
  } else if (jr && jr.status === 'cancelled') {
    logMessage('warn', 'Optimization cancelled');
  } else if (jr && jr.status === 'failed') {
    logMessage('error', `Optimize failed: ${jr.error || 'unknown error'}`);
  }
}

export async function toggleNearField() {
  if (!document.getElementById('toggle-nf')?.checked) { draw(); return; }
  syncFreq();
  logMessage('info', 'Computing near-field slice...');
  state.lastNearField = await (await fetch('/api/v1/near-field', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ project: state.currentProject, freq_mhz: state.currentProject.frequency.start_mhz }) })).json();
  logMessage('ok', `Near-field slice ready (${state.lastNearField.length} pts)`);
  draw();
}

export async function runMonitors() {
  if (!(state.currentProject.field_monitors || []).length) { logMessage('warn', 'Add at least one Field Monitor under Boundary Conditions \\ Field Monitors first'); return; }
  syncFreq();
  logMessage('info', `Evaluating ${state.currentProject.field_monitors.length} field monitor(s)...`);
  const resp = await fetch('/api/v1/monitors/evaluate', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ project: state.currentProject, freq_mhz: state.currentProject.frequency.start_mhz }) });
  if (!resp.ok) { logMessage('error', `Monitor evaluation failed: ${await resp.text()}`); return; }
  state.monitorResults = await resp.json();
  state.monitorResults.forEach((entry, idx) => {
    if (state.monitorVisible[idx] === undefined) state.monitorVisible[idx] = true;
    const o = entry.output;
    if (o.kind === 'near_field_slice' || o.kind === 'near_field_box') logMessage('ok', `Monitor '${o.name}': max E=${o.max_e_v_per_m.toFixed(2)} V/m, max S=${o.max_power_density_w_per_m2.toFixed(2)} W/m² (${o.exceeding_exposure_count} pts >= limit)`);
    else if (o.kind === 'near_field_point') logMessage('ok', `Probe '${o.name}': |E|=${o.point.e_mag_v_per_m.toFixed(3)} V/m, |H|=${o.point.h_mag_a_per_m.toExponential(2)} A/m`);
    else if (o.kind === 'far_field_cut' || o.kind === 'far_field_sphere') { state.lastFarField = o.grid; renderSolveReadouts(); drawPolar(); logMessage('ok', `Monitor '${o.name}': peak gain ${o.grid.peak_gain_dbi.toFixed(2)} dBi`); }
    else if (o.kind === 'rcs') logMessage('ok', `RCS '${o.name}': peak ${o.peak_rcs_dbsm.toFixed(2)} dBsm (${o.angles_deg.length} angles)`);
    else if (o.kind === 'current') logMessage('ok', `Current '${o.name}': ${o.segments.length} segs, max |I|=${o.max_current_amps.toExponential(3)} A`);
  });
  emitState('monitorsEvaluated');
  emitState('simUpdated');
  draw();
}
