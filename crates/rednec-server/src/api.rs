//! Axum REST API (`/api/v1/...`), WebSocket progress stream (`/api/v1/ws`), and OpenAPI schema.

use std::sync::atomic::Ordering;

use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{Path, State};
use axum::http::{header, StatusCode};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use futures_util::{SinkExt, StreamExt};
use rednec_core::{
    build_template, export_nec, lint_project, list_templates, parse_nec, parse_obj,
    parse_stl_ascii, standard_conductor_presets, standard_dielectric_presets, AntennaTemplate,
    ConductorMaterial, CustomMaterial, LintReport, Project, TemplateInfo, TriMesh,
};
use rednec_opt::{optimize_project, OptimizerConfig};
use rednec_solver::{
    compute_far_field, compute_near_field, evaluate_all_monitors, export_monitor_csv,
    run_frequency_sweep, run_parameter_sweep, run_sparam_sweep, solve, solve_with_options,
    MonitorOutput, NearFieldPoint, PrecisionMode, SolveOptions,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tower_http::cors::CorsLayer;

use crate::metrics::SystemMetrics;
use crate::state::{AppState, JobOutput, JobRecord};

const LOGO_PNG: &[u8] = include_bytes!("../../../docs/logo.png");

/// Builds the complete Axum router with REST API, WebSocket, OpenAPI, and embedded UI shell.
pub fn build_router(state: AppState) -> Router {
    Router::new()
        .route("/", get(index_html))
        .route("/assets/{*path}", get(serve_web_asset))
        .route("/docs/manual", get(manual_placeholder_html))
        .route("/api/v1/health", get(health))
        .route("/api/v1/system/metrics", get(system_metrics_handler))
        .route("/api/v1/openapi.json", get(openapi_schema))
        .route("/api/v1/logo.png", get(serve_logo))
        .route("/api/v1/templates", get(templates_list))
        .route("/api/v1/templates/build", post(templates_build))
        .route("/api/v1/materials/presets", get(material_presets_handler))
        .route("/api/v1/conductors/presets", get(conductor_presets_handler))
        .route("/api/v1/import/nec", post(import_nec_handler))
        .route("/api/v1/import/mesh", post(import_mesh_handler))
        .route("/api/v1/export/nec", post(export_nec_handler))
        .route("/api/v1/projects", get(list_projects).post(create_project))
        .route(
            "/api/v1/projects/{id}",
            get(get_project).put(update_project).delete(delete_project),
        )
        .route("/api/v1/lint", post(lint_handler))
        .route(
            "/api/v1/variables/evaluate",
            post(evaluate_variables_handler),
        )
        .route("/api/v1/near-field", post(near_field_handler))
        .route("/api/v1/monitors/evaluate", post(evaluate_monitors_handler))
        .route("/api/v1/jobs/solve", post(submit_solve_job))
        .route("/api/v1/jobs/sweep", post(submit_sweep_job))
        .route("/api/v1/jobs/param-sweep", post(submit_param_sweep_job))
        .route("/api/v1/jobs/sparams", post(submit_sparam_job))
        .route("/api/v1/jobs/optimize", post(submit_optimize_job))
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
        service: "rednec-server",
        version: rednec_core::VERSION,
        status: "ok",
    })
}

async fn system_metrics_handler(State(state): State<AppState>) -> Json<SystemMetrics> {
    Json(state.system_monitor.sample())
}

#[derive(Debug, Deserialize)]
struct NearFieldRequest {
    project: Project,
    freq_mhz: Option<f64>,
    #[serde(default)]
    slice: rednec_ui::NearFieldSliceSpec,
}

async fn near_field_handler(
    Json(req): Json<NearFieldRequest>,
) -> Result<Json<Vec<NearFieldPoint>>, (StatusCode, String)> {
    let freq = req.freq_mhz.unwrap_or(req.project.frequency.start_mhz);
    let soa = req
        .project
        .compile_segments(freq)
        .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
    let solved = solve(&req.project, freq).map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
    let pts = req.slice.sample_points();
    Ok(Json(compute_near_field(&soa, &solved, &req.project, &pts)))
}

#[derive(Debug, Deserialize)]
struct EvaluateMonitorsRequest {
    project: Project,
    freq_mhz: Option<f64>,
}

#[derive(Debug, Serialize)]
struct EvaluatedMonitorEntry {
    output: MonitorOutput,
    csv: String,
}

