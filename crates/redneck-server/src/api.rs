//! Axum REST API (`/api/v1/...`), WebSocket progress stream (`/api/v1/ws`), and OpenAPI schema.

use std::sync::atomic::Ordering;

use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Path, State};
use axum::http::{header, StatusCode};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use futures_util::{SinkExt, StreamExt};
use redneck_core::{lint_project, LintReport, Project};
use redneck_solver::{compute_far_field, run_frequency_sweep, solve};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tower_http::cors::CorsLayer;

use crate::state::{AppState, JobOutput, JobRecord, JobStatus};

const LOGO_PNG: &[u8] = include_bytes!("../../../docs/logo.png");

/// Builds the complete Axum router with REST API, WebSocket, OpenAPI, and embedded UI shell.
pub fn build_router(state: AppState) -> Router {
    Router::new()
        .route("/", get(index_html))
        .route("/api/v1/health", get(health))
        .route("/api/v1/openapi.json", get(openapi_schema))
        .route("/api/v1/logo.png", get(serve_logo))
        .route("/api/v1/projects", get(list_projects).post(create_project))
        .route(
            "/api/v1/projects/{id}",
            get(get_project).put(update_project).delete(delete_project),
        )
        .route("/api/v1/lint", post(lint_handler))
        .route("/api/v1/jobs/solve", post(submit_solve_job))
        .route("/api/v1/jobs/sweep", post(submit_sweep_job))
        .route("/api/v1/jobs/{id}", get(get_job))
        .route("/api/v1/jobs/{id}/cancel", post(cancel_job))
        .route("/api/v1/ws", get(ws_handler))
        .layer(CorsLayer::permissive())
        .with_state(state)
}

#[derive(Serialize)]
struct HealthResponse {
    service: &'static str,
    version: &'static str,
    status: &'static str,
}

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse {
        service: "redneck-server",
        version: redneck_core::VERSION,
        status: "ok",
    })
}

async fn serve_logo() -> Response {
    ([(header::CONTENT_TYPE, "image/png")], LOGO_PNG).into_response()
}

async fn index_html() -> Html<String> {
    Html(format!(
        r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8"/>
<meta name="viewport" content="width=device-width,initial-scale=1"/>
<title>Red_Neck v{ver}</title>
<style>
:root {{
  --bg-primary: #0b0a0a;
  --bg-surface: #141010;
  --bg-elevated: #1e1817;
  --border-umber: #3b271e;
  --border-bronze: #583828;
  --accent-crimson: #c81414;
  --accent-crimson-hover: #dc2626;
  --text-primary: #f2e2c4;
  --text-secondary: #d8bc90;
  --text-muted: #9c8366;
}}
body {{ margin:0; font-family: system-ui, -apple-system, sans-serif; background: var(--bg-primary); color: var(--text-primary); display:flex; align-items:center; justify-content:center; min-height:100vh; }}
.card {{ background: var(--bg-surface); border: 1px solid var(--border-umber); border-radius: 12px; padding: 2rem; max-width: 560px; text-align: center; box-shadow: 0 12px 32px rgba(0,0,0,0.6); }}
.logo {{ width: 140px; height: auto; border-radius: 8px; margin-bottom: 1rem; }}
h1 {{ margin: 0.25rem 0; color: var(--text-primary); }}
p {{ color: var(--text-secondary); }}
a.btn {{ display:inline-block; margin: 0.5rem; padding: 0.6rem 1.2rem; background: var(--accent-crimson); color: var(--text-primary); text-decoration:none; border-radius:6px; font-weight:600; }}
a.btn:hover {{ background: var(--accent-crimson-hover); }}
</style>
</head>
<body>
<div class="card">
  <img class="logo" src="/api/v1/logo.png" alt="Red_Neck Logo"/>
  <h1>Red_Neck v{ver}</h1>
  <p>Rust NEC-2 / NEC-4 Electromagnetic Modeling &amp; Simulation Server</p>
  <div>
    <a class="btn" href="/api/v1/health">Health</a>
    <a class="btn" href="/api/v1/openapi.json">OpenAPI Schema</a>
  </div>
</div>
</body>
</html>"#,
        ver = redneck_core::VERSION
    ))
}

