//! Environment-driven configuration. Fails fast on missing variables, naming the
//! variable and never its value. Secrets redact themselves in `Debug`/`Display`.

use std::fmt;
use std::net::SocketAddr;
use std::str::FromStr;

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ConfigError {
    #[error("missing required environment variable: {0}")]
    Missing(&'static str),
    #[error("invalid value for environment variable: {0}")]
    Invalid(&'static str),
}

/// A string that must never reach logs, traces, errors or responses.
#[derive(Clone)]
pub struct Secret(String);

impl Secret {
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }
    pub fn expose(&self) -> &str {
        &self.0
    }
}
impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret(<redacted>)")
    }
}
impl fmt::Display for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("<redacted>")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppEnv {
    Development,
    Staging,
    Production,
}

impl AppEnv {
    pub fn is_production(self) -> bool {
        self == AppEnv::Production
    }
}

impl FromStr for AppEnv {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, ()> {
        match s {
            "development" | "dev" | "test" => Ok(Self::Development),
            "staging" => Ok(Self::Staging),
            "production" => Ok(Self::Production),
            _ => Err(()),
        }
    }
}

/// Loads `.env` (searching upward from the working directory). Absent file is fine.
pub fn load_dotenv() {
    let _ = dotenvy::dotenv();
}

pub type Lookup<'a> = &'a dyn Fn(&str) -> Option<String>;

pub fn process_env(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.trim().is_empty())
}

fn required(get: Lookup<'_>, name: &'static str) -> Result<String, ConfigError> {
    get(name)
        .filter(|v| !v.trim().is_empty())
        .ok_or(ConfigError::Missing(name))
}

fn required_secret(get: Lookup<'_>, name: &'static str) -> Result<Secret, ConfigError> {
    required(get, name).map(Secret::new)
}

/// Settings every service needs.
#[derive(Debug, Clone)]
pub struct CommonConfig {
    pub service: &'static str,
    pub app_env: AppEnv,
    pub bind: SocketAddr,
    pub database_url: Secret,
    pub redis_url: Secret,
    pub internal_service_secret: Secret,
}

impl CommonConfig {
    pub fn from_lookup(
        get: Lookup<'_>,
        service: &'static str,
        bind_var: &'static str,
        default_port: u16,
    ) -> Result<Self, ConfigError> {
        let app_env = required(get, "APP_ENV")?
            .parse()
            .map_err(|_| ConfigError::Invalid("APP_ENV"))?;
        let bind = match get(bind_var) {
            Some(v) => v.parse().map_err(|_| ConfigError::Invalid(bind_var))?,
            None => {
                let port = match get("PORT") {
                    Some(p) => p.parse().map_err(|_| ConfigError::Invalid("PORT"))?,
                    None => default_port,
                };
                SocketAddr::from(([0, 0, 0, 0], port))
            }
        };
        let internal_service_secret = required_secret(get, "INTERNAL_SERVICE_SECRET")?;
        if internal_service_secret.expose().len() < 32 {
            return Err(ConfigError::Invalid("INTERNAL_SERVICE_SECRET"));
        }
        Ok(Self {
            service,
            app_env,
            bind,
            database_url: required_secret(get, "DATABASE_URL")?,
            redis_url: required_secret(get, "REDIS_URL")?,
            internal_service_secret,
        })
    }
}

/// Control-plane settings: common + Clerk + encryption.
#[derive(Debug, Clone)]
pub struct ControlPlaneConfig {
    pub common: CommonConfig,
    pub clerk_issuer: String,
    pub clerk_jwks_url: String,
    pub encryption_key: Secret,
    pub encryption_key_version: u16,
    pub app_base_url: String,
    pub clerk_secret_key: Option<Secret>,
    pub allowed_origins: Vec<String>,
    /// AI insights are enabled only when NVIDIA_API_KEY is set. Absent means the endpoint reports it, never a stub.
    pub nvidia: Option<NvidiaSettings>,
    pub flagsmith_api_url: String,
    /// GitHub App credentials. Absent means the GitHub screens report which variables are missing.
    pub github: Option<GithubSettings>,
    /// Needed only by the local synthetic generator.
    pub telemetry_identity_salt: Option<Secret>,
}

#[derive(Debug, Clone)]
pub struct GithubSettings {
    pub app_id: String,
    pub private_key: Secret,
}

#[derive(Debug, Clone)]
pub struct NvidiaSettings {
    pub api_url: String,
    pub api_key: Secret,
    pub model: String,
}

