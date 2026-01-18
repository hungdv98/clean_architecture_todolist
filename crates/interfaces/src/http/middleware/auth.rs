use actix_web::{Error, FromRequest, HttpRequest, dev::Payload, web};
use futures_util::future::LocalBoxFuture;

use crate::http::state::AppState;
use domain::UserId;

#[derive(Debug, Clone)]
pub struct AuthUser {
    pub user_id: UserId,
}

fn extract_bearer(req: &HttpRequest) -> Option<String> {
    let header = req.headers().get("Authorization")?.to_str().ok()?;
    let header = header.trim();

    if !header.starts_with("Bearer ") {
        return None;
    }

    Some(header.trim_start_matches("Bearer ").trim().to_string())
}

impl FromRequest for AuthUser {
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self, Error>>;

    fn from_request(req: &HttpRequest, _: &mut Payload) -> Self::Future {
        let state = req.app_data::<web::Data<AppState>>().cloned();
        let token = extract_bearer(req);

        Box::pin(async move {
            let state =
                state.ok_or_else(|| actix_web::error::ErrorInternalServerError("missing state"))?;

            let token =
                token.ok_or_else(|| actix_web::error::ErrorUnauthorized("missing bearer token"))?;

            let claims: application::ports::AccessClaims = state
                .auth
                .tokens
                .verify_access_token(&token)
                .await
                .map_err(|_| actix_web::error::ErrorUnauthorized("invalid token"))?;

            Ok(AuthUser {
                user_id: claims.user_id,
            })
        })
    }
}
