use std::fs;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AppConfig {
    pub device: DeviceConfig,
    #[serde(default)]
    pub collector: CollectorConfig,
    #[serde(default)]
    pub mqtt: MqttConfig,
    #[serde(default)]
    pub http: HttpConfig,
    #[serde(default)]
    pub plugins: Vec<PluginConfig>,
    #[serde(default = "default_config_version", skip_deserializing)]
    pub config_version: String,
}

impl AppConfig {
    pub fn load_from_path(path: &Path) -> Result<Self> {
        let contents = fs::read_to_string(path)
            .with_context(|| format!("failed to read config from {}", path.display()))?;
        let mut config: Self = toml::from_str(&contents)
            .with_context(|| format!("failed to parse config from {}", path.display()))?;
        config.config_version = compute_config_version(&contents);
        Ok(config)
    }
}

fn default_config_version() -> String {
    "static-v1".to_string()
}

fn compute_config_version(contents: &str) -> String {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    contents.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DeviceConfig {
    pub site: String,
    pub device_id: String,
    #[serde(default = "default_device_name")]
    pub name: String,
    #[serde(default)]
    pub tags: Vec<String>,
}

fn default_device_name() -> String {
    "luminitor-agent".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CollectorConfig {
    #[serde(default = "default_interval_secs")]
    pub interval_secs: u64,
    #[serde(default = "default_heartbeat_secs")]
    pub heartbeat_secs: u64,
    #[serde(default = "default_process_limit")]
    pub process_limit: usize,
}

impl Default for CollectorConfig {
    fn default() -> Self {
        Self {
            interval_secs: default_interval_secs(),
            heartbeat_secs: default_heartbeat_secs(),
            process_limit: default_process_limit(),
        }
    }
}

fn default_interval_secs() -> u64 {
    5
}

fn default_heartbeat_secs() -> u64 {
    30
}

fn default_process_limit() -> usize {
    10
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MqttConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default = "default_mqtt_host")]
    pub host: String,
    #[serde(default = "default_mqtt_port")]
    pub port: u16,
    #[serde(default = "default_mqtt_client_id")]
    pub client_id: String,
    #[serde(default = "default_qos")]
    pub qos: u8,
    #[serde(default = "default_true")]
    pub tls: bool,
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub password: Option<String>,
    #[serde(default = "default_buffer_limit")]
    pub buffer_limit: usize,
}

impl Default for MqttConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            host: default_mqtt_host(),
            port: default_mqtt_port(),
            client_id: default_mqtt_client_id(),
            qos: default_qos(),
            tls: default_true(),
            username: None,
            password: None,
            buffer_limit: default_buffer_limit(),
        }
    }
}

fn default_mqtt_host() -> String {
    "127.0.0.1".to_string()
}

fn default_mqtt_port() -> u16 {
    8883
}

fn default_mqtt_client_id() -> String {
    "luminitor-agent".to_string()
}

fn default_qos() -> u8 {
    1
}

fn default_true() -> bool {
    true
}

fn default_buffer_limit() -> usize {
    32 * 1024 * 1024
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HttpConfig {
    #[serde(default = "default_http_enabled")]
    pub enabled: bool,
    #[serde(default = "default_http_bind")]
    pub bind: String,
}

impl Default for HttpConfig {
    fn default() -> Self {
        Self {
            enabled: default_http_enabled(),
            bind: default_http_bind(),
        }
    }
}

fn default_http_enabled() -> bool {
    true
}

fn default_http_bind() -> String {
    "127.0.0.1:9466".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PluginConfig {
    pub name: String,
    pub command: PathBuf,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default = "default_interval_secs")]
    pub interval_secs: u64,
    #[serde(default = "default_plugin_timeout_millis")]
    pub timeout_millis: u64,
    #[serde(default = "default_plugin_restart_limit")]
    pub restart_limit: u32,
    #[serde(default = "default_plugin_restart_backoff_secs")]
    pub restart_backoff_secs: u64,
    #[serde(default = "default_plugin_cooldown_secs")]
    pub cooldown_secs: u64,
}

fn default_plugin_timeout_millis() -> u64 {
    3_000
}

fn default_plugin_restart_limit() -> u32 {
    5
}

fn default_plugin_restart_backoff_secs() -> u64 {
    5
}

fn default_plugin_cooldown_secs() -> u64 {
    60
}

#[cfg(test)]
mod tests {
    use super::AppConfig;

    #[test]
    fn load_config_computes_stable_config_version() {
        let raw = r#"
[device]
site = "factory-a"
device_id = "edge-1"

[collector]
interval_secs = 5
"#;
        let mut first: AppConfig = toml::from_str(raw).unwrap();
        let mut second: AppConfig = toml::from_str(raw).unwrap();
        first.config_version = super::compute_config_version(raw);
        second.config_version = super::compute_config_version(raw);
        assert_eq!(first.config_version, second.config_version);
        assert_ne!(first.config_version, "static-v1");
    }
}
