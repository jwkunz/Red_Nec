//! Pure-Rust Leptos WASM UI and `wgpu` 3D viewport for Red_Nec.
#![forbid(unsafe_code)]

pub mod app;
pub mod currents_nearfield;
pub mod editor;
pub mod plots;
pub mod theme;
pub mod viewport;

pub use app::render_app_shell_html;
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
        assert!(html.contains("drawAxisGuides"));
        assert!(html.contains("rgba(239,68,68,"));
        assert!(html.contains("rgba(34,197,94,"));
        assert!(html.contains("rgba(59,130,246,"));
        assert!(html.contains("data-menu=\"file\""));
        assert!(html.contains("data-menu=\"edit\""));
        assert!(html.contains("data-menu=\"run\""));
        assert!(html.contains("data-menu=\"view\""));
        assert!(html.contains("data-menu=\"help\""));
        assert!(html.contains("modal-preferences"));
        assert!(html.contains("modal-sweep"));
        assert!(html.contains("modal-optimize"));
        assert!(html.contains("modal-legal"));
        assert!(html.contains("modal-manual"));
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
        assert!(html.contains("openPrimitiveWizard"));
        assert!(html.contains("drawWizardGhost"));
        assert!(html.contains("Materials"));
        assert!(html.contains("Boundary Conditions"));
        assert!(html.contains("Field Monitors"));
        assert!(html.contains("port-driving"));
        assert!(html.contains("port-complex_load"));
        assert!(html.contains("/api/v1/jobs/sparams"));
        assert!(html.contains("differential_pair"));
        assert!(html.contains("dielectric_slabs"));
        assert!(html.contains("data-prim=\"slab\""));
        assert!(html.contains("conductor_assignments"));
        assert!(html.contains("data-prim=\"conductor\""));
        assert!(html.contains("/api/v1/monitors/evaluate"));
        assert!(html.contains("rcs_monitor"));
        assert!(html.contains("current_monitor"));
        assert!(html.contains("near_field_box"));
        assert!(html.contains("modal-element-editor"));
        assert!(html.contains("modal-excitation-editor"));
        assert!(html.contains("openElementEditor"));
        assert!(html.contains("openExcitationEditor"));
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
        assert!(html.contains("terminateSelectedPorts"));
        assert!(html.contains("setPortMode"));
        assert!(html.contains("renderNetworkParams"));
        assert!(html.contains("pane-pattern-analysis"));
        assert!(html.contains("Pattern Analysis"));
        assert!(html.contains("pane-plots"));
        assert!(html.contains("pane-messages"));
        assert!(html.contains("btn-inspect"));
        assert!(html.contains("btn-solve"));
        assert!(html.contains("updateSolveLockout"));
        assert!(html.contains("runInspect()"));
        assert!(html.contains("solver-stage-bar"));
        assert!(html.contains("solver-eta"));
        assert!(html.contains("/api/v1/system/metrics"));
        assert!(html.contains("cpu-bar"));
        assert!(html.contains("gpu-bar"));
        assert!(html.contains("ram-bar"));
        assert!(html.contains("voltage: [1.0, 0.0]"));
        assert!(!html.contains("voltage: { re:"));
        assert!(html.contains("clearSimulationData"));
        assert!(html.contains("loadProjectState"));
        assert!(html.contains("modal-variable-editor"));
        assert!(html.contains("btn-add-variable"));
        assert!(html.contains("toggleVariableLock"));
        assert!(html.contains("/api/v1/jobs/param-sweep"));
        assert!(html.contains("evalExprLocal"));
        assert!(html.contains("compileGeometryLocal"));
        assert!(html.contains("pref-projection"));
        assert!(html.contains("projection: 'orthographic'"));
        assert!(html.contains("pref-precision"));
        assert!(!html.contains("precision-select"));
        assert!(WGSL_VIEWPORT_SHADER.contains("vs_main"));
    }
}
