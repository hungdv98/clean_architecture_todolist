use crate::AppResult;
use async_trait::async_trait;
use domain::UserId;
use time::OffsetDateTime;

#[derive(Debug, Clone)]
pub struct TokenPair {
    pub access_token: String,
    pub refresh_token: String,
}

#[derive(Debug, Clone)]
pub struct AccessClaims {
    pub user_id: UserId,
    pub expires_at: OffsetDateTime,
}

#[derive(Debug, Clone)]
pub struct RefreshClaims {
    pub user_id: UserId,
    pub expires_at: OffsetDateTime,
}

#[async_trait]
pub trait TokenService: Send + Sync {
    async fn issue_tokens(&self, user_id: UserId) -> AppResult<TokenPair>;
    async fn verify_access_token(&self, token: &str) -> AppResult<AccessClaims>;
    async fn verify_refresh_token(&self, token: &str) -> AppResult<RefreshClaims>;
}
