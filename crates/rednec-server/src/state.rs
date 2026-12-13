//! Shared application state, project registry, job tracker, stage ETA, and WebSocket event bus.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, RwLock};
use std::time::Instant;

use rednec_core::Project;
use rednec_opt::{IterationRecord, OptimizationResult};
use rednec_solver::{
    FarFieldGrid, ParameterSweepResult, SParamSweepResult, SolveResult, SweepResult,
};
use serde::{Deserialize, Serialize};
use tokio::sync::broadcast;

use crate::metrics::SystemMonitor;

/// Lifecycle state of an asynchronous simulation job.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JobStatus {
    Queued,
    Running,
    Completed,
    Failed,
    Cancelled,
}

/// Progress state for a single named stage within a simulation job.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SolveStage {
    pub key: String,
    pub label: String,
    pub status: JobStatus,
    pub progress: f64,
}

/// Structured payload produced by a completed job.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum JobOutput {
    Solve {
        result: Box<SolveResult>,
        far_field: Option<Box<FarFieldGrid>>,
    },
    Sweep {
        result: SweepResult,
    },
    ParameterSweep {
        result: ParameterSweepResult,
    },
    SParams {
        result: SParamSweepResult,
        touchstone: String,
    },
    Optimize {
        result: Box<OptimizationResult>,
    },
}

/// Publicly visible record for a submitted job.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobRecord {
    pub id: String,
    pub kind: String,
    pub status: JobStatus,
    pub progress: f64,
    pub message: String,
    pub current_stage: String,
    pub stages: Vec<SolveStage>,
    pub elapsed_secs: f64,
    pub eta_secs: Option<f64>,
    pub output: Option<JobOutput>,
    pub error: Option<String>,
}

/// Real-time event broadcast over `/api/v1/ws`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum WsEvent {
    JobProgress {
        job_id: String,
        status: JobStatus,
        progress: f64,
        message: String,
        current_stage: String,
        stages: Vec<SolveStage>,
        elapsed_secs: f64,
        eta_secs: Option<f64>,
    },
    SolverResidual {
        job_id: String,
        iteration: usize,
        relative_residual: f64,
    },
    OptimizerIteration {
        job_id: String,
        record: IterationRecord,
    },
    JobCompleted {
        job_id: String,
        elapsed_secs: f64,
    },
    JobFailed {
        job_id: String,
        error: String,
    },
    JobCancelled {
        job_id: String,
    },
}

/// Thread-safe server state shared across Axum handlers.
#[derive(Clone)]
pub struct AppState {
    pub projects: Arc<RwLock<HashMap<String, Project>>>,
    pub jobs: Arc<RwLock<HashMap<String, JobRecord>>>,
    pub job_starts: Arc<RwLock<HashMap<String, Instant>>>,
    pub cancel_flags: Arc<RwLock<HashMap<String, Arc<AtomicBool>>>>,
    pub events_tx: broadcast::Sender<WsEvent>,
    pub system_monitor: Arc<SystemMonitor>,
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

impl AppState {
    pub fn new() -> Self {
        let (events_tx, _) = broadcast::channel(256);
        Self {
            projects: Arc::new(RwLock::new(HashMap::new())),
            jobs: Arc::new(RwLock::new(HashMap::new())),
            job_starts: Arc::new(RwLock::new(HashMap::new())),
            cancel_flags: Arc::new(RwLock::new(HashMap::new())),
            events_tx,
            system_monitor: Arc::new(SystemMonitor::new()),
        }
    }

    pub fn create_job(&self, kind: &str) -> (String, Arc<AtomicBool>) {
        let default_stages: &[(&str, &str)] = match kind {
            "solve" => &[
                ("compile", "Geometry"),
                ("solve", "MoM Solve"),
                ("far_field", "Far-Field"),
                ("finalize", "Finalize"),
            ],
            "sweep" => &[
                ("compile", "Setup"),
                ("sweep", "Freq Sweep"),
                ("finalize", "Finalize"),
            ],
            "optimize" => &[
                ("init", "Init"),
                ("optimize", "Optimize"),
                ("finalize", "Finalize"),
            ],
            _ => &[("run", "Running")],
        };
        self.create_job_with_stages(kind, default_stages)
    }

    pub fn create_job_with_stages(
        &self,
        kind: &str,
        stage_defs: &[(&str, &str)],
    ) -> (String, Arc<AtomicBool>) {
        let id = uuid::Uuid::new_v4().to_string();
        let cancel = Arc::new(AtomicBool::new(false));
        let stages = stage_defs
            .iter()
            .map(|&(k, lbl)| SolveStage {
                key: k.to_string(),
                label: lbl.to_string(),
                status: JobStatus::Queued,
                progress: 0.0,
            })
            .collect();
        let record = JobRecord {
            id: id.clone(),
            kind: kind.to_string(),
            status: JobStatus::Queued,
            progress: 0.0,
            message: "Queued".to_string(),
            current_stage: String::new(),
            stages,
            elapsed_secs: 0.0,
            eta_secs: None,
            output: None,
            error: None,
        };
        self.jobs.write().unwrap().insert(id.clone(), record);
        self.job_starts
            .write()
            .unwrap()
            .insert(id.clone(), Instant::now());
        self.cancel_flags
            .write()
            .unwrap()
            .insert(id.clone(), Arc::clone(&cancel));
        (id, cancel)
    }