async fn openapi_schema() -> Json<Value> {
    Json(json!({
        "openapi": "3.1.0",
        "info": {
            "title": "Red_Neck Electromagnetic Solver API",
            "version": redneck_core::VERSION,
            "description": "REST and WebSocket API for NEC-2/NEC-4 antenna modeling, linting, solving, and sweeps."
        },
        "paths": {
            "/api/v1/health": { "get": { "summary": "Server health and version" } },
            "/api/v1/projects": {
                "get": { "summary": "List stored projects" },
                "post": { "summary": "Create a new project" }
            },
            "/api/v1/projects/{id}": {
                "get": { "summary": "Fetch a project by ID" },
                "put": { "summary": "Update a project by ID" },
                "delete": { "summary": "Delete a project by ID" }
            },
            "/api/v1/lint": { "post": { "summary": "Lint an antenna project geometry" } },
            "/api/v1/jobs/solve": { "post": { "summary": "Launch a single-frequency MoM solve job" } },
            "/api/v1/jobs/sweep": { "post": { "summary": "Launch a multi-frequency sweep job" } },
            "/api/v1/jobs/{id}": { "get": { "summary": "Fetch job status and result" } },
            "/api/v1/jobs/{id}/cancel": { "post": { "summary": "Cancel a running job" } },
            "/api/v1/ws": { "get": { "summary": "WebSocket stream for live job progress and cancellation" } }
        }
    }))
}

#[derive(Serialize, Deserialize)]
struct ProjectSummary {
    id: String,
    name: String,
}

async fn list_projects(State(state): State<AppState>) -> Json<Vec<ProjectSummary>> {
    let map = state.projects.read().unwrap();
    let list = map
        .iter()
        .map(|(id, p)| ProjectSummary {
            id: id.clone(),
            name: p.name.clone(),
        })
        .collect();
    Json(list)
}

#[derive(Serialize, Deserialize)]
struct ProjectCreated {
    id: String,
    project: Project,
}

async fn create_project(
    State(state): State<AppState>,
    Json(project): Json<Project>,
) -> (StatusCode, Json<ProjectCreated>) {
    let id = uuid::Uuid::new_v4().to_string();
    state
        .projects
        .write()
        .unwrap()
        .insert(id.clone(), project.clone());
    (StatusCode::CREATED, Json(ProjectCreated { id, project }))
}

async fn get_project(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Project>, StatusCode> {
    state
        .projects
        .read()
        .unwrap()
        .get(&id)
        .cloned()
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

async fn update_project(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(project): Json<Project>,
) -> Result<Json<Project>, StatusCode> {
    let mut map = state.projects.write().unwrap();
    if !map.contains_key(&id) {
        return Err(StatusCode::NOT_FOUND);
    }
    map.insert(id, project.clone());
    Ok(Json(project))
}

async fn delete_project(State(state): State<AppState>, Path(id): Path<String>) -> StatusCode {
    if state.projects.write().unwrap().remove(&id).is_some() {
        StatusCode::NO_CONTENT
    } else {
        StatusCode::NOT_FOUND
    }
}

async fn lint_handler(
    Json(project): Json<Project>,
) -> Result<Json<LintReport>, (StatusCode, String)> {
    lint_project(&project)
        .map(Json)
        .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))
}

