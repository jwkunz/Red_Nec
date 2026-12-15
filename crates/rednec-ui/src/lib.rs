//! Pure-Rust Leptos WASM UI and `wgpu` 3D viewport for Red_Nec.
#![forbid(unsafe_code)]

pub mod app;
pub mod assets;
pub mod currents_nearfield;
pub mod editor;
pub mod plots;
pub mod theme;
pub mod viewport;

pub use app::render_app_shell_html;
pub use assets::{lookup_web_asset, WEB_ASSETS};
pub use currents_nearfield::{
    build_current_overlay, build_near_field_slice_mesh, CurrentOverlay, NearFieldSliceMesh,
    NearFieldSliceSpec, SlicePlane,
};
pub use editor::{AxisLock, EditorCommand, EditorState, SnapSettings};
pub use plots::{
    build_radiation_pattern_mesh, render_polar_cut_svg, render_smith_chart_svg, render_sweep_svg,
    Colormap, PatternMesh, PatternRenderConfig, PatternScale, PolarTrace, PolarizationView,
    SweepMetric,
};
pub use theme::{theme_css_vars, ThemePalette, DARK_THEME};
pub use viewport::{
    AxisLabel, OrbitCamera, ProjectionMode, Vertex3D, ViewportScene, WGSL_VIEWPORT_SHADER,
};

