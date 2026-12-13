//! Electromagnetic MoM, surface patch/RWG, and GPU/CPU compute solver.
#![forbid(unsafe_code)]

pub mod compute;
pub mod error;
pub mod fields;
pub mod ground;
pub mod iterative;
pub mod linalg;
pub mod loads;
pub mod mom;
pub mod monitors;
pub mod nec4;
pub mod rwg;
pub mod sparam;
pub mod symmetry;

pub use compute::{
    plan_vram_tiling, solve_linear_system, ComputeBackend, DenseMatrixF32, LuFactorizationF32,
    PrecisionMode, SolveOptions, VramTilePlan, WGSL_FAR_FIELD_SHADER, WGSL_MATVEC_SHADER,
    WGSL_Z_FILL_SHADER,
};
pub use error::SolverError;
pub use fields::{
    compute_far_field, compute_near_field, compute_polar_cut_metrics, eval_far_field_direction,
    run_frequency_sweep, run_parameter_sweep, FarFieldGrid, FarFieldPoint, NearFieldPoint,
    ParameterSweepPoint, ParameterSweepResult, PolarCutMetrics, SweepPoint, SweepResult,
};
pub use ground::{complex_permittivity, fresnel_reflection, GroundContext, SommerfeldTable};
pub use iterative::{
    solve_bicgstab, solve_fgmres, solve_gmres, BlockJacobiPreconditioner, HMatrixOperator,
    IdentityPreconditioner, IterativeConfig, IterativeResult, LinearOperator, Preconditioner,
};
pub use linalg::{DenseMatrix, LuFactorization};
pub use loads::{
    apply_loads_to_matrix, assemble_port_networks, compute_conductor_loads, compute_segment_loads,
    skin_effect_impedance, PortNetworkSystem,
};
pub use mom::{
    assemble_free_space_matrix, assemble_matrix, assemble_rhs, assemble_segment_greens,
    averaged_greens_function, build_rooftop_bases, build_rooftop_bases_with_ground,
    reconstruct_segment_currents, solve, solve_free_space, solve_with_options, AssembledRhs,
    FeedpointResult, RooftopBasis, SolveResult, EPS0, ETA0, MU0,
};
pub use monitors::{
    evaluate_all_monitors, evaluate_monitor, export_monitor_csv, CurrentMonitorSample,
    MonitorOutput,
};
pub use nec4::{
    apply_stepped_radius_junction_correction, classify_segment_media, compute_sheath_impedances,
    compute_sheath_impedances_with_materials, compute_slab_impedances, ground_complex_permittivity,
    ground_wavenumber, SegmentMedium,
};
pub use rwg::{
    assemble_rwg_matrix, build_rwg_bases, detect_wire_surface_junctions, solve_mfie_patches,
    solve_rwg_plane_wave, RwgBasis, RwgSolveResult, SurfaceFormulation, WireSurfaceJunction,
};
pub use sparam::{extract_sparameters, run_sparam_sweep, SParamPoint, SParamSweepResult};
pub use symmetry::{PlanarSymmetry, SymmetryPlane};

pub fn solver_version() -> &'static str {
    let _ = rednec_core::VERSION;
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solver_matches_core_version() {
        assert_eq!(solver_version(), rednec_core::VERSION);
    }
}