impl ControlPlaneConfig {
    pub fn from_lookup(get: Lookup<'_>) -> Result<Self, ConfigError> {
        use base64::Engine;
        let common = CommonConfig::from_lookup(get, "control-plane", "CONTROL_PLANE_BIND", 8080)?;
        let encryption_key = required_secret(get, "ENCRYPTION_KEY")?;
        let decoded = base64::engine::general_purpose::STANDARD
            .decode(encryption_key.expose())
            .map_err(|_| ConfigError::Invalid("ENCRYPTION_KEY"))?;
        if decoded.len() != 32 {
            return Err(ConfigError::Invalid("ENCRYPTION_KEY"));
        }
        let app_base_url = required(get, "APP_BASE_URL")?;
        let encryption_key_version = match get("ENCRYPTION_KEY_VERSION") {
            Some(v) => v
                .parse()
                .map_err(|_| ConfigError::Invalid("ENCRYPTION_KEY_VERSION"))?,
            None => 1,
        };
        Ok(Self {
            common,
            clerk_issuer: required(get, "CLERK_ISSUER")?,
            clerk_jwks_url: required(get, "CLERK_JWKS_URL")?,
            encryption_key,
            encryption_key_version,
            app_base_url: app_base_url.clone(),
            clerk_secret_key: get("CLERK_SECRET_KEY")
                .filter(|v| !v.trim().is_empty())
                .map(Secret::new),
            allowed_origins: allowed_origins(get, &app_base_url),
            github: match (get("GITHUB_APP_ID"), get("GITHUB_PRIVATE_KEY")) {
                (Some(id), Some(key)) if !id.trim().is_empty() && !key.trim().is_empty() => {
                    Some(GithubSettings {
                        app_id: id,
                        private_key: Secret::new(key),
                    })
                }
                _ => None,
            },
            telemetry_identity_salt: get("TELEMETRY_IDENTITY_SALT")
                .filter(|v| v.len() >= 16)
                .map(Secret::new),
            flagsmith_api_url: get("FLAGSMITH_API_URL")
                .unwrap_or_else(|| "https://api.flagsmith.com".into()),
            nvidia: get("NVIDIA_API_KEY")
                .filter(|v| !v.trim().is_empty())
                .map(|k| NvidiaSettings {
                    api_url: get("NVIDIA_API_URL")
                        .unwrap_or_else(|| "https://integrate.api.nvidia.com/v1".into()),
                    api_key: Secret::new(k),
                    model: get("NVIDIA_MODEL")
                        .unwrap_or_else(|| "nvidia/nemotron-3.5-lightning-30b-a3b".into()),
                }),
        })
    }

    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_lookup(&process_env)
    }
}

/// Release-orchestrator settings: common + Flagsmith + heartbeat.
#[derive(Debug, Clone)]
pub struct OrchestratorConfig {
    pub common: CommonConfig,
    pub flagsmith_api_url: String,
    pub flagsmith_organization_token: Secret,
    pub heartbeat_url: Option<String>,
    /// Unseals per-project provider credentials. Must equal the control-plane's key.
    pub encryption_key: Secret,
    pub encryption_key_version: u16,
}

impl OrchestratorConfig {
    pub fn from_lookup(get: Lookup<'_>) -> Result<Self, ConfigError> {
        Ok(Self {
            common: CommonConfig::from_lookup(
                get,
                "release-orchestrator",
                "ORCHESTRATOR_BIND",
                8082,
            )?,
            flagsmith_api_url: get("FLAGSMITH_API_URL")
                .unwrap_or_else(|| "https://api.flagsmith.com".into()),
            flagsmith_organization_token: required_secret(get, "FLAGSMITH_ORGANIZATION_TOKEN")?,
            heartbeat_url: get("BETTERSTACK_HEARTBEAT_ORCHESTRATOR_URL")
                .filter(|v| !v.trim().is_empty()),
            encryption_key: required_secret(get, "ENCRYPTION_KEY")?,
            encryption_key_version: match get("ENCRYPTION_KEY_VERSION") {
                Some(v) => v
                    .parse()
                    .map_err(|_| ConfigError::Invalid("ENCRYPTION_KEY_VERSION"))?,
                None => 1,
            },
        })
    }

    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_lookup(&process_env)
    }
}
/// Telemetry-engine settings: common + identity hashing salt + limits.
#[derive(Debug, Clone)]
pub struct TelemetryConfig {
    pub common: CommonConfig,
    /// Organisation-independent pepper mixed into identity hashes. Never logged.
    pub identity_salt: Secret,
    pub ingest_rate_limit_per_min: u32,
    pub max_batch_events: usize,
    pub allowed_origins: Vec<String>,
}

