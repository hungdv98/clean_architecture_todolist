use crate::{
    AppError, AppResult,
    ports::{PasswordHasher, RefreshTokenHasher, SessionRepository, TokenService, UserRepository},
};
use domain::Email;

pub struct LoginInput {
    pub email: String,
    pub password: String,
}

pub struct LoginOutput {
    pub access_token: String,
    pub refresh_token: String,
}

pub struct LoginUsecase<UR, PH, TS, SR, RH>
where
    UR: UserRepository,
    PH: PasswordHasher,
    TS: TokenService,
    SR: SessionRepository,
    RH: RefreshTokenHasher,
{
    pub users: UR,
    pub hasher: PH,
    pub tokens: TS,

    pub sessions: SR,
    pub refresh_hasher: RH,
}

impl<UR, PH, TS, SR, RH> LoginUsecase<UR, PH, TS, SR, RH>
where
    UR: UserRepository,
    PH: PasswordHasher,
    TS: TokenService,
    SR: SessionRepository,
    RH: RefreshTokenHasher,
{
    pub async fn execute(&self, input: LoginInput) -> AppResult<LoginOutput> {
        let email = Email::new(input.email)?;

        let rec = self
            .users
            .find_by_email(&email)
            .await?
            .ok_or(AppError::Unauthorized)?;

        let ok = self
            .hasher
            .verify(&input.password, &rec.password_hash)
            .await?;

        if !ok {
            return Err(AppError::Unauthorized);
        }

        let pair = self.tokens.issue_tokens(rec.user.id).await?;

        let refresh_claims = self
            .tokens
            .verify_refresh_token(&pair.refresh_token)
            .await?;
        let refresh_hash = self.refresh_hasher.hash(&pair.refresh_token).await?;

        self.sessions
            .store_refresh_token(rec.user.id, refresh_hash, refresh_claims.expires_at)
            .await?;

        Ok(LoginOutput {
            access_token: pair.access_token,
            refresh_token: pair.refresh_token,
        })
    }
}
