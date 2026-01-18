use async_trait::async_trait;
use jsonwebtoken::{DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use time::{Duration, OffsetDateTime};
use uuid::Uuid;

use application::ports::{AccessClaims, RefreshClaims, TokenPair, TokenService};
use application::{AppError, AppResult};
use domain::UserId;

#[derive(Clone)]
pub struct JwtConfig {
    pub issuer: String,
    pub access_ttl: Duration,
    pub refresh_ttl: Duration,
    pub secret: String,
}

#[derive(Clone)]
pub struct JwtTokenService {
    enc: EncodingKey,
    dec: DecodingKey,
    cfg: JwtConfig,
}

impl JwtTokenService {
    pub fn new(cfg: JwtConfig) -> Self {
        let enc = EncodingKey::from_secret(cfg.secret.as_bytes());
        let dec = DecodingKey::from_secret(cfg.secret.as_bytes());
        Self { enc, dec, cfg }
    }
}

#[derive(Debug, Serialize, Deserialize)]
struct Claims {
    iss: String,
    sub: String,
    exp: i64,
    iat: i64,
    jti: String,
    typ: String,
}

fn to_unix(t: OffsetDateTime) -> i64 {
    t.unix_timestamp()
}

fn from_unix(ts: i64) -> AppResult<OffsetDateTime> {
    OffsetDateTime::from_unix_timestamp(ts).map_err(|_| AppError::Unauthorized)
}

fn parse_user_id(sub: &str) -> AppResult<UserId> {
    let uuid = Uuid::parse_str(sub).map_err(|_| AppError::Unauthorized)?;
    Ok(UserId::from_uuid(uuid))
}

#[async_trait]
impl TokenService for JwtTokenService {
    async fn issue_tokens(&self, user_id: UserId) -> AppResult<TokenPair> {
        let now = OffsetDateTime::now_utc();

        let access_exp = now + self.cfg.access_ttl;
        let refresh_exp = now + self.cfg.refresh_ttl;

        let access_claims = Claims {
            iss: self.cfg.issuer.clone(),
            sub: user_id.as_uuid().to_string(),
            iat: to_unix(now),
            exp: to_unix(access_exp),
            jti: Uuid::new_v4().to_string(),
            typ: "access".into(),
        };

        let refresh_claims = Claims {
            iss: self.cfg.issuer.clone(),
            sub: user_id.as_uuid().to_string(),
            iat: to_unix(now),
            exp: to_unix(refresh_exp),
            jti: Uuid::new_v4().to_string(),
            typ: "refresh".into(),
        };

        let access_token = jsonwebtoken::encode(&Header::default(), &access_claims, &self.enc)
            .map_err(|e| AppError::Unexpected(e.to_string()))?;

        let refresh_token = jsonwebtoken::encode(&Header::default(), &refresh_claims, &self.enc)
            .map_err(|e| AppError::Unexpected(e.to_string()))?;

        Ok(TokenPair {
            access_token,
            refresh_token,
        })
    }

    async fn verify_access_token(&self, token: &str) -> AppResult<AccessClaims> {
        let mut validation = Validation::default();
        validation.set_issuer(&[self.cfg.issuer.clone()]);

        let data = jsonwebtoken::decode::<Claims>(token, &self.dec, &validation)
            .map_err(|_| AppError::Unauthorized)?;

        if data.claims.typ != "access" {
            return Err(AppError::Unauthorized);
        }

        let user_id = parse_user_id(&data.claims.sub)?;
        let expires_at = from_unix(data.claims.exp)?;

        Ok(AccessClaims {
            user_id,
            expires_at,
        })
    }

    async fn verify_refresh_token(&self, token: &str) -> AppResult<RefreshClaims> {
        let mut validation = Validation::default();
        validation.set_issuer(&[self.cfg.issuer.clone()]);

        let data = jsonwebtoken::decode::<Claims>(token, &self.dec, &validation)
            .map_err(|_| AppError::Unauthorized)?;

        if data.claims.typ != "refresh" {
            return Err(AppError::Unauthorized);
        }

        let user_id = parse_user_id(&data.claims.sub)?;
        let expires_at = from_unix(data.claims.exp)?;

        Ok(RefreshClaims {
            user_id,
            expires_at,
        })
    }
}