    fn elapsed_for(&self, job_id: &str) -> f64 {
        self.job_starts
            .read()
            .unwrap()
            .get(job_id)
            .map(|t| t.elapsed().as_secs_f64())
            .unwrap_or(0.0)
    }

    pub fn update_stage(
        &self,
        job_id: &str,
        stage_key: &str,
        stage_progress: f64,
        overall_progress: f64,
        message: &str,
    ) {
        let elapsed = self.elapsed_for(job_id);
        let p = overall_progress.clamp(0.0, 1.0);
        let eta = if p > 0.02 && p < 1.0 {
            Some((elapsed * (1.0 - p) / p).max(0.0))
        } else if p >= 1.0 {
            Some(0.0)
        } else {
            None
        };

        let mut stages_snapshot = Vec::new();
        if let Some(job) = self.jobs.write().unwrap().get_mut(job_id) {
            job.status = JobStatus::Running;
            job.progress = p;
            job.message = message.to_string();
            job.current_stage = stage_key.to_string();
            job.elapsed_secs = elapsed;
            job.eta_secs = eta;

            let mut seen_current = false;
            for st in &mut job.stages {
                if st.key == stage_key {
                    seen_current = true;
                    let sp = stage_progress.clamp(0.0, 1.0);
                    st.progress = sp;
                    st.status = if sp >= 1.0 {
                        JobStatus::Completed
                    } else {
                        JobStatus::Running
                    };
                } else if !seen_current {
                    st.progress = 1.0;
                    st.status = JobStatus::Completed;
                }
            }
            stages_snapshot = job.stages.clone();
        }

        let _ = self.events_tx.send(WsEvent::JobProgress {
            job_id: job_id.to_string(),
            status: JobStatus::Running,
            progress: p,
            message: message.to_string(),
            current_stage: stage_key.to_string(),
            stages: stages_snapshot,
            elapsed_secs: elapsed,
            eta_secs: eta,
        });
    }

    pub fn update_progress(&self, job_id: &str, status: JobStatus, progress: f64, message: &str) {
        let elapsed = self.elapsed_for(job_id);
        let p = progress.clamp(0.0, 1.0);
        let eta = if p > 0.02 && p < 1.0 {
            Some((elapsed * (1.0 - p) / p).max(0.0))
        } else if p >= 1.0 {
            Some(0.0)
        } else {
            None
        };
        let mut stages_snapshot = Vec::new();
        let mut cur_stage = String::new();
        if let Some(job) = self.jobs.write().unwrap().get_mut(job_id) {
            job.status = status;
            job.progress = p;
            job.message = message.to_string();
            job.elapsed_secs = elapsed;
            job.eta_secs = eta;
            stages_snapshot = job.stages.clone();
            cur_stage = job.current_stage.clone();
        }
        let _ = self.events_tx.send(WsEvent::JobProgress {
            job_id: job_id.to_string(),
            status,
            progress: p,
            message: message.to_string(),
            current_stage: cur_stage,
            stages: stages_snapshot,
            elapsed_secs: elapsed,
            eta_secs: eta,
        });
    }

    pub fn emit_residual(&self, job_id: &str, iteration: usize, relative_residual: f64) {
        let _ = self.events_tx.send(WsEvent::SolverResidual {
            job_id: job_id.to_string(),
            iteration,
            relative_residual,
        });
    }

    pub fn emit_optimizer_iteration(&self, job_id: &str, record: IterationRecord) {
        let _ = self.events_tx.send(WsEvent::OptimizerIteration {
            job_id: job_id.to_string(),
            record,
        });
    }

    pub fn complete_job(&self, job_id: &str, output: JobOutput) {
        let elapsed = self.elapsed_for(job_id);
        if let Some(job) = self.jobs.write().unwrap().get_mut(job_id) {
            job.status = JobStatus::Completed;
            job.progress = 1.0;
            job.message = "Completed".to_string();
            job.current_stage = "finalize".to_string();
            job.elapsed_secs = elapsed;
            job.eta_secs = Some(0.0);
            for st in &mut job.stages {
                st.status = JobStatus::Completed;
                st.progress = 1.0;
            }
            job.output = Some(output);
        }
        let _ = self.events_tx.send(WsEvent::JobCompleted {
            job_id: job_id.to_string(),
            elapsed_secs: elapsed,
        });
    }

    pub fn fail_job(&self, job_id: &str, err: String) {
        let elapsed = self.elapsed_for(job_id);
        if let Some(job) = self.jobs.write().unwrap().get_mut(job_id) {
            job.status = JobStatus::Failed;
            job.message = "Failed".to_string();
            job.elapsed_secs = elapsed;
            job.eta_secs = None;
            job.error = Some(err.clone());
        }
        let _ = self.events_tx.send(WsEvent::JobFailed {
            job_id: job_id.to_string(),
            error: err,
        });
    }

    pub fn cancel_job(&self, job_id: &str) -> bool {
        let flag = self.cancel_flags.read().unwrap().get(job_id).cloned();
        if let Some(f) = flag {
            f.store(true, Ordering::SeqCst);
            if let Some(job) = self.jobs.write().unwrap().get_mut(job_id) {
                if matches!(job.status, JobStatus::Queued | JobStatus::Running) {
                    job.status = JobStatus::Cancelled;
                    job.message = "Cancelled".to_string();
                    job.eta_secs = None;
                }
            }
            let _ = self.events_tx.send(WsEvent::JobCancelled {
                job_id: job_id.to_string(),
            });
            true
        } else {
            false
        }
    }
}
