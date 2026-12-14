import { state, cx, pushUndo, emitState } from '../state.js';
import { evalExprLocal, evaluateVariablesLocal, parseExprOrNum } from '../expr.js';
import { logMessage, downloadBlob } from '../console.js';
import { draw } from '../viewport3d.js';
import { openModal, closeModals } from '../files.js';
import { runMonitors } from '../api.js';

export function setPortMode(idx, mode) {
  const pt = state.currentProject.ports && state.currentProject.ports[idx];
  if (!pt) return;
  pushUndo();
  pt.mode = mode;
  renderElementTree();
  draw();
  logMessage('info', `Port '${pt.name || ('Port ' + (idx + 1))}' terminated as ${mode.replace('_', ' ')}`);
}

export function terminateSelectedPorts(mode) {
  const ports = state.currentProject.ports || [];
  if (!ports.length) return;
  const targets = state.selectedPortIndices.size > 0
    ? Array.from(state.selectedPortIndices).filter(i => i >= 0 && i < ports.length)
    : ports.map((_, i) => i);
  if (!targets.length) return;
  pushUndo();
  targets.forEach(i => { ports[i].mode = mode; });
  renderElementTree();
  draw();
  logMessage('info', `Terminated ${targets.length} port(s) as ${mode.replace('_', ' ')}`);
}

function toggleTreeFolder(id) {
  state.treeCollapsed[id] = !state.treeCollapsed[id];
  renderElementTree();
}

function makeTreeFolder(id, label, count, isSub, addPrim) {
  const collapsed = !!state.treeCollapsed[id];
  const wrap = document.createElement('div');
  wrap.className = 'tree-node';
  const head = document.createElement('div');
  head.className = 'tree-folder-head' + (isSub ? ' tree-folder-sub' : '');
  const arrow = collapsed ? '&#9656;' : '&#9662;';
  const left = document.createElement('span');
  left.innerHTML = `${arrow} ${label}`;
  const right = document.createElement('span');
  right.style.cssText = 'display:flex;align-items:center;gap:5px';
  const cnt = document.createElement('span');
  cnt.className = 'tree-count';
  cnt.textContent = String(count);
  right.appendChild(cnt);
  if (addPrim) {
    const ab = document.createElement('button');
    ab.style.cssText = 'padding:1px 5px;font-size:10px';
    ab.textContent = '+';
    ab.addEventListener('click', e => { e.stopPropagation(); openPrimitiveWizard(addPrim); });
    right.appendChild(ab);
  }
  head.appendChild(left);
  head.appendChild(right);
  head.addEventListener('click', () => toggleTreeFolder(id));
  const body = document.createElement('div');
  body.className = 'tree-children' + (collapsed ? ' collapsed' : '');
  wrap.appendChild(head);
  wrap.appendChild(body);
  return { wrap, body };
}

function makeTreeItem(title, sub, onEdit, onRemove, badgeHtml = '') {
  const div = document.createElement('div');
  div.className = 'wire-item';
  const main = document.createElement('div');
  main.className = 'wire-item-main';
  main.innerHTML = `${badgeHtml}<strong>${title}</strong><span class="wire-item-sub">${sub}</span>`;
  if (onEdit) main.addEventListener('click', onEdit);
  div.appendChild(main);
  if (onEdit) {
    const eb = document.createElement('button');
    eb.textContent = 'Edit';
    eb.style.cssText = 'padding:2px 6px;font-size:10px';
    eb.addEventListener('click', onEdit);
    div.appendChild(eb);
  }
  if (onRemove) {
    const rb = document.createElement('button');
    rb.textContent = 'x';
    rb.style.cssText = 'padding:2px 6px;font-size:10px';
    rb.addEventListener('click', onRemove);
    div.appendChild(rb);
  }
  return div;
}

function formatElementSummary(g) {
  if (g.type === 'wire') return `${g.segments} segs, r=${g.radius}`;
  if (g.type === 'arc') return `${g.segments} segs, R=${g.arc_radius}`;
  if (g.type === 'helix') return `${g.segments} segs, L=${g.total_length}`;
  if (g.type === 'transform') return `repeat=${g.repeat_count}, dTag=${g.tag_increment}`;
  if (g.type === 'reflect') return `X:${g.reflect_x ? 1 : 0} Y:${g.reflect_y ? 1 : 0} Z:${g.reflect_z ? 1 : 0}`;
  if (g.type === 'scale') return `factor=${g.factor}`;
  return '';
}

function removeGeom(idx) {
  pushUndo();
  state.currentProject.geometry.splice(idx, 1);
  emitState('projectChanged');
  logMessage('info', `Removed element #${idx + 1}`);
}

function removeExcitation(idx) {
  pushUndo();
  state.currentProject.excitations.splice(idx, 1);
  renderElementTree();
  draw();
  logMessage('info', `Removed excitation #${idx + 1}`);
}

