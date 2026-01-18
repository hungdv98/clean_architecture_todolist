use crate::{AppError, AppResult, ports::TodoRepository};
use domain::{TodoId, UserId};

pub struct DeleteTodoInput {
    pub user_id: UserId,
    pub todo_id: TodoId,
}

pub struct DeleteTodoUsecase<TR>
where
    TR: TodoRepository,
{
    pub todos: TR,
}

impl<TR> DeleteTodoUsecase<TR>
where
    TR: TodoRepository,
{
    pub async fn execute(&self, input: DeleteTodoInput) -> AppResult<()> {
        let ok = self
            .todos
            .belongs_to_user(input.todo_id, input.user_id)
            .await?;
        if !ok {
            return Err(AppError::NotFound);
        }

        self.todos.delete(input.todo_id).await?;
        Ok(())
    }
}
