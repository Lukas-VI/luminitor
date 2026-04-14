use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{anyhow, Result};
use clap::Parser;
use luminitor_collectors_platform::{platform_metrics, service_hint};
use luminitor_collectors_system::SystemCollector;
use luminitor_core::{AppConfig, SnapshotV1};
use luminitor_transport_httpws::{spawn as spawn_http, HttpServerHandle};
use tokio::sync::{mpsc, RwLock};
use tracing::{error, info, warn};
use tracing_subscriber::EnvFilter;

#[cfg(not(feature = "plugins"))]
use luminitor_core::MetricRecord;
#[cfg(feature = "mqtt")]
use luminitor_core::{unix_timestamp_secs, AgentStatus};
#[cfg(feature = "plugins")]
use luminitor_plugin_host::PluginSupervisor as ActivePluginSupervisor;
#[cfg(feature = "mqtt")]
use luminitor_transport_mqtt::{spawn as spawn_mqtt_impl, MqttHandle as ActiveMqttHandle};

#[cfg(not(feature = "plugins"))]
struct ActivePluginSupervisor;

#[cfg(not(feature = "plugins"))]
impl ActivePluginSupervisor {
    async fn from_config(_: &AppConfig) -> Self {
        Self
    }

    async fn collect_due(&mut self, _: &AppConfig, _: u64) -> Vec<MetricRecord> {
        Vec::new()
    }

    async fn shutdown(&mut self) {}
}

#[cfg(feature = "mqtt")]
type OptionalMqttHandle = Option<ActiveMqttHandle>;
#[cfg(not(feature = "mqtt"))]
type OptionalMqttHandle = Option<()>;

#[cfg(feature = "mqtt")]
async fn spawn_mqtt(config: AppConfig) -> Result<OptionalMqttHandle> {
    spawn_mqtt_impl(config).await
}

#[cfg(not(feature = "mqtt"))]
async fn spawn_mqtt(_: AppConfig) -> Result<OptionalMqttHandle> {
    Ok(None)
}

#[derive(Debug, Parser)]
#[command(
    author,
    version,
    about = "Lightweight edge-first system monitoring agent"
)]
struct Cli {
    #[arg(short, long, default_value = "luminitor.toml")]
    config: PathBuf,
}

struct RuntimeServices {
    http: Option<HttpServerHandle>,
    mqtt: OptionalMqttHandle,
    plugins: ActivePluginSupervisor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ReloadPlan {
    restart_http: bool,
    restart_mqtt: bool,
    restart_plugins: bool,
    restart_collector_schedule: bool,
    restart_heartbeat_schedule: bool,
}

impl ReloadPlan {
    fn between(current: &AppConfig, next: &AppConfig) -> Self {
        Self {
            restart_http: current.http != next.http,
            restart_mqtt: cfg!(feature = "mqtt")
                && (current.mqtt != next.mqtt
                    || current.device.site != next.device.site
                    || current.device.device_id != next.device.device_id
                    || current.config_version != next.config_version),
            restart_plugins: cfg!(feature = "plugins") && current.plugins != next.plugins,
            restart_collector_schedule: current.collector.interval_secs
                != next.collector.interval_secs,
            restart_heartbeat_schedule: current.collector.heartbeat_secs
                != next.collector.heartbeat_secs,
        }
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    init_tracing();
    let cli = Cli::parse();
    let initial_config = AppConfig::load_from_path(&cli.config)?;
    info!(service_hint = service_hint(), "starting luminitor agent");

    let config = Arc::new(RwLock::new(initial_config.clone()));
    let latest_snapshot = Arc::new(RwLock::new(None::<SnapshotV1>));
    let (reload_tx, mut reload_rx) = mpsc::channel(8);

    let mut services = RuntimeServices::start(
        initial_config.clone(),
        config.clone(),
        latest_snapshot.clone(),
        reload_tx.clone(),
    )
    .await?;

    let mut collector = SystemCollector::new();
    let mut interval = tokio::time::interval(Duration::from_secs(
        initial_config.collector.interval_secs.max(1),
    ));
    let mut heartbeat = tokio::time::interval(Duration::from_secs(
        initial_config.collector.heartbeat_secs.max(5),
    ));
    let mut elapsed_secs: u64 = 0;

    loop {
        tokio::select! {
            _ = interval.tick() => {
                let cfg = config.read().await.clone();
                elapsed_secs = elapsed_secs.saturating_add(cfg.collector.interval_secs.max(1));

                match collector.collect(&cfg) {
                    Ok(mut snapshot) => {
                        snapshot.agent_version = env!("CARGO_PKG_VERSION").to_string();
                        snapshot.config_version = cfg.config_version.clone();
                        snapshot.metrics.extend(platform_metrics());
                        snapshot
                            .metrics
                            .extend(services.plugins.collect_due(&cfg, elapsed_secs).await);

                        *latest_snapshot.write().await = Some(snapshot.clone());
                        if let Some(http) = &services.http {
                            let _ = http.snapshots.send(snapshot.clone());
                        }
                        #[cfg(feature = "mqtt")]
                        if let Some(mqtt) = &services.mqtt {
                            let publisher = mqtt.publisher();
                            for batch in snapshot.collector_batches() {
                                publisher.publish_batch(batch).await;
                            }
                        }
                    }
                    Err(error) => error!(?error, "system collection failed"),
                }
            }
            _ = heartbeat.tick() => {
                #[cfg(feature = "mqtt")]
                if let Some(mqtt) = &services.mqtt {
                    let cfg = config.read().await.clone();
                    mqtt.publisher().publish_status(AgentStatus {
                        timestamp: unix_timestamp_secs(),
                        device_id: cfg.device.device_id,
                        state: "online".to_string(),
                        agent_version: env!("CARGO_PKG_VERSION").to_string(),
                        config_version: cfg.config_version,
                    }).await;
                }
            }
            Some(_) = reload_rx.recv() => {
                match AppConfig::load_from_path(&cli.config) {
                    Ok(new_config) => {
                        let current = config.read().await.clone();
                        let plan = ReloadPlan::between(&current, &new_config);
                        match services
                            .reload(
                                plan,
                                new_config.clone(),
                                config.clone(),
                                latest_snapshot.clone(),
                                reload_tx.clone(),
                            )
                            .await
                        {
                            Ok(()) => {
                                *config.write().await = new_config.clone();
                                if plan.restart_collector_schedule {
                                    interval = tokio::time::interval(Duration::from_secs(
                                        new_config.collector.interval_secs.max(1),
                                    ));
                                }
                                if plan.restart_heartbeat_schedule {
                                    heartbeat = tokio::time::interval(Duration::from_secs(
                                        new_config.collector.heartbeat_secs.max(5),
                                    ));
                                }
                                info!(?plan, "configuration reloaded");
                            }
                            Err(error) => warn!(?error, "configuration reload failed"),
                        }
                    }
                    Err(error) => warn!(?error, "configuration reload failed"),
                }
            }
            _ = tokio::signal::ctrl_c() => {
                info!("received shutdown signal");
                break;
            }
        }
    }

    services.shutdown().await;
    Ok(())
}

impl RuntimeServices {
    async fn start(
        config_value: AppConfig,
        config: Arc<RwLock<AppConfig>>,
        latest_snapshot: Arc<RwLock<Option<SnapshotV1>>>,
        reload_tx: mpsc::Sender<()>,
    ) -> Result<Self> {
        Ok(Self {
            http: spawn_http(
                config_value.http.clone(),
                config,
                latest_snapshot,
                reload_tx,
            )
            .await?,
            mqtt: spawn_mqtt(config_value.clone()).await?,
            plugins: ActivePluginSupervisor::from_config(&config_value).await,
        })
    }