export function renderElementTree() {
  const root = document.getElementById('element-tree');
  if (!root) return;
  root.innerHTML = '';
  const p = state.currentProject;
  const sheaths = p.sheaths || [], slabs = p.dielectric_slabs || [], geom = p.geometry || [], patches = p.patches || [];
  const meshes = p.meshes || [], loads = p.loads || [], tls = p.transmission_lines || [];
  const condAsns = p.conductor_assignments || [], condMats = p.conductor_materials || [], customMats = p.custom_materials || [];
  const ports = p.ports || [], exs = p.excitations || [], monitors = p.field_monitors || [];

  const condCount = geom.length + patches.length + meshes.length + loads.length + tls.length + condAsns.length;
  const dielCount = sheaths.length + slabs.length + (p.ground && p.ground.type !== 'free_space' ? 1 : 0);
  const matTotal = dielCount + condCount + customMats.length + condMats.length;
  const bcTotal = ports.length + exs.length + monitors.length;

  const matFolder = makeTreeFolder('materials', 'Materials', matTotal, false, null);

  const dielFolder = makeTreeFolder('mat_dielectrics', 'Dielectrics', dielCount, true, 'sheath');
  if (p.ground && p.ground.type !== 'free_space') {
    const g = p.ground;
    dielFolder.body.appendChild(makeTreeItem(`Ground (${g.type})`, g.eps_r ? `εr=${g.eps_r}, σ=${g.sigma_s_per_m} S/m` : 'Boundary plane', null, null));
  }
  sheaths.forEach((sh, i) => {
    const matTxt = sh.material_name ? `${sh.material_name} · ` : `εr=${sh.eps_r}, tanδ=${sh.tan_delta ?? 0} · `;
    dielFolder.body.appendChild(makeTreeItem(`Sheath #${i + 1} (Tag ${sh.tag})`, `${matTxt}segs ${sh.seg_start}..${sh.seg_end}, r_out=${sh.outer_radius_m}m`, () => openPrimitiveWizard('sheath', i), () => { pushUndo(); p.sheaths.splice(i, 1); renderElementTree(); draw(); logMessage('info', `Removed sheath #${i + 1}`); }));
  });
  slabs.forEach((sl, i) => {
    const matTxt = sl.material_name || `εr=${sl.eps_r}, μr=${sl.mu_r ?? 1}`;
    dielFolder.body.appendChild(makeTreeItem(sl.name || `Slab #${i + 1}`, `${matTxt} · size (${sl.size.join('×')})m`, () => openPrimitiveWizard('slab', i), () => { pushUndo(); p.dielectric_slabs.splice(i, 1); renderElementTree(); draw(); logMessage('info', `Removed slab '${sl.name}'`); }));
  });
  if (!dielFolder.body.children.length) dielFolder.body.innerHTML = '<div class="tree-empty">Free space (no dielectrics)</div>';
  matFolder.body.appendChild(dielFolder.wrap);

  const condFolder = makeTreeFolder('mat_conductors', 'Conductors', condCount, true, 'wire');
  geom.forEach((g, idx) => {
    condFolder.body.appendChild(makeTreeItem(`#${idx + 1} ${g.type} (tag ${g.tag ?? '-'})`, formatElementSummary(g), () => openElementEditor(idx), () => removeGeom(idx)));
  });
  patches.forEach((pt, idx) => {
    condFolder.body.appendChild(makeTreeItem(`Patch #${idx + 1}`, `area=${pt.area_m2} m² at (${pt.center.x}, ${pt.center.y}, ${pt.center.z})`, () => openPrimitiveWizard('patch', idx), () => { pushUndo(); p.patches.splice(idx, 1); renderElementTree(); draw(); logMessage('info', `Removed patch #${idx + 1}`); }));
  });
  meshes.forEach((ms, idx) => {
    condFolder.body.appendChild(makeTreeItem(`Mesh: ${ms.name || ('Mesh ' + (idx + 1))}`, `${(ms.triangles || []).length} tris, ${(ms.vertices || []).length} verts`, null, () => { pushUndo(); p.meshes.splice(idx, 1); renderElementTree(); draw(); logMessage('info', `Removed mesh '${ms.name}'`); }));
  });
  loads.forEach((ld, idx) => {
    condFolder.body.appendChild(makeTreeItem(`Load #${idx + 1} (${ld.type})`, `tag ${ld.tag}, segs ${ld.seg_start}..${ld.seg_end}`, () => openPrimitiveWizard('load', idx), () => { pushUndo(); p.loads.splice(idx, 1); renderElementTree(); draw(); logMessage('info', `Removed load #${idx + 1}`); }));
  });
  tls.forEach((tl, idx) => {
    condFolder.body.appendChild(makeTreeItem(`TL #${idx + 1} (Z0=${tl.z0_ohm} Ω)`, `(${tl.tag1}:${tl.seg1}) ↔ (${tl.tag2}:${tl.seg2})`, null, () => { pushUndo(); p.transmission_lines.splice(idx, 1); renderElementTree(); draw(); }));
  });
  condAsns.forEach((ca, idx) => {
    const segTxt = ca.seg_start > 0 ? `segs ${ca.seg_start}..${ca.seg_end || ca.seg_start}` : 'all segs';
    condFolder.body.appendChild(makeTreeItem(`Metal: ${ca.material_name} (Tag ${ca.tag})`, segTxt, () => openPrimitiveWizard('conductor', idx), () => { pushUndo(); p.conductor_assignments.splice(idx, 1); renderElementTree(); logMessage('info', `Removed conductor '${ca.material_name}'`); }));
  });
  if (!condFolder.body.children.length) condFolder.body.innerHTML = '<div class="tree-empty">No conductors</div>';
  matFolder.body.appendChild(condFolder.wrap);

  const custFolder = makeTreeFolder('mat_custom', 'Custom', customMats.length + condMats.length, true, 'material');
  customMats.forEach((m, i) => {
    custFolder.body.appendChild(makeTreeItem(m.name, `εr=${m.eps_r}, μr=${m.mu_r}, σ=${m.sigma_s_per_m} S/m`, () => openPrimitiveWizard('material', i), () => { pushUndo(); p.custom_materials.splice(i, 1); renderElementTree(); logMessage('info', `Removed material '${m.name}'`); }));
  });
  condMats.forEach((cm, i) => {
    custFolder.body.appendChild(makeTreeItem(`Metal: ${cm.name}`, `σ=${cm.sigma_s_per_m} S/m, roughness=${(cm.roughness && cm.roughness.type) || 'smooth'}`, null, () => { pushUndo(); p.conductor_materials.splice(i, 1); renderElementTree(); logMessage('info', `Removed custom metal '${cm.name}'`); }));
  });
  if (!custFolder.body.children.length) custFolder.body.innerHTML = '<div class="tree-empty">No custom materials</div>';
  matFolder.body.appendChild(custFolder.wrap);
  root.appendChild(matFolder.wrap);

  const bcFolder = makeTreeFolder('boundary_conditions', 'Boundary Conditions', bcTotal, false, null);

  const portsFolder = makeTreeFolder('bc_ports', 'Ports', ports.length + exs.length, true, 'port');
  if (ports.length) {
    const termBar = document.createElement('div');
    termBar.className = 'port-term-bar';
    const lbl = document.createElement('span');
    lbl.style.cssText = 'font-size:10px;color:var(--text-muted);margin-right:2px';
    lbl.textContent = 'Terminate:';
    termBar.appendChild(lbl);
    [['driving', 'Drive', 'Set selected ports to Driving'], ['absorbing', 'Match Z0', 'Terminate selected ports with matched Z0'], ['short', 'Short', 'Short-circuit selected ports'], ['open', 'Open', 'Open-circuit selected ports'], ['complex_load', 'Load', 'Terminate selected ports with Complex Load']].forEach(([m, txt, tip]) => {
      const b = document.createElement('button');
      b.textContent = txt;
      b.title = tip;
      b.addEventListener('click', () => terminateSelectedPorts(m));
      termBar.appendChild(b);
    });
    portsFolder.body.appendChild(termBar);
  }
  ports.forEach((pt, i) => {
    const mode = pt.mode || 'driving';
    const pkind = pt.kind || 'lumped_delta_gap';
    const v = cx(pt.voltage ?? [1, 0]);
    const badge = `<span class="port-badge port-${mode}">${mode.replace('_', ' ')}</span>`;
    const diffTxt = pkind === 'differential_pair' ? ` / -(${pt.neg_tag ?? '?'}:${pt.neg_segment ?? '?'})` : '';
    const ampPh = (Number(pt.amplitude ?? 1) !== 1 || Number(pt.phase_deg ?? 0) !== 0) ? ` · ${Number(pt.amplitude ?? 1).toFixed(2)}∠${Number(pt.phase_deg ?? 0).toFixed(0)}°` : '';
    const sub = mode === 'driving'
      ? `Tag ${pt.tag}:${pt.segment}${diffTxt} · ${pkind.replace(/_/g, ' ')} · Z0=${pt.z0_ohm}Ω · V=${v.re.toFixed(1)}${v.im >= 0 ? '+' : '-'}j${Math.abs(v.im).toFixed(1)}V${ampPh}`
      : (mode === 'complex_load' ? `Tag ${pt.tag}:${pt.segment}${diffTxt} · Z_L=${cx(pt.load_impedance ?? [0, 0]).re}+j${cx(pt.load_impedance ?? [0, 0]).im}Ω` : `Tag ${pt.tag}:${pt.segment}${diffTxt} · Z0=${pt.z0_ohm}Ω`);
    const item = makeTreeItem(pt.name || `Port ${i + 1}`, sub, () => openPrimitiveWizard('port', i), () => { pushUndo(); p.ports.splice(i, 1); state.selectedPortIndices.delete(i); renderElementTree(); draw(); logMessage('info', `Removed port '${pt.name}'`); }, badge);
    const chk = document.createElement('input');
    chk.type = 'checkbox';
    chk.checked = state.selectedPortIndices.has(i);
    chk.title = 'Select port for termination';
    chk.style.width = 'auto';
    chk.addEventListener('change', () => { if (chk.checked) state.selectedPortIndices.add(i); else state.selectedPortIndices.delete(i); });
    item.insertBefore(chk, item.firstChild);
    const sel = document.createElement('select');
    sel.className = 'port-term-sel';
    sel.title = 'Port Termination Mode';
    [['driving', 'Driving'], ['absorbing', 'Match Z0'], ['short', 'Short'], ['open', 'Open'], ['complex_load', 'Load']].forEach(([mv, ml]) => {
      const o = document.createElement('option');
      o.value = mv; o.textContent = ml;
      if (mv === mode) o.selected = true;
      sel.appendChild(o);
    });
    sel.addEventListener('change', () => setPortMode(i, sel.value));
    item.insertBefore(sel, item.children[item.children.length - 2]);
    portsFolder.body.appendChild(item);
  });
  exs.forEach((ex, idx) => {
    let title = ex.type, detail = '';
    if (ex.type === 'voltage_source' || ex.type === 'current_slope_source') {
      const v = cx(ex.voltage ?? [1, 0]);
      title = ex.type === 'voltage_source' ? `V-Source (Tag ${ex.tag}, Seg ${ex.segment})` : `I-Slope (Tag ${ex.tag}, Seg ${ex.segment})`;
      detail = `V = ${v.re.toFixed(2)} ${v.im >= 0 ? '+' : '-'} j${Math.abs(v.im).toFixed(2)} V`;
    } else if (ex.type === 'plane_wave') { title = 'Plane Wave'; detail = `θ=${ex.theta_deg}° φ=${ex.phi_deg}°`; }
    else { title = 'Elementary Current'; detail = `M=${ex.moment} A·m`; }
    portsFolder.body.appendChild(makeTreeItem(title, detail, () => openExcitationEditor(idx), () => removeExcitation(idx), '<span class="port-badge port-driving">EX</span>'));
  });
  if (!portsFolder.body.children.length) portsFolder.body.innerHTML = '<div class="tree-empty">No ports or excitations</div>';
  bcFolder.body.appendChild(portsFolder.wrap);

  const monFolder = makeTreeFolder('bc_monitors', 'Field Monitors', monitors.length, true, 'monitor');
  monitors.forEach((m, i) => {
    let sub = '';
    if (m.type === 'near_field_slice') sub = `${(m.plane || 'xz').toUpperCase()} slice @ ${m.offset_m}m (span ${m.span_m}m, lim ${m.exposure_limit_w_per_m2 ?? 10} W/m²)`;
    else if (m.type === 'near_field_box') sub = `3D Box (${(m.size || []).join('×')})m · res (${(m.resolution || []).join('×')})`;
    else if (m.type === 'near_field_point') sub = `Point (${(m.position || []).join(', ')})`;
    else if (m.type === 'far_field_cut') sub = `Far-Field ${m.cut_plane} @ ${m.fixed_angle_deg}° (step ${m.step_deg}°)`;
    else if (m.type === 'far_field_sphere') sub = `3D Sphere (Δθ=${m.theta_step_deg}°, Δφ=${m.phi_step_deg}°)`;
    else if (m.type === 'rcs_monitor') sub = `RCS ${m.cut_plane} (inc θ=${m.incident_theta_deg}°, φ=${m.incident_phi_deg}°)`;
    else if (m.type === 'current_monitor') sub = `Wire Current (Tag ${m.tag}, segs ${m.seg_start || 'all'}..${m.seg_end || 'end'})`;
    const resEntry = state.monitorResults[i];
    const item = makeTreeItem(m.name || `Monitor ${i + 1}`, sub, () => openPrimitiveWizard('monitor', i), () => { pushUndo(); p.field_monitors.splice(i, 1); state.monitorResults.splice(i, 1); renderElementTree(); emitState('monitorsEvaluated'); draw(); logMessage('info', `Removed monitor '${m.name}'`); });
    if (resEntry) {
      const visBtn = document.createElement('button');
      visBtn.textContent = state.monitorVisible[i] === false ? 'Show' : 'Hide';
      visBtn.style.cssText = 'padding:2px 5px;font-size:9px';
      visBtn.addEventListener('click', () => { state.monitorVisible[i] = state.monitorVisible[i] === false; renderElementTree(); emitState('monitorsEvaluated'); draw(); });
      const csvBtn = document.createElement('button');
      csvBtn.textContent = 'CSV';
      csvBtn.style.cssText = 'padding:2px 5px;font-size:9px';
      csvBtn.addEventListener('click', () => downloadBlob(`${(m.name || 'monitor').replace(/[^a-zA-Z0-9_-]/g, '_')}.csv`, resEntry.csv, 'text/csv'));
      const jsonBtn = document.createElement('button');
      jsonBtn.textContent = 'JSON';
      jsonBtn.style.cssText = 'padding:2px 5px;font-size:9px';
      jsonBtn.addEventListener('click', () => downloadBlob(`${(m.name || 'monitor').replace(/[^a-zA-Z0-9_-]/g, '_')}.json`, JSON.stringify(resEntry.output, null, 2), 'application/json'));
      item.appendChild(visBtn); item.appendChild(csvBtn); item.appendChild(jsonBtn);
    }
    monFolder.body.appendChild(item);
  });
  if (monitors.length) {
    const runBtn = document.createElement('button');
    runBtn.textContent = 'Evaluate All Monitors';
    runBtn.style.cssText = 'width:100%;margin-top:4px;padding:4px 8px;font-size:11px';
    runBtn.addEventListener('click', () => runMonitors());
    monFolder.body.appendChild(runBtn);
  }
  if (!monFolder.body.children.length) monFolder.body.innerHTML = '<div class="tree-empty">No field monitors</div>';
  bcFolder.body.appendChild(monFolder.wrap);
  root.appendChild(bcFolder.wrap);
}

