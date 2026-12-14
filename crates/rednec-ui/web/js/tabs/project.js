import { state, syncFreq, loadProjectState, emitState } from '../state.js';
import { logMessage, downloadBlob } from '../console.js';
import { draw, updateViewportHud } from '../viewport3d.js';
import { closeModals } from '../files.js';

export function getRecents() {
  try {
    return JSON.parse(localStorage.getItem('rednec_recents') || '[]');
  } catch {
    return [];
  }
}

export function addRecent(proj) {
  const recents = getRecents().filter(r => r.name !== proj.name);
  recents.unshift({ name: proj.name || 'Untitled', savedAt: new Date().toISOString(), project: proj });
  localStorage.setItem('rednec_recents', JSON.stringify(recents.slice(0, 8)));
  renderRecentsList();
}

export function clearRecents() {
  localStorage.removeItem('rednec_recents');
  renderRecentsList();
  logMessage('info', 'Cleared recent projects list');
}

export function renderRecentsList() {
  const box = document.getElementById('pm-recents-list');
  if (!box) return;
  box.innerHTML = '';
  const recents = getRecents();
  if (!recents.length) {
    box.innerHTML = '<div class="tree-empty">No recent projects</div>';
    return;
  }
  recents.forEach(r => {
    const div = document.createElement('div');
    div.className = 'wire-item';
    const main = document.createElement('div');
    main.className = 'wire-item-main';
    main.innerHTML = `<strong>${String(r.name).replace(/</g, '&lt;')}</strong><span class="wire-item-sub">${new Date(r.savedAt).toLocaleString()}</span>`;
    const btn = document.createElement('button');
    btn.textContent = 'Open';
    btn.addEventListener('click', () => {
      loadProjectState(r.project, `Opened recent: ${r.name}`);
      emitState('navigate', { wf: 'model', sub: 'm-editor' });
    });
    div.appendChild(main);
    div.appendChild(btn);
    box.appendChild(div);
  });
}

export function createNewProject() {
  const fresh = {
    schema_version: 1,
    name: 'New Antenna',
    frequency: { start_mhz: 300.0, step_mhz: 5.0, count: 5, multiplicative: false },
    parameters: {
      len_wl: { kind: 'parameter', value: 0.475, min: 0.35, max: 0.60, locked: false, units: 'lambda', description: 'Total dipole electrical length' },
      half_len: { kind: 'equation', expr: 'len_wl * lambda / 2', units: 'm', description: 'Half dipole length' }
    },
    geometry: [{ type: 'wire', tag: 1, segments: 21, start: { x: 0, y: 0, z: '-half_len' }, end: { x: 0, y: 0, z: 'half_len' }, radius: 0.001 }],
    excitations: [],
    ports: [{ name: 'Port 1', kind: 'lumped_delta_gap', tag: 1, segment: 11, mode: 'driving', z0_ohm: 50.0, voltage: [1.0, 0.0], amplitude: 1.0, phase_deg: 0.0 }],
    field_monitors: [],
    loads: [],
    sheaths: [],
    dielectric_slabs: [],
    custom_materials: [],
    conductor_materials: [],
    conductor_assignments: [],
    patches: [],
    meshes: [],
    transmission_lines: [],
    networks: [],
    ground: { type: 'free_space' },
    extended_kernel: false
  };
  loadProjectState(fresh, 'Created new dipole project');
  emitState('navigate', { wf: 'model', sub: 'm-editor' });
}

export async function fileSave() {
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

export function downloadProjectJson() {
  syncFreq();
  const fname = `${(state.currentProject.name || 'antenna').replace(/[^a-zA-Z0-9_-]/g, '_')}.rednec.json`;
  downloadBlob(fname, JSON.stringify(state.currentProject, null, 2), 'application/json');
  logMessage('ok', `Exported ${fname}`);
}

export async function downloadNecDeck() {
  syncFreq();
  const resp = await fetch('/api/v1/export/nec', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(state.currentProject) });
  const necText = await resp.text();
  const fname = `${(state.currentProject.name || 'antenna').replace(/[^a-zA-Z0-9_-]/g, '_')}.nec`;
  downloadBlob(fname, necText, 'text/plain');
  logMessage('ok', `Exported ${fname}`);
}

