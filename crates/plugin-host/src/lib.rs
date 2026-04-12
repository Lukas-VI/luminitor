use std::process::Stdio;
use std::time::{Duration, Instant};

use anyhow::{anyhow, Context, Result};
use luminitor_core::{
    unix_timestamp_secs, AppConfig, MetricRecord, PluginConfig, PluginManifestV1,
};
use luminitor_plugin_sdk::{HostToPlugin, PluginToHost};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, BufWriter};
use tokio::process::{Child, ChildStdin, ChildStdout, Command};
use tokio::time::timeout;
use tracing::{debug, warn};

pub struct PluginSupervisor {
    plugins: Vec<ManagedPlugin>,
}

struct ManagedPlugin {
    config: PluginConfig,
    runtime: Option<PluginRuntime>,
    failures: u32,
    next_attempt_at: Instant,
    cooldown_until: Option<Instant>,
}

struct PluginRuntime {
    child: Child,
    stdin: BufWriter<ChildStdin>,
    stdout: BufReader<ChildStdout>,
    manifest: PluginManifestV1,
}

impl PluginSupervisor {
    pub async fn from_config(app: &AppConfig) -> Self {
        let plugins = app
            .plugins
            .iter()
            .cloned()
            .map(ManagedPlugin::new)
            .collect();
        Self { plugins }
    }

    pub async fn collect_due(&mut self, app: &AppConfig, elapsed_secs: u64) -> Vec<MetricRecord> {
        let mut all_metrics = Vec::new();
        for plugin in &mut self.plugins {
            if !plugin.is_due(elapsed_secs) {
                continue;
            }
            if let Some(metrics) = plugin.collect(app).await {
                all_metrics.extend(metrics);
            }
        }
        all_metrics
    }

    pub async fn shutdown(&mut self) {
        for plugin in &mut self.plugins {
            plugin.shutdown().await;
        }
    }
}

impl ManagedPlugin {
    fn new(config: PluginConfig) -> Self {
        Self {
            config,
            runtime: None,
            failures: 0,
            next_attempt_at: Instant::now(),
            cooldown_until: None,
        }
    }

    fn is_due(&self, elapsed_secs: u64) -> bool {
        elapsed_secs % self.config.interval_secs.max(1) == 0
    }

    async fn collect(&mut self, app: &AppConfig) -> Option<Vec<MetricRecord>> {
        if !self.ready_for_attempt() {
            return None;
        }

        if self.runtime.is_none() {
            match PluginRuntime::start(self.config.clone()).await {
                Ok(runtime) => {
                    self.runtime = Some(runtime);
                    self.failures = 0;
                    self.cooldown_until = None;
                }
                Err(error) => {
                    self.register_failure("plugin start failed", &error.to_string());
                    return None;
                }
            }
        }

        let runtime = match self.runtime.as_mut() {
            Some(runtime) => runtime,
            None => return None,
        };

        match runtime.collect(app).await {
            Ok(metrics) => {
                self.failures = 0;
                self.next_attempt_at = Instant::now();
                Some(metrics)
            }
            Err(error) => {
                self.register_failure("plugin collect failed", &error.to_string());
                if let Some(runtime) = self.runtime.as_mut() {
                    let _ = runtime.shutdown().await;
                }
                self.runtime = None;
                None
            }
        }
    }

    fn ready_for_attempt(&mut self) -> bool {
        let now = Instant::now();
        if let Some(cooldown_until) = self.cooldown_until {
            if now < cooldown_until {
                return false;
            }
            self.cooldown_until = None;
            self.failures = 0;
        }
        now >= self.next_attempt_at
    }

    fn register_failure(&mut self, message: &str, error: &str) {
        self.failures = self.failures.saturating_add(1);
        let now = Instant::now();
        let mut backoff_secs = self
            .config
            .restart_backoff_secs
            .saturating_mul(self.failures.max(1) as u64);

        if backoff_secs == 0 {
            backoff_secs = 1;
        }

        if self.failures >= self.config.restart_limit.max(1) {
            let cooldown_until = now + Duration::from_secs(self.config.cooldown_secs.max(1));
            self.cooldown_until = Some(cooldown_until);
            self.next_attempt_at = cooldown_until;
            warn!(
                plugin = self.config.name.as_str(),
                failures = self.failures,
                cooldown_secs = self.config.cooldown_secs,
                error,
                "{message}; plugin entering cooldown"
            );
        } else {
            self.next_attempt_at = now + Duration::from_secs(backoff_secs);
            warn!(
                plugin = self.config.name.as_str(),
                failures = self.failures,
                retry_in_secs = backoff_secs,
                error,
                "{message}; plugin will retry"
            );
        }
    }

    async fn shutdown(&mut self) {
        if let Some(runtime) = self.runtime.as_mut() {
            let _ = runtime.shutdown().await;
        }
        self.runtime = None;
    }
}