export function openElementEditor(idx) {
  const g = state.currentProject.geometry[idx];
  if (!g) return;
  state.editingElementIdx = idx;
  document.getElementById('elem-modal-title').textContent = `Edit Element #${idx + 1} (${g.type})`;
  const box = document.getElementById('elem-editor-fields');
  if (g.type === 'wire') {
    box.innerHTML = `<div class="row"><div style="flex:1"><label>Tag</label><input id="el-tag" type="number" value="${g.tag}"/></div><div style="flex:1"><label>Segments</label><input id="el-segs" type="number" min="1" value="${g.segments}"/></div><div style="flex:1"><label>Radius (m)</label><input id="el-rad" value="${g.radius}"/></div></div><label>Start Point (x1, y1, z1)</label><div class="row"><input id="el-x1" value="${g.start.x}"/><input id="el-y1" value="${g.start.y}"/><input id="el-z1" value="${g.start.z}"/></div><label>End Point (x2, y2, z2)</label><div class="row"><input id="el-x2" value="${g.end.x}"/><input id="el-y2" value="${g.end.y}"/><input id="el-z2" value="${g.end.z}"/></div><div class="row"><div style="flex:1"><label>Length Taper Ratio (opt)</label><input id="el-lrat" value="${g.length_ratio ?? ''}" placeholder="1.0"/></div><div style="flex:1"><label>Radius Taper Ratio (opt)</label><input id="el-rrat" value="${g.radius_ratio ?? ''}" placeholder="1.0"/></div></div>`;
  } else if (g.type === 'arc') {
    box.innerHTML = `<div class="row"><div style="flex:1"><label>Tag</label><input id="el-tag" type="number" value="${g.tag}"/></div><div style="flex:1"><label>Segments</label><input id="el-segs" type="number" min="1" value="${g.segments}"/></div></div><div class="row"><div style="flex:1"><label>Arc Radius</label><input id="el-arad" value="${g.arc_radius}"/></div><div style="flex:1"><label>Wire Radius</label><input id="el-rad" value="${g.wire_radius}"/></div></div><div class="row"><div style="flex:1"><label>Start Angle (deg)</label><input id="el-a1" value="${g.start_angle_deg}"/></div><div style="flex:1"><label>End Angle (deg)</label><input id="el-a2" value="${g.end_angle_deg}"/></div></div>`;
  } else if (g.type === 'helix') {
    box.innerHTML = `<div class="row"><div style="flex:1"><label>Tag</label><input id="el-tag" type="number" value="${g.tag}"/></div><div style="flex:1"><label>Segments</label><input id="el-segs" type="number" min="1" value="${g.segments}"/></div><div style="flex:1"><label>Wire Radius</label><input id="el-rad" value="${g.wire_radius}"/></div></div><div class="row"><div style="flex:1"><label>Spacing</label><input id="el-sp" value="${g.spacing}"/></div><div style="flex:1"><label>Total Length</label><input id="el-hl" value="${g.total_length}"/></div></div><div class="row"><div style="flex:1"><label>Rx Start</label><input id="el-rx1" value="${g.radius_x_start}"/></div><div style="flex:1"><label>Ry Start</label><input id="el-ry1" value="${g.radius_y_start}"/></div></div><div class="row"><div style="flex:1"><label>Rx End</label><input id="el-rx2" value="${g.radius_x_end}"/></div><div style="flex:1"><label>Ry End</label><input id="el-ry2" value="${g.radius_y_end}"/></div></div>`;
  } else if (g.type === 'transform') {
    box.innerHTML = `<div class="row"><div style="flex:1"><label>Tag Increment</label><input id="el-tinc" type="number" value="${g.tag_increment}"/></div><div style="flex:1"><label>Repeat Count</label><input id="el-rep" type="number" value="${g.repeat_count}"/></div><div style="flex:1"><label>Start Tag</label><input id="el-stag" type="number" value="${g.start_tag ?? 0}"/></div></div><label>Rotate (deg X, Y, Z)</label><div class="row"><input id="el-rx" value="${g.rotate_deg.x}"/><input id="el-ry" value="${g.rotate_deg.y}"/><input id="el-rz" value="${g.rotate_deg.z}"/></div><label>Translate (m X, Y, Z)</label><div class="row"><input id="el-tx" value="${g.translate.x}"/><input id="el-ty" value="${g.translate.y}"/><input id="el-tz" value="${g.translate.z}"/></div>`;
  } else if (g.type === 'reflect') {
    box.innerHTML = `<label>Tag Increment</label><input id="el-tinc" type="number" style="width:100%" value="${g.tag_increment}"/><div class="row" style="margin-top:10px;"><label style="display:flex;align-items:center;gap:6px;margin:0;"><input id="el-refx" type="checkbox" ${g.reflect_x ? 'checked' : ''}/> Reflect X</label><label style="display:flex;align-items:center;gap:6px;margin:0;"><input id="el-refy" type="checkbox" ${g.reflect_y ? 'checked' : ''}/> Reflect Y</label><label style="display:flex;align-items:center;gap:6px;margin:0;"><input id="el-refz" type="checkbox" ${g.reflect_z ? 'checked' : ''}/> Reflect Z</label></div>`;
  } else if (g.type === 'scale') {
    box.innerHTML = `<label>Scale Factor</label><input id="el-sf" style="width:100%" value="${g.factor}"/>`;
  }
  openModal('modal-element-editor');
}

export function saveElementEditor() {
  const g = state.currentProject.geometry[state.editingElementIdx];
  if (!g) return;
  pushUndo();
  if (g.type === 'wire') {
    g.tag = Math.max(0, Number(document.getElementById('el-tag').value) || 1);
    g.segments = Math.max(1, Number(document.getElementById('el-segs').value) || 1);
    g.radius = parseExprOrNum(document.getElementById('el-rad').value);
    g.start = { x: parseExprOrNum(document.getElementById('el-x1').value), y: parseExprOrNum(document.getElementById('el-y1').value), z: parseExprOrNum(document.getElementById('el-z1').value) };
    g.end = { x: parseExprOrNum(document.getElementById('el-x2').value), y: parseExprOrNum(document.getElementById('el-y2').value), z: parseExprOrNum(document.getElementById('el-z2').value) };
    const lr = document.getElementById('el-lrat').value.trim(), rr = document.getElementById('el-rrat').value.trim();
    g.length_ratio = lr ? parseExprOrNum(lr) : null;
    g.radius_ratio = rr ? parseExprOrNum(rr) : null;
  } else if (g.type === 'arc') {
    g.tag = Math.max(0, Number(document.getElementById('el-tag').value) || 1);
    g.segments = Math.max(1, Number(document.getElementById('el-segs').value) || 1);
    g.arc_radius = parseExprOrNum(document.getElementById('el-arad').value);
    g.wire_radius = parseExprOrNum(document.getElementById('el-rad').value);
    g.start_angle_deg = parseExprOrNum(document.getElementById('el-a1').value);
    g.end_angle_deg = parseExprOrNum(document.getElementById('el-a2').value);
  } else if (g.type === 'helix') {
    g.tag = Math.max(0, Number(document.getElementById('el-tag').value) || 1);
    g.segments = Math.max(1, Number(document.getElementById('el-segs').value) || 1);
    g.wire_radius = parseExprOrNum(document.getElementById('el-rad').value);
    g.spacing = parseExprOrNum(document.getElementById('el-sp').value);
    g.total_length = parseExprOrNum(document.getElementById('el-hl').value);
    g.radius_x_start = parseExprOrNum(document.getElementById('el-rx1').value);
    g.radius_y_start = parseExprOrNum(document.getElementById('el-ry1').value);
    g.radius_x_end = parseExprOrNum(document.getElementById('el-rx2').value);
    g.radius_y_end = parseExprOrNum(document.getElementById('el-ry2').value);
  } else if (g.type === 'transform') {
    g.tag_increment = Math.max(0, Number(document.getElementById('el-tinc').value) || 0);
    g.repeat_count = Math.max(0, Number(document.getElementById('el-rep').value) || 0);
    g.start_tag = Math.max(0, Number(document.getElementById('el-stag').value) || 0);
    g.rotate_deg = { x: parseExprOrNum(document.getElementById('el-rx').value), y: parseExprOrNum(document.getElementById('el-ry').value), z: parseExprOrNum(document.getElementById('el-rz').value) };
    g.translate = { x: parseExprOrNum(document.getElementById('el-tx').value), y: parseExprOrNum(document.getElementById('el-ty').value), z: parseExprOrNum(document.getElementById('el-tz').value) };
  } else if (g.type === 'reflect') {
    g.tag_increment = Math.max(0, Number(document.getElementById('el-tinc').value) || 0);
    g.reflect_x = document.getElementById('el-refx').checked;
    g.reflect_y = document.getElementById('el-refy').checked;
    g.reflect_z = document.getElementById('el-refz').checked;
  } else if (g.type === 'scale') {
    g.factor = parseExprOrNum(document.getElementById('el-sf').value);
  }
  closeModals();
  emitState('projectChanged');
  logMessage('info', `Updated element #${state.editingElementIdx + 1} (${g.type})`);
}

