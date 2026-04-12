use std::collections::BTreeMap;

use anyhow::Result;
use luminitor_core::{MetricRecord, MetricValue, PluginManifest};
use luminitor_plugin_sdk::{HostToPlugin, PluginIo, PluginToHost};

#[tokio::main]
async fn main() -> Result<()> {
    let mut io = PluginIo::stdio();
    io.send(&PluginToHost::Manifest {
        manifest: PluginManifest {
            name: "demo-plugin".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            metrics: vec!["demo.heartbeat".to_string()],
        },
    })
    .await?;

    while let Some(message) = io.recv().await? {
        match message {
            HostToPlugin::Collect {
                timestamp,
                device_id,
            } => {
                let mut labels = BTreeMap::new();
                labels.insert("source".to_string(), "demo-plugin".to_string());
                io.send(&PluginToHost::Metrics {
                    metrics: vec![MetricRecord {
                        timestamp,
                        device_id,
                        collector: "demo-plugin".to_string(),
                        metric: "demo.heartbeat".to_string(),
                        value: MetricValue::Integer(1),
                        labels,
                    }],
                })
                .await?;
            }
            HostToPlugin::Shutdown => break,
        }
    }
    Ok(())
}
