use crate::AppResult;
use async_trait::async_trait;

#[async_trait]
pub trait RefreshTokenHasher: Send + Sync {
    async fn hash(&self, refresh_token: &str) -> AppResult<String>;
}