export function openExcitationEditor(idx) {
  state.editingExcitationIdx = idx;
  const isNew = idx < 0 || !state.currentProject.excitations[idx];
  const ex = isNew ? { type: 'voltage_source', tag: 1, segment: 1, voltage: [1.0, 0.0] } : state.currentProject.excitations[idx];
  document.getElementById('ex-modal-title').textContent = isNew ? 'Add Excitation' : `Edit Excitation #${idx + 1}`;
  document.getElementById('ex-type').value = ex.type;
  renderExcitationTypeFields(ex);
  openModal('modal-excitation-editor');
}

export function renderExcitationTypeFields(exOverride) {
  const type = document.getElementById('ex-type').value;
  const ex = exOverride || (state.editingExcitationIdx >= 0 ? state.currentProject.excitations[state.editingExcitationIdx] : {}) || {};
  const box = document.getElementById('ex-editor-fields');
  if (type === 'voltage_source' || type === 'current_slope_source') {
    const tagOpts = state.currentProject.geometry.filter(g => g.tag !== undefined).map(g => `<option value="${g.tag}" ${Number(ex.tag) === Number(g.tag) ? 'selected' : ''}>Tag ${g.tag} (${g.type}, ${g.segments ?? '?'} segs)</option>`).join('');
    const v = cx(ex.voltage ?? [1.0, 0.0]);
    box.innerHTML = `<label>Source Element (Tag)</label><div class="row"><select id="ex-tag-sel"><option value="">Custom tag...</option>${tagOpts}</select><input id="ex-tag" type="number" min="0" value="${ex.tag ?? 1}" style="max-width:90px"/></div><label>Segment Index (1-based within tag)</label><input id="ex-seg" type="number" min="1" style="width:100%" value="${ex.segment ?? 1}"/><div class="row"><div style="flex:1"><label>Voltage Real (V)</label><input id="ex-vre" type="number" step="0.1" value="${v.re}"/></div><div style="flex:1"><label>Voltage Imag (V)</label><input id="ex-vim" type="number" step="0.1" value="${v.im}"/></div></div>`;
    document.getElementById('ex-tag-sel')?.addEventListener('change', e => { document.getElementById('ex-tag').value = e.target.value; });
  } else if (type === 'plane_wave') {
    box.innerHTML = `<div class="row"><div style="flex:1"><label>Theta (deg)</label><input id="ex-th" type="number" step="1" value="${ex.theta_deg ?? 90}"/></div><div style="flex:1"><label>Phi (deg)</label><input id="ex-ph" type="number" step="1" value="${ex.phi_deg ?? 0}"/></div></div><div class="row"><div style="flex:1"><label>Eta Pol (deg)</label><input id="ex-eta" type="number" step="1" value="${ex.eta_deg ?? 0}"/></div><div style="flex:1"><label>Axial Ratio</label><input id="ex-ar" type="number" step="0.1" value="${ex.axial_ratio ?? 0}"/></div></div>`;
  } else {
    const pos = ex.position || [0, 0, 0];
    box.innerHTML = `<label>Position (x, y, z)</label><div class="row"><input id="ex-px" type="number" step="0.05" value="${pos[0]}"/><input id="ex-py" type="number" step="0.05" value="${pos[1]}"/><input id="ex-pz" type="number" step="0.05" value="${pos[2]}"/></div><div class="row"><div style="flex:1"><label>Theta (deg)</label><input id="ex-th" type="number" step="1" value="${ex.theta_deg ?? 0}"/></div><div style="flex:1"><label>Phi (deg)</label><input id="ex-ph" type="number" step="1" value="${ex.phi_deg ?? 0}"/></div><div style="flex:1"><label>Moment (A·m)</label><input id="ex-mom" type="number" step="0.1" value="${ex.moment ?? 1.0}"/></div></div>`;
  }
}

export function saveExcitationEditor() {
  const type = document.getElementById('ex-type').value;
  let ex;
  if (type === 'voltage_source' || type === 'current_slope_source') {
    ex = { type, tag: Math.max(0, Number(document.getElementById('ex-tag').value) || 0), segment: Math.max(1, Number(document.getElementById('ex-seg').value) || 1), voltage: [Number(document.getElementById('ex-vre').value) || 0, Number(document.getElementById('ex-vim').value) || 0] };
  } else if (type === 'plane_wave') {
    ex = { type, theta_deg: Number(document.getElementById('ex-th').value) || 0, phi_deg: Number(document.getElementById('ex-ph').value) || 0, eta_deg: Number(document.getElementById('ex-eta').value) || 0, axial_ratio: Number(document.getElementById('ex-ar').value) || 0 };
  } else {
    ex = { type, position: [Number(document.getElementById('ex-px').value) || 0, Number(document.getElementById('ex-py').value) || 0, Number(document.getElementById('ex-pz').value) || 0], theta_deg: Number(document.getElementById('ex-th').value) || 0, phi_deg: Number(document.getElementById('ex-ph').value) || 0, moment: Number(document.getElementById('ex-mom').value) || 1.0 };
  }
  pushUndo();
  if (!state.currentProject.excitations) state.currentProject.excitations = [];
  if (state.editingExcitationIdx < 0 || state.editingExcitationIdx >= state.currentProject.excitations.length) {
    state.currentProject.excitations.push(ex);
    logMessage('info', `Added excitation (${type})`);
  } else {
    state.currentProject.excitations[state.editingExcitationIdx] = ex;
    logMessage('info', `Updated excitation #${state.editingExcitationIdx + 1} (${type})`);
  }
  closeModals();
  renderElementTree();
  draw();
}

function nextAvailableTag() {
  let maxTag = 0;
  (state.currentProject.geometry || []).forEach(g => { if (Number(g.tag) > maxTag) maxTag = Number(g.tag); });
  return maxTag + 1;
}

