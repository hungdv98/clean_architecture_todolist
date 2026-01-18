use async_trait::async_trait;
use sqlx::PgPool;

use application::ports::TodoRepository;
use application::{AppError, AppResult};
use domain::{Todo, TodoId, TodoTitle, UserId};

pub struct TodoRepoSqlx {
    pool: PgPool,
}

impl TodoRepoSqlx {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl TodoRepository for TodoRepoSqlx {
    async fn insert(&self, todo: &Todo) -> AppResult<()> {
        sqlx::query!(
            r#"
            INSERT INTO todos (id, user_id, title, done, created_at, updated_at, completed_at)
            VALUES ($1,$2,$3,$4,$5,$6,$7)
            "#,
            todo.id.as_uuid(),
            todo.user_id.as_uuid(),
            todo.title.as_str(),
            todo.done,
            todo.created_at,
            todo.updated_at,
            todo.completed_at
        )
        .execute(&self.pool)
        .await
        .map_err(|e| AppError::Repo(e.to_string()))?;

        Ok(())
    }

    async fn find_by_id(&self, todo_id: TodoId) -> AppResult<Option<Todo>> {
        let row = sqlx::query!(
            r#"
            SELECT id, user_id, title, done, created_at, updated_at, completed_at
            FROM todos
            WHERE id = $1
            "#,
            todo_id.as_uuid()
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::Repo(e.to_string()))?;

        let Some(r) = row else {
            return Ok(None);
        };

        Ok(Some(Todo {
            id: TodoId::from_uuid(r.id),
            user_id: UserId::from_uuid(r.user_id),
            title: TodoTitle::new(r.title).map_err(AppError::from)?,
            done: r.done,
            created_at: r.created_at,
            updated_at: r.updated_at,
            completed_at: r.completed_at,
        }))
    }

    async fn list_by_user(&self, user_id: UserId) -> AppResult<Vec<Todo>> {
        let rows = sqlx::query!(
            r#"
            SELECT id, user_id, title, done, created_at, updated_at, completed_at
            FROM todos
            WHERE user_id = $1
            ORDER BY created_at DESC
            "#,
            user_id.as_uuid()
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|e| AppError::Repo(e.to_string()))?;

        let mut out = Vec::with_capacity(rows.len());
        for r in rows {
            out.push(Todo {
                id: TodoId::from_uuid(r.id),
                user_id: UserId::from_uuid(r.user_id),
                title: TodoTitle::new(r.title).map_err(AppError::from)?,
                done: r.done,
                created_at: r.created_at,
                updated_at: r.updated_at,
                completed_at: r.completed_at,
            });
        }
        Ok(out)
    }

    async fn update(&self, todo: &Todo) -> AppResult<()> {
        sqlx::query!(
            r#"
            UPDATE todos
            SET title = $2,
                done = $3,
                updated_at = $4,
                completed_at = $5
            WHERE id = $1
            "#,
            todo.id.as_uuid(),
            todo.title.as_str(),
            todo.done,
            todo.updated_at,
            todo.completed_at
        )
        .execute(&self.pool)
        .await
        .map_err(|e| AppError::Repo(e.to_string()))?;

        Ok(())
    }

    async fn delete(&self, todo_id: TodoId) -> AppResult<()> {
        sqlx::query!(
            r#"
            DELETE FROM todos
            WHERE id = $1
            "#,
            todo_id.as_uuid()
        )
        .execute(&self.pool)
        .await
        .map_err(|e| AppError::Repo(e.to_string()))?;

        Ok(())
    }

    async fn belongs_to_user(&self, todo_id: TodoId, user_id: UserId) -> AppResult<bool> {
        let row = sqlx::query!(
            r#"
            SELECT 1 as "one!"
            FROM todos
            WHERE id = $1 AND user_id = $2
            "#,
            todo_id.as_uuid(),
            user_id.as_uuid()
        )
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| AppError::Repo(e.to_string()))?;

        Ok(row.is_some())
    }
}