    async fn reload(
        &mut self,
        plan: ReloadPlan,
        next: AppConfig,
        config: Arc<RwLock<AppConfig>>,
        latest_snapshot: Arc<RwLock<Option<SnapshotV1>>>,
        reload_tx: mpsc::Sender<()>,
    ) -> Result<()> {
        let mut next_http = None;
        let mut next_mqtt = None;
        let mut next_plugins = None;

        if plan.restart_http {
            next_http = spawn_http(
                next.http.clone(),
                config.clone(),
                latest_snapshot,
                reload_tx.clone(),
            )
            .await?;
        }

        if plan.restart_mqtt {
            next_mqtt = spawn_mqtt(next.clone()).await?;
        }

        if plan.restart_plugins {
            next_plugins = Some(ActivePluginSupervisor::from_config(&next).await);
        }

        if plan.restart_http {
            if let Some(handle) = self.http.take() {
                handle.shutdown().await;
            }
            self.http = next_http;
        }

        if plan.restart_mqtt {
            #[cfg(feature = "mqtt")]
            if let Some(handle) = self.mqtt.take() {
                handle.shutdown().await;
            }
            self.mqtt = next_mqtt;
        }

        if plan.restart_plugins {
            self.plugins.shutdown().await;
            self.plugins = next_plugins.ok_or_else(|| {
                anyhow!("plugin supervisor missing during reload despite restart plan")
            })?;
        }

        Ok(())
    }

    async fn shutdown(&mut self) {
        self.plugins.shutdown().await;
        if let Some(handle) = self.http.take() {
            handle.shutdown().await;
        }
        #[cfg(feature = "mqtt")]
        if let Some(handle) = self.mqtt.take() {
            handle.shutdown().await;
        }
    }
}

fn init_tracing() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .compact()
        .init();
}

#[cfg(test)]
mod tests {
    use luminitor_core::{AppConfig, DeviceConfig, HttpConfig, MqttConfig, PluginConfig};
    use std::path::PathBuf;

    use super::ReloadPlan;

    fn sample_config() -> AppConfig {
        AppConfig {
            device: DeviceConfig {
                site: "factory-a".to_string(),
                device_id: "edge-01".to_string(),
                name: "Edge 01".to_string(),
                tags: Vec::new(),
            },
            collector: Default::default(),
            mqtt: Default::default(),
            http: Default::default(),
            plugins: Vec::new(),
            config_version: "cfg-1".to_string(),
        }
    }

    #[test]
    fn reload_plan_detects_transport_changes() {
        let current = sample_config();
        let mut next = sample_config();
        next.http = HttpConfig {
            enabled: true,
            bind: "127.0.0.1:9555".to_string(),
        };
        next.mqtt = MqttConfig {
            enabled: true,
            ..Default::default()
        };
        next.plugins = vec![PluginConfig {
            name: "demo".to_string(),
            command: PathBuf::from("demo.exe"),
            args: Vec::new(),
            interval_secs: 10,
            timeout_millis: 3000,
            restart_limit: 5,
            restart_backoff_secs: 5,
            cooldown_secs: 60,
        }];

        let plan = ReloadPlan::between(&current, &next);
        assert!(plan.restart_http);
        assert!(plan.restart_mqtt);
        assert!(plan.restart_plugins);
    }

    #[test]
    fn reload_plan_detects_schedule_changes_without_restarting_transports() {
        let current = sample_config();
        let mut next = sample_config();
        next.collector.interval_secs = 10;
        next.collector.heartbeat_secs = 45;

        let plan = ReloadPlan::between(&current, &next);
        assert!(!plan.restart_http);
        assert!(!plan.restart_mqtt);
        assert!(!plan.restart_plugins);
        assert!(plan.restart_collector_schedule);
        assert!(plan.restart_heartbeat_schedule);
    }
}
