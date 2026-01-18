use actix_web::{HttpResponse, web};
use uuid::Uuid;

use crate::http::{
    dto::todos::{
        CreateTodoRequest, CreateTodoResponse, TodoResponse, ToggleDoneRequest, UpdateTodoRequest,
    },
    error::app_error_to_http,
    middleware::auth::AuthUser,
    state::AppState,
};

use domain::TodoId;

/// Create a new todo
#[utoipa::path(
    post,
    path = "/v1/todos",
    tag = "Todos",
    request_body = CreateTodoRequest,
    responses(
        (status = 200, description = "Todo created successfully", body = CreateTodoResponse),
        (status = 400, description = "Validation error"),
        (status = 401, description = "Not authenticated")
    ),
    security(
        ("bearer_auth" = [])
    )
)]
pub async fn create(
    state: web::Data<AppState>,
    auth: AuthUser,
    body: web::Json<CreateTodoRequest>,
) -> HttpResponse {
    let input = application::usecases::todos::CreateTodoInput {
        user_id: auth.user_id,
        title: body.title.clone(),
    };

    match state.todos.create.execute(input).await {
        Ok(out) => HttpResponse::Ok().json(CreateTodoResponse {
            todo_id: out.todo_id.as_uuid().to_string(),
        }),
        Err(e) => app_error_to_http(e),
    }
}

/// List all todos for the current user
#[utoipa::path(
    get,
    path = "/v1/todos",
    tag = "Todos",
    responses(
        (status = 200, description = "List of todos", body = Vec<TodoResponse>),
        (status = 401, description = "Not authenticated")
    ),
    security(
        ("bearer_auth" = [])
    )
)]
pub async fn list(state: web::Data<AppState>, auth: AuthUser) -> HttpResponse {
    match state.todos.list.execute(auth.user_id).await {
        Ok(items) => {
            let resp: Vec<TodoResponse> = items
                .into_iter()
                .map(|t| TodoResponse {
                    id: t.id.as_uuid().to_string(),
                    title: t.title.as_str().to_string(),
                    done: t.done,
                    created_at: t.created_at.to_string(),
                    updated_at: t.updated_at.to_string(),
                    completed_at: t.completed_at.map(|x| x.to_string()),
                })
                .collect();

            HttpResponse::Ok().json(resp)
        }
        Err(e) => app_error_to_http(e),
    }
}

/// Update a todo's title
#[utoipa::path(
    patch,
    path = "/v1/todos/{id}",
    tag = "Todos",
    params(
        ("id" = Uuid, Path, description = "Todo ID")
    ),
    request_body = UpdateTodoRequest,
    responses(
        (status = 200, description = "Todo updated successfully"),
        (status = 401, description = "Not authenticated"),
        (status = 404, description = "Todo not found")
    ),
    security(
        ("bearer_auth" = [])
    )
)]
pub async fn update(
    state: web::Data<AppState>,
    auth: AuthUser,
    path: web::Path<Uuid>,
    body: web::Json<UpdateTodoRequest>,
) -> HttpResponse {
    let todo_id = TodoId::from_uuid(*path);

    let input = application::usecases::todos::UpdateTodoInput {
        user_id: auth.user_id,
        todo_id,
        new_title: body.title.clone(),
    };

    match state.todos.update.execute(input).await {
        Ok(_) => HttpResponse::Ok().finish(),
        Err(e) => app_error_to_http(e),
    }
}

/// Toggle todo done status
#[utoipa::path(
    patch,
    path = "/v1/todos/{id}/done",
    tag = "Todos",
    params(
        ("id" = Uuid, Path, description = "Todo ID")
    ),
    request_body = ToggleDoneRequest,
    responses(
        (status = 200, description = "Todo status toggled successfully"),
        (status = 401, description = "Not authenticated"),
        (status = 404, description = "Todo not found")
    ),
    security(
        ("bearer_auth" = [])
    )
)]
pub async fn toggle_done(
    state: web::Data<AppState>,
    auth: AuthUser,
    path: web::Path<Uuid>,
    body: web::Json<ToggleDoneRequest>,
) -> HttpResponse {
    let todo_id = TodoId::from_uuid(*path);

    let input = application::usecases::todos::ToggleDoneInput {
        user_id: auth.user_id,
        todo_id,
        done: body.done,
    };

    match state.todos.toggle_done.execute(input).await {
        Ok(_) => HttpResponse::Ok().finish(),
        Err(e) => app_error_to_http(e),
    }
}

/// Delete a todo
#[utoipa::path(
    delete,
    path = "/v1/todos/{id}",
    tag = "Todos",
    params(
        ("id" = Uuid, Path, description = "Todo ID")
    ),
    responses(
        (status = 204, description = "Todo deleted successfully"),
        (status = 401, description = "Not authenticated"),
        (status = 404, description = "Todo not found")
    ),
    security(
        ("bearer_auth" = [])
    )
)]
pub async fn delete(
    state: web::Data<AppState>,
    auth: AuthUser,
    path: web::Path<Uuid>,
) -> HttpResponse {
    let todo_id = TodoId::from_uuid(*path);

    let input = application::usecases::todos::DeleteTodoInput {
        user_id: auth.user_id,
        todo_id,
    };

    match state.todos.delete.execute(input).await {
        Ok(_) => HttpResponse::NoContent().finish(),
        Err(e) => app_error_to_http(e),
    }
}
