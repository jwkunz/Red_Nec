import { state } from '../state.js';
import { logMessage, downloadBlob } from '../console.js';
import { renderCartesianCanvas, exportCartesianSvg, exportCartesianCsv } from './cartesian.js';
import { renderPolarCanvas, exportPolarSvg, exportPolarCsv } from './polar.js';
import { renderSmithCanvas, exportSmithSvg, exportSmithCsv } from './smith.js';

let nextCardId = 1;

function defaultCards() {
  return [
    { id: nextCardId++, kind: 'cartesian', title: 'VSWR / Return Loss', metric: 'swr', scale: 'linear', portRow: 0, portCol: 0 },
    { id: nextCardId++, kind: 'cartesian', title: '|S_ij| Magnitude', metric: 'sparam', scale: 'db', portRow: 0, portCol: 0 },
    { id: nextCardId++, kind: 'polar', title: '2D Polar Radiation Cut', plane: 'el', scale: 'db', dynRange: 30 },
    { id: nextCardId++, kind: 'smith', title: 'Smith Chart Impedance', portRow: 0 }
  ];
}

let cards = defaultCards();
const hoverMap = new Map();

export function addPlotCard(preset) {
  if (preset === 'swr') cards.push({ id: nextCardId++, kind: 'cartesian', title: 'VSWR / Return Loss', metric: 'swr', scale: 'linear', portRow: 0, portCol: 0 });
  else if (preset === 'sparam') cards.push({ id: nextCardId++, kind: 'cartesian', title: '|S_ij| Magnitude', metric: 'sparam', scale: 'db', portRow: 0, portCol: 0 });
  else if (preset === 'impedance') cards.push({ id: nextCardId++, kind: 'cartesian', title: 'Impedance R / X', metric: 'impedance', scale: 'linear', portRow: 0, portCol: 0 });
  else if (preset === 'polar') cards.push({ id: nextCardId++, kind: 'polar', title: '2D Polar Radiation Cut', plane: 'el', scale: 'db', dynRange: 30 });
  else if (preset === 'smith') cards.push({ id: nextCardId++, kind: 'smith', title: 'Smith Chart Impedance', portRow: 0 });
  renderPlotBuilder();
}

export function resetPlotBuilderLayout() {
  cards = defaultCards();
  hoverMap.clear();
  renderPlotBuilder();
  logMessage('info', 'Reset 2D Plot Builder layout');
}

function moveCard(idx, delta) {
  const ni = idx + delta;
  if (ni < 0 || ni >= cards.length) return;
  const [c] = cards.splice(idx, 1);
  cards.splice(ni, 0, c);
  renderPlotBuilder();
}

function removeCard(id) {
  cards = cards.filter(c => c.id !== id);
  hoverMap.delete(id);
  renderPlotBuilder();
}

function exportCard(card, fmt) {
  let content = null;
  if (card.kind === 'cartesian') content = fmt === 'svg' ? exportCartesianSvg(card) : exportCartesianCsv(card);
  else if (card.kind === 'polar') content = fmt === 'svg' ? exportPolarSvg(card) : exportPolarCsv(card);
  else if (card.kind === 'smith') content = fmt === 'svg' ? exportSmithSvg(card) : exportSmithCsv(card);
  if (!content) { logMessage('warn', `No data available to export for '${card.title}'`); return; }
  const slug = card.title.toLowerCase().replace(/[^a-z0-9]+/g, '_');
  downloadBlob(`rednec_${slug}.${fmt}`, content, fmt === 'svg' ? 'image/svg+xml' : 'text/csv');
  logMessage('ok', `Exported rednec_${slug}.${fmt}`);
}

function paintCard(card, canvas, legendEl, readoutEl) {
  if (!canvas || !canvas.clientWidth) return;
  canvas.width = canvas.clientWidth;
  canvas.height = canvas.clientHeight || 240;
  const hover = hoverMap.get(card.id) || null;
  let res;
  if (card.kind === 'cartesian') {
    res = renderCartesianCanvas(canvas, card, hover);
    if (legendEl) {
      legendEl.innerHTML = (res.data.series || []).map(s => `<span><span class="plot2d-swatch" style="background:${s.color}"></span>${s.name}</span>`).join('');
    }
  } else if (card.kind === 'polar') {
    res = renderPolarCanvas(canvas, card, hover);
    if (legendEl) legendEl.innerHTML = `<span><span class="plot2d-swatch" style="background:#dc2626"></span>${card.plane === 'az' ? 'Azimuth Cut' : 'Elevation Cut'}</span>`;
  } else {
    res = renderSmithCanvas(canvas, card, hover);
    if (legendEl) legendEl.innerHTML = `<span><span class="plot2d-swatch" style="background:#f2e2c4"></span>${res.data.traceName}</span>`;
  }
  if (readoutEl) readoutEl.textContent = res.readout || '';
}

