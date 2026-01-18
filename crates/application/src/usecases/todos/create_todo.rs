use crate::{
    AppResult,
    ports::{Clock, TodoRepository},
};
use domain::{Todo, TodoId, TodoTitle, UserId};

pub struct CreateTodoInput {
    pub user_id: UserId,
    pub title: String,
}

pub struct CreateTodoOutput {
    pub todo_id: TodoId,
}

pub struct CreateTodoUsecase<TR, C>
where
    TR: TodoRepository,
    C: Clock,
{
    pub todos: TR,
    pub clock: C,
}

impl<TR, C> CreateTodoUsecase<TR, C>
where
    TR: TodoRepository,
    C: Clock,
{
    pub async fn execute(&self, input: CreateTodoInput) -> AppResult<CreateTodoOutput> {
        let now = self.clock.now();
        let title = TodoTitle::new(input.title)?;

        let todo_id = TodoId::new();
        let todo = Todo::new(todo_id, input.user_id, title, now);

        self.todos.insert(&todo).await?;

        Ok(CreateTodoOutput { todo_id })
    }
}
