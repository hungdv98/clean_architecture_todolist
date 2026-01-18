use crate::{DomainError, DomainResult};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TodoTitle(String);

impl TodoTitle {
    pub const MAX_LEN: usize = 128;

    pub fn new(raw: impl Into<String>) -> DomainResult<Self> {
        let s = raw.into();
        let trimmed = s.trim();

        if trimmed.is_empty() {
            return Err(DomainError::TodoTitleEmpty);
        }

        if trimmed.len() > Self::MAX_LEN {
            return Err(DomainError::TodoTitleTooLong { max: Self::MAX_LEN });
        }

        Ok(Self(trimmed.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}
