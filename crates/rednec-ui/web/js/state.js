import { logMessage, clearMessages } from './console.js';

export const DEFAULT_SOLVE_STAGES = [
  { key: 'compile', label: 'Geometry', status: 'queued', progress: 0 },
  { key: 'solve', label: 'MoM Solve', status: 'queued', progress: 0 },
  { key: 'far_field', label: 'Far-Field', status: 'queued', progress: 0 },
  { key: 'finalize', label: 'Finalize', status: 'queued', progress: 0 }
];

export function cx(v) {
  if (Array.isArray(v)) return { re: Number(v[0]) || 0, im: Number(v[1]) || 0 };
  if (v && typeof v === 'object') return { re: Number(v.re) || 0, im: Number(v.im) || 0 };
  return { re: 0, im: 0 };
}

export function normalizeVariable(v) {
  if (v && typeof v === 'object' && v.kind) return v;
  if (typeof v === 'number') return { kind: 'constant', value: v };
  if (typeof v === 'string') return { kind: 'equation', expr: v };
  return { kind: 'constant', value: 0 };
}

export function normalizeProject(p) {
  if (p && p.parameters && typeof p.parameters === 'object') {
    for (const [k, v] of Object.entries(p.parameters)) {
      p.parameters[k] = normalizeVariable(v);
    }
  }
  if (p && Array.isArray(p.excitations)) {
    p.excitations.forEach(ex => {
      if ((ex.type === 'voltage_source' || ex.type === 'current_slope_source') && ex.voltage && !Array.isArray(ex.voltage)) {
        const v = cx(ex.voltage);
        ex.voltage = [v.re, v.im];
      }
    });
  }
  if (p) {
    if (!Array.isArray(p.geometry)) p.geometry = [];
    if (!Array.isArray(p.patches)) p.patches = [];
    if (!Array.isArray(p.meshes)) p.meshes = [];
    if (!Array.isArray(p.excitations)) p.excitations = [];
    if (!Array.isArray(p.loads)) p.loads = [];
    if (!Array.isArray(p.sheaths)) p.sheaths = [];
    if (!Array.isArray(p.dielectric_slabs)) p.dielectric_slabs = [];
    if (!Array.isArray(p.custom_materials)) p.custom_materials = [];
    if (!Array.isArray(p.conductor_materials)) p.conductor_materials = [];
    if (!Array.isArray(p.conductor_assignments)) p.conductor_assignments = [];
    if (!Array.isArray(p.ports)) p.ports = [];
    if (!Array.isArray(p.field_monitors)) p.field_monitors = [];
    if (!Array.isArray(p.transmission_lines)) p.transmission_lines = [];
    if (!Array.isArray(p.networks)) p.networks = [];
    p.ports.forEach(pt => {
      if (pt.voltage && !Array.isArray(pt.voltage)) {
        const v = cx(pt.voltage);
        pt.voltage = [v.re, v.im];
      }
    });
  }
  return p;
}

function loadStoredPrefs() {
  try {
    return JSON.parse(localStorage.getItem('rednec_prefs') || '{}');
  } catch {
    return {};
  }
}

export const WORKFLOW_SUBTABS = {
  project: [
    { id: 'p-files', label: 'Files & Templates' },
    { id: 'p-prefs', label: 'Preferences' },
    { id: 'p-help', label: 'Help & Legal' }
  ],
  model: [
    { id: 'm-nec-write', label: 'NEC Write' },
    { id: 'm-io', label: 'NEC Import/Export' },
    { id: 'm-variables', label: 'Variables' },
    { id: 'm-editor', label: 'Interactive Editor' }
  ],
  simulate: [
    { id: 's-mesh', label: 'Mesh Generation' },
    { id: 's-settings', label: 'Simulation Settings' },
    { id: 's-batch-create', label: 'Batch Creation' },
    { id: 's-batch-exec', label: 'Batch Execution' },
    { id: 's-post', label: 'Post Processing' },
    { id: 's-io', label: 'Results I/O' }
  ],
  visualize: [
    { id: 'v-calc', label: 'Calculations' },
    { id: 'v-plots', label: '2D Line Plots' },
    { id: 'v-3d', label: '3D Field Plots' },
    { id: 'v-network', label: 'Network Analysis' }
  ]
};