function getWizardSteps(kind) {
  const defs = {
    wire: [
      { title: 'Wire (GW) — Endpoints', hint: 'Define start and end coordinates. Variables and JS expressions (e.g. -half_len, 0.25*lambda) are supported.', fields: [{ id: 'tag', label: 'Element Tag', type: 'number', row: 'meta' }, { id: 'x1', label: 'Start X', row: 'p1' }, { id: 'y1', label: 'Start Y', row: 'p1' }, { id: 'z1', label: 'Start Z', row: 'p1' }, { id: 'x2', label: 'End X', row: 'p2' }, { id: 'y2', label: 'End Y', row: 'p2' }, { id: 'z2', label: 'End Z', row: 'p2' }] },
      { title: 'Wire (GW) — Segmentation & Radius', hint: 'Choose segment count (odd recommended for center feed) and wire radius.', fields: [{ id: 'segments', label: 'Segments', type: 'number', row: 's1' }, { id: 'radius', label: 'Wire Radius (m or expr)', row: 's1' }] }
    ],
    arc: [
      { title: 'Wire Arc (GA) — Geometry', hint: 'Circular arc in the X-Z plane. Expressions allowed.', fields: [{ id: 'tag', label: 'Element Tag', type: 'number', row: 'a0' }, { id: 'arc_radius', label: 'Arc Radius', row: 'a0' }, { id: 'start_angle_deg', label: 'Start Angle (deg)', row: 'a1' }, { id: 'end_angle_deg', label: 'End Angle (deg)', row: 'a1' }] },
      { title: 'Wire Arc (GA) — Segmentation', hint: 'Set segment count and conductor wire radius.', fields: [{ id: 'segments', label: 'Segments', type: 'number', row: 'a2' }, { id: 'wire_radius', label: 'Wire Radius', row: 'a2' }] }
    ],
    helix: [
      { title: 'Helix (GH) — Pitch & Length', hint: 'Helix along the Z axis. Supports variable expressions.', fields: [{ id: 'tag', label: 'Element Tag', type: 'number', row: 'h0' }, { id: 'segments', label: 'Segments', type: 'number', row: 'h0' }, { id: 'spacing', label: 'Turn Spacing', row: 'h1' }, { id: 'total_length', label: 'Total Length', row: 'h1' }] },
      { title: 'Helix (GH) — Radii', hint: 'Set start/end helix radii and conductor radius.', fields: [{ id: 'radius_x_start', label: 'Rx Start', row: 'h2' }, { id: 'radius_y_start', label: 'Ry Start', row: 'h2' }, { id: 'radius_x_end', label: 'Rx End', row: 'h3' }, { id: 'radius_y_end', label: 'Ry End', row: 'h3' }, { id: 'wire_radius', label: 'Wire Radius', row: 'h4' }] }
    ],
    patch: [
      { title: 'Surface Patch (SP) — Center & Area', hint: 'Define conducting patch center coordinates and area (m²).', fields: [{ id: 'cx', label: 'Center X', row: 'pc' }, { id: 'cy', label: 'Center Y', row: 'pc' }, { id: 'cz', label: 'Center Z', row: 'pc' }, { id: 'area_m2', label: 'Area (m²)', row: 'pa' }] },
      { title: 'Surface Patch (SP) — Normal Vector', hint: 'Outward unit normal vector (nx, ny, nz).', fields: [{ id: 'nx', label: 'Normal X', row: 'pn' }, { id: 'ny', label: 'Normal Y', row: 'pn' }, { id: 'nz', label: 'Normal Z', row: 'pn' }] }
    ],
    transform: [
      { title: 'Transform / Array (GM) — Translation & Rotation', hint: 'Move existing geometry or generate array copies.', fields: [{ id: 'tx', label: 'Translate X', row: 'tr1' }, { id: 'ty', label: 'Translate Y', row: 'tr1' }, { id: 'tz', label: 'Translate Z', row: 'tr1' }, { id: 'rx', label: 'Rotate X (deg)', row: 'tr2' }, { id: 'ry', label: 'Rotate Y (deg)', row: 'tr2' }, { id: 'rz', label: 'Rotate Z (deg)', row: 'tr2' }] },
      { title: 'Transform / Array (GM) — Copies', hint: 'repeat=0 moves in place; repeat>0 creates array copies.', fields: [{ id: 'repeat_count', label: 'Repeat Count', type: 'number', row: 'tr3' }, { id: 'tag_increment', label: 'Tag Increment', type: 'number', row: 'tr3' }, { id: 'start_tag', label: 'Start Tag (0=all)', type: 'number', row: 'tr3' }] }
    ],
    reflect: [
      { title: 'Reflect Symmetry (GX)', hint: 'Mirror existing geometry across coordinate planes.', fields: [{ id: 'tag_increment', label: 'Tag Increment', type: 'number', row: 'rf0' }, { id: 'reflect_x', label: 'Reflect X (Y-Z plane)', type: 'checkbox', row: 'rf1' }, { id: 'reflect_y', label: 'Reflect Y (X-Z plane)', type: 'checkbox', row: 'rf1' }, { id: 'reflect_z', label: 'Reflect Z (X-Y plane)', type: 'checkbox', row: 'rf1' }] }
    ],
    load: [
      { title: 'Impedance Load (LD) — Placement', hint: 'Select target tag and 1-based segment range.', fields: [{ id: 'load_type', label: 'Load Type', type: 'select', options: [['series_rlc', 'Series RLC (LD 0)'], ['parallel_rlc', 'Parallel RLC (LD 1)'], ['fixed_impedance', 'Fixed Z (LD 4)'], ['conductivity', 'Conductivity (LD 5)']], row: 'ld0' }, { id: 'tag', label: 'Tag (0=all)', type: 'number', row: 'ld1' }, { id: 'seg_start', label: 'Seg Start', type: 'number', row: 'ld1' }, { id: 'seg_end', label: 'Seg End', type: 'number', row: 'ld1' }] },
      { title: 'Impedance Load (LD) — Values', hint: 'Enter R/L/C, fixed R+jX, or conductivity σ (S/m).', fields: [{ id: 'r_ohm', label: 'R (Ω) / σ (S/m)', row: 'ld2' }, { id: 'l_henry', label: 'L (H) / X (Ω)', row: 'ld2' }, { id: 'c_farad', label: 'C (F)', row: 'ld2' }] }
    ],
    conductor: [
      { title: 'Conductor Metal — Assignment', hint: 'Assign a standard metal preset or custom conductor to wire elements.', fields: [{ id: 'material_name', label: 'Metal Preset / Custom Name', type: 'select', options: [['Copper', 'Copper (5.8e7 S/m)'], ['Aluminum', 'Aluminum (3.5e7 S/m)'], ['Silver', 'Silver (6.3e7 S/m)'], ['Gold', 'Gold (4.1e7 S/m)'], ['Brass', 'Brass (1.5e7 S/m)'], ['Stainless Steel (304)', 'Stainless Steel 304'], ['Copper-Clad Steel (CCS)', 'Copper-Clad Steel (CCS)'], ['Silver-Plated Copper', 'Silver-Plated Copper'], ['Litz Wire (660/46)', 'Litz Wire (660/46)'], ['PEC', 'PEC (Lossless)'], ['__custom__', 'Define Custom Metal...']], row: 'cm0' }, { id: 'tag', label: 'Tag (0=all)', type: 'number', row: 'cm1' }, { id: 'seg_start', label: 'Seg Start (0=all)', type: 'number', row: 'cm1' }, { id: 'seg_end', label: 'Seg End', type: 'number', row: 'cm1' }] },
      { title: 'Conductor Metal — Roughness, Plating & Litz (Custom)', hint: 'Used when defining a custom metal (Hammerstad-Jensen/Groiss roughness, plating, Litz, or sheet R).', fields: [{ id: 'custom_name', label: 'Custom Name', row: 'cm2' }, { id: 'sigma', label: 'Conductivity σ (S/m)', row: 'cm2' }, { id: 'roughness_type', label: 'Roughness Model', type: 'select', options: [['smooth', 'Smooth'], ['hammerstad_jensen', 'Hammerstad-Jensen'], ['groiss', 'Groiss']], row: 'cm3' }, { id: 'rq_um', label: 'RMS Roughness Rq (μm)', row: 'cm3' }, { id: 'litz_strands', label: 'Litz Strands', type: 'number', row: 'cm4' }, { id: 'sheet_r', label: 'Sheet R (Ω/sq, opt)', row: 'cm4' }] }
    ],
    sheath: [
      { title: 'Dielectric Sheath (IS) — Target', hint: 'Attach a NEC-4 dielectric/ferrite jacket to wire segments.', fields: [{ id: 'tag', label: 'Tag', type: 'number', row: 'sh0' }, { id: 'seg_start', label: 'Seg Start', type: 'number', row: 'sh0' }, { id: 'seg_end', label: 'Seg End', type: 'number', row: 'sh0' }] },
      { title: 'Dielectric Sheath (IS) — Material & Radius', hint: 'Choose a preset/custom material name or set εr, tanδ, σ, and outer radius.', fields: [{ id: 'material_name', label: 'Material Preset (opt, e.g. PTFE (Teflon), FR4, NiZn Ferrite (Mix 43))', row: 'sh1' }, { id: 'eps_r', label: 'εr', row: 'sh2' }, { id: 'tan_delta', label: 'tan δ', row: 'sh2' }, { id: 'sigma_s_per_m', label: 'σ (S/m)', row: 'sh2' }, { id: 'outer_radius_m', label: 'Outer Radius (m)', row: 'sh3' }] }
    ],
    slab: [
      { title: '3D Dielectric Slab — Geometry', hint: 'Axis-aligned 3D dielectric/magnetic substrate volume.', fields: [{ id: 'name', label: 'Slab Name', row: 'sl0' }, { id: 'cx', label: 'Center X', row: 'sl1' }, { id: 'cy', label: 'Center Y', row: 'sl1' }, { id: 'cz', label: 'Center Z', row: 'sl1' }, { id: 'sx', label: 'Size X (m)', row: 'sl2' }, { id: 'sy', label: 'Size Y (m)', row: 'sl2' }, { id: 'sz', label: 'Size Z (m)', row: 'sl2' }] },
      { title: '3D Dielectric Slab — Material', hint: 'Assign a preset/custom material or enter εr, tanδ, μr, μr″.', fields: [{ id: 'material_name', label: 'Material Preset (opt, e.g. FR4, Rogers RO4350B)', row: 'sl3' }, { id: 'eps_r', label: 'εr', row: 'sl4' }, { id: 'tan_delta', label: 'tan δ', row: 'sl4' }, { id: 'mu_r', label: 'μr′', row: 'sl5' }, { id: 'mu_r_imag', label: 'μr″ (Ferrite Loss)', row: 'sl5' }] }
    ],
    material: [
      { title: 'Custom Material — Base Properties', hint: 'Define a dielectric, lossy, dispersive, or ferrite material under Materials \\ Custom.', fields: [{ id: 'name', label: 'Material Name', row: 'm0' }, { id: 'eps_r', label: 'εr', row: 'm1' }, { id: 'tan_delta', label: 'tan δ', row: 'm1' }, { id: 'sigma_s_per_m', label: 'σ (S/m)', row: 'm1' }, { id: 'mu_r', label: 'μr′', row: 'm2' }, { id: 'mu_r_imag', label: 'μr″ (Magnetic Loss)', row: 'm2' }, { id: 'description', label: 'Description', row: 'm3' }] },
      { title: 'Custom Material — Dispersion & Anisotropy', hint: 'Optional Debye/Lorentz dispersion and diagonal εr tensor.', fields: [{ id: 'disp_type', label: 'Dispersion', type: 'select', options: [['constant', 'Constant (Non-Dispersive)'], ['debye', 'Debye Relaxation'], ['lorentz', 'Lorentz Resonance']], row: 'm4' }, { id: 'disp_p1', label: 'eps_inf', row: 'm5' }, { id: 'disp_p2', label: 'delta_eps', row: 'm5' }, { id: 'disp_p3', label: 'tau (s) / f0 (GHz)', row: 'm6' }, { id: 'disp_p4', label: 'gamma (GHz, Lorentz)', row: 'm6' }, { id: 'aniso_eps', label: 'Anisotropic diag εr (opt: ex,ey,ez)', row: 'm7' }] }
    ],
    port: [
      { title: 'Network Port — Feed & Attachment', hint: 'Choose port type (Lumped, Current-Slope, Coax, Differential Pair) and wire segment(s).', fields: [{ id: 'name', label: 'Port Name', row: 'pt0' }, { id: 'port_kind', label: 'Port Type', type: 'select', options: [['lumped_delta_gap', 'Lumped Delta-Gap (EX 0)'], ['current_slope', 'Current-Slope (EX 5)'], ['coaxial_feed', 'Coaxial / Waveguide Feed'], ['differential_pair', 'Differential Pair (+/-)']], row: 'pt0' }, { id: 'tag', label: '+Tag', type: 'number', row: 'pt1' }, { id: 'segment', label: '+Segment', type: 'number', row: 'pt1' }, { id: 'neg_tag', label: '-Tag (Diff)', type: 'number', row: 'pt2' }, { id: 'neg_segment', label: '-Seg (Diff)', type: 'number', row: 'pt2' }] },
      { title: 'Network Port — Mode, Weighting & Load', hint: 'Configure Driving/Absorbing/Short/Open/Complex Load, Z0, phase/amplitude, or RLC load.', fields: [{ id: 'mode', label: 'Port Mode', type: 'select', options: [['driving', 'Driving (Voltage Source)'], ['absorbing', 'Absorbing (Matched Z0)'], ['short', 'Short Circuit (0 Ω)'], ['open', 'Open Circuit (∞ Ω)'], ['complex_load', 'Complex Load (R+jX / RLC)']], row: 'pt3' }, { id: 'z0_ohm', label: 'Z0 (Ω)', row: 'pt3' }, { id: 'v_re', label: 'V Real (V)', row: 'pt4' }, { id: 'v_im', label: 'V Imag (V)', row: 'pt4' }, { id: 'amplitude', label: 'Amplitude', row: 'pt5' }, { id: 'phase_deg', label: 'Phase (deg)', row: 'pt5' }, { id: 'load_r', label: 'Load R (Ω)', row: 'pt6' }, { id: 'load_x', label: 'Load X (Ω)', row: 'pt6' }, { id: 'load_l', label: 'Load L (H)', row: 'pt7' }, { id: 'load_c', label: 'Load C (F)', row: 'pt7' }] }
    ],
    monitor: [
      { title: 'Field Monitor — Type', hint: 'Select Near-Field Slice/3D Box/Point, Far-Field Cut/Sphere, RCS, or Current Monitor.', fields: [{ id: 'name', label: 'Monitor Name', row: 'mn0' }, { id: 'mon_type', label: 'Monitor Type', type: 'select', options: [['near_field_slice', 'Near-Field Planar Slice (E/H/Exposure)'], ['near_field_box', 'Near-Field 3D Volume Box'], ['near_field_point', 'Near-Field Point Probe'], ['far_field_cut', 'Far-Field Polar Cut'], ['far_field_sphere', 'Far-Field 3D Sphere'], ['rcs_monitor', 'Radar Cross Section (RCS)'], ['current_monitor', 'Wire Current Monitor']], row: 'mn1' }] },
      { title: 'Field Monitor — Geometry & Limits', hint: 'Plane (xy/xz/yz), Cut (az/el), Point (x,y,z), Box size, Tag, or Exposure limit (W/m²).', fields: [{ id: 'plane', label: 'Plane / Cut / Point (x,y,z) / Tag', row: 'mn2' }, { id: 'offset_m', label: 'Offset (m) / Fixed Deg / Seg Start', row: 'mn2' }, { id: 'span_m', label: 'Span (m) / Step Deg / Seg End', row: 'mn3' }, { id: 'resolution', label: 'Grid Res / Incident θ (RCS)', row: 'mn3' }, { id: 'exposure_limit', label: 'FCC/ICNIRP Limit (W/m²) / Inc φ', row: 'mn4' }] }
    ]
  };
  return defs[kind] || [];
}

