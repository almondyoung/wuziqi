/// 应用配置
#[derive(Debug, Clone)]
pub struct AppConfig {
    pub server_host: String,
    pub server_port: u16,
    pub database_url: String,
    pub jwt_secret: String,
    pub replay_store_path: String,
    pub replay_store_capacity: usize,
    pub allowed_origins: Vec<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("invalid PORT value `{value}`: {source}")]
    InvalidPort {
        value: String,
        source: std::num::ParseIntError,
    },
    #[error("invalid REPLAY_STORE_CAPACITY value `{value}`: {source}")]
    InvalidReplayStoreCapacity {
        value: String,
        source: std::num::ParseIntError,
    },
}

impl AppConfig {
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_lookup(|key| std::env::var(key).ok())
    }

    pub fn from_lookup(mut get: impl FnMut(&str) -> Option<String>) -> Result<Self, ConfigError> {
        let port = get("PORT").unwrap_or_else(|| "3000".to_string());
        let allowed_origins = get("ALLOWED_ORIGINS")
            .map(|value| parse_csv(&value))
            .filter(|values| !values.is_empty())
            .unwrap_or_else(|| vec!["*".to_string()]);
        let replay_store_capacity =
            get("REPLAY_STORE_CAPACITY").unwrap_or_else(|| "1000".to_string());

        Ok(AppConfig {
            server_host: get("HOST").unwrap_or_else(|| "0.0.0.0".to_string()),
            server_port: port.parse().map_err(|source| ConfigError::InvalidPort {
                value: port,
                source,
            })?,
            database_url: get("DATABASE_URL")
                .unwrap_or_else(|| "postgres://localhost/wuziqi".to_string()),
            jwt_secret: get("JWT_SECRET").unwrap_or_else(|| "wuziqi_dev_secret_2026".to_string()),
            replay_store_path: get("REPLAY_STORE_PATH")
                .unwrap_or_else(|| "data/replays.json".to_string()),
            replay_store_capacity: replay_store_capacity.parse().map_err(|source| {
                ConfigError::InvalidReplayStoreCapacity {
                    value: replay_store_capacity,
                    source,
                }
            })?,
            allowed_origins,
        })
    }
}

fn parse_csv(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(ToString::to_string)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_uses_defaults_for_missing_values() {
        let config = AppConfig::from_lookup(|_| None).unwrap();

        assert_eq!(config.server_host, "0.0.0.0");
        assert_eq!(config.server_port, 3000);
        assert_eq!(config.replay_store_path, "data/replays.json");
        assert_eq!(config.replay_store_capacity, 1000);
        assert_eq!(config.allowed_origins, vec!["*".to_string()]);
    }

    #[test]
    fn config_parses_allowed_origins_csv() {
        let config = AppConfig::from_lookup(|key| match key {
            "ALLOWED_ORIGINS" => {
                Some("https://game.example.com, http://localhost:3001".to_string())
            }
            _ => None,
        })
        .unwrap();

        assert_eq!(
            config.allowed_origins,
            vec![
                "https://game.example.com".to_string(),
                "http://localhost:3001".to_string()
            ]
        );
    }

    #[test]
    fn config_rejects_invalid_port() {
        let error = AppConfig::from_lookup(|key| match key {
            "PORT" => Some("not-a-port".to_string()),
            _ => None,
        })
        .unwrap_err();

        assert!(matches!(error, ConfigError::InvalidPort { .. }));
    }

    #[test]
    fn config_parses_replay_store_capacity() {
        let config = AppConfig::from_lookup(|key| match key {
            "REPLAY_STORE_CAPACITY" => Some("42".to_string()),
            _ => None,
        })
        .unwrap();

        assert_eq!(config.replay_store_capacity, 42);
    }

    #[test]
    fn config_rejects_invalid_replay_store_capacity() {
        let error = AppConfig::from_lookup(|key| match key {
            "REPLAY_STORE_CAPACITY" => Some("many".to_string()),
            _ => None,
        })
        .unwrap_err();

        assert!(matches!(
            error,
            ConfigError::InvalidReplayStoreCapacity { .. }
        ));
    }
}
