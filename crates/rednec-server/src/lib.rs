//! Axum HTTP REST and WebSocket server hosting the Red_Nec API and embedded GUI.
#![forbid(unsafe_code)]

pub mod api;
pub mod metrics;
pub mod state;

use std::net::SocketAddr;

pub use api::{build_router, JobSubmitted, SolveJobRequest, SweepJobRequest};
pub use metrics::{SystemMetrics, SystemMonitor};
pub use state::{AppState, JobOutput, JobRecord, JobStatus, SolveStage, WsEvent};

pub fn server_version() -> &'static str {
    let _ = (
        rednec_core::VERSION,
        rednec_solver::solver_version(),
        rednec_opt::optimizer_version(),
    );
    env!("CARGO_PKG_VERSION")
}

/// Starts the Red_Nec HTTP/WebSocket server on `addr`.
pub async fn serve(addr: SocketAddr) -> std::io::Result<()> {
    let state = AppState::new();
    let app = build_router(state);
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use rednec_core::{Excitation, ExprValue, ExprVec3, FrequencySpec, GeometryCommand, Project};
    use std::time::Duration;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    #[test]
    fn server_matches_core_version() {
        assert_eq!(server_version(), rednec_core::VERSION);
    }

    #[tokio::test]
    async fn rest_api_health_openapi_and_solve_job_work() {
        let state = AppState::new();
        let app = build_router(state.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();

        let server_handle = tokio::spawn(async move {
            axum::serve(listener, app).await.unwrap();
        });

        // Simple raw HTTP GET /api/v1/health check
        let mut stream = tokio::net::TcpStream::connect(addr).await.unwrap();
        stream
            .write_all(
                b"GET /api/v1/health HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
            )
            .await
            .unwrap();
        let mut resp = String::new();
        stream.read_to_string(&mut resp).await.unwrap();
        assert!(resp.contains("200 OK"));
        assert!(resp.contains("rednec-server"));

        // Verify GET /api/v1/system/metrics returns valid JSON
        let mut sm = tokio::net::TcpStream::connect(addr).await.unwrap();
        sm.write_all(
            b"GET /api/v1/system/metrics HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
        )
        .await
        .unwrap();
        let mut rm = String::new();
        sm.read_to_string(&mut rm).await.unwrap();
        assert!(rm.contains("200 OK"));
        let m_json = rm.split("\r\n\r\n").nth(1).unwrap();
        let metrics: SystemMetrics = serde_json::from_str(m_json).unwrap();
        assert!((0.0..=100.0).contains(&metrics.cpu_percent));
        assert!((0.0..=100.0).contains(&metrics.ram_percent));

        // Verify solve job lifecycle via direct state + handler
        let mut proj = Project {
            name: "API Dipole".into(),
            frequency: FrequencySpec {
                start_mhz: 300.0,
                step_mhz: 0.0,
                count: 1,
                multiplicative: false,
            },
            ..Project::default()
        };
        proj.geometry.push(GeometryCommand::Wire {
            tag: 1,
            segments: 11,
            start: ExprVec3::new(0.0, 0.0, "-0.24 * lambda"),
            end: ExprVec3::new(0.0, 0.0, "0.24 * lambda"),
            radius: ExprValue::expr("0.001 * lambda"),
            length_ratio: None,
            radius_ratio: None,
        });
        proj.excitations.push(Excitation::VoltageSource {
            tag: 1,
            segment: 6,
            voltage: num_complex::Complex64::new(1.0, 0.0),
        });

        let body = serde_json::to_string(&SolveJobRequest {
            project: proj,
            freq_mhz: Some(300.0),
            include_far_field: false,
            precision: rednec_solver::PrecisionMode::Mixed,
        })
        .unwrap();
        let req_str = format!(
            "POST /api/v1/jobs/solve HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            body.len(),
            body
        );
        let mut s2 = tokio::net::TcpStream::connect(addr).await.unwrap();
        s2.write_all(req_str.as_bytes()).await.unwrap();
        let mut r2 = String::new();
        s2.read_to_string(&mut r2).await.unwrap();
        assert!(r2.contains("202 Accepted"));
        let json_part = r2.split("\r\n\r\n").nth(1).unwrap();
        let submitted: JobSubmitted = serde_json::from_str(json_part).unwrap();

        // Wait briefly for background solve to finish
        let mut completed = false;
        for _ in 0..40 {
            if let Some(rec) = state.jobs.read().unwrap().get(&submitted.job_id) {
                if rec.status == JobStatus::Completed {
                    assert_eq!(rec.stages.len(), 4);
                    assert!(rec.stages.iter().all(|s| s.status == JobStatus::Completed));
                    assert!(rec.elapsed_secs >= 0.0);
                    assert_eq!(rec.eta_secs, Some(0.0));
                    completed = true;
                    break;
                }
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        assert!(completed, "solve job did not complete in time");

        // Verify solve lock-out rejects a model with geometry lint warnings
        let mut bad_proj = Project {
            name: "Coarse Dipole".into(),
            frequency: FrequencySpec {
                start_mhz: 300.0,
                step_mhz: 0.0,
                count: 1,
                multiplicative: false,
            },
            ..Project::default()
        };
        bad_proj.geometry.push(GeometryCommand::Wire {
            tag: 1,
            segments: 3,
            start: ExprVec3::new(0.0, 0.0, "-0.25 * lambda"),
            end: ExprVec3::new(0.0, 0.0, "0.25 * lambda"),
            radius: ExprValue::expr("0.001 * lambda"),
            length_ratio: None,
            radius_ratio: None,
        });
        bad_proj.excitations.push(Excitation::VoltageSource {
            tag: 1,
            segment: 2,
            voltage: num_complex::Complex64::new(1.0, 0.0),
        });
        let bad_body = serde_json::to_string(&SolveJobRequest {
            project: bad_proj,
            freq_mhz: Some(300.0),
            include_far_field: false,
            precision: rednec_solver::PrecisionMode::StrictF64,
        })
        .unwrap();
        let bad_req = format!(
            "POST /api/v1/jobs/solve HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            bad_body.len(),
            bad_body
        );
        let mut s3 = tokio::net::TcpStream::connect(addr).await.unwrap();
        s3.write_all(bad_req.as_bytes()).await.unwrap();
        let mut r3 = String::new();
        s3.read_to_string(&mut r3).await.unwrap();
        assert!(r3.contains("422 Unprocessable Entity"), "got: {r3}");
        assert!(r3.contains("Solve locked out"));

        // Verify embedded frontend /assets/* routes and 404 fallback
        let mut s_css = tokio::net::TcpStream::connect(addr).await.unwrap();
        s_css
            .write_all(
                b"GET /assets/css/base.css HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
            )
            .await
            .unwrap();
        let mut r_css = String::new();
        s_css.read_to_string(&mut r_css).await.unwrap();
        assert!(r_css.contains("200 OK"));
        assert!(r_css.contains("text/css"));

        let mut s_js = tokio::net::TcpStream::connect(addr).await.unwrap();
        s_js.write_all(
            b"GET /assets/js/main.js HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
        )
        .await
        .unwrap();
        let mut r_js = String::new();
        s_js.read_to_string(&mut r_js).await.unwrap();
        assert!(r_js.contains("200 OK"));
        assert!(r_js.contains("application/javascript"));

        let mut s_404 = tokio::net::TcpStream::connect(addr).await.unwrap();
        s_404
            .write_all(
                b"GET /assets/js/does-not-exist.js HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
            )
            .await
            .unwrap();
        let mut r_404 = String::new();
        s_404.read_to_string(&mut r_404).await.unwrap();
        assert!(r_404.contains("404 Not Found"));

        // Verify POST /api/v1/import/mesh parses OBJ and ASCII STL
        let obj_body = serde_json::json!({
            "name": "plate.obj",
            "format": "obj",
            "content": "v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n"
        })
        .to_string();
        let obj_req = format!(
            "POST /api/v1/import/mesh HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            obj_body.len(),
            obj_body
        );
        let mut s_obj = tokio::net::TcpStream::connect(addr).await.unwrap();
        s_obj.write_all(obj_req.as_bytes()).await.unwrap();
        let mut r_obj = String::new();
        s_obj.read_to_string(&mut r_obj).await.unwrap();
        assert!(r_obj.contains("200 OK"), "got: {r_obj}");
        let obj_json = r_obj.split("\r\n\r\n").nth(1).unwrap();
        let mesh_obj: rednec_core::TriMesh = serde_json::from_str(obj_json).unwrap();
        assert_eq!(mesh_obj.triangles.len(), 1);
        assert_eq!(mesh_obj.vertices.len(), 3);

        let stl_body = serde_json::json!({
            "name": "tri.stl",
            "format": "stl",
            "content": "solid t\nfacet normal 0 0 1\nouter loop\nvertex 0 0 0\nvertex 1 0 0\nvertex 0 1 0\nendloop\nendfacet\nendsolid t\n"
        })
        .to_string();
        let stl_req = format!(
            "POST /api/v1/import/mesh HTTP/1.1\r\nHost: localhost\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            stl_body.len(),
            stl_body
        );
        let mut s_stl = tokio::net::TcpStream::connect(addr).await.unwrap();
        s_stl.write_all(stl_req.as_bytes()).await.unwrap();
        let mut r_stl = String::new();
        s_stl.read_to_string(&mut r_stl).await.unwrap();
        assert!(r_stl.contains("200 OK"), "got: {r_stl}");
        let stl_json = r_stl.split("\r\n\r\n").nth(1).unwrap();
        let mesh_stl: rednec_core::TriMesh = serde_json::from_str(stl_json).unwrap();
        assert_eq!(mesh_stl.triangles.len(), 1);

        let _ = (Body::empty(), Request::builder(), StatusCode::OK);
        server_handle.abort();
    }
}
