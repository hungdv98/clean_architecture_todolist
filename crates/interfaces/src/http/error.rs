use actix_web::HttpResponse;

pub fn app_error_to_http(e: application::AppError) -> HttpResponse {
    use application::AppError::*;

    match e {
        NotFound => HttpResponse::NotFound().finish(),
        Unauthorized => HttpResponse::Unauthorized().finish(),
        Forbidden => HttpResponse::Forbidden().finish(),

        Validation(msg) => HttpResponse::BadRequest().json(serde_json::json!({
            "error": msg
        })),

        Conflict(msg) => HttpResponse::Conflict().json(serde_json::json!({
            "error": msg
        })),

        Repo(msg) | Unexpected(msg) => {
            HttpResponse::InternalServerError().json(serde_json::json!({
                "error": msg
            }))
        }
    }
}
