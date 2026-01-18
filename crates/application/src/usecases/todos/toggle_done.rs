use crate::{
    AppError, AppResult,
    ports::{Clock, TodoRepository},
};
use domain::{TodoId, UserId};

pub struct ToggleDoneInput {
    pub user_id: UserId,
    pub todo_id: TodoId,
    pub done: bool,
}

pub struct ToggleDoneUsecase<TR, C>
where
    TR: TodoRepository,
    C: Clock,
{
    pub todos: TR,
    pub clock: C,
}

impl<TR, C> ToggleDoneUsecase<TR, C>
where
    TR: TodoRepository,
    C: Clock,
{
    pub async fn execute(&self, input: ToggleDoneInput) -> AppResult<()> {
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

        if input.done {
            todo.mark_done(now)?;
        } else {
            todo.mark_undone(now)?;
        }

        self.todos.update(&todo).await?;
        Ok(())
    }
}
