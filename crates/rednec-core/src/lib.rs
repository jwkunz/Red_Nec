//! Core geometry AST, parametric expression engine, validation linter, and file I/O.
#![forbid(unsafe_code)]

pub mod error;
pub mod export;
pub mod expr;
pub mod geometry;
pub mod linter;
pub mod materials;
pub mod mesh;
pub mod nec;
pub mod project;
pub mod templates;

pub use error::CoreError;
pub use export::{
    export_currents_csv, export_far_field_csv, export_near_field_csv, export_sweep_csv,
    export_touchstone_s1p, export_touchstone_snp, reflection_coeff, return_loss_db, swr_from_gamma,
    SweepExportRow,
};
pub use expr::{eval_expression, EvalContext, ExprValue, Variable, VariableKind, SPEED_OF_LIGHT};
pub use geometry::{compile_geometry, ExprVec3, GeometryCommand, SegmentSoA, Vec3};
pub use linter::{
    lint_excitations, lint_ports, lint_project, lint_segments, Diagnostic, LintReport, Severity,
};
pub use materials::{
    resolve_conductor_material, resolve_dielectric_material, standard_conductor_presets,
    standard_dielectric_presets, AnisotropyTensor, ConductorAssignment, ConductorMaterial,
    CustomMaterial, DielectricSlab, DispersionModel, RoughnessModel,
};
pub use mesh::{parse_obj, parse_stl_ascii, SurfacePatch, TriMesh};
pub use nec::{export_nec, parse_nec};
pub use project::{
    Excitation, FieldMonitor, FrequencySpec, GroundModel, InsulatedSheath, Load, Port, PortKind,
    PortMode, Project, TransmissionLine, TwoPortNetwork, SCHEMA_VERSION,
};
pub use templates::{build_template, list_templates, AntennaTemplate, TemplateInfo};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_is_non_empty() {
        assert!(!VERSION.is_empty());
    }
}
