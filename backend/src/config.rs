/// 应用配置
#[derive(Debug, Clone)]
pub struct AppConfig {
    pub server_host: String,
    pub server_port: u16,
    pub database_url: String,
    pub jwt_secret: String,
    pub replay_store_path: String,
}

impl AppConfig {
    pub fn from_env() -> Self {
        AppConfig {
            server_host: std::env::var("HOST").unwrap_or_else(|_| "0.0.0.0".to_string()),
            server_port: std::env::var("PORT")
                .unwrap_or_else(|_| "3000".to_string())
                .parse()
                .unwrap_or(3000),
            database_url: std::env::var("DATABASE_URL")
                .unwrap_or_else(|_| "postgres://localhost/wuziqi".to_string()),
            jwt_secret: std::env::var("JWT_SECRET")
                .unwrap_or_else(|_| "wuziqi_dev_secret_2026".to_string()),
            replay_store_path: std::env::var("REPLAY_STORE_PATH")
                .unwrap_or_else(|_| "data/replays.json".to_string()),
        }
    }
}
