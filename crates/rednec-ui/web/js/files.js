import { state, syncFreq, getUnlockedParameters, loadProjectState, emitState } from './state.js';
import { logMessage, downloadBlob } from './console.js';
import { draw, updateViewportHud } from './viewport3d.js';
import { runSweep, runParameterSweep, runOptimize } from './api.js';

export function closeMenus() {
  document.querySelectorAll('.menu-item.open').forEach(el => el.classList.remove('open'));
}

export function toggleMenu(name) {
  const item = document.querySelector(`.menu-item[data-menu="${name}"]`);
  const wasOpen = item && item.classList.contains('open');
  closeMenus();
  if (item && !wasOpen) item.classList.add('open');
}

export function closeModals() {
  document.querySelectorAll('.modal-backdrop.open').forEach(el => el.classList.remove('open'));
}

export function openModal(id) {
  closeMenus();
  closeModals();
  const el = document.getElementById(id);
  if (el) el.classList.add('open');
}

export function getRecents() {
  try { return JSON.parse(localStorage.getItem('rednec_recents') || '[]'); } catch { return []; }
}

export function addRecent(proj) {
  const recents = getRecents().filter(r => r.name !== proj.name);
  recents.unshift({ name: proj.name || 'Untitled', savedAt: new Date().toISOString(), project: proj });
  localStorage.setItem('rednec_recents', JSON.stringify(recents.slice(0, 8)));
  renderRecentsMenu();
}

export function renderRecentsMenu() {
  const box = document.getElementById('menu-recents');
  if (!box) return;
  box.innerHTML = '';
  const recents = getRecents();
  if (!recents.length) {
    box.innerHTML = '<div style="padding:7px 14px;font-size:12px;color:var(--text-muted)">No recent files</div>';
    return;
  }
  recents.forEach(r => {
    const btn = document.createElement('button');
    btn.className = 'menu-action';
    btn.textContent = r.name;
    btn.addEventListener('click', () => { closeMenus(); loadProjectState(r.project, `Opened recent: ${r.name}`); });
    box.appendChild(btn);
  });
  const sep = document.createElement('div');
  sep.className = 'menu-sep';
  box.appendChild(sep);
  const clr = document.createElement('button');
  clr.className = 'menu-action';
  clr.textContent = 'Clear Recents';
  clr.addEventListener('click', () => { localStorage.removeItem('rednec_recents'); renderRecentsMenu(); closeMenus(); });
  box.appendChild(clr);
}

export async function fileSave() {
  closeMenus();
  syncFreq();
  const method = state.currentProjectId ? 'PUT' : 'POST';
  const url = state.currentProjectId ? `/api/v1/projects/${state.currentProjectId}` : '/api/v1/projects';
  const resp = await fetch(url, { method, headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(state.currentProject) });
  if (resp.ok) {
    const data = await resp.json();
    if (data.id) state.currentProjectId = data.id;
    addRecent(state.currentProject);
    logMessage('ok', `Saved '${state.currentProject.name}'`);
  }
}

export async function confirmSaveAs() {
  syncFreq();
  const rawName = (document.getElementById('save-as-name').value || 'antenna').trim();
  const fmt = document.getElementById('save-as-format').value;
  state.currentProject.name = rawName;
  if (fmt === 'nec') {
    const resp = await fetch('/api/v1/export/nec', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(state.currentProject) });
    const necText = await resp.text();
    downloadBlob(rawName.endsWith('.nec') ? rawName : `${rawName}.nec`, necText, 'text/plain');
  } else {
    downloadBlob(rawName.endsWith('.json') ? rawName : `${rawName}.rednec.json`, JSON.stringify(state.currentProject, null, 2), 'application/json');
  }
  addRecent(state.currentProject);
  emitState('projectChanged');
  closeModals();
  logMessage('ok', `Exported '${rawName}'`);
}

export function triggerFileOpen() {
  closeMenus();
  document.getElementById('file-open-input')?.click();
}

export async function handleFileOpen(ev) {
  const file = ev.target.files && ev.target.files[0];
  if (!file) return;
  const text = await file.text();
  try {
    let proj;
    if (file.name.toLowerCase().endsWith('.nec')) {
      const resp = await fetch('/api/v1/import/nec', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ nec: text }) });
      if (!resp.ok) throw new Error(await resp.text());
      proj = await resp.json();
    } else {
      proj = JSON.parse(text);
    }
    loadProjectState(proj, `Opened ${file.name}`);
  } catch (err) {
    logMessage('error', `Open failed: ${err.message}`);
  }
  ev.target.value = '';
}

export async function loadTemplates() {
  const list = await (await fetch('/api/v1/templates')).json();
  const menu = document.getElementById('menu-templates');
  if (!menu) return;
  menu.innerHTML = '';
  list.forEach(t => {
    const btn = document.createElement('button');
    btn.className = 'menu-action';
    btn.textContent = t.name;
    btn.addEventListener('click', () => loadTemplateById(t.id));
    menu.appendChild(btn);
  });
}

export async function loadTemplateById(id) {
  closeMenus();
  const freq = Number(document.getElementById('freq-input')?.value) || 146.0;
  const proj = await (await fetch('/api/v1/templates/build', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ template: id, freq_mhz: freq }) })).json();
  loadProjectState(proj, `Loaded template: ${proj.name}`);
}

export function openPreferencesModal() {
  document.getElementById('pref-z0').value = state.prefs.z0;
  document.getElementById('pref-precision').value = state.prefs.precision;
  document.getElementById('pref-projection').value = state.prefs.projection || 'orthographic';
  document.getElementById('pref-axis-alpha').value = state.prefs.axisAlpha;
  document.getElementById('pref-show-grid').checked = state.prefs.showGrid;
  document.getElementById('pref-show-axes').checked = state.prefs.showAxes;
  openModal('modal-preferences');
}

export function savePreferences() {
  state.prefs.z0 = Math.max(1, Number(document.getElementById('pref-z0').value) || 50);
  state.prefs.precision = document.getElementById('pref-precision').value || 'strict_f64';
  state.prefs.projection = document.getElementById('pref-projection').value === 'perspective' ? 'perspective' : 'orthographic';
  state.prefs.axisAlpha = Math.max(0.05, Math.min(0.8, Number(document.getElementById('pref-axis-alpha').value) || 0.28));
  state.prefs.showGrid = document.getElementById('pref-show-grid').checked;
  state.prefs.showAxes = document.getElementById('pref-show-axes').checked;
  localStorage.setItem('rednec_prefs', JSON.stringify(state.prefs));
  const zl = document.getElementById('z0-label');
  if (zl) zl.textContent = String(state.prefs.z0);
  updateViewportHud();
  closeModals();
  draw();
  logMessage('info', 'Preferences updated');
}

export function toggleSweepModeFields() {
  const mode = document.getElementById('sw-mode').value;
  document.getElementById('sw-freq-fields').style.display = mode === 'frequency' ? '' : 'none';
  document.getElementById('sw-param-fields').style.display = mode === 'parameter' ? '' : 'none';
}

export function syncSweepParamBounds() {
  const name = document.getElementById('sw-param-name').value;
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
    box.innerHTML = '<div style="color:var(--text-muted);padding:4px;">No unlocked Parameter variables available. Unlock a parameter in the Variables panel first.</div>';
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
