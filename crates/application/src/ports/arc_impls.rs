use std::sync::Arc;

use async_trait::async_trait;
use time::OffsetDateTime;

use super::{
    AccessClaims, Clock, PasswordHasher, RefreshClaims, RefreshTokenHasher, SessionRepository,
    TodoRepository, TokenPair, TokenService, UserRecord, UserRepository,
};
use crate::AppResult;

use domain::{Email, Todo, TodoId, User, UserId};

impl<T: Clock + ?Sized> Clock for Arc<T> {
    fn now(&self) -> OffsetDateTime {
        (**self).now()
    }
}

#[async_trait]
impl<T: UserRepository + ?Sized> UserRepository for Arc<T> {
    async fn find_by_email(&self, email: &Email) -> AppResult<Option<UserRecord>> {
        (**self).find_by_email(email).await
    }

    async fn find_by_id(&self, user_id: UserId) -> AppResult<Option<User>> {
        (**self).find_by_id(user_id).await
    }

    async fn insert_user(&self, user: &User) -> AppResult<()> {
        (**self).insert_user(user).await
    }

    async fn email_exists(&self, email: &Email) -> AppResult<bool> {
        (**self).email_exists(email).await
    }
}

#[async_trait]
impl<T: TodoRepository + ?Sized> TodoRepository for Arc<T> {
    async fn insert(&self, todo: &Todo) -> AppResult<()> {
        (**self).insert(todo).await
    }

    async fn find_by_id(&self, todo_id: TodoId) -> AppResult<Option<Todo>> {
        (**self).find_by_id(todo_id).await
    }

    async fn list_by_user(&self, user_id: UserId) -> AppResult<Vec<Todo>> {
        (**self).list_by_user(user_id).await
    }

    async fn update(&self, todo: &Todo) -> AppResult<()> {
        (**self).update(todo).await
    }

    async fn delete(&self, todo_id: TodoId) -> AppResult<()> {
        (**self).delete(todo_id).await
    }

    async fn belongs_to_user(&self, todo_id: TodoId, user_id: UserId) -> AppResult<bool> {
        (**self).belongs_to_user(todo_id, user_id).await
    }
}

#[async_trait]
impl<T: PasswordHasher + ?Sized> PasswordHasher for Arc<T> {
    async fn hash(&self, password: &str) -> AppResult<String> {
        (**self).hash(password).await
    }

    async fn verify(&self, password: &str, password_hash: &str) -> AppResult<bool> {
        (**self).verify(password, password_hash).await
    }
}

#[async_trait]
impl<T: TokenService + ?Sized> TokenService for Arc<T> {
    async fn issue_tokens(&self, user_id: UserId) -> AppResult<TokenPair> {
        (**self).issue_tokens(user_id).await
    }

    async fn verify_access_token(&self, token: &str) -> AppResult<AccessClaims> {
        (**self).verify_access_token(token).await
    }

    async fn verify_refresh_token(&self, token: &str) -> AppResult<RefreshClaims> {
        (**self).verify_refresh_token(token).await
    }
}

#[async_trait]
impl<T: SessionRepository + ?Sized> SessionRepository for Arc<T> {
    async fn store_refresh_token(
        &self,
        user_id: UserId,
        refresh_token_hash: String,
        expires_at: OffsetDateTime,
    ) -> AppResult<()> {
        (**self)
            .store_refresh_token(user_id, refresh_token_hash, expires_at)
            .await
    }

    async fn revoke_refresh_token(&self, refresh_token_hash: String) -> AppResult<()> {
        (**self).revoke_refresh_token(refresh_token_hash).await
    }

    async fn find_active_user_by_refresh_hash(
        &self,
        refresh_token_hash: String,
        now: OffsetDateTime,
    ) -> AppResult<Option<UserId>> {
        (**self)
            .find_active_user_by_refresh_hash(refresh_token_hash, now)
            .await
    }
}

#[async_trait]
impl<T: RefreshTokenHasher + ?Sized> RefreshTokenHasher for Arc<T> {
    async fn hash(&self, refresh_token: &str) -> AppResult<String> {
        (**self).hash(refresh_token).await
    }
}
