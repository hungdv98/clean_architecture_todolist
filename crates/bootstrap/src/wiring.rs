use std::sync::Arc;

use application::ports::{
    Clock, PasswordHasher, RefreshTokenHasher, SessionRepository, TodoRepository, TokenService,
    UserRepository,
};
use infrastructure::{
    Argon2PasswordHasher, JwtConfig, JwtTokenService, SessionRepoSqlx, Sha256RefreshTokenHasher,
    SystemClock, TodoRepoSqlx, UserRepoSqlx,
};
use interfaces::http::state::{AppState, AuthState, TodoState};

use crate::config::Settings;

pub struct Wired {
    pub state: AppState,
}

pub async fn wire(settings: &Settings) -> Wired {
    let pool = infrastructure::new_pg_pool(&settings.database_url)
        .await
        .expect("cannot connect database");

    let users_repo: Arc<dyn UserRepository> = Arc::new(UserRepoSqlx::new(pool.clone()));
    let todos_repo: Arc<dyn TodoRepository> = Arc::new(TodoRepoSqlx::new(pool.clone()));
    let sessions_repo: Arc<dyn SessionRepository> = Arc::new(SessionRepoSqlx::new(pool.clone()));

    let clock: Arc<dyn Clock> = Arc::new(SystemClock);
    let hasher: Arc<dyn PasswordHasher> = Arc::new(Argon2PasswordHasher::new());

    let refresh_hasher: Arc<dyn RefreshTokenHasher> = Arc::new(Sha256RefreshTokenHasher);

    let jwt_cfg = JwtConfig {
        issuer: settings.jwt_issuer.clone(),
        access_ttl: settings.access_ttl(),
        refresh_ttl: settings.refresh_ttl(),
        secret: settings.jwt_secret.clone(),
    };

    let tokens_svc: Arc<dyn TokenService> = Arc::new(JwtTokenService::new(jwt_cfg));

    let register = application::usecases::auth::RegisterUsecase {
        users: users_repo.clone(),
        hasher: hasher.clone(),
        clock: clock.clone(),
    };

    let login = application::usecases::auth::LoginUsecase {
        users: users_repo.clone(),
        hasher: hasher.clone(),
        tokens: tokens_svc.clone(),
        sessions: sessions_repo.clone(),
        refresh_hasher: refresh_hasher.clone(),
    };

    let logout = application::usecases::auth::LogoutUsecase {
        tokens: tokens_svc.clone(),
        sessions: sessions_repo.clone(),
        refresh_hasher: refresh_hasher.clone(),
    };

    let refresh = application::usecases::auth::RefreshUsecase {
        tokens: tokens_svc.clone(),
        sessions: sessions_repo.clone(),
        refresh_hasher: refresh_hasher.clone(),
    };

    let me = application::usecases::auth::MeUsecase {
        users: users_repo.clone(),
    };

    let create_todo = application::usecases::todos::CreateTodoUsecase {
        todos: todos_repo.clone(),
        clock: clock.clone(),
    };

    let list_todos = application::usecases::todos::ListTodosUsecase {
        todos: todos_repo.clone(),
    };

    let update_todo = application::usecases::todos::UpdateTodoUsecase {
        todos: todos_repo.clone(),
        clock: clock.clone(),
    };

    let toggle_done = application::usecases::todos::ToggleDoneUsecase {
        todos: todos_repo.clone(),
        clock: clock.clone(),
    };

    let delete_todo = application::usecases::todos::DeleteTodoUsecase {
        todos: todos_repo.clone(),
    };

    let auth_state = AuthState {
        register,
        login,
        logout,
        refresh,
        me,
        tokens: tokens_svc.clone(),
    };

    let todo_state = TodoState {
        create: create_todo,
        list: list_todos,
        update: update_todo,
        toggle_done,
        delete: delete_todo,
    };

    Wired {
        state: AppState {
            auth: auth_state,
            todos: todo_state,
        },
    }
}
