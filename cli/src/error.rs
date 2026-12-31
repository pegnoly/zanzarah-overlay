use sea_orm::sqlx;

#[derive(thiserror::Error, Debug)]
pub enum CliError {
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    TryFromInt(#[from] std::num::TryFromIntError),
    #[error(transparent)]
    ParseInt(#[from] std::num::ParseIntError),
    #[error(transparent)]
    Bmp(#[from]bmp::BmpError),
    #[error(transparent)]
    Json(#[from] serde_json::error::Error),
    #[error("File processor error: {0}")]
    Processor(String),
    #[error(transparent)]
    Db(#[from] sea_orm::DbErr),
}