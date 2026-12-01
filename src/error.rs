use sea_orm::DbErr;

/// Errors raised by the DocType engine. Controllers map these to HTTP statuses.
#[derive(Debug)]
pub enum EngineError {
    Validation(String),
    Permission(String),
    NotFound(String),
    Db(DbErr),
}

impl std::fmt::Display for EngineError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EngineError::Validation(msg) => write!(f, "{msg}"),
            EngineError::Permission(msg) => write!(f, "{msg}"),
            EngineError::NotFound(msg) => write!(f, "{msg}"),
            EngineError::Db(err) => write!(f, "{err}"),
        }
    }
}

impl std::error::Error for EngineError {}

impl From<DbErr> for EngineError {
    fn from(err: DbErr) -> Self {
        EngineError::Db(err)
    }
}

impl EngineError {
    pub fn is_retryable(&self) -> bool {
        match self {
            EngineError::Db(err) => sea_orm_turso::is_retryable(err),
            _ => false,
        }
    }
}

pub type EngineResult<T> = Result<T, EngineError>;