pub fn ui_version() -> &'static str {
    let _ = rednec_core::VERSION;
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ui_matches_core_version() {
        assert_eq!(ui_version(), rednec_core::VERSION);
    }

    #[test]
    fn shell_html_contains_dark_theme_and_logo() {
        let html = render_app_shell_html();
        assert!(html.contains("#0b0a0a"));
        assert!(html.contains("#c81414"));
        assert!(html.contains("/api/v1/logo.png"));
        assert!(html.contains("Red_Nec"));
        assert!(html.contains("/assets/css/base.css"));
        assert!(html.contains("/assets/js/main.js"));
        assert!(html.contains("data-wf=\"project\""));
        assert!(html.contains("data-wf=\"model\""));
        assert!(html.contains("data-wf=\"simulate\""));
        assert!(html.contains("data-wf=\"visualize\""));
        assert!(html.contains("Project Management"));
        assert!(html.contains("subtab-bar"));
        assert!(
            html.find("subtab-actions").expect("subtab-actions")
                < html.find("subtab-list").expect("subtab-list")
        );
        assert!(html.contains("view-p-files"));
        assert!(html.contains("view-p-prefs"));
        assert!(html.contains("view-p-help"));
        assert!(html.contains("view-m-nec-write"));
        assert!(html.contains("nec-code-editor"));
        assert!(html.contains("view-m-io"));
        assert!(html.contains("mesh-open-input"));
        assert!(html.contains("view-m-variables"));
        assert!(html.contains("view-m-editor"));
        assert!(html.contains("view-s-mesh"));
        assert!(html.contains("mesh-ground-type"));
        assert!(html.contains("view-s-settings"));
        assert!(html.contains("pane-network-config"));
        assert!(html.contains("Network Configuration"));
        assert!(html.contains("net-cfg-z0"));
        assert!(html.contains("pane-solver-settings"));
        assert!(html.contains("sim-precision"));
        assert!(html.contains("view-s-batch-create"));
        assert!(html.contains("batch-job-type"));
        assert!(html.contains("batch-queue-list"));
        assert!(html.contains("sw-range-mode"));
        assert!(html.contains("sw-spacing-mode"));
        assert!(html.contains("sw-stop"));
        assert!(html.contains("sw-center"));
        assert!(html.contains("sw-span"));
        assert!(html.contains("sw-step"));
        assert!(html.contains("sw-count"));
        assert!(html.contains("sw-summary"));
        assert!(!html.contains("sw-z0"));
        assert!(html.contains("opt-alg"));
        assert!(html.contains("view-s-batch-exec"));
        assert!(html.contains("btn-exec-run"));
        assert!(html.contains("btn-cancel-job"));
        assert!(html.contains("batch-exec-log"));
        assert!(html.contains("opt-convergence-canvas"));
        assert!(!html.contains("view-s-config"));
        assert!(!html.contains("view-s-run"));
        assert!(html.contains("view-s-io"));
        assert!(html.contains("pane-engineering-exports"));
        assert!(
            html.find("view-s-io").expect("view-s-io")
                < html
                    .find("pane-engineering-exports")
                    .expect("pane-engineering-exports")
        );
        assert!(html.contains("bundle-open-input"));
        assert!(html.contains("view-s-post"));
        assert!(html.contains("post-monitor-list"));
        assert!(html.contains("console-panel"));
        assert!(html.contains("btn-console-toggle"));
        assert!(!html.contains("modal-sweep"));
        assert!(!html.contains("modal-optimize"));
        assert!(html.contains("pane-status"));
        assert!(html.contains("pane-overlay"));
        assert!(html.contains("Overlay Settings"));
        assert!(html.contains("pane-variables"));
        assert!(!html.contains("pane-draw"));
        assert!(html.contains("pane-elements"));
        assert!(html.contains("Element Table"));
        assert!(html.contains("element-tree"));
        assert!(!html.contains("pane-excitations"));
        assert!(html.contains("draw-toolbar"));
        assert!(html.contains("primitive-wizard"));
        assert!(html.contains("data-prim=\"slab\""));
        assert!(html.contains("data-prim=\"conductor\""));
        assert!(html.contains("modal-element-editor"));
        assert!(html.contains("modal-excitation-editor"));
        assert!(html.contains("pane-feedpoint"));
        assert!(html.contains("Feedpoint Analysis"));
        assert!(html.contains("pane-network-params"));
        assert!(html.contains("Network Parameters"));
        assert!(html.contains("net-matrix-container"));
        assert!(html.contains("net-matrix-type"));
        assert!(html.contains("net-display-fmt"));
        assert!(html.contains("net-freq-idx"));
        assert!(html.contains("sparam-canvas"));
        assert!(html.contains("btn-export-snp"));
        assert!(html.contains("pane-pattern-analysis"));
        assert!(html.contains("Pattern Analysis"));
        assert!(html.contains("res-hpbw"));
        assert!(html.contains("res-fb"));
        assert!(html.contains("overlay-monitor-list"));
        assert!(html.contains("pane-plots"));
        assert!(html.contains("plot2d-grid"));
        assert!(html.contains("btn-plot-add-swr"));
        assert!(html.contains("btn-plot-add-smith"));
        assert!(html.contains("pane-messages"));
        assert!(!html.contains("quick-actions"));
        assert!(!html.contains("btn-inspect"));
        assert!(!html.contains("btn-solve"));
        assert!(html.contains("model-tab-actions"));
        assert!(html.contains("btn-undo"));
        assert!(html.contains("btn-redo"));
        assert!(!html.contains("btn-sparams"));
        assert!(!html.contains("btn-run-solve"));
        assert!(html.contains("solver-stage-bar"));
        assert!(html.contains("solver-eta"));
        assert!(html.contains("cpu-bar"));
        assert!(html.contains("gpu-bar"));
        assert!(html.contains("ram-bar"));
        assert!(html.contains("modal-variable-editor"));
        assert!(html.contains("btn-add-variable"));
        assert!(html.contains("pref-projection"));
        assert!(html.contains("pref-precision"));
        assert!(!html.contains("precision-select"));
        assert!(WGSL_VIEWPORT_SHADER.contains("vs_main"));
    }

    #[test]
    fn embedded_web_assets_are_present_and_valid() {
        assert!(lookup_web_asset("nonexistent.js").is_none());
        let mut combined_js = String::new();
        let mut combined_css = String::new();
        for &(path, mime, body) in WEB_ASSETS {
            let (found_mime, found_body) = lookup_web_asset(path).expect("asset must resolve");
            assert_eq!(found_mime, mime);
            assert_eq!(found_body, body);
            assert!(!body.trim().is_empty(), "empty asset: {path}");
            if path.ends_with(".js") {
                assert!(mime.starts_with("application/javascript"));
                combined_js.push_str(body);
                combined_js.push('\n');
            } else if path.ends_with(".css") {
                assert!(mime.starts_with("text/css"));
                combined_css.push_str(body);
                combined_css.push('\n');
            }
        }
        assert!(combined_css.contains(".port-driving"));
        assert!(combined_css.contains(".port-complex_load"));
        assert!(combined_js.contains("drawAxisGuides"));
        assert!(combined_js.contains("rgba(239,68,68,"));
        assert!(combined_js.contains("rgba(34,197,94,"));
        assert!(combined_js.contains("rgba(59,130,246,"));
        assert!(combined_js.contains("openPrimitiveWizard"));
        assert!(combined_js.contains("drawWizardGhost"));
        assert!(combined_js.contains("Materials"));
        assert!(combined_js.contains("Boundary Conditions"));
        assert!(combined_js.contains("Field Monitors"));
        assert!(combined_js.contains("/api/v1/jobs/sparams"));
        assert!(combined_js.contains("differential_pair"));
        assert!(combined_js.contains("dielectric_slabs"));
        assert!(combined_js.contains("conductor_assignments"));
        assert!(combined_js.contains("/api/v1/monitors/evaluate"));
        assert!(combined_js.contains("rcs_monitor"));
        assert!(combined_js.contains("current_monitor"));
        assert!(combined_js.contains("near_field_box"));
        assert!(combined_js.contains("openElementEditor"));
        assert!(combined_js.contains("openExcitationEditor"));
        assert!(combined_js.contains("terminateSelectedPorts"));
        assert!(combined_js.contains("setPortMode"));
        assert!(combined_js.contains("renderNetworkParams"));
        assert!(combined_js.contains("updateSolveLockout"));
        assert!(combined_js.contains("runInspect()"));
        assert!(combined_js.contains("/api/v1/system/metrics"));
        assert!(combined_js.contains("voltage: [1.0, 0.0]"));
        assert!(!combined_js.contains("voltage: { re:"));
        assert!(combined_js.contains("clearSimulationData"));
        assert!(combined_js.contains("loadProjectState"));
        assert!(combined_js.contains("/api/v1/import/mesh"));
        assert!(combined_js.contains("syncNecFromProject"));
        assert!(combined_js.contains("applyNecFromEditor"));
        assert!(combined_js.contains("applyGroundSettings"));
        assert!(combined_js.contains("cancelActiveJob"));
        assert!(combined_js.contains("resolveSweepSpec"));
        assert!(combined_js.contains("updateNetworkZ0"));
        assert!(combined_js.contains("addCurrentJobToBatch"));
        assert!(combined_js.contains("executeBatch"));
        assert!(combined_js.contains("drawConvergencePlot"));
        assert!(combined_js.contains("optimizer_iteration"));
        assert!(combined_js.contains("Mesh Generation"));
        assert!(combined_js.contains("Simulation Settings"));
        assert!(combined_js.contains("Batch Creation"));
        assert!(combined_js.contains("Batch Execution"));
        assert!(combined_js.contains("Results I/O"));
        assert!(combined_js.contains("saveResultBundle"));
        assert!(combined_js.contains("renderCalculations"));
        assert!(combined_js.contains("renderOverlayMonitorToggles"));
        assert!(combined_js.contains("initPlotBuilder"));
        assert!(combined_js.contains("exportCartesianSvg"));
        assert!(combined_js.contains("exportPolarSvg"));
        assert!(combined_js.contains("exportSmithSvg"));
        assert!(combined_js.contains("toggleVariableLock"));
        assert!(combined_js.contains("/api/v1/jobs/param-sweep"));
        assert!(combined_js.contains("evalExprLocal"));
        assert!(combined_js.contains("compileGeometryLocal"));
        assert!(combined_js.contains("projection: 'orthographic'"));
    }
}
