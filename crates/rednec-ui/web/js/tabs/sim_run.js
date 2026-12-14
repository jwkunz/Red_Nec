import { DEFAULT_SOLVE_STAGES } from '../state.js';
import { renderSolverStatus, pollSystemMetrics, connectStatusWs, runSweep, cancelActiveJob } from '../api.js';

export function initSimRunTab() {
  document.getElementById('btn-run-sweep')?.addEventListener('click', () => runSweep());
  document.getElementById('btn-cancel-job')?.addEventListener('click', cancelActiveJob);
  renderSolverStatus({
    status: 'queued',
    progress: 0,
    message: 'Idle',
    stages: DEFAULT_SOLVE_STAGES,
    elapsed_secs: 0,
    eta_secs: null
  });
  pollSystemMetrics();
  setInterval(pollSystemMetrics, 1500);
  connectStatusWs();
}
