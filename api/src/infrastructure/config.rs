use std::net::SocketAddr;

/// Configuration loaded once in the composition root. Fail fast on bad values.
#[derive(Debug, Clone)]
pub struct Config {
    pub bind_addr: SocketAddr,
    pub agent_api_key: String,
    pub database_url: Option<String>,
    pub database_max_connections: u32,
    pub jwt_secret: String,
    pub cors_origins: Vec<String>,
    pub max_body_bytes: usize,
    pub request_timeout_secs: u64,
    pub rate_limit_per_minute: u32,
    pub radius: RadiusConfig,
    /// Base URL of the Go edge agent. Unset leaves provisioning fail-closed.
    pub agent_base_url: Option<String>,
    pub agent_timeout_secs: u64,
}

impl Config {
    pub fn from_env() -> Result<Self, String> {
        let agent_api_key = required_secret("ROAMNET_AGENT_API_KEY")?;
        let jwt_secret = required_secret("ROAMNET_JWT_SECRET")?;
        if agent_api_key == jwt_secret {
            return Err("ROAMNET_AGENT_API_KEY and ROAMNET_JWT_SECRET must be distinct".into());
        }

        let bind_addr = env_value("ROAMNET_BIND_ADDR", "0.0.0.0:3000")
            .parse::<SocketAddr>()
            .map_err(|_| {
                "ROAMNET_BIND_ADDR must be a socket address such as 0.0.0.0:3000".to_string()
            })?;
        let database_url = std::env::var("ROAMNET_DATABASE_URL")
            .ok()
            .filter(|value| !value.trim().is_empty());
        let database_max_connections = env_value("ROAMNET_DATABASE_MAX_CONNECTIONS", "10")
            .parse::<u32>()
            .map_err(|_| "ROAMNET_DATABASE_MAX_CONNECTIONS must be an integer".to_string())?;
        if !(1..=100).contains(&database_max_connections) {
            return Err("ROAMNET_DATABASE_MAX_CONNECTIONS must be between 1 and 100".into());
        }
        let cors_origins = std::env::var("ROAMNET_CORS_ORIGINS")
            .unwrap_or_default()
            .split(',')
            .map(str::trim)
            .filter(|origin| !origin.is_empty())
            .map(ToOwned::to_owned)
            .collect::<Vec<_>>();
        for origin in &cors_origins {
            if origin == "*" || !valid_origin(origin) {
                return Err("ROAMNET_CORS_ORIGINS must contain exact HTTPS origins (or localhost during development), not paths or wildcards".into());
            }
        }

        let max_body_bytes = env_value("ROAMNET_MAX_BODY_BYTES", "65536")
            .parse::<usize>()
            .map_err(|_| "ROAMNET_MAX_BODY_BYTES must be an integer".to_string())?;
        if !(1024..=1_048_576).contains(&max_body_bytes) {
            return Err("ROAMNET_MAX_BODY_BYTES must be between 1024 and 1048576".into());
        }

        let request_timeout_secs = env_value("ROAMNET_REQUEST_TIMEOUT_SECS", "10")
            .parse::<u64>()
            .map_err(|_| "ROAMNET_REQUEST_TIMEOUT_SECS must be an integer".to_string())?;
        if !(1..=120).contains(&request_timeout_secs) {
            return Err("ROAMNET_REQUEST_TIMEOUT_SECS must be between 1 and 120".into());
        }

        let rate_limit_per_minute = env_value("ROAMNET_RATE_LIMIT_PER_MINUTE", "120")
            .parse::<u32>()
            .map_err(|_| "ROAMNET_RATE_LIMIT_PER_MINUTE must be an integer".to_string())?;
        if !(1..=100_000).contains(&rate_limit_per_minute) {
            return Err("ROAMNET_RATE_LIMIT_PER_MINUTE must be between 1 and 100000".into());
        }

        let radius = RadiusConfig::from_env()?;
        let agent_base_url = optional_http_base_url("ROAMNET_AGENT_BASE_URL")?;
        let agent_timeout_secs = env_value("ROAMNET_AGENT_TIMEOUT_SECS", "5")
            .parse::<u64>()
            .map_err(|_| "ROAMNET_AGENT_TIMEOUT_SECS must be an integer".to_string())?;
        if !(1..=60).contains(&agent_timeout_secs) {
            return Err("ROAMNET_AGENT_TIMEOUT_SECS must be between 1 and 60".into());
        }
        Ok(Self {
            bind_addr,
            agent_api_key,
            database_url,
            database_max_connections,
            jwt_secret,
            cors_origins,
            max_body_bytes,
            request_timeout_secs,
            rate_limit_per_minute,
            radius,
            agent_base_url,
            agent_timeout_secs,
        })
    }
}

