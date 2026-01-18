use argon2::{Argon2, PasswordHash, PasswordHasher as _, PasswordVerifier as _};
use async_trait::async_trait;
use password_hash::{SaltString, rand_core::OsRng};

use application::ports::PasswordHasher;
use application::{AppError, AppResult};

#[derive(Clone)]
pub struct Argon2PasswordHasher {
    argon2: Argon2<'static>,
}

impl Argon2PasswordHasher {
    pub fn new() -> Self {
        Self {
            argon2: Argon2::default(),
        }
    }
}

#[async_trait]
impl PasswordHasher for Argon2PasswordHasher {
    async fn hash(&self, password: &str) -> AppResult<String> {
        let salt = SaltString::generate(&mut OsRng);

        let hash = self
            .argon2
            .hash_password(password.as_bytes(), &salt)
            .map_err(|e| AppError::Unexpected(e.to_string()))?
            .to_string();

        Ok(hash)
    }

    async fn verify(&self, password: &str, password_hash: &str) -> AppResult<bool> {
        let parsed =
            PasswordHash::new(password_hash).map_err(|e| AppError::Unexpected(e.to_string()))?;

        Ok(self
            .argon2
            .verify_password(password.as_bytes(), &parsed)
            .is_ok())
    }
}
