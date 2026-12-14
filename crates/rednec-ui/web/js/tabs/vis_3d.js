import { state } from '../state.js';
import { draw } from '../viewport3d.js';
import { toggleNearField } from '../api.js';

export function renderOverlayMonitorToggles() {
  const box = document.getElementById('overlay-monitor-list');
  if (!box) return;
  box.innerHTML = '';
  if (!state.monitorResults.length) {
    box.innerHTML = '<div class="tree-empty">No evaluated monitors</div>';
    return;
  }
  state.monitorResults.forEach((entry, idx) => {
    const o = entry.output;
    const div = document.createElement('div');
    div.className = 'wire-item';
    const main = document.createElement('div');
    main.className = 'wire-item-main';
    main.innerHTML = `<strong>${String(o.name || 'Monitor').replace(/</g, '&lt;')}</strong><span class="wire-item-sub">${o.kind}</span>`;
    const btn = document.createElement('button');
    btn.textContent = state.monitorVisible[idx] === false ? 'Show' : 'Hide';
    btn.style.cssText = 'padding:2px 6px;font-size:10px';
    btn.addEventListener('click', () => {
      state.monitorVisible[idx] = state.monitorVisible[idx] === false;
      renderOverlayMonitorToggles();
      draw();
    });
    div.appendChild(main);
    div.appendChild(btn);
    box.appendChild(div);
  });
}

export function initVis3dTab() {
  document.getElementById('toggle-pattern')?.addEventListener('change', draw);
  document.getElementById('toggle-currents')?.addEventListener('change', draw);
  document.getElementById('toggle-nf')?.addEventListener('change', toggleNearField);
  document.getElementById('phase-slider')?.addEventListener('input', e => {
    const lbl = document.getElementById('phase-val-lbl');
    if (lbl) lbl.textContent = e.target.value;
    draw();
  });
  renderOverlayMonitorToggles();
}