fn optional_http_base_url(name: &str) -> Result<Option<String>, String> {
    let Some(value) = std::env::var(name).ok() else {
        return Ok(None);
    };
    let value = value.trim().trim_end_matches('/').to_string();
    if value.is_empty() {
        return Ok(None);
    }
    let valid = (value.starts_with("http://") || value.starts_with("https://"))
        && !value.chars().any(char::is_whitespace)
        && !value[value.find("://").unwrap_or(0) + 3..].is_empty();
    if !valid {
        return Err(format!("{name} must be an http or https base URL"));
    }
    Ok(Some(value))
}

/// FreeRADIUS accounting database and RADIUS Disconnect-Request configuration.
#[derive(Debug, Clone, Default)]
pub struct RadiusConfig {
    pub database_url: Option<String>,
    pub disconnect: Option<RadiusDisconnectConfig>,
}

#[derive(Debug, Clone)]
pub struct RadiusDisconnectConfig {
    /// Port at which each NAS receives Disconnect-Requests (RFC 5176, default 3799).
    pub port: u16,
    pub secret: String,
    pub timeout_ms: u64,
    pub max_attempts: u8,
    pub failure_threshold: u32,
    pub circuit_open_seconds: u64,
}

impl RadiusConfig {
    pub fn from_env() -> Result<Self, String> {
        let database_url = std::env::var("ROAMNET_RADIUS_DATABASE_URL")
            .ok()
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty());
        if let Some(url) = database_url.as_deref() {
            if !(url.starts_with("postgres://") || url.starts_with("postgresql://"))
                || url.chars().any(char::is_whitespace)
                || url.parse::<sqlx::postgres::PgConnectOptions>().is_err()
            {
                return Err(
                    "ROAMNET_RADIUS_DATABASE_URL must be a valid PostgreSQL connection URL".into(),
                );
            }
        }

        let secret = match std::env::var("ROAMNET_RADIUS_SECRET") {
            Ok(value) => Some(value),
            Err(_) => match std::env::var("ROAMNET_RADIUS_SECRET_FILE") {
                Ok(path) => Some(
                    std::fs::read_to_string(path)
                        .map_err(|_| {
                            "unable to read secret file configured by ROAMNET_RADIUS_SECRET_FILE"
                                .to_string()
                        })?
                        .trim_end_matches(['\r', '\n'])
                        .to_owned(),
                ),
                Err(_) => None,
            },
        };
        let disconnect = if let Some(secret) = secret {
            if secret.trim() != secret || secret.len() < 16 {
                return Err("ROAMNET_RADIUS_SECRET must be at least 16 characters with no surrounding whitespace".into());
            }
            let port = env_value("ROAMNET_RADIUS_PORT", "3799")
                .parse::<u16>()
                .map_err(|_| {
                    "ROAMNET_RADIUS_PORT must be an integer between 1 and 65535".to_string()
                })?;
            if port == 0 {
                return Err("ROAMNET_RADIUS_PORT must be between 1 and 65535".into());
            }
            let timeout_ms = env_value("ROAMNET_RADIUS_TIMEOUT_MS", "1500")
                .parse::<u64>()
                .map_err(|_| "ROAMNET_RADIUS_TIMEOUT_MS must be an integer".to_string())?;
            if !(100..=30_000).contains(&timeout_ms) {
                return Err("ROAMNET_RADIUS_TIMEOUT_MS must be between 100 and 30000".into());
            }
            let max_attempts = env_value("ROAMNET_RADIUS_MAX_ATTEMPTS", "3")
                .parse::<u8>()
                .map_err(|_| "ROAMNET_RADIUS_MAX_ATTEMPTS must be an integer".to_string())?;
            if !(1..=5).contains(&max_attempts) {
                return Err("ROAMNET_RADIUS_MAX_ATTEMPTS must be between 1 and 5".into());
            }
            let failure_threshold = env_value("ROAMNET_RADIUS_CIRCUIT_FAILURE_THRESHOLD", "5")
                .parse::<u32>()
                .map_err(|_| {
                    "ROAMNET_RADIUS_CIRCUIT_FAILURE_THRESHOLD must be an integer".to_string()
                })?;
            if !(1..=100).contains(&failure_threshold) {
                return Err(
                    "ROAMNET_RADIUS_CIRCUIT_FAILURE_THRESHOLD must be between 1 and 100".into(),
                );
            }
            let circuit_open_seconds = env_value("ROAMNET_RADIUS_CIRCUIT_OPEN_SECS", "30")
                .parse::<u64>()
                .map_err(|_| "ROAMNET_RADIUS_CIRCUIT_OPEN_SECS must be an integer".to_string())?;
            if !(1..=3600).contains(&circuit_open_seconds) {
                return Err("ROAMNET_RADIUS_CIRCUIT_OPEN_SECS must be between 1 and 3600".into());
            }
            Some(RadiusDisconnectConfig {
                port,
                secret,
                timeout_ms,
                max_attempts,
                failure_threshold,
                circuit_open_seconds,
            })
        } else {
            if std::env::var("ROAMNET_RADIUS_PORT").is_ok()
                || std::env::var("ROAMNET_RADIUS_TIMEOUT_MS").is_ok()
                || std::env::var("ROAMNET_RADIUS_MAX_ATTEMPTS").is_ok()
                || std::env::var("ROAMNET_RADIUS_CIRCUIT_FAILURE_THRESHOLD").is_ok()
                || std::env::var("ROAMNET_RADIUS_CIRCUIT_OPEN_SECS").is_ok()
            {
                return Err("ROAMNET_RADIUS_SECRET is required when RADIUS disconnect settings are configured".into());
            }
            None
        };
        Ok(Self {
            database_url,
            disconnect,
        })
    }
}

