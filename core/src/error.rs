use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("ledger error: {0}")]
    Db(#[from] rusqlite::Error),

    #[error("vault io error: {0}")]
    Io(#[from] std::io::Error),

    #[error("bad action json: {0}")]
    ActionJson(#[from] serde_json::Error),

    #[error("unknown action: {0}")]
    UnknownAction(String),

    #[error("invalid action: {0}")]
    InvalidAction(String),

    #[error("francis backend error: {0}")]
    Backend(String),
}

pub type Result<T> = std::result::Result<T, Error>;