async fn evaluate_monitors_handler(
    Json(req): Json<EvaluateMonitorsRequest>,
) -> Result<Json<Vec<EvaluatedMonitorEntry>>, (StatusCode, String)> {
    let freq = req.freq_mhz.unwrap_or(req.project.frequency.start_mhz);
    let outputs = evaluate_all_monitors(&req.project, freq)
        .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))?;
    let entries = outputs
        .into_iter()
        .map(|output| {
            let csv = export_monitor_csv(&output);
            EvaluatedMonitorEntry { output, csv }
        })
        .collect();
    Ok(Json(entries))
}

async fn serve_logo() -> Response {
    ([(header::CONTENT_TYPE, "image/png")], LOGO_PNG).into_response()
}

async fn templates_list() -> Json<Vec<TemplateInfo>> {
    Json(list_templates())
}

async fn material_presets_handler() -> Json<Vec<CustomMaterial>> {
    Json(standard_dielectric_presets())
}

async fn conductor_presets_handler() -> Json<Vec<ConductorMaterial>> {
    Json(standard_conductor_presets())
}

#[derive(Deserialize)]
struct BuildTemplateReq {
    template: AntennaTemplate,
    freq_mhz: Option<f64>,
}

async fn templates_build(Json(req): Json<BuildTemplateReq>) -> Json<Project> {
    let f = req.freq_mhz.unwrap_or(146.0);
    Json(build_template(req.template, f))
}

#[derive(Deserialize)]
struct ImportNecReq {
    nec: String,
}

async fn import_nec_handler(
    Json(req): Json<ImportNecReq>,
) -> Result<Json<Project>, (StatusCode, String)> {
    parse_nec(&req.nec)
        .map(Json)
        .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))
}

#[derive(Deserialize)]
struct ImportMeshReq {
    name: String,
    format: String,
    content: String,
}

async fn import_mesh_handler(
    Json(req): Json<ImportMeshReq>,
) -> Result<Json<TriMesh>, (StatusCode, String)> {
    let fmt = req.format.to_ascii_lowercase();
    let res = if fmt == "stl" {
        parse_stl_ascii(&req.content, req.name)
    } else if fmt == "obj" {
        parse_obj(&req.content, req.name)
    } else {
        return Err((
            StatusCode::BAD_REQUEST,
            format!("unsupported mesh format: {}", req.format),
        ));
    };
    res.map(Json)
        .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))
}

