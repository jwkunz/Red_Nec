//! Error types for `redneck-core`.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("expression parse error: {0}")]
    ExprParse(String),

    #[error("expression evaluation error: {0}")]
    ExprEval(String),

    #[error("circular parameter dependency involving '{0}'")]
    CyclicParameter(String),

    #[error("unknown parameter '{0}'")]
    UnknownParameter(String),

    #[error("invalid geometry: {0}")]
    InvalidGeometry(String),

    #[error("unsupported schema version {found} (max supported: {supported})")]
    UnsupportedSchemaVersion { found: u32, supported: u32 },

    #[error("NEC parse error at line {line}: {message}")]
    NecParse { line: usize, message: String },

    #[error("serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
}
