use actix_web::{HttpResponse, web};

use crate::http::{
    dto::auth::{
        LoginRequest, LoginResponse, LogoutRequest, MeResponse, RefreshRequest, RefreshResponse,
        RegisterRequest, RegisterResponse,
    },
    error::app_error_to_http,
    middleware::auth::AuthUser,
    state::AppState,
};

/// Register a new user
#[utoipa::path(
    post,
    path = "/v1/auth/register",
    tag = "Auth",
    request_body = RegisterRequest,
    responses(
        (status = 200, description = "User registered successfully", body = RegisterResponse),
        (status = 400, description = "Validation error"),
        (status = 409, description = "Email already exists")
    )
)]
pub async fn register(
    state: web::Data<AppState>,
    body: web::Json<RegisterRequest>,
) -> HttpResponse {
    let input = application::usecases::auth::RegisterInput {
        email: body.email.clone(),
        password: body.password.clone(),
    };

    match state.auth.register.execute(input).await {
        Ok(out) => HttpResponse::Ok().json(RegisterResponse {
            user_id: out.user_id.as_uuid().to_string(),
        }),
        Err(e) => app_error_to_http(e),
    }
}

/// Login with email and password
#[utoipa::path(
    post,
    path = "/v1/auth/login",
    tag = "Auth",
    request_body = LoginRequest,
    responses(
        (status = 200, description = "Login successful", body = LoginResponse),
        (status = 401, description = "Invalid credentials")
    )
)]
pub async fn login(state: web::Data<AppState>, body: web::Json<LoginRequest>) -> HttpResponse {
    let input = application::usecases::auth::LoginInput {
        email: body.email.clone(),
        password: body.password.clone(),
    };

    match state.auth.login.execute(input).await {
        Ok(out) => HttpResponse::Ok().json(LoginResponse {
            access_token: out.access_token,
            refresh_token: out.refresh_token,
        }),
        Err(e) => app_error_to_http(e),
    }
}

/// Refresh access token
#[utoipa::path(
    post,
    path = "/v1/auth/refresh",
    tag = "Auth",
    request_body = RefreshRequest,
    responses(
        (status = 200, description = "Tokens refreshed successfully", body = RefreshResponse),
        (status = 401, description = "Invalid refresh token")
    )
)]
pub async fn refresh(state: web::Data<AppState>, body: web::Json<RefreshRequest>) -> HttpResponse {
    let input = application::usecases::auth::RefreshInput {
        refresh_token: body.refresh_token.clone(),
    };

    match state.auth.refresh.execute(input).await {
        Ok(out) => HttpResponse::Ok().json(RefreshResponse {
            access_token: out.access_token,
            refresh_token: out.refresh_token,
        }),
        Err(e) => app_error_to_http(e),
    }
}

/// Logout and invalidate refresh token
#[utoipa::path(
    post,
    path = "/v1/auth/logout",
    tag = "Auth",
    request_body = LogoutRequest,
    responses(
        (status = 200, description = "Logged out successfully"),
        (status = 401, description = "Invalid refresh token")
    )
)]
pub async fn logout(state: web::Data<AppState>, body: web::Json<LogoutRequest>) -> HttpResponse {
    let input = application::usecases::auth::LogoutInput {
        refresh_token: body.refresh_token.clone(),
    };

    match state.auth.logout.execute(input).await {
        Ok(_) => HttpResponse::Ok().finish(),
        Err(e) => app_error_to_http(e),
    }
}

/// Get current user information
#[utoipa::path(
    get,
    path = "/v1/auth/me",
    tag = "Auth",
    responses(
        (status = 200, description = "User information", body = MeResponse),
        (status = 401, description = "Not authenticated")
    ),
    security(
        ("bearer_auth" = [])
    )
)]
pub async fn me(state: web::Data<AppState>, auth: AuthUser) -> HttpResponse {
    match state.auth.me.execute(auth.user_id).await {
        Ok(user) => HttpResponse::Ok().json(MeResponse {
            user_id: user.id.as_uuid().to_string(),
            email: user.email.as_str().to_string(),
            created_at: user.created_at.to_string(),
        }),
        Err(e) => app_error_to_http(e),
    }
}
