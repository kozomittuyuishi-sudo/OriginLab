use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("SQLite error: {0}")]
    Sqlite(String),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("source not found: {0}")]
    SourceNotFound(String),
    #[error("invalid input: {0}")]
    InvalidInput(String),
    #[error("read-only violation: {0}")]
    ReadOnlyViolation(String),
    #[error("source changed during observation: {0}")]
    SourceChanged(String),
    #[error("incomplete observation: {0}")]
    Incomplete(String),
    #[error("audit error: {0}")]
    Audit(String),
    #[error("configuration error: {0}")]
    Config(String),
    #[error("not implemented: {0}")]
    NotImplemented(String),
    #[error("path error: {0}")]
    Path(String),
}

pub type AppResult<T> = Result<T, AppError>;

impl From<rusqlite::Error> for AppError {
    fn from(value: rusqlite::Error) -> Self {
        AppError::Sqlite(value.to_string())
    }
}
