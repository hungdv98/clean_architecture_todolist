use crate::{
    AppError, AppResult,
    ports::{Clock, TodoRepository},
};
use domain::{TodoId, TodoTitle, UserId};

pub struct UpdateTodoInput {
    pub user_id: UserId,
    pub todo_id: TodoId,
    pub new_title: String,
}

pub struct UpdateTodoUsecase<TR, C>
where
    TR: TodoRepository,
    C: Clock,
{
    pub todos: TR,
    pub clock: C,
}

impl<TR, C> UpdateTodoUsecase<TR, C>
where
    TR: TodoRepository,
    C: Clock,
{
    pub async fn execute(&self, input: UpdateTodoInput) -> AppResult<()> {
        let ok = self
            .todos
            .belongs_to_user(input.todo_id, input.user_id)
            .await?;
        if !ok {
            return Err(AppError::NotFound);
        }

        let mut todo = self
            .todos
            .find_by_id(input.todo_id)
            .await?
            .ok_or(AppError::NotFound)?;

        let now = self.clock.now();
        let title = TodoTitle::new(input.new_title)?;
        todo.rename(title, now)?;

        self.todos.update(&todo).await?;
        Ok(())
    }
}
