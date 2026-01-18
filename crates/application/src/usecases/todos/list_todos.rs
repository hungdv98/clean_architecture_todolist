use crate::{AppResult, ports::TodoRepository};
use domain::{Todo, UserId};

pub struct ListTodosUsecase<TR>
where
    TR: TodoRepository,
{
    pub todos: TR,
}

impl<TR> ListTodosUsecase<TR>
where
    TR: TodoRepository,
{
    pub async fn execute(&self, user_id: UserId) -> AppResult<Vec<Todo>> {
        self.todos.list_by_user(user_id).await
    }
}