impl crate::infrastructure::adapters::wireguard::WireGuardConfig {
    /// `Ok(None)` disables WG provisioning; when enabled, all required values
    /// must be present. The storage key is a base64-encoded 32-byte AES key.
    pub fn from_env() -> Result<Option<Self>, String> {
        let interface = match std::env::var("ROAMNET_WG_INTERFACE") {
            Ok(value) if !value.trim().is_empty() => value.trim().to_owned(),
            _ => return Ok(None),
        };
        let required = |name: &str| -> Result<String, String> {
            std::env::var(name)
                .ok()
                .map(|value| value.trim().to_owned())
                .filter(|value| !value.is_empty())
                .ok_or_else(|| format!("{name} is required when ROAMNET_WG_INTERFACE is set"))
        };
        let server_public_key = required("ROAMNET_WG_SERVER_PUBLIC_KEY")?;
        let endpoint = required("ROAMNET_WG_ENDPOINT")?;
        let address_pool = required("ROAMNET_WG_ADDRESS_POOL")?
            .parse()
            .map_err(|error| format!("invalid ROAMNET_WG_ADDRESS_POOL: {error}"))?;
        let encoded_key = required("ROAMNET_WG_STORAGE_KEY")?;
        let storage_key: [u8; 32] =
            base64::Engine::decode(&base64::engine::general_purpose::STANDARD, encoded_key)
                .map_err(|error| format!("invalid ROAMNET_WG_STORAGE_KEY: {error}"))?
                .try_into()
                .map_err(|_| {
                    "ROAMNET_WG_STORAGE_KEY must decode to exactly 32 bytes".to_string()
                })?;
        let client_dns = std::env::var("ROAMNET_WG_CLIENT_DNS")
            .ok()
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty());
        let allowed_ips = std::env::var("ROAMNET_WG_CLIENT_ALLOWED_IPS")
            .unwrap_or_else(|_| "0.0.0.0/0, ::/0".into());
        let keepalive = std::env::var("ROAMNET_WG_PERSISTENT_KEEPALIVE")
            .ok()
            .map(|value| value.parse::<u16>())
            .transpose()
            .map_err(|error| format!("invalid ROAMNET_WG_PERSISTENT_KEEPALIVE: {error}"))?
            .unwrap_or(25);
        Self::new(
            interface,
            server_public_key,
            endpoint,
            address_pool,
            client_dns,
            allowed_ips,
            keepalive,
            storage_key,
        )
        .map(Some)
        .map_err(|error| error.to_string())
    }
}

fn required_secret(name: &str) -> Result<String, String> {
    let file_name = format!("{name}_FILE");
    let value = match std::env::var(&file_name) {
        Ok(path) => std::fs::read_to_string(path)
            .map_err(|_| format!("unable to read secret file configured by {file_name}"))?
            .trim_end_matches(['\r', '\n'])
            .to_string(),
        Err(_) => std::env::var(name).map_err(|_| format!("{name} is required"))?,
    };
    if value.trim().len() < 32 || value.trim() != value {
        return Err(format!(
            "{name} must be at least 32 characters and contain no surrounding whitespace"
        ));
    }
    Ok(value)
}

fn env_value(name: &str, fallback: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| fallback.to_string())
}

fn valid_origin(origin: &str) -> bool {
    let Some((scheme, host)) = origin.split_once("://") else {
        return false;
    };
    if host.is_empty()
        || host.contains('/')
        || host.contains('?')
        || host.contains('#')
        || host.contains('*')
        || host.contains('@')
        || host.chars().any(char::is_whitespace)
    {
        return false;
    }
    scheme == "https"
        || (scheme == "http"
            && ["localhost", "127.0.0.1"]
                .iter()
                .any(|local| host == *local || host.starts_with(&format!("{local}:"))))
}

#[cfg(test)]
mod tests {
    use super::valid_origin;

    #[test]
    fn cors_origins_are_exact_and_secure() {
        assert!(valid_origin("https://admin.example.com"));
        assert!(valid_origin("http://localhost:3000"));
        assert!(!valid_origin("https://example.com/path"));
        assert!(!valid_origin("http://example.com"));
        assert!(!valid_origin("*"));
        assert!(!valid_origin("https://*.example.com"));
        assert!(!valid_origin("http://localhost.evil"));
    }
}
