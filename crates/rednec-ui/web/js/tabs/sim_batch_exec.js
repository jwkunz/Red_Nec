import { state, DEFAULT_SOLVE_STAGES, updateSolveLockout, emitState } from '../state.js';
import { logMessage } from '../console.js';
import {
  renderSolverStatus, pollSystemMetrics, connectStatusWs, cancelActiveJob,
  runSolve, runSweep, runParameterSweep, runSParams, runOptimize, runMonitors, fmtDuration
} from '../api.js';

function appendBatchLog(level, jobLabel, detail) {
  const ts = new Date().toLocaleTimeString([], { hour12: false });
  state.batchLog.push({ ts, level, jobLabel, detail });
  if (state.batchLog.length > 200) state.batchLog.shift();
  renderBatchExecutionLog();
}

export function clearBatchExecutionLog() {
  state.batchLog = [];
  renderBatchExecutionLog();
}

export function renderBatchExecutionLog() {
  const summaryEl = document.getElementById('batch-exec-summary');
  if (summaryEl) {
    const total = state.batchQueue.length;
    const done = state.batchQueue.filter(j => j.status === 'completed').length;
    const running = state.batchQueue.find(j => j.status === 'running');
    if (running) summaryEl.textContent = `Running: ${running.label} (${done}/${total} done)`;
    else if (total > 0) summaryEl.textContent = `${done}/${total} completed`;
    else summaryEl.textContent = 'Queue empty';
  }

  const queueBox = document.getElementById('batch-exec-queue');
  if (queueBox) {
    queueBox.innerHTML = '';
    if (!state.batchQueue.length) {
      queueBox.innerHTML = '<div class="tree-empty">No batch jobs queued. Build a batch in Simulate &rarr; Batch Creation.</div>';
    } else {
      state.batchQueue.forEach((job, idx) => {
        const row = document.createElement('div');
        row.className = 'batch-item';
        const st = job.status || 'queued';
        const dur = job.duration_secs !== undefined ? ` · ${fmtDuration(job.duration_secs)}` : '';
        const resTxt = job.resultSummary ? ` · ${job.resultSummary}` : (job.error ? ` · ${job.error}` : '');
        row.innerHTML = `<div class="batch-item-main"><div><span class="batch-badge batch-${st}">${st}</span><strong>#${idx + 1} ${String(job.label).replace(/</g, '&lt;')}</strong></div><span class="batch-item-sub">${String(job.detail || '').replace(/</g, '&lt;')}${String(dur + resTxt).replace(/</g, '&lt;')}</span></div>`;
        queueBox.appendChild(row);
      });
    }
  }

  const logBox = document.getElementById('batch-exec-log');
  if (logBox) {
    logBox.innerHTML = '';
    if (!state.batchLog.length) {
      logBox.innerHTML = '<div class="tree-empty">Batch execution events will appear here as jobs start and complete.</div>';
    } else {
      state.batchLog.forEach(entry => {
        const div = document.createElement('div');
        div.className = 'batch-log-entry';
        div.innerHTML = `<span class="msg-ts">[${entry.ts}]</span><span class="msg-lvl-${entry.level}">${String(entry.jobLabel).replace(/</g, '&lt;')}</span> <span style="color:var(--text-secondary)">${String(entry.detail).replace(/</g, '&lt;')}</span>`;
        logBox.appendChild(div);
      });
      logBox.scrollTop = logBox.scrollHeight;
    }
  }
}

