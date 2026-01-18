use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateTodoRequest {
    /// Todo title
    pub title: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct CreateTodoResponse {
    /// Newly created todo ID
    pub todo_id: String,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct TodoResponse {
    /// Todo ID
    pub id: String,
    /// Todo title
    pub title: String,
    /// Whether the todo is completed
    pub done: bool,
    /// Creation timestamp
    pub created_at: String,
    /// Last update timestamp
    pub updated_at: String,
    /// Completion timestamp (if completed)
    pub completed_at: Option<String>,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct UpdateTodoRequest {
    /// New todo title
    pub title: String,
}

#[derive(Debug, Deserialize, ToSchema)]
pub struct ToggleDoneRequest {
    /// New done status
    pub done: bool,
}
