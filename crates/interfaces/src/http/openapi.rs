use utoipa::OpenApi;
use utoipa::openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme};

use crate::http::dto::auth::{
    LoginRequest, LoginResponse, LogoutRequest, MeResponse, RefreshRequest, RefreshResponse,
    RegisterRequest, RegisterResponse,
};
use crate::http::dto::todos::{
    CreateTodoRequest, CreateTodoResponse, TodoResponse, ToggleDoneRequest, UpdateTodoRequest,
};
use crate::http::handlers::{auth, todos};

#[derive(OpenApi)]
#[openapi(
    info(
        title = "Todo List API",
        description = "A clean architecture Todo List REST API",
        version = "1.0.0",
        contact(
            name = "API Support"
        ),
        license(
            name = "MIT"
        )
    ),
    tags(
        (name = "Auth", description = "Authentication endpoints"),
        (name = "Todos", description = "Todo management endpoints")
    ),
    paths(
        auth::register,
        auth::login,
        auth::refresh,
        auth::logout,
        auth::me,
        todos::create,
        todos::list,
        todos::update,
        todos::toggle_done,
        todos::delete,
    ),
    components(
        schemas(
            RegisterRequest,
            RegisterResponse,
            LoginRequest,
            LoginResponse,
            MeResponse,
            RefreshRequest,
            RefreshResponse,
            LogoutRequest,
            CreateTodoRequest,
            CreateTodoResponse,
            TodoResponse,
            UpdateTodoRequest,
            ToggleDoneRequest,
        )
    ),
    modifiers(&SecurityAddon)
)]
pub struct ApiDoc;

struct SecurityAddon;

impl utoipa::Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        if let Some(components) = openapi.components.as_mut() {
            components.add_security_scheme(
                "bearer_auth",
                SecurityScheme::Http(
                    HttpBuilder::new()
                        .scheme(HttpAuthScheme::Bearer)
                        .bearer_format("JWT")
                        .build(),
                ),
            );
        }
    }
}