function defaultWizardData(kind, editIdx) {
  const p = state.currentProject;
  const hasEdit = typeof editIdx === 'number' && editIdx >= 0;
  if (kind === 'wire') return { tag: nextAvailableTag(), x1: '0', y1: '0', z1: '-0.25 * lambda', x2: '0', y2: '0', z2: '0.25 * lambda', segments: 11, radius: '0.001 * lambda' };
  if (kind === 'arc') return { tag: nextAvailableTag(), arc_radius: '0.25 * lambda', start_angle_deg: '0', end_angle_deg: '180', segments: 12, wire_radius: '0.001 * lambda' };
  if (kind === 'helix') return { tag: nextAvailableTag(), segments: 32, spacing: '0.24 * lambda', total_length: '0.96 * lambda', radius_x_start: '0.16 * lambda', radius_y_start: '0.16 * lambda', radius_x_end: '0.16 * lambda', radius_y_end: '0.16 * lambda', wire_radius: '0.002 * lambda' };
  if (kind === 'patch') { const pt = hasEdit ? p.patches[editIdx] : null; return pt ? { cx: pt.center.x, cy: pt.center.y, cz: pt.center.z, area_m2: pt.area_m2, nx: pt.normal.x, ny: pt.normal.y, nz: pt.normal.z } : { cx: '0', cy: '0', cz: '0', area_m2: '0.02', nx: '0', ny: '0', nz: '1' }; }
  if (kind === 'transform') return { tx: '0.5 * lambda', ty: '0', tz: '0', rx: '0', ry: '0', rz: '0', repeat_count: 1, tag_increment: 10, start_tag: 0 };
  if (kind === 'reflect') return { tag_increment: 10, reflect_x: true, reflect_y: false, reflect_z: false };
  if (kind === 'load') { const ld = hasEdit ? p.loads[editIdx] : null; return ld ? { load_type: ld.type, tag: ld.tag, seg_start: ld.seg_start, seg_end: ld.seg_end, r_ohm: ld.r_ohm ?? ld.sigma_s_per_m ?? (ld.z_ohm ? cx(ld.z_ohm).re : 50), l_henry: ld.l_henry ?? (ld.z_ohm ? cx(ld.z_ohm).im : 0), c_farad: ld.c_farad ?? 0 } : { load_type: 'series_rlc', tag: 1, seg_start: 1, seg_end: 1, r_ohm: '50', l_henry: '0', c_farad: '0' }; }
  if (kind === 'conductor') { const ca = hasEdit ? p.conductor_assignments[editIdx] : null; return ca ? { material_name: ca.material_name, tag: ca.tag, seg_start: ca.seg_start, seg_end: ca.seg_end, custom_name: ca.material_name, sigma: '5.8e7', roughness_type: 'smooth', rq_um: '0', litz_strands: 1, sheet_r: '' } : { material_name: 'Copper', tag: 0, seg_start: 0, seg_end: 0, custom_name: 'RoughCopper', sigma: '5.8e7', roughness_type: 'hammerstad_jensen', rq_um: '1.5', litz_strands: 1, sheet_r: '' }; }
  if (kind === 'sheath') { const sh = hasEdit ? p.sheaths[editIdx] : null; return sh ? { tag: sh.tag, seg_start: sh.seg_start, seg_end: sh.seg_end, material_name: sh.material_name || '', eps_r: sh.eps_r, tan_delta: sh.tan_delta ?? 0, sigma_s_per_m: sh.sigma_s_per_m, outer_radius_m: sh.outer_radius_m } : { tag: 1, seg_start: 1, seg_end: 21, material_name: 'PTFE (Teflon)', eps_r: '2.1', tan_delta: '0.0002', sigma_s_per_m: '0', outer_radius_m: '0.003' }; }
  if (kind === 'slab') { const sl = hasEdit ? p.dielectric_slabs[editIdx] : null; return sl ? { name: sl.name, cx: sl.center[0], cy: sl.center[1], cz: sl.center[2], sx: sl.size[0], sy: sl.size[1], sz: sl.size[2], material_name: sl.material_name || '', eps_r: sl.eps_r, tan_delta: sl.tan_delta ?? 0, mu_r: sl.mu_r ?? 1, mu_r_imag: sl.mu_r_imag ?? 0 } : { name: `Slab ${(p.dielectric_slabs || []).length + 1}`, cx: '0', cy: '0', cz: '-0.02', sx: '0.4', sy: '0.4', sz: '0.016', material_name: 'FR4', eps_r: '4.4', tan_delta: '0.02', mu_r: '1', mu_r_imag: '0' }; }
  if (kind === 'material') { const m = hasEdit ? p.custom_materials[editIdx] : null; return m ? { name: m.name, eps_r: m.eps_r, tan_delta: m.tan_delta ?? 0, sigma_s_per_m: m.sigma_s_per_m ?? 0, mu_r: m.mu_r ?? 1, mu_r_imag: m.mu_r_imag ?? 0, description: m.description || '', disp_type: (m.dispersion && m.dispersion.type) || 'constant', disp_p1: (m.dispersion && m.dispersion.eps_inf) ?? 2.0, disp_p2: (m.dispersion && m.dispersion.delta_eps) ?? 0.0, disp_p3: (m.dispersion && (m.dispersion.tau_s ?? m.dispersion.f0_ghz)) ?? 1e-11, disp_p4: (m.dispersion && m.dispersion.gamma_ghz) ?? 0.5, aniso_eps: m.anisotropy ? m.anisotropy.diag_eps_r.join(',') : '' } : { name: 'CustomSub', eps_r: '4.4', tan_delta: '0.02', sigma_s_per_m: '0', mu_r: '1.0', mu_r_imag: '0', description: 'Custom RF dielectric', disp_type: 'constant', disp_p1: '2.0', disp_p2: '0', disp_p3: '1e-11', disp_p4: '0.5', aniso_eps: '' }; }
  if (kind === 'port') { const pt = hasEdit ? p.ports[editIdx] : null; if (pt) { const v = cx(pt.voltage ?? [1, 0]); const zl = cx(pt.load_impedance ?? [0, 0]); return { name: pt.name, port_kind: pt.kind || 'lumped_delta_gap', tag: pt.tag, segment: pt.segment, neg_tag: pt.neg_tag ?? '', neg_segment: pt.neg_segment ?? '', mode: pt.mode || 'driving', z0_ohm: pt.z0_ohm ?? 50, v_re: v.re, v_im: v.im, amplitude: pt.amplitude ?? 1.0, phase_deg: pt.phase_deg ?? 0.0, load_r: zl.re, load_x: zl.im, load_l: pt.load_l_henry ?? 0, load_c: pt.load_c_farad ?? 0 }; } return { name: `Port ${(p.ports || []).length + 1}`, port_kind: 'lumped_delta_gap', tag: 1, segment: 1, neg_tag: '', neg_segment: '', mode: 'driving', z0_ohm: String(state.prefs.z0 || 50), v_re: '1', v_im: '0', amplitude: '1', phase_deg: '0', load_r: '50', load_x: '0', load_l: '0', load_c: '0' }; }
  if (kind === 'monitor') { const m = hasEdit ? p.field_monitors[editIdx] : null; if (m) { if (m.type === 'near_field_slice') return { name: m.name, mon_type: m.type, plane: m.plane, offset_m: m.offset_m, span_m: m.span_m, resolution: m.resolution, exposure_limit: m.exposure_limit_w_per_m2 ?? 10 }; if (m.type === 'near_field_box') return { name: m.name, mon_type: m.type, plane: m.center.join(','), offset_m: m.size[0], span_m: m.size[1], resolution: m.resolution[0], exposure_limit: m.exposure_limit_w_per_m2 ?? 10 }; if (m.type === 'near_field_point') return { name: m.name, mon_type: m.type, plane: m.position.join(','), offset_m: 0, span_m: 0, resolution: 1, exposure_limit: 10 }; if (m.type === 'far_field_cut') return { name: m.name, mon_type: m.type, plane: m.cut_plane, offset_m: m.fixed_angle_deg, span_m: m.step_deg, resolution: 72, exposure_limit: 0 }; if (m.type === 'far_field_sphere') return { name: m.name, mon_type: m.type, plane: 'sphere', offset_m: m.theta_step_deg, span_m: m.phi_step_deg, resolution: 36, exposure_limit: 0 }; if (m.type === 'rcs_monitor') return { name: m.name, mon_type: m.type, plane: m.cut_plane, offset_m: m.fixed_angle_deg, span_m: m.step_deg, resolution: m.incident_theta_deg, exposure_limit: m.incident_phi_deg }; if (m.type === 'current_monitor') return { name: m.name, mon_type: m.type, plane: String(m.tag), offset_m: m.seg_start, span_m: m.seg_end, resolution: 0, exposure_limit: 0 }; } return { name: `Monitor ${(p.field_monitors || []).length + 1}`, mon_type: 'near_field_slice', plane: 'xz', offset_m: '0', span_m: '2.0', resolution: '15', exposure_limit: '10.0' }; }
  return {};
}