#[derive(Debug, Deserialize, Serialize)]
pub struct SolveJobRequest {
    pub project: Project,
    pub freq_mhz: Option<f64>,
    #[serde(default)]
    pub include_far_field: bool,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct SweepJobRequest {
    pub project: Project,
    #[serde(default = "default_z0")]
    pub z0_ohm: f64,
}

fn default_z0() -> f64 {
    50.0
}

#[derive(Debug, Deserialize, Serialize)]
pub struct JobSubmitted {
    pub job_id: String,
}

async fn submit_solve_job(
    State(state): State<AppState>,
    Json(req): Json<SolveJobRequest>,
) -> (StatusCode, Json<JobSubmitted>) {
    let (job_id, cancel) = state.create_job("solve");
    let id_clone = job_id.clone();
    let state_clone = state.clone();

    tokio::spawn(async move {
        if cancel.load(Ordering::SeqCst) {
            return;
        }
        state_clone.update_progress(&id_clone, JobStatus::Running, 0.1, "Compiling geometry");
        let freq = req.freq_mhz.unwrap_or(req.project.frequency.start_mhz);
        let project = req.project;
        let include_ff = req.include_far_field;
        let cancel_bg = cancel.clone();

        let res = tokio::task::spawn_blocking(move || {
            if cancel_bg.load(Ordering::SeqCst) {
                return Err("cancelled".to_string());
            }
            let soa = project.compile_segments(freq).map_err(|e| e.to_string())?;
            let solved = solve(&project, freq).map_err(|e| e.to_string())?;
            let ff = if include_ff {
                let theta: Vec<f64> = (0..=36).map(|i| (i * 5) as f64).collect();
                let phi: Vec<f64> = (0..72).map(|i| (i * 5) as f64).collect();
                Some(compute_far_field(&soa, &solved, &project, &theta, &phi))
            } else {
                None
            };
            Ok((solved, ff))
        })
        .await;

        if cancel.load(Ordering::SeqCst) {
            return;
        }
        match res {
            Ok(Ok((result, far_field))) => {
                state_clone.complete_job(
                    &id_clone,
                    JobOutput::Solve {
                        result: Box::new(result),
                        far_field: far_field.map(Box::new),
                    },
                );
            }
            Ok(Err(e)) => state_clone.fail_job(&id_clone, e),
            Err(e) => state_clone.fail_job(&id_clone, e.to_string()),
        }
    });

    (StatusCode::ACCEPTED, Json(JobSubmitted { job_id }))
}

async fn submit_sweep_job(
    State(state): State<AppState>,
    Json(req): Json<SweepJobRequest>,
) -> (StatusCode, Json<JobSubmitted>) {
    let (job_id, cancel) = state.create_job("sweep");
    let id_clone = job_id.clone();
    let state_clone = state.clone();

    tokio::spawn(async move {
        if cancel.load(Ordering::SeqCst) {
            return;
        }
        state_clone.update_progress(
            &id_clone,
            JobStatus::Running,
            0.1,
            "Running frequency sweep",
        );
        let project = req.project;
        let z0 = req.z0_ohm;
        let cancel_bg = cancel.clone();

        let res = tokio::task::spawn_blocking(move || {
            if cancel_bg.load(Ordering::SeqCst) {
                return Err("cancelled".to_string());
            }
            run_frequency_sweep(&project, z0).map_err(|e| e.to_string())
        })
        .await;

        if cancel.load(Ordering::SeqCst) {
            return;
        }
        match res {
            Ok(Ok(result)) => state_clone.complete_job(&id_clone, JobOutput::Sweep { result }),
            Ok(Err(e)) => state_clone.fail_job(&id_clone, e),
            Err(e) => state_clone.fail_job(&id_clone, e.to_string()),
        }
    });

    (StatusCode::ACCEPTED, Json(JobSubmitted { job_id }))
}

async fn get_job(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<JobRecord>, StatusCode> {
    state
        .jobs
        .read()
        .unwrap()
        .get(&id)
        .cloned()
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}

async fn cancel_job(State(state): State<AppState>, Path(id): Path<String>) -> StatusCode {
    if state.cancel_job(&id) {
        StatusCode::OK
    } else {
        StatusCode::NOT_FOUND
    }
}

#[derive(Deserialize)]
struct WsClientMsg {
    cancel: Option<String>,
}

async fn ws_handler(ws: WebSocketUpgrade, State(state): State<AppState>) -> Response {
    ws.on_upgrade(move |socket| handle_ws(socket, state))
}

async fn handle_ws(socket: WebSocket, state: AppState) {
    let (mut sender, mut receiver) = socket.split();
    let mut rx = state.events_tx.subscribe();

    let send_task = tokio::spawn(async move {
        while let Ok(evt) = rx.recv().await {
            if let Ok(text) = serde_json::to_string(&evt) {
                if sender.send(Message::Text(text.into())).await.is_err() {
                    break;
                }
            }
        }
    });

    while let Some(Ok(msg)) = receiver.next().await {
        if let Message::Text(text) = msg {
            if let Ok(cmd) = serde_json::from_str::<WsClientMsg>(&text) {
                if let Some(job_id) = cmd.cancel {
                    state.cancel_job(&job_id);
                }
            }
        }
    }

    send_task.abort();
}