export function drawConvergencePlot() {
  const card = document.getElementById('opt-convergence-card');
  const hasOptJob = state.batchQueue.some(j => j.type === 'optimize');
  const pts = state.optConvergence || [];
  if (card) card.classList.toggle('hidden', !hasOptJob && !pts.length && !state.lastOptimization);

  const meta = document.getElementById('opt-conv-meta');
  if (meta) {
    if (pts.length) {
      const last = pts[pts.length - 1];
      meta.textContent = `Iter ${last.iteration} · Best SWR ${Number(last.best_swr).toFixed(3)} · Cost ${Number(last.best_cost).toFixed(4)}`;
    } else if (hasOptJob) {
      meta.textContent = 'Waiting for optimizer iterations...';
    } else {
      meta.textContent = 'Idle';
    }
  }

  const canvas = document.getElementById('opt-convergence-canvas');
  if (!canvas || !canvas.clientWidth) return;
  canvas.width = canvas.clientWidth;
  canvas.height = canvas.clientHeight || 200;
  const ctx = canvas.getContext('2d');
  const W = canvas.width, H = canvas.height;
  ctx.fillStyle = '#0a0909';
  ctx.fillRect(0, 0, W, H);

  if (!pts.length) {
    ctx.fillStyle = '#9c8366';
    ctx.font = '12px system-ui, sans-serif';
    ctx.textAlign = 'center';
    ctx.fillText('Run an Optimization batch job to stream live SWR & Cost convergence', W / 2, H / 2);
    return;
  }

  const padL = 52, padR = 52, padT = 18, padB = 30;
  const pw = Math.max(20, W - padL - padR), ph = Math.max(20, H - padT - padB);
  ctx.strokeStyle = '#3b271e';
  ctx.strokeRect(padL, padT, pw, ph);

  const iters = pts.map(p => Number(p.iteration) || 0);
  const swrs = pts.map(p => Math.min(20, Number(p.best_swr) || 1));
  const costs = pts.map(p => Number(p.best_cost) || 0);
  let xMin = Math.min(...iters), xMax = Math.max(...iters);
  if (xMin === xMax) xMax = xMin + 1;
  let sMin = Math.min(1, ...swrs), sMax = Math.max(...swrs);
  if (sMax - sMin < 1e-4) { sMin = Math.max(1, sMin - 0.2); sMax += 0.2; }
  let cMin = Math.min(...costs), cMax = Math.max(...costs);
  if (cMax - cMin < 1e-6) { cMin -= 0.1; cMax += 0.1; }

  const toX = x => padL + ((x - xMin) / (xMax - xMin)) * pw;
  const toYS = y => padT + (1 - (y - sMin) / (sMax - sMin)) * ph;
  const toYC = y => padT + (1 - (y - cMin) / (cMax - cMin)) * ph;

  ctx.font = '10px ui-monospace, SFMono-Regular, monospace';
  for (let i = 0; i <= 4; i++) {
    const gy = padT + (ph * i) / 4;
    ctx.strokeStyle = 'rgba(59,39,30,0.45)';
    ctx.beginPath(); ctx.moveTo(padL, gy); ctx.lineTo(padL + pw, gy); ctx.stroke();
    const sv = sMax - ((sMax - sMin) * i) / 4;
    const cv = cMax - ((cMax - cMin) * i) / 4;
    ctx.fillStyle = '#dc2626';
    ctx.textAlign = 'right';
    ctx.fillText(sv.toFixed(2), padL - 6, gy + 3);
    ctx.fillStyle = '#38bdf8';
    ctx.textAlign = 'left';
    ctx.fillText(Math.abs(cv) >= 10 ? cv.toFixed(1) : cv.toFixed(3), padL + pw + 6, gy + 3);
  }
  ctx.fillStyle = '#9c8366';
  ctx.textAlign = 'center';
  ctx.fillText(`Iteration (${xMin} → ${xMax})`, padL + pw / 2, H - 6);

  // Cost curve (right axis)
  ctx.strokeStyle = '#38bdf8';
  ctx.lineWidth = 1.6;
  ctx.setLineDash([4, 3]);
  ctx.beginPath();
  pts.forEach((p, idx) => {
    const x = toX(iters[idx]), y = toYC(costs[idx]);
    if (idx === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y);
  });
  ctx.stroke();
  ctx.setLineDash([]);

  // Best SWR curve (left axis)
  ctx.strokeStyle = '#dc2626';
  ctx.lineWidth = 2.2;
  ctx.beginPath();
  pts.forEach((p, idx) => {
    const x = toX(iters[idx]), y = toYS(swrs[idx]);
    if (idx === 0) ctx.moveTo(x, y); else ctx.lineTo(x, y);
  });
  ctx.stroke();
  pts.forEach((p, idx) => {
    ctx.fillStyle = '#f2e2c4';
    ctx.beginPath(); ctx.arc(toX(iters[idx]), toYS(swrs[idx]), 2.8, 0, Math.PI * 2); ctx.fill();
  });
}