export function openPrimitiveWizard(kind, editIdx = -1) {
  if (kind === 'excitation') { openExcitationEditor(editIdx); return; }
  const steps = getWizardSteps(kind);
  if (!steps.length) return;
  if (state.activeWorkflow !== 'model') emitState('navigate', { wf: 'model', sub: 'm-editor' });
  state.activeWizard = { kind, editIdx, step: 0, steps, data: defaultWizardData(kind, editIdx) };
  document.querySelectorAll('.prim-btn').forEach(b => b.classList.toggle('active', b.dataset.prim === kind));
  renderWizardStep();
  document.getElementById('primitive-wizard')?.classList.add('open');
  draw();
}

export function closePrimitiveWizard() {
  state.activeWizard = null;
  document.querySelectorAll('.prim-btn.active').forEach(b => b.classList.remove('active'));
  document.getElementById('primitive-wizard')?.classList.remove('open');
  draw();
}

function captureWizardStep() {
  if (!state.activeWizard) return;
  const stepDef = state.activeWizard.steps[state.activeWizard.step];
  stepDef.fields.forEach(f => {
    const el = document.getElementById('wiz-f-' + f.id);
    if (!el) return;
    state.activeWizard.data[f.id] = f.type === 'checkbox' ? el.checked : el.value;
  });
}

function renderWizardStep() {
  if (!state.activeWizard) return;
  const { step, steps, data } = state.activeWizard;
  const def = steps[step];
  document.getElementById('wiz-title').textContent = def.title;
  document.getElementById('wiz-step-tag').textContent = `Step ${step + 1} / ${steps.length}`;
  document.getElementById('wiz-hint').textContent = def.hint;
  const rows = new Map();
  def.fields.forEach(f => {
    const r = f.row || f.id;
    if (!rows.has(r)) rows.set(r, []);
    rows.get(r).push(f);
  });
  let html = '';
  for (const fields of rows.values()) {
    html += '<div class="row">';
    fields.forEach(f => {
      const val = data[f.id] ?? '';
      if (f.type === 'checkbox') {
        html += `<label style="display:flex;align-items:center;gap:5px;flex:1"><input id="wiz-f-${f.id}" type="checkbox" ${val ? 'checked' : ''}/> ${f.label}</label>`;
      } else if (f.type === 'select') {
        const opts = f.options.map(([ov, ol]) => `<option value="${ov}" ${String(val) === ov ? 'selected' : ''}>${ol}</option>`).join('');
        html += `<div style="flex:1"><label>${f.label}</label><select id="wiz-f-${f.id}">${opts}</select></div>`;
      } else {
        html += `<div style="flex:1"><label>${f.label}</label><input id="wiz-f-${f.id}" type="${f.type || 'text'}" value="${String(val).replace(/"/g, '&quot;')}"/></div>`;
      }
    });
    html += '</div>';
  }
  const body = document.getElementById('wiz-body');
  body.innerHTML = html;
  def.fields.forEach(f => {
    const el = document.getElementById('wiz-f-' + f.id);
    if (!el) return;
    const evName = (f.type === 'checkbox' || f.type === 'select') ? 'change' : 'input';
    el.addEventListener(evName, () => { captureWizardStep(); draw(); });
  });
  document.getElementById('wiz-back-btn').style.display = step > 0 ? '' : 'none';
  document.getElementById('wiz-next-btn').textContent = step === steps.length - 1 ? 'Finish' : 'Next';
}

export function wizardBack() {
  if (!state.activeWizard || state.activeWizard.step === 0) return;
  captureWizardStep();
  state.activeWizard.step--;
  renderWizardStep();
  draw();
}

export function wizardNext() {
  if (!state.activeWizard) return;
  captureWizardStep();
  if (state.activeWizard.step < state.activeWizard.steps.length - 1) {
    state.activeWizard.step++;
    renderWizardStep();
    draw();
  } else {
    commitPrimitiveWizard();
  }
}

