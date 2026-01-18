use crate::AppResult;
use async_trait::async_trait;
use domain::UserId;
use time::OffsetDateTime;

#[async_trait]
pub trait SessionRepository: Send + Sync {
    async fn store_refresh_token(
        &self,
        user_id: UserId,
        refresh_token_bash: String,
        expires_at: OffsetDateTime,
    ) -> AppResult<()>;

    async fn revoke_refresh_token(&self, refresh_token_bash: String) -> AppResult<()>;

    async fn find_active_user_by_refresh_hash(
        &self,
        refresh_token_hash: String,
        now: OffsetDateTime,
    ) -> AppResult<Option<UserId>>;
}
