use crate::{AppError, AppResult, ports::UserRepository};
use domain::{User, UserId};

pub struct MeUsecase<UR>
where
    UR: UserRepository,
{
    pub users: UR,
}

impl<UR> MeUsecase<UR>
where
    UR: UserRepository,
{
    pub async fn execute(&self, user_id: UserId) -> AppResult<User> {
        self.users
            .find_by_id(user_id)
            .await?
            .ok_or(AppError::NotFound)
    }
}
