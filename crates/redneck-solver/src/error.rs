//! Error types for `redneck-solver`.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum SolverError {
    #[error("core error: {0}")]
    Core(#[from] redneck_core::CoreError),

    #[error("empty model: at least one segment is required")]
    EmptyModel,

    #[error("invalid frequency: {0} MHz")]
    InvalidFrequency(f64),

    #[error("excitation references invalid segment (tag={tag}, segment={segment})")]
    InvalidExcitationSegment { tag: u32, segment: usize },

    #[error("singular impedance matrix at pivot {0}")]
    SingularMatrix(usize),

    #[error("linear solver failed to converge: {0}")]
    ConvergenceFailure(String),

    #[error("invalid configuration: {0}")]
    InvalidConfig(String),
}
