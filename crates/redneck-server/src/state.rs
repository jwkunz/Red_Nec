//! Shared application state, project registry, job tracker, and WebSocket event bus.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, RwLock};

use redneck_core::Project;
use redneck_opt::{IterationRecord, OptimizationResult};
use redneck_solver::{FarFieldGrid, SolveResult, SweepResult};
use serde::{Deserialize, Serialize};
use tokio::sync::broadcast;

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
    pub cancel_flags: Arc<RwLock<HashMap<String, Arc<AtomicBool>>>>,
    pub events_tx: broadcast::Sender<WsEvent>,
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
            cancel_flags: Arc::new(RwLock::new(HashMap::new())),
            events_tx,
        }
    }

    pub fn create_job(&self, kind: &str) -> (String, Arc<AtomicBool>) {
        let id = uuid::Uuid::new_v4().to_string();
        let cancel = Arc::new(AtomicBool::new(false));
        let record = JobRecord {
            id: id.clone(),
            kind: kind.to_string(),
            status: JobStatus::Queued,
            progress: 0.0,
            message: "Queued".to_string(),
            output: None,
            error: None,
        };
        self.jobs.write().unwrap().insert(id.clone(), record);
        self.cancel_flags
            .write()
            .unwrap()
            .insert(id.clone(), Arc::clone(&cancel));
        (id, cancel)
    }

    pub fn update_progress(&self, job_id: &str, status: JobStatus, progress: f64, message: &str) {
        if let Some(job) = self.jobs.write().unwrap().get_mut(job_id) {
            job.status = status;
            job.progress = progress;
            job.message = message.to_string();
        }
        let _ = self.events_tx.send(WsEvent::JobProgress {
            job_id: job_id.to_string(),
            status,
            progress,
            message: message.to_string(),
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
        if let Some(job) = self.jobs.write().unwrap().get_mut(job_id) {
            job.status = JobStatus::Completed;
            job.progress = 1.0;
            job.message = "Completed".to_string();
            job.output = Some(output);
        }
        let _ = self.events_tx.send(WsEvent::JobCompleted {
            job_id: job_id.to_string(),
        });
    }

    pub fn fail_job(&self, job_id: &str, err: String) {
        if let Some(job) = self.jobs.write().unwrap().get_mut(job_id) {
            job.status = JobStatus::Failed;
            job.message = "Failed".to_string();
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