export const state = {
  activeWorkflow: 'model',
  activeSubtab: { project: 'p-files', model: 'm-editor', simulate: 's-mesh', visualize: 'v-calc' },
  undoStack: [],
  redoStack: [],
  lastFarField: null,
  lastSweep: null,
  lastSolve: null,
  lastNearField: null,
  currentProjectId: null,
  activeJobId: null,
  inspectPassed: false,
  batchQueue: [],
  batchRunning: false,
  batchCancelRequested: false,
  batchLog: [],
  optConvergence: [],
  lastOptimization: null,
  editingElementIdx: -1,
  editingExcitationIdx: -1,
  editingVariableName: null,
  activeWizard: null,
  treeCollapsed: {},
  monitorResults: [],
  monitorVisible: {},
  lastSParams: null,
  lastTouchstone: null,
  selectedNetCell: [0, 0],
  selectedPortIndices: new Set(),
  paneVisibility: {
    freq: true, overlay: true, variables: true, elements: true,
    viewport: true,
    feedpoint: true, networkParams: true, patternAnalysis: true, plots: true, messages: true,
    status: true
  },
  prefs: Object.assign(
    { z0: 50, precision: 'strict_f64', includeFarField: true, optPrecision: 'fast_f32', projection: 'orthographic', axisAlpha: 0.28, showGrid: true, showAxes: true },
    loadStoredPrefs()
  ),
  currentProject: {
    schema_version: 1,
    name: 'Half-Wave Dipole',
    frequency: { start_mhz: 300.0, step_mhz: 5.0, count: 5, multiplicative: false },
    parameters: {
      len_wl: { kind: 'parameter', value: 0.475, min: 0.35, max: 0.60, locked: false, units: 'lambda', description: 'Total dipole electrical length' },
      wire_rad_wl: { kind: 'constant', value: 0.001, units: 'lambda', description: 'Conductor radius ratio' },
      half_len: { kind: 'equation', expr: 'len_wl * lambda / 2', units: 'm', description: 'Half dipole physical length' },
      wire_rad: { kind: 'equation', expr: 'wire_rad_wl * lambda', units: 'm', description: 'Conductor physical radius' }
    },
    geometry: [{ type: 'wire', tag: 1, segments: 21, start: { x: 0, y: 0, z: '-half_len' }, end: { x: 0, y: 0, z: 'half_len' }, radius: 'wire_rad' }],
    excitations: [],
    ports: [{ name: 'Port 1', tag: 1, segment: 11, mode: 'driving', z0_ohm: 50.0, voltage: [1.0, 0.0] }],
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
  }
};

const listeners = new Map();

export function onState(event, fn) {
  if (!listeners.has(event)) listeners.set(event, new Set());
  listeners.get(event).add(fn);
}

export function emitState(event, payload) {
  const set = listeners.get(event);
  if (!set) return;
  set.forEach(fn => fn(payload));
}

export function getUnlockedParameters() {
  const out = [];
  for (const [name, raw] of Object.entries(state.currentProject.parameters || {})) {
    const v = normalizeVariable(raw);
    if (v.kind === 'parameter' && !v.locked) {
      out.push({ name, value: Number(v.value) || 0, min: Number(v.min) || 0, max: Number(v.max) || 1, units: v.units || '' });
    }
  }
  return out;
}

export function updateSolveLockout() {
  const locked = !state.inspectPassed;
  const tip = locked ? 'Run Inspect with 0 warnings and 0 errors to unlock Solve' : '';
  ['btn-extract-sparams', 'btn-batch-add-run', 'btn-batch-execute', 'btn-exec-run'].forEach(id => {
    const el = document.getElementById(id);
    if (el) {
      el.disabled = locked || state.batchRunning;
      el.title = state.batchRunning ? 'Batch execution in progress' : tip;
    }
  });
  const ms = document.getElementById('mesh-inspect-status');
  if (ms) ms.textContent = locked ? 'Locked (Run Inspect)' : 'Passed (Unlocked)';
}

export function invalidateInspect() {
  if (state.inspectPassed) {
    state.inspectPassed = false;
    updateSolveLockout();
  }
}

export function pushUndo() {
  state.undoStack.push(JSON.stringify(state.currentProject));
  state.redoStack = [];
  invalidateInspect();
}

export function undoEdit() {
  if (!state.undoStack.length) return;
  state.redoStack.push(JSON.stringify(state.currentProject));
  state.currentProject = normalizeProject(JSON.parse(state.undoStack.pop()));
  invalidateInspect();
  emitState('projectChanged');
}

export function redoEdit() {
  if (!state.redoStack.length) return;
  state.undoStack.push(JSON.stringify(state.currentProject));
  state.currentProject = normalizeProject(JSON.parse(state.redoStack.pop()));
  invalidateInspect();
  emitState('projectChanged');
}

export function syncFreq() {
  const fi = document.getElementById('freq-input');
  const si = document.getElementById('step-input');
  const ci = document.getElementById('count-input');
  if (fi) state.currentProject.frequency.start_mhz = Number(fi.value) || 300.0;
  if (si) state.currentProject.frequency.step_mhz = Number(si.value) || 5.0;
  if (ci) state.currentProject.frequency.count = Math.max(1, Number(ci.value) || 1);
}

export function clearSimulationData() {
  state.lastFarField = null;
  state.lastSweep = null;
  state.lastSolve = null;
  state.lastNearField = null;
  state.monitorResults = [];
  state.monitorVisible = {};
  state.lastSParams = null;
  state.lastTouchstone = null;
  state.optConvergence = [];
  state.lastOptimization = null;
  state.selectedNetCell = [0, 0];
  state.selectedPortIndices = new Set();
  state.inspectPassed = false;
  updateSolveLockout();
  const nf = document.getElementById('toggle-nf');
  if (nf) nf.checked = false;
  ['res-z', 'res-swr', 'res-pin', 'res-backend', 'res-res', 'res-gain', 'res-peak-dir', 'res-eff', 'res-prad', 'mesh-seg-count', 'mesh-wl', 'mesh-diag-count'].forEach(id => {
    const el = document.getElementById(id);
    if (el) el.textContent = '--';
  });
  emitState('simCleared');
  clearMessages();
}

export function loadProjectState(proj, message) {
  pushUndo();
  state.currentProject = normalizeProject(proj);
  state.currentProjectId = null;
  clearSimulationData();
  emitState('projectLoaded', state.currentProject);
  emitState('projectChanged');
  logMessage('info', message);
}
