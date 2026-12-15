import { state, pushUndo, emitState } from '../state.js';
import { logMessage } from '../console.js';

export function syncSimSettingsUI() {
  const z0El = document.getElementById('net-cfg-z0');
  if (z0El) z0El.value = String(state.prefs.z0 || 50);
  const precEl = document.getElementById('sim-precision');
  if (precEl) precEl.value = state.prefs.precision || 'strict_f64';
  const optPrecEl = document.getElementById('sim-opt-precision');
  if (optPrecEl) optPrecEl.value = state.prefs.optPrecision || 'fast_f32';
  const ffEl = document.getElementById('sim-include-ff');
  if (ffEl) ffEl.checked = state.prefs.includeFarField !== false;
}

export function updateNetworkZ0(val) {
  const z0 = Math.max(1, Number(val) || 50);
  state.prefs.z0 = z0;
  localStorage.setItem('rednec_prefs', JSON.stringify(state.prefs));
  const prefZ0 = document.getElementById('pref-z0');
  if (prefZ0) prefZ0.value = String(z0);
  const zl = document.getElementById('z0-label');
  if (zl) zl.textContent = String(z0);
  syncSimSettingsUI();
  emitState('prefsChanged');
  logMessage('info', `Network reference impedance Z0 set to ${z0} Ω`);
}

export function applyZ0ToAllPorts() {
  const z0 = Math.max(1, Number(document.getElementById('net-cfg-z0')?.value) || state.prefs.z0 || 50);
  state.prefs.z0 = z0;
  localStorage.setItem('rednec_prefs', JSON.stringify(state.prefs));
  const prefZ0 = document.getElementById('pref-z0');
  if (prefZ0) prefZ0.value = String(z0);
  const zl = document.getElementById('z0-label');
  if (zl) zl.textContent = String(z0);
  const ports = state.currentProject.ports || [];
  if (!ports.length) {
    emitState('prefsChanged');
    logMessage('warn', 'No ports defined to update');
    return;
  }
  pushUndo();
  ports.forEach(pt => { pt.z0_ohm = z0; });
  emitState('projectChanged');
  emitState('prefsChanged');
  logMessage('ok', `Applied Z0 = ${z0} Ω to ${ports.length} port(s)`);
}

function saveSolverSettings() {
  const prec = document.getElementById('sim-precision')?.value || 'strict_f64';
  const optPrec = document.getElementById('sim-opt-precision')?.value || 'fast_f32';
  const includeFF = document.getElementById('sim-include-ff')?.checked !== false;
  state.prefs.precision = prec;
  state.prefs.optPrecision = optPrec;
  state.prefs.includeFarField = includeFF;
  localStorage.setItem('rednec_prefs', JSON.stringify(state.prefs));
  const prefPrec = document.getElementById('pref-precision');
  if (prefPrec) prefPrec.value = prec;
  emitState('prefsChanged');
  logMessage('info', `Solver settings updated (precision=${prec}, far-field=${includeFF ? 'on' : 'off'})`);
}

export function initSimSettingsTab() {
  document.getElementById('net-cfg-z0')?.addEventListener('change', e => updateNetworkZ0(e.target.value));
  document.getElementById('btn-apply-z0-ports')?.addEventListener('click', applyZ0ToAllPorts);
  document.getElementById('sim-precision')?.addEventListener('change', saveSolverSettings);
  document.getElementById('sim-opt-precision')?.addEventListener('change', saveSolverSettings);
  document.getElementById('sim-include-ff')?.addEventListener('change', saveSolverSettings);
  syncSimSettingsUI();
}
