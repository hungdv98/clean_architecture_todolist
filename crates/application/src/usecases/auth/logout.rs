use crate::{
    AppResult,
    ports::{RefreshTokenHasher, SessionRepository, TokenService},
};

pub struct LogoutInput {
    pub refresh_token: String,
}

pub struct LogoutUsecase<TS, SR, RH>
where
    TS: TokenService,
    SR: SessionRepository,
    RH: RefreshTokenHasher,
{
    pub tokens: TS,
    pub sessions: SR,
    pub refresh_hasher: RH,
}

impl<TS, SR, RH> LogoutUsecase<TS, SR, RH>
where
    TS: TokenService,
    SR: SessionRepository,
    RH: RefreshTokenHasher,
{
    pub async fn execute(&self, input: LogoutInput) -> AppResult<()> {
        let _claims = self
            .tokens
            .verify_refresh_token(&input.refresh_token)
            .await?;

        let hash = self.refresh_hasher.hash(&input.refresh_token).await?;
        self.sessions.revoke_refresh_token(hash).await?;

        Ok(())
    }
}
