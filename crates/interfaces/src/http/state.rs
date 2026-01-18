use std::sync::Arc;

use application::ports::{
    Clock, PasswordHasher, RefreshTokenHasher, SessionRepository, TodoRepository, TokenService,
    UserRepository,
};
use application::usecases::{
    auth::{LoginUsecase, LogoutUsecase, MeUsecase, RefreshUsecase, RegisterUsecase},
    todos::{
        CreateTodoUsecase, DeleteTodoUsecase, ListTodosUsecase, ToggleDoneUsecase,
        UpdateTodoUsecase,
    },
};

pub type Users = Arc<dyn UserRepository>;
pub type Todos = Arc<dyn TodoRepository>;
pub type Sessions = Arc<dyn SessionRepository>;
pub type Hasher = Arc<dyn PasswordHasher>;
pub type Tokens = Arc<dyn TokenService>;
pub type RefreshHasher = Arc<dyn RefreshTokenHasher>;
pub type AppClock = Arc<dyn Clock>;

pub struct AuthState {
    pub register: RegisterUsecase<Users, Hasher, AppClock>,
    pub login: LoginUsecase<Users, Hasher, Tokens, Sessions, RefreshHasher>,
    pub logout: LogoutUsecase<Tokens, Sessions, RefreshHasher>,
    pub refresh: RefreshUsecase<Tokens, Sessions, RefreshHasher>,
    pub me: MeUsecase<Users>,
    pub tokens: Tokens,
}

pub struct TodoState {
    pub create: CreateTodoUsecase<Todos, AppClock>,
    pub list: ListTodosUsecase<Todos>,
    pub update: UpdateTodoUsecase<Todos, AppClock>,
    pub toggle_done: ToggleDoneUsecase<Todos, AppClock>,
    pub delete: DeleteTodoUsecase<Todos>,
}

pub struct AppState {
    pub auth: AuthState,
    pub todos: TodoState,
}
