import { state, normalizeVariable, pushUndo, invalidateInspect, emitState } from '../state.js';
import { evaluateVariablesLocal } from '../expr.js';
import { logMessage } from '../console.js';
import { draw } from '../viewport3d.js';
import { openModal, closeModals } from '../files.js';

export function renderVariablesPanel() {
  const pl = document.getElementById('param-list');
  if (!pl) return;
  pl.innerHTML = '';
  const env = evaluateVariablesLocal();
  const entries = Object.entries(state.currentProject.parameters || {});
  if (!entries.length) {
    pl.innerHTML = '<div class="tree-empty">No variables defined</div>';
    return;
  }
  for (const [k, raw] of entries) {
    const v = normalizeVariable(raw);
    state.currentProject.parameters[k] = v;
    const card = document.createElement('div');
    card.className = 'var-card';
    const units = v.units ? ` <span style="color:var(--text-muted)">${v.units}</span>` : '';
    const desc = v.description ? `<div class="var-desc">${String(v.description).replace(/</g, '&lt;')}</div>` : '';
    const evalVal = Number.isFinite(env[k]) ? env[k].toPrecision(4) : '?';

    const head = document.createElement('div');
    head.className = 'var-head';
    const tagClass = v.kind === 'parameter' ? 'var-tag-parameter' : (v.kind === 'constant' ? 'var-tag-constant' : 'var-tag-equation');
    const tagText = v.kind === 'parameter' ? 'PARAM' : (v.kind === 'constant' ? 'CONST' : 'EQ');
    const left = document.createElement('span');
    left.innerHTML = `<span class="var-tag ${tagClass}">${tagText}</span> <strong>${k}</strong>${units}`;
    const right = document.createElement('span');
    right.style.cssText = 'display:flex;gap:3px';

    if (v.kind === 'parameter') {
      const lockBtn = document.createElement('button');
      lockBtn.style.cssText = 'padding:2px 6px;font-size:10px';
      lockBtn.textContent = v.locked ? 'Locked' : 'Free';
      lockBtn.title = v.locked ? 'Unlock for Sweep/Optimize' : 'Lock parameter';
      lockBtn.addEventListener('click', () => toggleVariableLock(k));
      right.appendChild(lockBtn);
    }
    const editBtn = document.createElement('button');
    editBtn.style.cssText = 'padding:2px 6px;font-size:10px';
    editBtn.textContent = 'Edit';
    editBtn.addEventListener('click', () => openVariableEditor(k));
    const rmBtn = document.createElement('button');
    rmBtn.style.cssText = 'padding:2px 6px;font-size:10px';
    rmBtn.textContent = 'x';
    rmBtn.addEventListener('click', () => removeVariable(k));
    right.appendChild(editBtn);
    right.appendChild(rmBtn);
    head.appendChild(left);
    head.appendChild(right);
    card.appendChild(head);

    if (v.kind === 'parameter') {
      const step = Math.max(1e-5, ((Number(v.max) - Number(v.min)) / 100) || 0.001);
      const slider = document.createElement('input');
      slider.className = 'var-slider';
      slider.type = 'range';
      slider.min = v.min;
      slider.max = v.max;
      slider.step = step;
      slider.value = v.value;
      slider.disabled = !!v.locked;
      slider.addEventListener('input', () => setParameterSlider(k, slider.value));
      card.appendChild(slider);

      const row = document.createElement('div');
      row.className = 'row';
      row.style.cssText = 'margin:0;font-size:11px';
      const minSp = document.createElement('span');
      minSp.style.color = 'var(--text-muted)';
      minSp.textContent = String(v.min);
      const numIn = document.createElement('input');
      numIn.type = 'number';
      numIn.step = step;
      numIn.value = v.value;
      numIn.style.cssText = 'padding:2px 6px;font-size:11px';
      numIn.disabled = !!v.locked;
      numIn.addEventListener('change', () => setParameterValue(k, numIn.value));
      const maxSp = document.createElement('span');
      maxSp.style.color = 'var(--text-muted)';
      maxSp.textContent = String(v.max);
      row.appendChild(minSp);
      row.appendChild(numIn);
      row.appendChild(maxSp);
      card.appendChild(row);
    } else if (v.kind === 'constant') {
      const valDiv = document.createElement('div');
      valDiv.style.cssText = 'margin-top:4px;font-family:monospace;color:var(--text-secondary)';
      valDiv.textContent = `= ${v.value}`;
      card.appendChild(valDiv);
    } else {
      const eqDiv = document.createElement('div');
      eqDiv.style.cssText = 'margin-top:4px;font-family:monospace;font-size:11px;color:var(--text-secondary)';
      eqDiv.innerHTML = `${String(v.expr).replace(/</g, '&lt;')} &rarr; <strong style="color:var(--text-primary)">${evalVal}</strong>`;
      card.appendChild(eqDiv);
    }
    if (desc) {
      const d = document.createElement('div');
      d.innerHTML = desc;
      card.appendChild(d.firstChild);
    }
    pl.appendChild(card);
  }
}

