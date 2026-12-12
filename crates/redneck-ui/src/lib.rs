//! Pure-Rust Leptos WASM UI and `wgpu` 3D viewport for Red_Neck.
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
pub use viewport::{AxisLabel, OrbitCamera, Vertex3D, ViewportScene, WGSL_VIEWPORT_SHADER};

pub fn ui_version() -> &'static str {
    let _ = redneck_core::VERSION;
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ui_matches_core_version() {
        assert_eq!(ui_version(), redneck_core::VERSION);
    }

    #[test]
    fn shell_html_contains_dark_theme_and_logo() {
        let html = render_app_shell_html();
        assert!(html.contains("#0b0a0a"));
        assert!(html.contains("#c81414"));
        assert!(html.contains("/api/v1/logo.png"));
        assert!(html.contains("drawAxisGuides"));
        assert!(html.contains("rgba(239,68,68,0.28)"));
        assert!(html.contains("rgba(34,197,94,0.28)"));
        assert!(html.contains("rgba(59,130,246,0.28)"));
        assert!(WGSL_VIEWPORT_SHADER.contains("vs_main"));
    }
}