impl TelemetryConfig {
    pub fn from_lookup(get: Lookup<'_>) -> Result<Self, ConfigError> {
        let num = |name: &'static str, default: u64| -> Result<u64, ConfigError> {
            match get(name) {
                Some(v) => v.parse().map_err(|_| ConfigError::Invalid(name)),
                None => Ok(default),
            }
        };
        let salt = required_secret(get, "TELEMETRY_IDENTITY_SALT")?;
        if salt.expose().len() < 16 {
            return Err(ConfigError::Invalid("TELEMETRY_IDENTITY_SALT"));
        }
        Ok(Self {
            common: CommonConfig::from_lookup(get, "telemetry-engine", "TELEMETRY_BIND", 8083)?,
            identity_salt: salt,
            ingest_rate_limit_per_min: num("TELEMETRY_INGEST_RATE_LIMIT", 600)? as u32,
            max_batch_events: num("TELEMETRY_MAX_BATCH_EVENTS", 500)? as usize,
            allowed_origins: Vec::new(),
        })
    }

    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_lookup(&process_env)
    }
}
/// Maintenance-worker settings: common + heartbeat.
#[derive(Debug, Clone)]
pub struct MaintenanceConfig {
    pub common: CommonConfig,
    pub heartbeat_url: Option<String>,
    /// Approval emails. Absent means approval notifications are recorded as ailed with mail.not_configured.
    pub email: Option<EmailSettings>,
    /// Base URL of the web app, used for links in emails.
    pub app_base_url: String,
}
#[derive(Debug, Clone)]
pub struct EmailSettings {
    pub resend_api_key: Secret,
    pub from: String,
}

impl MaintenanceConfig {
    pub fn from_lookup(get: Lookup<'_>) -> Result<Self, ConfigError> {
        Ok(Self {
            common: CommonConfig::from_lookup(get, "maintenance-worker", "MAINTENANCE_BIND", 8084)?,
            heartbeat_url: get("BETTERSTACK_HEARTBEAT_MAINTENANCE_URL")
                .filter(|v| !v.trim().is_empty()),
            email: match (get("RESEND_API_KEY"), get("EMAIL_FROM")) {
                (Some(k), Some(f)) if !k.trim().is_empty() && !f.trim().is_empty() => {
                    Some(EmailSettings {
                        resend_api_key: Secret::new(k),
                        from: f,
                    })
                }
                _ => None,
            },
            app_base_url: get("APP_BASE_URL").unwrap_or_else(|| "http://localhost:5173".into()),
        })
    }

    pub fn from_env() -> Result<Self, ConfigError> {
        Self::from_lookup(&process_env)
    }
}
/// Browser origins allowed by CORS and accepted as Clerk zp.
fn allowed_origins(get: Lookup<'_>, app_base_url: &str) -> Vec<String> {
    let mut v: Vec<String> = match get("CLERK_ALLOWED_ORIGINS") {
        Some(s) => s
            .split(',')
            .map(|x| x.trim().to_string())
            .filter(|x| !x.is_empty())
            .collect(),
        None => vec![
            "http://localhost:5173".into(),
            "http://127.0.0.1:5173".into(),
        ],
    };
    let base = app_base_url.trim_end_matches('/').to_string();
    if !v.contains(&base) {
        v.push(base);
    }
    v
}