impl PluginRuntime {
    async fn start(config: PluginConfig) -> Result<Self> {
        let mut child = Command::new(&config.command)
            .args(&config.args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .with_context(|| format!("failed to start plugin {}", config.name))?;

        let stdin = child.stdin.take().context("plugin stdin unavailable")?;
        let stdout = child.stdout.take().context("plugin stdout unavailable")?;
        let mut runtime = Self {
            child,
            stdin: BufWriter::new(stdin),
            stdout: BufReader::new(stdout),
            manifest: PluginManifestV1 {
                name: String::new(),
                version: String::new(),
                metrics: Vec::new(),
            },
        };
        runtime.manifest = runtime.read_manifest(&config).await?;
        debug!(plugin = runtime.manifest.name.as_str(), "plugin started");
        Ok(runtime)
    }

    async fn collect(&mut self, app: &AppConfig) -> Result<Vec<MetricRecord>> {
        let request = HostToPlugin::Collect {
            timestamp: unix_timestamp_secs(),
            device_id: app.device.device_id.clone(),
        };
        self.write_message(&request).await?;
        let message = self.read_message_with_timeout(app).await?;
        match message {
            PluginToHost::Metrics { metrics } => Ok(metrics),
            PluginToHost::Event { message } => Err(anyhow!(message)),
            PluginToHost::Manifest { .. } => Err(anyhow!("unexpected manifest from plugin")),
        }
    }

    async fn read_manifest(&mut self, config: &PluginConfig) -> Result<PluginManifestV1> {
        let message = timeout(
            Duration::from_millis(config.timeout_millis),
            self.read_message(),
        )
        .await
        .context("plugin manifest timed out")??;
        match message {
            PluginToHost::Manifest { manifest } => Ok(manifest),
            _ => Err(anyhow!("plugin {} did not provide manifest", config.name)),
        }
    }

    async fn read_message_with_timeout(&mut self, app: &AppConfig) -> Result<PluginToHost> {
        let timeout_millis = app
            .plugins
            .iter()
            .find(|plugin| plugin.name == self.manifest.name)
            .map(|plugin| plugin.timeout_millis)
            .unwrap_or(3_000);
        timeout(Duration::from_millis(timeout_millis), self.read_message())
            .await
            .context("plugin collect timed out")?
    }

    async fn write_message(&mut self, message: &HostToPlugin) -> Result<()> {
        let line = serde_json::to_string(message)?;
        self.stdin.write_all(line.as_bytes()).await?;
        self.stdin.write_all(b"\n").await?;
        self.stdin.flush().await?;
        Ok(())
    }

    async fn read_message(&mut self) -> Result<PluginToHost> {
        let mut line = String::new();
        let bytes = self.stdout.read_line(&mut line).await?;
        if bytes == 0 {
            return Err(anyhow!("plugin {} exited unexpectedly", self.manifest.name));
        }
        let message = serde_json::from_str::<PluginToHost>(line.trim())?;
        Ok(message)
    }

    async fn shutdown(&mut self) -> Result<()> {
        let _ = self.write_message(&HostToPlugin::Shutdown).await;
        let _ = self.child.kill().await;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::time::{Duration, Instant};

    use luminitor_core::PluginConfig;

    use super::ManagedPlugin;

    fn sample_plugin() -> ManagedPlugin {
        ManagedPlugin::new(PluginConfig {
            name: "demo".to_string(),
            command: PathBuf::from("demo.exe"),
            args: Vec::new(),
            interval_secs: 10,
            timeout_millis: 1000,
            restart_limit: 2,
            restart_backoff_secs: 5,
            cooldown_secs: 60,
        })
    }

    #[test]
    fn plugin_due_matches_interval() {
        let plugin = sample_plugin();
        assert!(!plugin.is_due(5));
        assert!(plugin.is_due(10));
        assert!(plugin.is_due(20));
    }

    #[test]
    fn plugin_failure_enters_cooldown_after_limit() {
        let mut plugin = sample_plugin();
        plugin.register_failure("failed", "boom");
        assert_eq!(plugin.failures, 1);
        assert!(plugin.next_attempt_at > Instant::now());
        assert!(plugin.cooldown_until.is_none());

        plugin.register_failure("failed", "boom");
        assert_eq!(plugin.failures, 2);
        assert!(plugin.cooldown_until.is_some());
        assert!(plugin.next_attempt_at > Instant::now() + Duration::from_secs(50));
    }

    #[test]
    fn cooldown_resets_failure_counter_after_expiry() {
        let mut plugin = sample_plugin();
        plugin.failures = 2;
        plugin.cooldown_until = Some(Instant::now() - Duration::from_secs(1));
        plugin.next_attempt_at = Instant::now() - Duration::from_secs(1);
        assert!(plugin.ready_for_attempt());
        assert_eq!(plugin.failures, 0);
        assert!(plugin.cooldown_until.is_none());
    }
}