export async function confirmSaveAs() {
  syncFreq();
  const rawName = (document.getElementById('save-as-name').value || 'antenna').trim();
  const fmt = document.getElementById('save-as-format').value;
  state.currentProject.name = rawName;
  if (fmt === 'nec') {
    await downloadNecDeck();
  } else {
    downloadProjectJson();
  }
  addRecent(state.currentProject);
  emitState('projectChanged');
  closeModals();
}

export function triggerFileOpen() {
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
    emitState('navigate', { wf: 'model', sub: 'm-editor' });
  } catch (err) {
    logMessage('error', `Open failed: ${err.message}`);
  }
  ev.target.value = '';
}

export async function loadTemplates() {
  const list = await (await fetch('/api/v1/templates')).json();
  ['pm-templates-list', 'io-template-list'].forEach(boxId => {
    const box = document.getElementById(boxId);
    if (!box) return;
    box.innerHTML = '';
    list.forEach(t => {
      const div = document.createElement('div');
      div.className = 'wire-item';
      const main = document.createElement('div');
      main.className = 'wire-item-main';
      main.innerHTML = `<strong>${t.name}</strong><span class="wire-item-sub">${t.description}</span>`;
      const btn = document.createElement('button');
      btn.textContent = 'Load';
      btn.addEventListener('click', () => loadTemplateById(t.id));
      div.appendChild(main);
      div.appendChild(btn);
      box.appendChild(div);
    });
  });
}

export async function loadTemplateById(id) {
  const freq = Number(document.getElementById('freq-input')?.value) || 146.0;
  const proj = await (await fetch('/api/v1/templates/build', { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify({ template: id, freq_mhz: freq }) })).json();
  loadProjectState(proj, `Loaded template: ${proj.name}`);
  emitState('navigate', { wf: 'model', sub: 'm-editor' });
}

export function syncPreferencesForm() {
  const setV = (id, v) => { const e = document.getElementById(id); if (e) e.value = v; };
  const setC = (id, v) => { const e = document.getElementById(id); if (e) e.checked = !!v; };
  setV('pref-z0', state.prefs.z0);
  setV('pref-precision', state.prefs.precision);
  setV('pref-projection', state.prefs.projection || 'orthographic');
  setV('pref-axis-alpha', state.prefs.axisAlpha);
  setC('pref-show-grid', state.prefs.showGrid);
  setC('pref-show-axes', state.prefs.showAxes);
  const zl = document.getElementById('z0-label');
  if (zl) zl.textContent = String(state.prefs.z0);
}

export function savePreferences() {
  state.prefs.z0 = Math.max(1, Number(document.getElementById('pref-z0').value) || 50);
  state.prefs.precision = document.getElementById('pref-precision').value || 'strict_f64';
  state.prefs.projection = document.getElementById('pref-projection').value === 'perspective' ? 'perspective' : 'orthographic';
  state.prefs.axisAlpha = Math.max(0.05, Math.min(0.8, Number(document.getElementById('pref-axis-alpha').value) || 0.28));
  state.prefs.showGrid = document.getElementById('pref-show-grid').checked;
  state.prefs.showAxes = document.getElementById('pref-show-axes').checked;
  localStorage.setItem('rednec_prefs', JSON.stringify(state.prefs));
  syncPreferencesForm();
  updateViewportHud();
  emitState('prefsChanged');
  draw();
  logMessage('ok', 'Preferences saved');
}

export function initProjectTab() {
  document.getElementById('pm-proj-name')?.addEventListener('change', e => {
    state.currentProject.name = e.target.value.trim() || 'Untitled';
    emitState('projectChanged');
  });
  document.getElementById('btn-pm-new')?.addEventListener('click', createNewProject);
  document.getElementById('btn-pm-save')?.addEventListener('click', fileSave);
  document.getElementById('btn-pm-open')?.addEventListener('click', triggerFileOpen);
  document.getElementById('btn-pm-clear-recents')?.addEventListener('click', clearRecents);
  document.getElementById('btn-save-prefs')?.addEventListener('click', savePreferences);
  document.getElementById('btn-confirm-save-as')?.addEventListener('click', confirmSaveAs);
  document.getElementById('file-open-input')?.addEventListener('change', handleFileOpen);
  syncPreferencesForm();
  renderRecentsList();
  loadTemplates();
}