macro_rules! simple_service {
    ($name:ident, $svc:literal, $var:literal, $port:literal) => {
        pub fn $name() -> Result<CommonConfig, ConfigError> {
            CommonConfig::from_lookup(&process_env, $svc, $var, $port)
        }
    };
}
simple_service!(
    integration_ingress_from_env,
    "integration-ingress",
    "INGRESS_BIND",
    8081
);
simple_service!(
    release_orchestrator_from_env,
    "release-orchestrator",
    "ORCHESTRATOR_BIND",
    8082
);
simple_service!(
    telemetry_engine_from_env,
    "telemetry-engine",
    "TELEMETRY_BIND",
    8083
);
simple_service!(
    maintenance_worker_from_env,
    "maintenance-worker",
    "MAINTENANCE_BIND",
    8084
);

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    const SECRET_DB: &str = "postgres://u:hunter2-password@h/db";

    fn env() -> HashMap<&'static str, String> {
        HashMap::from([
            ("APP_ENV", "development".into()),
            ("INTERNAL_SERVICE_SECRET", "x".repeat(40)),
            ("DATABASE_URL", SECRET_DB.into()),
            ("REDIS_URL", "redis://:topsecret@r:6379".into()),
            (
                "ENCRYPTION_KEY",
                "MDEyMzQ1Njc4OWFiY2RlZjAxMjM0NTY3ODlhYmNkZWY=".into(),
            ),
            ("CLERK_ISSUER", "https://example.clerk.accounts.dev".into()),
            (
                "CLERK_JWKS_URL",
                "https://example.clerk.accounts.dev/.well-known/jwks.json".into(),
            ),
            ("APP_BASE_URL", "http://localhost:5173".into()),
        ])
    }

    fn load(m: &HashMap<&'static str, String>) -> Result<ControlPlaneConfig, ConfigError> {
        ControlPlaneConfig::from_lookup(&|k| m.get(k).cloned())
    }

    #[test]
    fn loads_valid_config() {
        let cfg = load(&env()).unwrap();
        assert_eq!(cfg.common.bind.port(), 8080);
        assert_eq!(cfg.encryption_key_version, 1);
    }

    #[test]
    fn missing_variable_names_variable_only() {
        let mut m = env();
        m.remove("DATABASE_URL");
        let err = load(&m).unwrap_err();
        assert_eq!(err, ConfigError::Missing("DATABASE_URL"));
        assert!(!err.to_string().contains("hunter2"));
    }

    #[test]
    fn debug_redacts_every_secret() {
        let cfg = load(&env()).unwrap();
        let dbg = format!("{cfg:?} {cfg:#?}");
        for leaked in ["hunter2", "topsecret", "MDEyMzQ1Njc4", &"x".repeat(40)] {
            assert!(!dbg.contains(leaked), "leaked {leaked}");
        }
        assert!(dbg.contains("<redacted>"));
        assert_eq!(format!("{}", cfg.common.database_url), "<redacted>");
    }

    #[test]
    fn rejects_short_internal_secret_without_echoing_it() {
        let mut m = env();
        m.insert("INTERNAL_SERVICE_SECRET", "short".into());
        let err = load(&m).unwrap_err();
        assert_eq!(err, ConfigError::Invalid("INTERNAL_SERVICE_SECRET"));
        assert!(!err.to_string().contains("short"));
    }

    #[test]
    fn orchestrator_config_requires_flagsmith_token_and_redacts_it() {
        let mut m = env();
        m.insert(
            "FLAGSMITH_ORGANIZATION_TOKEN",
            "fs-secret-token-value".into(),
        );
        let cfg = OrchestratorConfig::from_lookup(&|k| m.get(k).cloned()).unwrap();
        assert!(!format!("{cfg:?}").contains("fs-secret-token-value"));
        m.remove("FLAGSMITH_ORGANIZATION_TOKEN");
        assert_eq!(
            OrchestratorConfig::from_lookup(&|k| m.get(k).cloned()).unwrap_err(),
            ConfigError::Missing("FLAGSMITH_ORGANIZATION_TOKEN")
        );
    }

    #[test]
    fn telemetry_config_defaults_and_redaction() {
        let mut m = env();
        m.insert(
            "TELEMETRY_IDENTITY_SALT",
            "super-secret-salt-0123456789".into(),
        );
        let cfg = TelemetryConfig::from_lookup(&|k| m.get(k).cloned()).unwrap();
        assert_eq!(
            (cfg.ingest_rate_limit_per_min, cfg.max_batch_events),
            (600, 500)
        );
        assert!(!format!("{cfg:?}").contains("super-secret-salt"));
        m.insert("TELEMETRY_IDENTITY_SALT", "short".into());
        assert_eq!(
            TelemetryConfig::from_lookup(&|k| m.get(k).cloned()).unwrap_err(),
            ConfigError::Invalid("TELEMETRY_IDENTITY_SALT")
        );
        m.remove("TELEMETRY_IDENTITY_SALT");
        assert_eq!(
            TelemetryConfig::from_lookup(&|k| m.get(k).cloned()).unwrap_err(),
            ConfigError::Missing("TELEMETRY_IDENTITY_SALT")
        );
    }

    #[test]
    fn rejects_encryption_key_not_32_bytes() {
        let mut m = env();
        m.insert("ENCRYPTION_KEY", "c2hvcnQ=".into());
        assert_eq!(
            load(&m).unwrap_err(),
            ConfigError::Invalid("ENCRYPTION_KEY")
        );
    }
}
