use domain::DomainError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("not found")]
    NotFound,
    #[error("unauthorized")]
    Unauthorized,
    #[error("forbidden")]
    Forbidden,
    #[error("validation error: {0}")]
    Validation(String),
    #[error("conflict: {0}")]
    Conflict(String),
    #[error("repository error: {0}")]
    Repo(String),
    #[error("unexpected error: {0}")]
    Unexpected(String),
}

pub type AppResult<T> = Result<T, AppError>;

impl From<DomainError> for AppError {
    fn from(e: DomainError) -> Self {
        use domain::DomainError::*;
        match e {
            EmailEmpty | EmailInvalid | EmailTooLong { .. } => AppError::Validation(e.to_string()),
            TodoTitleEmpty | TodoTitleTooLong { .. } => AppError::Validation(e.to_string()),
            PasswordHashEmpty => AppError::Unexpected("password hash invalid".into()),
            TodoAlreadyDone => AppError::Conflict("todo already done".into()),
            TodoNotDone => AppError::Conflict("todo not done".into()),
        }
    }
}