function buildCardControls(card, repaint) {
  const bar = document.createElement('div');
  bar.className = 'plot2d-controls';
  const nPorts = Math.max(1, (state.lastSParams && state.lastSParams.n_ports) || (state.currentProject.ports || []).length || 1);

  const addSelect = (label, opts, value, onChange) => {
    const lbl = document.createElement('label');
    lbl.textContent = label + ' ';
    const sel = document.createElement('select');
    opts.forEach(([v, t]) => {
      const o = document.createElement('option');
      o.value = String(v); o.textContent = t;
      if (String(v) === String(value)) o.selected = true;
      sel.appendChild(o);
    });
    sel.addEventListener('change', () => { onChange(sel.value); repaint(); });
    lbl.appendChild(sel);
    bar.appendChild(lbl);
  };

  if (card.kind === 'cartesian') {
    addSelect('Metric', [['swr', 'VSWR / RL'], ['sparam', '|S_ij|'], ['impedance', 'Impedance R/X'], ['gain_cut', 'Gain Cut']], card.metric, v => { card.metric = v; });
    addSelect('Scale', [['linear', 'Linear'], ['db', 'dB']], card.scale, v => { card.scale = v; });
    const pOpts = Array.from({ length: nPorts }, (_, i) => [i, `P${i + 1}`]);
    addSelect('i', pOpts, card.portRow, v => { card.portRow = Number(v); });
    addSelect('j', pOpts, card.portCol, v => { card.portCol = Number(v); });
  } else if (card.kind === 'polar') {
    addSelect('Plane', [['el', 'Elevation (θ)'], ['az', 'Azimuth (φ)']], card.plane, v => { card.plane = v; });
    addSelect('Scale', [['db', 'dB'], ['linear', 'Linear']], card.scale, v => { card.scale = v; });
    addSelect('Range', [[20, '20 dB'], [30, '30 dB'], [40, '40 dB'], [60, '60 dB']], card.dynRange, v => { card.dynRange = Number(v); });
  } else if (card.kind === 'smith') {
    const pOpts = Array.from({ length: nPorts }, (_, i) => [i, `Port ${i + 1}`]);
    addSelect('Port', pOpts, card.portRow, v => { card.portRow = Number(v); });
  }
  return bar;
}

export function renderPlotBuilder() {
  const grid = document.getElementById('plot2d-grid');
  if (!grid) return;
  grid.innerHTML = '';
  if (!cards.length) {
    grid.innerHTML = '<div class="card"><div class="tree-empty">No plot cards active. Use the toolbar above to add 2D charts.</div></div>';
    return;
  }
  cards.forEach((card, idx) => {
    const el = document.createElement('div');
    el.className = 'plot2d-card';

    const head = document.createElement('div');
    head.className = 'plot2d-head';
    const title = document.createElement('span');
    title.className = 'plot2d-title';
    title.textContent = card.title;
    const actions = document.createElement('span');
    actions.className = 'plot2d-actions';
    const mkBtn = (txt, tip, fn) => { const b = document.createElement('button'); b.textContent = txt; b.title = tip; b.addEventListener('click', fn); return b; };
    actions.appendChild(mkBtn('SVG', 'Export vector SVG', () => exportCard(card, 'svg')));
    actions.appendChild(mkBtn('CSV', 'Export CSV data', () => exportCard(card, 'csv')));
    if (idx > 0) actions.appendChild(mkBtn('←', 'Move left', () => moveCard(idx, -1)));
    if (idx < cards.length - 1) actions.appendChild(mkBtn('→', 'Move right', () => moveCard(idx, 1)));
    actions.appendChild(mkBtn('×', 'Remove plot card', () => removeCard(card.id)));
    head.appendChild(title);
    head.appendChild(actions);
    el.appendChild(head);

    const wrap = document.createElement('div');
    wrap.className = 'plot2d-canvas-wrap';
    const canvas = document.createElement('canvas');
    canvas.className = 'plot2d-canvas';
    wrap.appendChild(canvas);

    const foot = document.createElement('div');
    foot.className = 'plot2d-foot';
    const legendEl = document.createElement('div');
    legendEl.className = 'plot2d-legend';
    const readoutEl = document.createElement('div');
    readoutEl.className = 'plot2d-readout';
    foot.appendChild(legendEl);
    foot.appendChild(readoutEl);

    const repaint = () => paintCard(card, canvas, legendEl, readoutEl);
    el.appendChild(buildCardControls(card, repaint));
    el.appendChild(wrap);
    el.appendChild(foot);
    grid.appendChild(el);

    canvas.addEventListener('mousemove', e => {
      const rect = canvas.getBoundingClientRect();
      hoverMap.set(card.id, { x: e.clientX - rect.left, y: e.clientY - rect.top });
      repaint();
    });
    canvas.addEventListener('mouseleave', () => {
      hoverMap.delete(card.id);
      repaint();
    });
    requestAnimationFrame(repaint);
  });
}

export function initPlotBuilder() {
  document.getElementById('btn-plot-add-swr')?.addEventListener('click', () => addPlotCard('swr'));
  document.getElementById('btn-plot-add-sparam')?.addEventListener('click', () => addPlotCard('sparam'));
  document.getElementById('btn-plot-add-imp')?.addEventListener('click', () => addPlotCard('impedance'));
  document.getElementById('btn-plot-add-polar')?.addEventListener('click', () => addPlotCard('polar'));
  document.getElementById('btn-plot-add-smith')?.addEventListener('click', () => addPlotCard('smith'));
  document.getElementById('btn-plot-reset')?.addEventListener('click', resetPlotBuilderLayout);
  const grid = document.getElementById('plot2d-grid');
  if (grid && typeof ResizeObserver !== 'undefined') {
    new ResizeObserver(() => {
      if (state.activeWorkflow === 'visualize' && state.activeSubtab.visualize === 'v-plots') {
        renderPlotBuilder();
      }
    }).observe(grid);
  }
  renderPlotBuilder();
}