function commitPrimitiveWizard() {
  if (!state.activeWizard) return;
  const { kind, editIdx, data } = state.activeWizard;
  const p = state.currentProject;
  const env = evaluateVariablesLocal();
  const numEval = (v, fb = 0) => evalExprLocal(parseExprOrNum(v), env, fb);
  pushUndo();
  if (kind === 'wire') {
    p.geometry.push({ type: 'wire', tag: Math.max(1, Number(data.tag) || nextAvailableTag()), segments: Math.max(1, Number(data.segments) || 11), start: { x: parseExprOrNum(data.x1), y: parseExprOrNum(data.y1), z: parseExprOrNum(data.z1) }, end: { x: parseExprOrNum(data.x2), y: parseExprOrNum(data.y2), z: parseExprOrNum(data.z2) }, radius: parseExprOrNum(data.radius), length_ratio: null, radius_ratio: null });
  } else if (kind === 'arc') {
    p.geometry.push({ type: 'arc', tag: Math.max(1, Number(data.tag) || nextAvailableTag()), segments: Math.max(1, Number(data.segments) || 12), arc_radius: parseExprOrNum(data.arc_radius), start_angle_deg: parseExprOrNum(data.start_angle_deg), end_angle_deg: parseExprOrNum(data.end_angle_deg), wire_radius: parseExprOrNum(data.wire_radius) });
  } else if (kind === 'helix') {
    p.geometry.push({ type: 'helix', tag: Math.max(1, Number(data.tag) || nextAvailableTag()), segments: Math.max(4, Number(data.segments) || 32), spacing: parseExprOrNum(data.spacing), total_length: parseExprOrNum(data.total_length), radius_x_start: parseExprOrNum(data.radius_x_start), radius_y_start: parseExprOrNum(data.radius_y_start), radius_x_end: parseExprOrNum(data.radius_x_end), radius_y_end: parseExprOrNum(data.radius_y_end), wire_radius: parseExprOrNum(data.wire_radius) });
  } else if (kind === 'patch') {
    const pt = { center: { x: numEval(data.cx, 0), y: numEval(data.cy, 0), z: numEval(data.cz, 0) }, normal: { x: numEval(data.nx, 0), y: numEval(data.ny, 0), z: numEval(data.nz, 1) }, area_m2: Math.max(1e-6, numEval(data.area_m2, 0.01)) };
    if (editIdx >= 0) p.patches[editIdx] = pt; else p.patches.push(pt);
  } else if (kind === 'transform') {
    p.geometry.push({ type: 'transform', tag_increment: Math.max(0, Number(data.tag_increment) || 0), repeat_count: Math.max(0, Number(data.repeat_count) || 0), rotate_deg: { x: parseExprOrNum(data.rx), y: parseExprOrNum(data.ry), z: parseExprOrNum(data.rz) }, translate: { x: parseExprOrNum(data.tx), y: parseExprOrNum(data.ty), z: parseExprOrNum(data.tz) }, start_tag: Math.max(0, Number(data.start_tag) || 0) });
  } else if (kind === 'reflect') {
    p.geometry.push({ type: 'reflect', tag_increment: Math.max(0, Number(data.tag_increment) || 0), reflect_x: !!data.reflect_x, reflect_y: !!data.reflect_y, reflect_z: !!data.reflect_z });
  } else if (kind === 'load') {
    const tag = Math.max(0, Number(data.tag) || 0), seg_start = Math.max(0, Number(data.seg_start) || 0), seg_end = Math.max(0, Number(data.seg_end) || 0);
    const r = numEval(data.r_ohm, 50), l = numEval(data.l_henry, 0), c = numEval(data.c_farad, 0);
    const ld = data.load_type === 'conductivity' ? { type: 'conductivity', tag, seg_start, seg_end, sigma_s_per_m: r } : (data.load_type === 'fixed_impedance' ? { type: 'fixed_impedance', tag, seg_start, seg_end, z_ohm: [r, l] } : { type: data.load_type, tag, seg_start, seg_end, r_ohm: r, l_henry: l, c_farad: c });
    if (editIdx >= 0) p.loads[editIdx] = ld; else p.loads.push(ld);
  } else if (kind === 'conductor') {
    let matName = data.material_name || 'Copper';
    if (matName === '__custom__') {
      matName = String(data.custom_name || 'CustomMetal').trim();
      const rt = data.roughness_type || 'smooth', rq = Math.max(0, numEval(data.rq_um, 0));
      const roughness = rt === 'hammerstad_jensen' ? { type: 'hammerstad_jensen', rq_um: rq } : (rt === 'groiss' ? { type: 'groiss', rq_um: rq } : { type: 'smooth' });
      const sr = String(data.sheet_r || '').trim();
      p.conductor_materials.push({ name: matName, is_pec: false, sigma_s_per_m: Math.max(1, numEval(data.sigma, 5.8e7)), mu_r: 1.0, roughness, plating_sigma_s_per_m: null, plating_thickness_um: null, litz_strands: Math.max(1, Number(data.litz_strands) || 1), sheet_resistance_ohm_per_sq: sr ? Math.max(0, numEval(sr, 0)) : null, description: 'Custom conductor' });
    }
    const ca = { tag: Math.max(0, Number(data.tag) || 0), seg_start: Math.max(0, Number(data.seg_start) || 0), seg_end: Math.max(0, Number(data.seg_end) || 0), material_name: matName };
    if (editIdx >= 0) p.conductor_assignments[editIdx] = ca; else p.conductor_assignments.push(ca);
  } else if (kind === 'sheath') {
    const mname = String(data.material_name || '').trim() || null;
    const sh = { tag: Math.max(0, Number(data.tag) || 1), seg_start: Math.max(1, Number(data.seg_start) || 1), seg_end: Math.max(1, Number(data.seg_end) || 1), eps_r: Math.max(1.0, numEval(data.eps_r, 3.5)), tan_delta: Math.max(0, numEval(data.tan_delta, 0)), sigma_s_per_m: Math.max(0, numEval(data.sigma_s_per_m, 0)), outer_radius_m: Math.max(1e-5, numEval(data.outer_radius_m, 0.003)), material_name: mname };
    if (editIdx >= 0) p.sheaths[editIdx] = sh; else p.sheaths.push(sh);
  } else if (kind === 'slab') {
    const mname = String(data.material_name || '').trim() || null;
    const sl = { name: String(data.name || 'Slab').trim(), material_name: mname, center: [numEval(data.cx, 0), numEval(data.cy, 0), numEval(data.cz, 0)], size: [Math.max(1e-4, numEval(data.sx, 0.4)), Math.max(1e-4, numEval(data.sy, 0.4)), Math.max(1e-4, numEval(data.sz, 0.016))], eps_r: Math.max(1.0, numEval(data.eps_r, 4.4)), tan_delta: Math.max(0, numEval(data.tan_delta, 0)), mu_r: Math.max(1e-3, numEval(data.mu_r, 1)), mu_r_imag: Math.max(0, numEval(data.mu_r_imag, 0)) };
    if (editIdx >= 0) p.dielectric_slabs[editIdx] = sl; else p.dielectric_slabs.push(sl);
  } else if (kind === 'material') {
    const dt = data.disp_type || 'constant';
    const dispersion = dt === 'debye' ? { type: 'debye', eps_inf: numEval(data.disp_p1, 2), delta_eps: numEval(data.disp_p2, 1), tau_s: Math.max(0, numEval(data.disp_p3, 1e-11)) } : (dt === 'lorentz' ? { type: 'lorentz', eps_inf: numEval(data.disp_p1, 2), delta_eps: numEval(data.disp_p2, 1), f0_ghz: Math.max(1e-3, numEval(data.disp_p3, 5)), gamma_ghz: Math.max(1e-3, numEval(data.disp_p4, 0.5)) } : { type: 'constant' });
    let anisotropy = null;
    const aStr = String(data.aniso_eps || '').trim();
    if (aStr) { const ps = aStr.split(',').map(s => numEval(s, 1)); if (ps.length === 3) anisotropy = { diag_eps_r: ps, diag_mu_r: [1, 1, 1] }; }
    const mat = { name: String(data.name || 'Custom').trim(), eps_r: Math.max(1.0, numEval(data.eps_r, 1.0)), mu_r: Math.max(1e-3, numEval(data.mu_r, 1.0)), mu_r_imag: Math.max(0, numEval(data.mu_r_imag, 0)), tan_delta: Math.max(0, numEval(data.tan_delta, 0)), sigma_s_per_m: Math.max(0, numEval(data.sigma_s_per_m, 0)), dispersion, anisotropy, description: String(data.description || '').trim() };
    if (editIdx >= 0) p.custom_materials[editIdx] = mat; else p.custom_materials.push(mat);
  } else if (kind === 'port') {
    const pk = data.port_kind || 'lumped_delta_gap';
    const pt = { name: String(data.name || 'Port').trim(), kind: pk, tag: Math.max(0, Number(data.tag) || 1), segment: Math.max(1, Number(data.segment) || 1), neg_tag: pk === 'differential_pair' && String(data.neg_tag).trim() !== '' ? Number(data.neg_tag) : null, neg_segment: pk === 'differential_pair' && String(data.neg_segment).trim() !== '' ? Number(data.neg_segment) : null, mode: data.mode || 'driving', z0_ohm: Math.max(0.1, numEval(data.z0_ohm, 50)), voltage: [numEval(data.v_re, 1), numEval(data.v_im, 0)], amplitude: numEval(data.amplitude, 1), phase_deg: numEval(data.phase_deg, 0), load_impedance: [numEval(data.load_r, 0), numEval(data.load_x, 0)], load_l_henry: Math.max(0, numEval(data.load_l, 0)), load_c_farad: Math.max(0, numEval(data.load_c, 0)) };
    if (editIdx >= 0) p.ports[editIdx] = pt; else p.ports.push(pt);
  } else if (kind === 'monitor') {
    const name = String(data.name || 'Monitor').trim();
    let mon;
    if (data.mon_type === 'near_field_point') { const parts = String(data.plane || '0,0,0').split(',').map(s => numEval(s, 0)); mon = { type: 'near_field_point', name, position: [parts[0] || 0, parts[1] || 0, parts[2] || 0] }; }
    else if (data.mon_type === 'near_field_box') { const parts = String(data.plane || '0,0,0').split(',').map(s => numEval(s, 0)); const s0 = Math.max(0.05, numEval(data.offset_m, 0.8)); const s1 = Math.max(0.05, numEval(data.span_m, s0)); const res = Math.max(2, Math.min(11, Math.round(numEval(data.resolution, 5)))); mon = { type: 'near_field_box', name, center: [parts[0] || 0, parts[1] || 0, parts[2] || 0], size: [s0, s1, s0], resolution: [res, res, res], exposure_limit_w_per_m2: Math.max(0.1, numEval(data.exposure_limit, 10)) }; }
    else if (data.mon_type === 'far_field_cut') { mon = { type: 'far_field_cut', name, cut_plane: String(data.plane || 'el').trim(), fixed_angle_deg: numEval(data.offset_m, 0), step_deg: Math.max(1, numEval(data.span_m, 5)) }; }
    else if (data.mon_type === 'far_field_sphere') { mon = { type: 'far_field_sphere', name, theta_step_deg: Math.max(2, numEval(data.offset_m, 10)), phi_step_deg: Math.max(2, numEval(data.span_m, 10)) }; }
    else if (data.mon_type === 'rcs_monitor') { mon = { type: 'rcs_monitor', name, cut_plane: String(data.plane || 'el').trim(), fixed_angle_deg: numEval(data.offset_m, 0), step_deg: Math.max(1, numEval(data.span_m, 5)), incident_theta_deg: numEval(data.resolution, 90), incident_phi_deg: numEval(data.exposure_limit, 0) }; }
    else if (data.mon_type === 'current_monitor') { mon = { type: 'current_monitor', name, tag: Math.max(0, Math.round(numEval(data.plane, 1))), seg_start: Math.max(0, Math.round(numEval(data.offset_m, 0))), seg_end: Math.max(0, Math.round(numEval(data.span_m, 0))) }; }
    else { mon = { type: 'near_field_slice', name, plane: ['xy', 'xz', 'yz'].includes(String(data.plane).toLowerCase()) ? String(data.plane).toLowerCase() : 'xz', offset_m: numEval(data.offset_m, 0), span_m: Math.max(0.1, numEval(data.span_m, 2.0)), resolution: Math.max(4, Math.round(numEval(data.resolution, 15))), exposure_limit_w_per_m2: Math.max(0.1, numEval(data.exposure_limit, 10)) }; }
    if (editIdx >= 0) p.field_monitors[editIdx] = mon; else p.field_monitors.push(mon);
  }
  const msgKind = kind;
  closePrimitiveWizard();
  emitState('projectChanged');
  logMessage('ok', `${editIdx >= 0 ? 'Updated' : 'Added'} ${msgKind}`);
}

export function initModelEditorTab() {
  document.getElementById('wiz-cancel-btn')?.addEventListener('click', closePrimitiveWizard);
  document.getElementById('wiz-back-btn')?.addEventListener('click', wizardBack);
  document.getElementById('wiz-next-btn')?.addEventListener('click', wizardNext);
  document.getElementById('btn-save-element')?.addEventListener('click', saveElementEditor);
  document.getElementById('ex-type')?.addEventListener('change', () => renderExcitationTypeFields());
  document.getElementById('btn-save-excitation')?.addEventListener('click', saveExcitationEditor);

  document.addEventListener('keydown', e => {
    if (e.key === 'Escape' && state.activeWizard) { closePrimitiveWizard(); return; }
    const tag = (document.activeElement && document.activeElement.tagName || '').toLowerCase();
    if (tag === 'input' || tag === 'textarea' || tag === 'select' || e.ctrlKey || e.metaKey || e.altKey) return;
    if (document.querySelector('.modal-backdrop.open')) return;
    if (state.activeWorkflow !== 'model') return;
    const map = { w: 'wire', a: 'arc', h: 'helix', p: 'patch', t: 'transform', r: 'reflect', l: 'load', c: 'conductor', i: 'sheath', b: 'slab', m: 'material', o: 'port', e: 'excitation', n: 'monitor' };
    const prim = map[e.key.toLowerCase()];
    if (prim) { e.preventDefault(); openPrimitiveWizard(prim); }
  });
}
