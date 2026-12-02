/// Why a definitions file was rejected.
#[derive(Debug, thiserror::Error)]
pub enum DataError {
    #[error("invalid JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("{context} refers to unknown {kind} \"{name}\"")]
    UnknownName {
        context: String,
        kind: &'static str,
        name: String,
    },
    #[error("duplicate {kind} name \"{name}\"")]
    Duplicate { kind: &'static str, name: String },
    #[error("{0}")]
    Invalid(String),
}
