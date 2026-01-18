use async_trait::async_trait;
use sqlx::PgPool;
use time::OffsetDateTime;
use uuid::Uuid;

use application::ports::SessionRepository;
use application::{AppError, AppResult};
use domain::UserId;

pub struct SessionRepoSqlx {
    pool: PgPool,
}

impl SessionRepoSqlx {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl SessionRepository for SessionRepoSqlx {
    async fn store_refresh_token(
        &self,
        user_id: UserId,
        refresh_token_hash: String,
        expires_at: OffsetDateTime,
    ) -> AppResult<()> {
        let session_id = Uuid::new_v4();
        let now = OffsetDateTime::now_utc();

        sqlx::query!(
            r#"
            INSERT INTO sessions (id, user_id, refresh_token_hash, expires_at, revoked_at, created_at)
            VALUES ($1,$2,$3,$4,NULL,$5)
            "#,
            session_id,
            user_id.as_uuid(),
            refresh_token_hash,
            expires_at,
            now
        )
        .execute(&self.pool)
        .await
        .map_err(|e| AppError::Repo(e.to_string()))?;

        Ok(())
    }

    async fn revoke_refresh_token(&self, refresh_token_hash: String) -> AppResult<()> {
        let now = OffsetDateTime::now_utc();

        sqlx::query!(
            r#"
            UPDATE sessions
            SET revoked_at = $2
            WHERE refresh_token_hash = $1 AND revoked_at IS NULL
            "#,
            refresh_token_hash,
            now
        )
        .execute(&self.pool)
        .await
        .map_err(|e| AppError::Repo(e.to_string()))?;

        Ok(())
    }

    async fn find_active_user_by_refresh_hash(
        &self,
        refresh_token_hash: String,
        now: OffsetDateTime,
    ) -> AppResult<Option<UserId>> {
        let record = sqlx::query!(
            r#"
            SELECT user_id
            FROM sessions
            WHERE refresh_token_hash = $1
              AND revoked_at IS NULL
              AND expires_at > $2
            "#,
            refresh_token_hash,
            now
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::Repo(e.to_string()))?;

        Ok(record.map(|r| UserId::from_uuid(r.user_id)))
    }
}