async function runSingleBatchJob(job) {
  if (job.type === 'single') {
    return await runSolve(job.config);
  }
  if (job.type === 'freq_sweep') {
    state.currentProject.frequency.start_mhz = job.config.start_mhz;
    state.currentProject.frequency.step_mhz = job.config.step_mhz;
    state.currentProject.frequency.count = job.config.count;
    emitState('projectChanged');
    return await runSweep(job.config.z0_ohm);
  }
  if (job.type === 'param_sweep') {
    return await runParameterSweep(
      job.config.param_name,
      job.config.start,
      job.config.end,
      job.config.count,
      job.config.z0_ohm,
      job.config.freq_mhz
    );
  }
  if (job.type === 'sparams') {
    state.currentProject.frequency.start_mhz = job.config.start_mhz;
    state.currentProject.frequency.step_mhz = job.config.step_mhz;
    state.currentProject.frequency.count = job.config.count;
    emitState('projectChanged');
    return await runSParams();
  }
  if (job.type === 'monitors') {
    return await runMonitors(job.config.freq_mhz);
  }
  if (job.type === 'optimize') {
    return await runOptimize(job.config);
  }
  return { ok: false, status: 'failed', error: `Unsupported job type: ${job.type}` };
}

export async function executeBatch() {
  if (state.batchRunning) {
    logMessage('warn', 'A batch is already running');
    return;
  }
  if (!state.batchQueue.length) {
    logMessage('warn', 'Batch queue is empty. Add at least one job in Simulate → Batch Creation.');
    return;
  }
  const needsInspect = state.batchQueue.some(j => j.type !== 'optimize');
  if (needsInspect && !state.inspectPassed) {
    logMessage('warn', 'Run Inspect in Mesh Generation with 0 warnings/errors to unlock batch execution');
    return;
  }

  state.batchRunning = true;
  state.batchCancelRequested = false;
  updateSolveLockout();
  const cancelBtn = document.getElementById('btn-cancel-job');
  if (cancelBtn) cancelBtn.disabled = false;

  state.batchQueue.forEach(j => {
    j.status = 'queued';
    delete j.duration_secs;
    delete j.resultSummary;
    delete j.error;
  });
  appendBatchLog('info', 'Batch Started', `${state.batchQueue.length} job(s) queued`);
  emitState('batchChanged');
  drawConvergencePlot();

  let completed = 0;
  let failed = 0;
  try {
    for (let i = 0; i < state.batchQueue.length; i++) {
      const job = state.batchQueue[i];
      if (state.batchCancelRequested) {
        job.status = 'cancelled';
        appendBatchLog('warn', `#${i + 1} ${job.label}`, 'Skipped (batch cancelled)');
        continue;
      }
      job.status = 'running';
      renderBatchExecutionLog();
      emitState('batchChanged');
      appendBatchLog('info', `#${i + 1} ${job.label}`, 'Started');
      const t0 = performance.now();
      const res = await runSingleBatchJob(job);
      job.duration_secs = (performance.now() - t0) / 1000;
      if (res && res.ok) {
        job.status = 'completed';
        job.resultSummary = res.summary || 'Done';
        completed++;
        appendBatchLog('ok', `#${i + 1} ${job.label}`, `${job.resultSummary} (${fmtDuration(job.duration_secs)})`);
      } else if (res && res.status === 'cancelled') {
        job.status = 'cancelled';
        job.error = 'Cancelled';
        appendBatchLog('warn', `#${i + 1} ${job.label}`, `Cancelled after ${fmtDuration(job.duration_secs)}`);
      } else {
        job.status = 'failed';
        job.error = (res && res.error) || 'Failed';
        failed++;
        appendBatchLog('error', `#${i + 1} ${job.label}`, job.error);
      }
      renderBatchExecutionLog();
      drawConvergencePlot();
      emitState('batchChanged');
    }
    const lvl = failed > 0 ? 'warn' : (state.batchCancelRequested ? 'warn' : 'ok');
    appendBatchLog(lvl, 'Batch Finished', `${completed}/${state.batchQueue.length} completed, ${failed} failed`);
  } finally {
    state.batchRunning = false;
    state.batchCancelRequested = false;
    updateSolveLockout();
    if (cancelBtn) cancelBtn.disabled = !state.activeJobId;
    renderBatchExecutionLog();
    emitState('batchChanged');
  }
}

export function initSimBatchExecTab() {
  document.getElementById('btn-exec-run')?.addEventListener('click', executeBatch);
  document.getElementById('btn-cancel-job')?.addEventListener('click', cancelActiveJob);
  document.getElementById('btn-clear-batch-log')?.addEventListener('click', clearBatchExecutionLog);
  renderSolverStatus({
    status: 'queued',
    progress: 0,
    message: 'Idle',
    stages: DEFAULT_SOLVE_STAGES,
    elapsed_secs: 0,
    eta_secs: null
  });
  renderBatchExecutionLog();
  drawConvergencePlot();
  pollSystemMetrics();
  setInterval(pollSystemMetrics, 1500);
  connectStatusWs();
}
