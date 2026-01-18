use thiserror::Error;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum DomainError {
    #[error("email cannot be empty")]
    EmailEmpty,
    #[error("invalid email format")]
    EmailInvalid,
    #[error("email is too long (max {max})")]
    EmailTooLong { max: usize },
    #[error("password hash cannot be empty")]
    PasswordHashEmpty,
    #[error("todo title cannot be empty")]
    TodoTitleEmpty,
    #[error("todo title is too long (max {max})")]
    TodoTitleTooLong { max: usize },
    #[error("todo is already completed")]
    TodoAlreadyDone,
    #[error("todo is not completed")]
    TodoNotDone,
}

pub type DomainResult<T> = Result<T, DomainError>;
