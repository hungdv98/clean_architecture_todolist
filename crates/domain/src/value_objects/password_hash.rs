use crate::{DomainError, DomainResult};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PasswordHash(String);

impl PasswordHash {
    pub fn new(raw_hash: impl Into<String>) -> DomainResult<Self> {
        let s = raw_hash.into().trim().to_string();
        if s.is_empty() {
            return Err(DomainError::PasswordHashEmpty);
        }

        Ok(Self(s))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}
