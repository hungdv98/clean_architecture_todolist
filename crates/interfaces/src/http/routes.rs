use actix_web::web;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use crate::http::handlers;
use crate::http::openapi::ApiDoc;

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(
        SwaggerUi::new("/swagger-ui/{_:.*}").url("/api-docs/openapi.json", ApiDoc::openapi()),
    )
    .service(
        web::scope("/v1")
            .service(
                web::scope("/auth")
                    .route("/register", web::post().to(handlers::auth::register))
                    .route("/login", web::post().to(handlers::auth::login))
                    .route("/logout", web::post().to(handlers::auth::logout))
                    .route("/refresh", web::post().to(handlers::auth::refresh))
                    .route("/me", web::get().to(handlers::auth::me)),
            )
            .service(
                web::scope("/todos")
                    .route("", web::post().to(handlers::todos::create))
                    .route("", web::get().to(handlers::todos::list))
                    .route("/{id}", web::patch().to(handlers::todos::update))
                    .route("/{id}/done", web::patch().to(handlers::todos::toggle_done))
                    .route("/{id}", web::delete().to(handlers::todos::delete)),
            ),
    );
}
