import { state, pushUndo, loadProjectState, emitState } from '../state.js';
import { logMessage } from '../console.js';
import { draw } from '../viewport3d.js';
import { triggerFileOpen, downloadProjectJson, downloadNecDeck } from './project.js';

export async function syncNecFromProject() {
  const ed = document.getElementById('nec-code-editor');
  if (!ed) return;
  try {
    const resp = await fetch('/api/v1/export/nec', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(state.currentProject)
    });
    if (resp.ok) {
      ed.value = await resp.text();
    } else {
      logMessage('warn', `NEC export preview failed: ${await resp.text()}`);
    }
  } catch (err) {
    logMessage('error', `NEC sync error: ${err.message}`);
  }
}

export async function applyNecFromEditor() {
  const ed = document.getElementById('nec-code-editor');
  if (!ed) return;
  try {
    const resp = await fetch('/api/v1/import/nec', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ nec: ed.value })
    });
    if (!resp.ok) {
      logMessage('error', `NEC parse error: ${await resp.text()}`);
      return;
    }
    const proj = await resp.json();
    loadProjectState(proj, 'Applied NEC deck from editor');
    syncNecFromProject();
  } catch (err) {
    logMessage('error', `NEC apply error: ${err.message}`);
  }
}

export function copyNecDeck() {
  const ed = document.getElementById('nec-code-editor');
  if (ed && navigator.clipboard) {
    navigator.clipboard.writeText(ed.value);
    logMessage('info', 'Copied NEC deck to clipboard');
  }
}

export async function handleMeshImport(ev) {
  const file = ev.target.files && ev.target.files[0];
  if (!file) return;
  const content = await file.text();
  const format = file.name.toLowerCase().endsWith('.stl') ? 'stl' : 'obj';
  try {
    const resp = await fetch('/api/v1/import/mesh', {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ name: file.name, format, content })
    });
    if (!resp.ok) {
      logMessage('error', `Mesh import failed: ${await resp.text()}`);
      ev.target.value = '';
      return;
    }
    const mesh = await resp.json();
    pushUndo();
    if (!Array.isArray(state.currentProject.meshes)) state.currentProject.meshes = [];
    state.currentProject.meshes.push(mesh);
    emitState('projectChanged');
    draw();
    logMessage('ok', `Imported mesh '${mesh.name}' (${mesh.triangles.length} triangles, ${mesh.vertices.length} vertices)`);
  } catch (err) {
    logMessage('error', `Mesh import error: ${err.message}`);
  }
  ev.target.value = '';
}

export function initModelNecTab() {
  document.getElementById('btn-nec-refresh')?.addEventListener('click', syncNecFromProject);
  document.getElementById('btn-nec-apply')?.addEventListener('click', applyNecFromEditor);
  document.getElementById('btn-nec-copy')?.addEventListener('click', copyNecDeck);
  document.getElementById('btn-nec-download')?.addEventListener('click', downloadNecDeck);
  document.getElementById('btn-io-open-file')?.addEventListener('click', triggerFileOpen);
  document.getElementById('btn-io-import-mesh')?.addEventListener('click', () => {
    document.getElementById('mesh-open-input')?.click();
  });
  document.getElementById('btn-io-export-json')?.addEventListener('click', downloadProjectJson);
  document.getElementById('btn-io-export-nec')?.addEventListener('click', downloadNecDeck);
  document.getElementById('mesh-open-input')?.addEventListener('change', handleMeshImport);
}
