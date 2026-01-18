use crate::AppResult;
use async_trait::async_trait;
use domain::{Email, User, UserId};

#[derive(Debug, Clone)]
pub struct UserRecord {
    pub user: User,
    pub password_hash: String,
}

#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn find_by_email(&self, email: &Email) -> AppResult<Option<UserRecord>>;
    async fn find_by_id(&self, user_id: UserId) -> AppResult<Option<User>>;
    async fn insert_user(&self, user: &User) -> AppResult<()>;
    async fn email_exists(&self, email: &Email) -> AppResult<bool>;
}