export function toggleVariableLock(k) {
  const v = state.currentProject.parameters[k];
  if (!v || v.kind !== 'parameter') return;
  pushUndo();
  v.locked = !v.locked;
  renderVariablesPanel();
  emitState('variablesChanged');
  logMessage('info', `${v.locked ? 'Locked' : 'Unlocked'} parameter '${k}'`);
}

export function setParameterSlider(k, val) {
  const v = state.currentProject.parameters[k];
  if (!v || v.kind !== 'parameter' || v.locked) return;
  v.value = Math.max(v.min, Math.min(v.max, Number(val) || 0));
  invalidateInspect();
  renderVariablesPanel();
  draw();
}

export function setParameterValue(k, val) {
  const v = state.currentProject.parameters[k];
  if (!v || v.kind !== 'parameter' || v.locked) return;
  pushUndo();
  v.value = Math.max(v.min, Math.min(v.max, Number(val) || 0));
  renderVariablesPanel();
  draw();
}

export function removeVariable(k) {
  pushUndo();
  delete state.currentProject.parameters[k];
  renderVariablesPanel();
  emitState('variablesChanged');
  draw();
  logMessage('info', `Removed variable '${k}'`);
}

export function openVariableEditor(name) {
  state.editingVariableName = name;
  const existing = name && state.currentProject.parameters[name] ? normalizeVariable(state.currentProject.parameters[name]) : null;
  document.getElementById('var-modal-title').textContent = existing ? `Edit Variable '${name}'` : 'Add Variable';
  document.getElementById('var-name').value = name || '';
  document.getElementById('var-name').disabled = !!existing;
  document.getElementById('var-kind').value = existing ? existing.kind : 'parameter';
  document.getElementById('var-units').value = (existing && existing.units) || '';
  document.getElementById('var-desc').value = (existing && existing.description) || '';
  renderVariableKindFields(existing);
  openModal('modal-variable-editor');
}

export function renderVariableKindFields(existing) {
  const kind = document.getElementById('var-kind').value;
  const v = existing || (state.editingVariableName && state.currentProject.parameters[state.editingVariableName]) || {};
  const box = document.getElementById('var-kind-fields');
  if (kind === 'constant') {
    box.innerHTML = `<label>Value</label><input id="var-val" type="number" step="any" style="width:100%" value="${v.value ?? 0}"/>`;
  } else if (kind === 'parameter') {
    box.innerHTML = `<div class="row"><div style="flex:1"><label>Min</label><input id="var-min" type="number" step="any" value="${v.min ?? 0}"/></div><div style="flex:1"><label>Value</label><input id="var-val" type="number" step="any" value="${v.value ?? 0.5}"/></div><div style="flex:1"><label>Max</label><input id="var-max" type="number" step="any" value="${v.max ?? 1}"/></div></div><label style="display:flex;align-items:center;gap:6px;margin-top:6px;"><input id="var-locked" type="checkbox" ${v.locked ? 'checked' : ''}/> Lock parameter (exclude from Sweep &amp; Optimize)</label>`;
  } else {
    box.innerHTML = `<label>JavaScript Equation (uses other variables, Math.*, lambda, freq_mhz)</label><input id="var-expr" style="width:100%;font-family:monospace" value="${String(v.expr ?? '0.25 * lambda').replace(/"/g, '&quot;')}"/>`;
  }
}

export function saveVariableEditor() {
  const name = (state.editingVariableName || document.getElementById('var-name').value || '').trim();
  if (!name || !/^[A-Za-z_][A-Za-z0-9_]*$/.test(name)) { logMessage('warn', 'Variable name must be a valid identifier'); return; }
  const kind = document.getElementById('var-kind').value;
  const units = document.getElementById('var-units').value.trim() || null;
  const description = document.getElementById('var-desc').value.trim() || null;
  let v;
  if (kind === 'constant') {
    v = { kind: 'constant', value: Number(document.getElementById('var-val').value) || 0 };
  } else if (kind === 'parameter') {
    const min = Number(document.getElementById('var-min').value) || 0;
    const max = Number(document.getElementById('var-max').value) || 1;
    const lo = Math.min(min, max), hi = Math.max(min, max);
    const val = Math.max(lo, Math.min(hi, Number(document.getElementById('var-val').value) || lo));
    v = { kind: 'parameter', value: val, min: lo, max: hi, locked: document.getElementById('var-locked').checked };
  } else {
    v = { kind: 'equation', expr: document.getElementById('var-expr').value.trim() || '0' };
  }
  if (units) v.units = units;
  if (description) v.description = description;
  pushUndo();
  if (!state.currentProject.parameters) state.currentProject.parameters = {};
  state.currentProject.parameters[name] = v;
  closeModals();
  renderVariablesPanel();
  emitState('variablesChanged');
  draw();
  logMessage('info', `Saved ${kind} variable '${name}'`);
}

export function initModelVarsTab() {
  document.getElementById('btn-add-variable')?.addEventListener('click', () => openVariableEditor(null));
  document.getElementById('var-kind')?.addEventListener('change', () => renderVariableKindFields());
  document.getElementById('btn-save-variable')?.addEventListener('click', saveVariableEditor);
}
