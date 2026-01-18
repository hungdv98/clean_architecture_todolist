use crate::{DomainError, DomainResult};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Email(String);

impl Email {
    pub const MAX_LEN: usize = 254;

    pub fn new(raw: impl Into<String>) -> DomainResult<Self> {
        let s = raw.into().trim().to_lowercase();

        if s.is_empty() {
            return Err(DomainError::EmailEmpty);
        }

        if s.len() > Self::MAX_LEN {
            return Err(DomainError::EmailTooLong { max: Self::MAX_LEN });
        }

        let parts: Vec<&str> = s.split('@').collect();
        if parts.len() != 2 {
            return Err(DomainError::EmailInvalid);
        }

        let (local, domain) = (parts[0], parts[1]);
        if local.is_empty() || domain.is_empty() {
            return Err(DomainError::EmailInvalid);
        }
        if !domain.contains('.') {
            return Err(DomainError::EmailInvalid);
        }

        Ok(Self(s))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}