async fn export_nec_handler(Json(project): Json<Project>) -> Response {
    (
        [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
        export_nec(&project),
    )
        .into_response()
}

async fn manual_placeholder_html() -> Html<String> {
    let ver = rednec_core::VERSION;
    Html(format!(
        r#"<!doctype html><html lang="en"><head><meta charset="utf-8"/><title>Red_Nec v{ver} Manual (Placeholder)</title><style>body{{margin:0;padding:40px;background:#0b0a0a;color:#f2e2c4;font-family:system-ui,-apple-system,sans-serif;}}a{{color:#dc2626;}}.box{{max-width:720px;margin:0 auto;background:#141010;border:1px solid #3b271e;border-radius:10px;padding:28px;}}</style></head><body><div class="box"><h1>Red_Nec v{ver} Help Manual</h1><p>This is a placeholder for the upcoming <strong>mdBook</strong> compiled documentation manual covering the Red_Nec electromagnetic solver, GUI workflows, REST/WebSocket API, and antenna examples.</p><p>In the meantime, inspect the live <a href="/api/v1/openapi.json">OpenAPI 3.1 Schema</a> or return to <a href="/">Red_Nec Studio</a>.</p></div></body></html>"#
    ))
}

async fn index_html() -> Html<String> {
    Html(rednec_ui::render_app_shell_html())
}

async fn serve_web_asset(Path(path): Path<String>) -> Response {
    match rednec_ui::lookup_web_asset(&path) {
        Some((content_type, body)) => {
            ([(header::CONTENT_TYPE, content_type)], body).into_response()
        }
        None => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn openapi_schema() -> Json<Value> {
    Json(json!({
        "openapi": "3.1.0",
        "info": {
            "title": "Red_Nec Electromagnetic Solver API",
            "version": rednec_core::VERSION,
            "description": "REST and WebSocket API for NEC-2/NEC-4 antenna modeling, linting, solving, and sweeps."
        },
        "paths": {
            "/api/v1/health": { "get": { "summary": "Server health and version" } },
            "/api/v1/system/metrics": { "get": { "summary": "Live host CPU, GPU, and RAM utilization" } },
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

#[derive(Debug, Deserialize)]
struct EvalVarsRequest {
    project: Project,
    freq_mhz: Option<f64>,
}

async fn evaluate_variables_handler(
    Json(req): Json<EvalVarsRequest>,
) -> Result<Json<std::collections::BTreeMap<String, f64>>, (StatusCode, String)> {
    let freq = req.freq_mhz.unwrap_or(req.project.frequency.start_mhz);
    req.project
        .evaluate_variables(freq)
        .map(Json)
        .map_err(|e| (StatusCode::BAD_REQUEST, e.to_string()))
}

#[derive(Debug, Deserialize, Serialize)]
pub struct ParameterSweepJobRequest {
    pub project: Project,
    pub param_name: String,
    pub start: f64,
    pub end: f64,
    pub count: usize,
    pub freq_mhz: Option<f64>,
    #[serde(default = "default_z0")]
    pub z0_ohm: f64,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct SolveJobRequest {
    pub project: Project,
    pub freq_mhz: Option<f64>,
    #[serde(default)]
    pub include_far_field: bool,
    #[serde(default)]
    pub precision: PrecisionMode,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct SweepJobRequest {
    pub project: Project,
    #[serde(default = "default_z0")]
    pub z0_ohm: f64,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct OptimizeJobRequest {
    pub project: Project,
    pub config: OptimizerConfig,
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
) -> Response {
    match lint_project(&req.project) {
        Ok(report) if report.error_count() > 0 || report.warning_count() > 0 => {
            return (
                StatusCode::UNPROCESSABLE_ENTITY,
                Json(json!({
                    "error": format!(
                        "Solve locked out: geometry inspection failed with {} error(s) and {} warning(s)",
                        report.error_count(),
                        report.warning_count()
                    ),
                    "report": report,
                })),
            )
                .into_response();
        }
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": e.to_string() })),
            )
                .into_response();
        }
        Ok(_) => {}
    }

    let (job_id, cancel) = state.create_job("solve");
    let id_clone = job_id.clone();
    let state_clone = state.clone();

    tokio::spawn(async move {
        if cancel.load(Ordering::SeqCst) {
            return;
        }
        state_clone.update_stage(
            &id_clone,
            "compile",
            0.2,
            0.08,
            "Compiling geometry segments",
        );
        let freq = req.freq_mhz.unwrap_or(req.project.frequency.start_mhz);
        let project = req.project;
        let include_ff = req.include_far_field;
        let options = SolveOptions {
            precision: req.precision,
            ..SolveOptions::default()
        };
        let cancel_bg = cancel.clone();
        let state_bg = state_clone.clone();
        let id_bg = id_clone.clone();

        let res = tokio::task::spawn_blocking(move || {
            if cancel_bg.load(Ordering::SeqCst) {
                return Err("cancelled".to_string());
            }
            let soa = project.compile_segments(freq).map_err(|e| e.to_string())?;
            state_bg.update_stage(
                &id_bg,
                "solve",
                0.15,
                0.30,
                &format!("Assembling & solving MoM ({} segments)", soa.len()),
            );
            let solved = solve_with_options(&project, freq, &options).map_err(|e| e.to_string())?;
            let ff = if include_ff {
                if cancel_bg.load(Ordering::SeqCst) {
                    return Err("cancelled".to_string());
                }
                state_bg.update_stage(
                    &id_bg,
                    "far_field",
                    0.2,
                    0.72,
                    "Computing 3D far-field pattern",
                );
                let theta: Vec<f64> = (0..=36).map(|i| (i * 5) as f64).collect();
                let phi: Vec<f64> = (0..72).map(|i| (i * 5) as f64).collect();
                Some(compute_far_field(&soa, &solved, &project, &theta, &phi))
            } else {
                state_bg.update_stage(&id_bg, "far_field", 1.0, 0.85, "Far-field skipped");
                None
            };
            state_bg.update_stage(&id_bg, "finalize", 0.5, 0.95, "Packaging results");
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

    (StatusCode::ACCEPTED, Json(JobSubmitted { job_id })).into_response()
}

async fn submit_sweep_job(
    State(state): State<AppState>,
    Json(req): Json<SweepJobRequest>,
) -> Response {
    match lint_project(&req.project) {
        Ok(report) if report.error_count() > 0 || report.warning_count() > 0 => {
            return (
                StatusCode::UNPROCESSABLE_ENTITY,
                Json(json!({
                    "error": format!(
                        "Sweep locked out: geometry inspection failed with {} error(s) and {} warning(s)",
                        report.error_count(),
                        report.warning_count()
                    ),
                    "report": report,
                })),
            )
                .into_response();
        }
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": e.to_string() })),
            )
                .into_response();
        }
        Ok(_) => {}
    }

    let (job_id, cancel) = state.create_job("sweep");
    let id_clone = job_id.clone();
    let state_clone = state.clone();

    tokio::spawn(async move {
        if cancel.load(Ordering::SeqCst) {
            return;
        }
        state_clone.update_stage(&id_clone, "compile", 0.5, 0.10, "Preparing frequency sweep");
        let project = req.project;
        let z0 = req.z0_ohm;
        let cancel_bg = cancel.clone();
        let state_bg = state_clone.clone();
        let id_bg = id_clone.clone();

        let res = tokio::task::spawn_blocking(move || {
            if cancel_bg.load(Ordering::SeqCst) {
                return Err("cancelled".to_string());
            }
            let n_pts = project.frequency.count.max(1);
            state_bg.update_stage(
                &id_bg,
                "sweep",
                0.2,
                0.35,
                &format!("Sweeping {n_pts} frequency point(s)"),
            );
            let out = run_frequency_sweep(&project, z0).map_err(|e| e.to_string())?;
            state_bg.update_stage(&id_bg, "finalize", 0.8, 0.95, "Finalizing sweep");
            Ok(out)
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

    (StatusCode::ACCEPTED, Json(JobSubmitted { job_id })).into_response()
}

async fn submit_param_sweep_job(
    State(state): State<AppState>,
    Json(req): Json<ParameterSweepJobRequest>,
) -> Response {
    match lint_project(&req.project) {
        Ok(report) if report.error_count() > 0 || report.warning_count() > 0 => {
            return (
                StatusCode::UNPROCESSABLE_ENTITY,
                Json(json!({
                    "error": format!(
                        "Parameter sweep locked out: geometry inspection failed with {} error(s) and {} warning(s)",
                        report.error_count(),
                        report.warning_count()
                    ),
                    "report": report,
                })),
            )
                .into_response();
        }
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": e.to_string() })),
            )
                .into_response();
        }
        Ok(_) => {}
    }

    let (job_id, cancel) = state.create_job("sweep");
    let id_clone = job_id.clone();
    let state_clone = state.clone();

    tokio::spawn(async move {
        if cancel.load(Ordering::SeqCst) {
            return;
        }
        state_clone.update_stage(&id_clone, "compile", 0.5, 0.10, "Preparing parameter sweep");
        let project = req.project;
        let param_name = req.param_name;
        let start = req.start;
        let end = req.end;
        let count = req.count.max(2);
        let freq = req.freq_mhz.unwrap_or(project.frequency.start_mhz);
        let z0 = req.z0_ohm;
        let cancel_bg = cancel.clone();
        let state_bg = state_clone.clone();
        let id_bg = id_clone.clone();

        let res = tokio::task::spawn_blocking(move || {
            if cancel_bg.load(Ordering::SeqCst) {
                return Err("cancelled".to_string());
            }
            state_bg.update_stage(
                &id_bg,
                "sweep",
                0.2,
                0.35,
                &format!("Sweeping {param_name} ({count} pts)"),
            );
            let out = run_parameter_sweep(&project, &param_name, start, end, count, freq, z0)
                .map_err(|e| e.to_string())?;
            state_bg.update_stage(&id_bg, "finalize", 0.8, 0.95, "Finalizing parameter sweep");
            Ok(out)
        })
        .await;

        if cancel.load(Ordering::SeqCst) {
            return;
        }
        match res {
            Ok(Ok(result)) => {
                state_clone.complete_job(&id_clone, JobOutput::ParameterSweep { result });
            }
            Ok(Err(e)) => state_clone.fail_job(&id_clone, e),
            Err(e) => state_clone.fail_job(&id_clone, e.to_string()),
        }
    });

    (StatusCode::ACCEPTED, Json(JobSubmitted { job_id })).into_response()
}

#[derive(Debug, Deserialize, Serialize)]
pub struct SParamJobRequest {
    pub project: Project,
}

async fn submit_sparam_job(
    State(state): State<AppState>,
    Json(req): Json<SParamJobRequest>,
) -> Response {
    if req.project.effective_ports().is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "At least one Port or Voltage/Current-Slope excitation is required for S-parameter extraction" })),
        )
            .into_response();
    }
    match lint_project(&req.project) {
        Ok(report) if report.error_count() > 0 || report.warning_count() > 0 => {
            return (
                StatusCode::UNPROCESSABLE_ENTITY,
                Json(json!({
                    "error": format!(
                        "S-parameter sweep locked out: inspection failed with {} error(s) and {} warning(s)",
                        report.error_count(),
                        report.warning_count()
                    ),
                    "report": report,
                })),
            )
                .into_response();
        }
        Err(e) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "error": e.to_string() })),
            )
                .into_response();
        }
        Ok(_) => {}
    }

    let (job_id, cancel) = state.create_job("sweep");
    let id_clone = job_id.clone();
    let state_clone = state.clone();

    tokio::spawn(async move {
        if cancel.load(Ordering::SeqCst) {
            return;
        }
        state_clone.update_stage(
            &id_clone,
            "compile",
            0.5,
            0.10,
            "Preparing N-port S-parameter extraction",
        );
        let project = req.project;
        let cancel_bg = cancel.clone();
        let state_bg = state_clone.clone();
        let id_bg = id_clone.clone();

        let res = tokio::task::spawn_blocking(move || {
            if cancel_bg.load(Ordering::SeqCst) {
                return Err("cancelled".to_string());
            }
            let n_ports = project.effective_ports().len();
            state_bg.update_stage(
                &id_bg,
                "sweep",
                0.25,
                0.40,
                &format!("Extracting {n_ports}-port S/Z/Y matrices"),
            );
            let out = run_sparam_sweep(&project).map_err(|e| e.to_string())?;
            let touchstone = out.to_touchstone(&project.name);
            state_bg.update_stage(&id_bg, "finalize", 0.9, 0.95, "Packaging Touchstone .sNp");
            Ok((out, touchstone))
        })
        .await;

        if cancel.load(Ordering::SeqCst) {
            return;
        }
        match res {
            Ok(Ok((result, touchstone))) => {
                state_clone.complete_job(&id_clone, JobOutput::SParams { result, touchstone });
            }
            Ok(Err(e)) => state_clone.fail_job(&id_clone, e),
            Err(e) => state_clone.fail_job(&id_clone, e.to_string()),
        }
    });

    (StatusCode::ACCEPTED, Json(JobSubmitted { job_id })).into_response()
}

async fn submit_optimize_job(
    State(state): State<AppState>,
    Json(req): Json<OptimizeJobRequest>,
) -> (StatusCode, Json<JobSubmitted>) {
    let (job_id, cancel) = state.create_job("optimize");
    let id_clone = job_id.clone();
    let state_clone = state.clone();

    tokio::spawn(async move {
        if cancel.load(Ordering::SeqCst) {
            return;
        }
        state_clone.update_stage(&id_clone, "init", 0.5, 0.05, "Initializing optimizer");
        let project = req.project;
        let config = req.config;
        let cancel_bg = cancel.clone();
        let state_bg = state_clone.clone();
        let id_bg = id_clone.clone();

        let res = tokio::task::spawn_blocking(move || {
            let max_iters = config.max_iterations.max(1) as f64;
            optimize_project(&project, &config, Some(&cancel_bg), |rec| {
                let stage_p = ((rec.iteration + 1) as f64 / max_iters).clamp(0.05, 0.99);
                let overall_p = 0.10 + 0.85 * stage_p;
                state_bg.update_stage(
                    &id_bg,
                    "optimize",
                    stage_p,
                    overall_p,
                    &format!("Iter {} best SWR {:.2}", rec.iteration, rec.best_swr),
                );
                state_bg.emit_optimizer_iteration(&id_bg, rec.clone());
            })
            .map_err(|e| e.to_string())
        })
        .await;

        if cancel.load(Ordering::SeqCst) {
            return;
        }
        match res {
            Ok(Ok(result)) => {
                state_clone.complete_job(
                    &id_clone,
                    JobOutput::Optimize {
                        result: Box::new(result),
                    },
                );
            }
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
