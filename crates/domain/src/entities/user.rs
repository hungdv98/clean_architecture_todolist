use crate::{Email, PasswordHash, UserId};
use time::OffsetDateTime;

#[derive(Debug, Clone)]
pub struct User {
    pub id: UserId,
    pub email: Email,
    pub password_hash: PasswordHash,
    pub created_at: OffsetDateTime,
}

impl User {
    pub fn new(id: UserId, email: Email, password_hash: PasswordHash, now: OffsetDateTime) -> Self {
        Self {
            id,
            email,
            password_hash,
            created_at: now,
        }
    }
}
