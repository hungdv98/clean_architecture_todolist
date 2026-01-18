use async_trait::async_trait;
use sha2::{Digest, Sha256};

use application::AppResult;
use application::ports::RefreshTokenHasher;

#[derive(Clone)]
pub struct Sha256RefreshTokenHasher;

#[async_trait]
impl RefreshTokenHasher for Sha256RefreshTokenHasher {
    async fn hash(&self, refresh_token: &str) -> AppResult<String> {
        let mut h = Sha256::new();
        h.update(refresh_token.as_bytes());
        Ok(hex::encode(h.finalize()))
    }
}
