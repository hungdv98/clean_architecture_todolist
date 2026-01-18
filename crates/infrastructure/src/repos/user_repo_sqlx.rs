use async_trait::async_trait;
use sqlx::PgPool;

use application::ports::{UserRecord, UserRepository};
use application::{AppError, AppResult};
use domain::{Email, PasswordHash, User, UserId};

pub struct UserRepoSqlx {
    pool: PgPool,
}

impl UserRepoSqlx {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl UserRepository for UserRepoSqlx {
    async fn find_by_email(&self, email: &Email) -> AppResult<Option<UserRecord>> {
        let row = sqlx::query!(
            r#"
            SELECT id, email, password_hash, created_at
            FROM users
            WHERE email = $1
            "#,
            email.as_str()
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::Repo(e.to_string()))?;

        let Some(r) = row else {
            return Ok(None);
        };

        let user = User {
            id: UserId::from_uuid(r.id),
            email: Email::new(r.email).map_err(AppError::from)?,
            password_hash: PasswordHash::new(r.password_hash.clone()).map_err(AppError::from)?,
            created_at: r.created_at,
        };

        Ok(Some(UserRecord {
            user,
            password_hash: r.password_hash,
        }))
    }

    async fn find_by_id(&self, user_id: UserId) -> AppResult<Option<User>> {
        let row = sqlx::query!(
            r#"
            SELECT id, email, password_hash, created_at
            FROM users
            WHERE id = $1
            "#,
            user_id.as_uuid()
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::Repo(e.to_string()))?;

        let Some(r) = row else {
            return Ok(None);
        };

        Ok(Some(User {
            id: UserId::from_uuid(r.id),
            email: Email::new(r.email).map_err(AppError::from)?,
            password_hash: PasswordHash::new(r.password_hash).map_err(AppError::from)?,
            created_at: r.created_at,
        }))
    }

    async fn insert_user(&self, user: &User) -> AppResult<()> {
        let res = sqlx::query!(
            r#"
            INSERT INTO users (id, email, password_hash, created_at)
            VALUES ($1, $2, $3, $4)
            "#,
            user.id.as_uuid(),
            user.email.as_str(),
            user.password_hash.as_str(),
            user.created_at
        )
        .execute(&self.pool)
        .await;

        match res {
            Ok(_) => Ok(()),
            Err(e) => Err(AppError::Repo(e.to_string())),
        }
    }

    async fn email_exists(&self, email: &Email) -> AppResult<bool> {
        let row = sqlx::query!(
            r#"
            SELECT 1 as "one!"
            FROM users
            WHERE email = $1
            "#,
            email.as_str()
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::Repo(e.to_string()))?;

        Ok(row.is_some())
    }
}
