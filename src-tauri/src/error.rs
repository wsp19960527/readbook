use serde::Serialize;
use thiserror::Error;

/// 应用内部错误类型，service 层统一返回 `AppResult<T>`。
#[derive(Debug, Error)]
#[allow(dead_code)]
pub enum AppError {
    #[error("book not found: {0}")]
    BookNotFound(String),
    #[error("parse error: {0}")]
    ParseError(String),
    #[error("database error: {0}")]
    DatabaseError(String),
    #[error("io error: {0}")]
    IoError(String),
    #[error("{0}")]
    Other(String),
}

impl From<std::io::Error> for AppError {
    fn from(value: std::io::Error) -> Self {
        Self::IoError(value.to_string())
    }
}

impl From<sqlx::Error> for AppError {
    fn from(value: sqlx::Error) -> Self {
        Self::DatabaseError(value.to_string())
    }
}

/// 返回给前端的 IPC 错误结构（Tauri command 的 Err 类型）。
#[derive(Debug, Serialize)]
pub struct CommandError {
    pub code: String,
    pub message: String,
}

impl From<AppError> for CommandError {
    fn from(err: AppError) -> Self {
        let code = match &err {
            AppError::BookNotFound(_) => "BOOK_NOT_FOUND",
            AppError::ParseError(_) => "PARSE_ERROR",
            AppError::DatabaseError(_) => "DATABASE_ERROR",
            AppError::IoError(_) => "IO_ERROR",
            AppError::Other(_) => "OTHER",
        };
        Self {
            code: code.to_string(),
            message: err.to_string(),
        }
    }
}

/// Service 层统一返回类型别名。
pub type AppResult<T> = Result<T, AppError>;
