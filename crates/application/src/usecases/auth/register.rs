use crate::{
    AppError, AppResult,
    ports::{Clock, PasswordHasher, UserRepository},
};
use domain::{Email, PasswordHash, User, UserId};

pub struct RegisterInput {
    pub email: String,
    pub password: String,
}

pub struct RegisterOutput {
    pub user_id: UserId,
}

pub struct RegisterUsecase<UR, PH, C>
where
    UR: UserRepository,
    PH: PasswordHasher,
    C: Clock,
{
    pub users: UR,
    pub hasher: PH,
    pub clock: C,
}

impl<UR, PH, C> RegisterUsecase<UR, PH, C>
where
    UR: UserRepository,
    PH: PasswordHasher,
    C: Clock,
{
    pub async fn execute(&self, input: RegisterInput) -> AppResult<RegisterOutput> {
        let email = Email::new(input.email)?;
        let now = self.clock.now();

        if self.users.email_exists(&email).await? {
            return Err(AppError::Conflict("email already registered".into()));
        }

        let hashed = self.hasher.hash(&input.password).await?;
        let password_hash = PasswordHash::new(hashed)?;

        let user_id = UserId::new();
        let user = User::new(user_id, email, password_hash, now);

        self.users.insert_user(&user).await?;

        Ok(RegisterOutput { user_id })
    }
}
