use time::Duration;

#[derive(Clone)]
pub struct Settings {
    pub bind_addr: String,
    pub database_url: String,

    pub jwt_secret: String,
    pub jwt_issuer: String,

    pub access_ttl_minutes: i64,
    pub refresh_ttl_days: i64,
}

impl Settings {
    pub fn from_env() -> Self {
        let bind_addr = std::env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8080".to_string());

        let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");

        let jwt_secret = std::env::var("JWT_SECRET").expect("JWT_SECRET must be set");

        let jwt_issuer = std::env::var("JWT_ISSUER").unwrap_or_else(|_| "todoapp".to_string());

        let access_ttl_minutes: i64 = std::env::var("ACCESS_TTL_MINUTES")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(15);

        let refresh_ttl_days: i64 = std::env::var("REFRESH_TTL_DAYS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(7);

        Self {
            bind_addr,
            database_url,
            jwt_secret,
            jwt_issuer,
            access_ttl_minutes,
            refresh_ttl_days,
        }
    }

    pub fn access_ttl(&self) -> Duration {
        Duration::minutes(self.access_ttl_minutes)
    }

    pub fn refresh_ttl(&self) -> Duration {
        Duration::days(self.refresh_ttl_days)
    }
}
