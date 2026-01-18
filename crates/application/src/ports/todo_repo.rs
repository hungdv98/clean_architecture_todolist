use crate::AppResult;
use async_trait::async_trait;
use domain::{Todo, TodoId, UserId};

#[async_trait]
pub trait TodoRepository: Send + Sync {
    async fn insert(&self, todo: &Todo) -> AppResult<()>;
    async fn find_by_id(&self, todo_id: TodoId) -> AppResult<Option<Todo>>;
    async fn list_by_user(&self, user_id: UserId) -> AppResult<Vec<Todo>>;
    async fn update(&self, todo: &Todo) -> AppResult<()>;
    async fn delete(&self, todo: TodoId) -> AppResult<()>;
    async fn belongs_to_user(&self, todo_id: TodoId, user_id: UserId) -> AppResult<bool>;
}
