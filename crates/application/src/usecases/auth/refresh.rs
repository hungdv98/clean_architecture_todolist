use crate::{
    AppError, AppResult,
    ports::{RefreshTokenHasher, SessionRepository, TokenService},
};
use time::OffsetDateTime;

pub struct RefreshInput {
    pub refresh_token: String,
}

pub struct RefreshOutput {
    pub access_token: String,
    pub refresh_token: String,
}

pub struct RefreshUsecase<TS, SR, RH>
where
    TS: TokenService,
    SR: SessionRepository,
    RH: RefreshTokenHasher,
{
    pub tokens: TS,
    pub sessions: SR,
    pub refresh_hasher: RH,
}

impl<TS, SR, RH> RefreshUsecase<TS, SR, RH>
where
    TS: TokenService,
    SR: SessionRepository,
    RH: RefreshTokenHasher,
{
    pub async fn execute(&self, input: RefreshInput) -> AppResult<RefreshOutput> {
        let now = OffsetDateTime::now_utc();

        let _refresh_claims = self
            .tokens
            .verify_refresh_token(&input.refresh_token)
            .await?;

        let old_hash = self.refresh_hasher.hash(&input.refresh_token).await?;

        let user_id = self
            .sessions
            .find_active_user_by_refresh_hash(old_hash.clone(), now)
            .await?
            .ok_or(AppError::Unauthorized)?;

        let pair = self.tokens.issue_tokens(user_id).await?;

        let new_refresh_claims = self
            .tokens
            .verify_refresh_token(&pair.refresh_token)
            .await?;
        let new_hash = self.refresh_hasher.hash(&pair.refresh_token).await?;

        self.sessions
            .store_refresh_token(user_id, new_hash, new_refresh_claims.expires_at)
            .await?;

        self.sessions.revoke_refresh_token(old_hash).await?;

        Ok(RefreshOutput {
            access_token: pair.access_token,
            refresh_token: pair.refresh_token,
        })
    }
}
