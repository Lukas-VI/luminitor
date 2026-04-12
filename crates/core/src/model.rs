use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricRecord {
    pub timestamp: u64,
    pub device_id: String,
    pub collector: String,
    pub metric: String,
    pub value: MetricValue,
    #[serde(default)]
    pub labels: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum MetricValue {
    Number(f64),
    Integer(i64),
    Text(String),
    Bool(bool),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Snapshot {
    pub timestamp: u64,
    pub device_id: String,
    pub agent_version: String,
    pub config_version: String,
    pub metrics: Vec<MetricRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CollectorBatch {
    pub timestamp: u64,
    pub device_id: String,
    pub collector: String,
    pub agent_version: String,
    pub config_version: String,
    pub metrics: Vec<MetricRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatusV1 {
    pub timestamp: u64,
    pub device_id: String,
    pub state: String,
    pub agent_version: String,
    pub config_version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginManifest {
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub metrics: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginMetrics {
    pub metrics: Vec<MetricRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthResponse {
    pub ok: bool,
    pub uptime_secs: u64,
    pub last_snapshot_at: Option<u64>,
}

pub fn unix_timestamp_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

impl Snapshot {
    pub fn collector_batches(&self) -> Vec<CollectorBatch> {
        let mut grouped: BTreeMap<String, Vec<MetricRecord>> = BTreeMap::new();
        for metric in &self.metrics {
            grouped
                .entry(metric.collector.clone())
                .or_default()
                .push(metric.clone());
        }

        grouped
            .into_iter()
            .map(|(collector, metrics)| CollectorBatch {
                timestamp: self.timestamp,
                device_id: self.device_id.clone(),
                collector,
                agent_version: self.agent_version.clone(),
                config_version: self.config_version.clone(),
                metrics,
            })
            .collect()
    }
}

pub type SnapshotV1 = Snapshot;
pub type CollectorBatchV1 = CollectorBatch;
pub type AgentStatus = StatusV1;
pub type StatusEnvelopeV1 = StatusV1;
pub type PluginManifestV1 = PluginManifest;
pub type PluginMetricsV1 = PluginMetrics;

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::{
        CollectorBatchV1, MetricRecord, MetricValue, PluginMetricsV1, SnapshotV1, StatusV1,
    };

    #[test]
    fn snapshot_groups_metrics_by_collector() {
        let snapshot = SnapshotV1 {
            timestamp: 1,
            device_id: "edge-1".to_string(),
            agent_version: "0.2.0".to_string(),
            config_version: "cfg".to_string(),
            metrics: vec![
                MetricRecord {
                    timestamp: 1,
                    device_id: "edge-1".to_string(),
                    collector: "system".to_string(),
                    metric: "cpu".to_string(),
                    value: MetricValue::Number(1.0),
                    labels: BTreeMap::new(),
                },
                MetricRecord {
                    timestamp: 1,
                    device_id: "edge-1".to_string(),
                    collector: "process".to_string(),
                    metric: "mem".to_string(),
                    value: MetricValue::Integer(2),
                    labels: BTreeMap::new(),
                },
            ],
        };

        let batches = snapshot.collector_batches();
        assert_eq!(batches.len(), 2);
        assert!(batches.iter().any(|batch| batch.collector == "system"));
        assert!(batches.iter().any(|batch| batch.collector == "process"));
    }

    #[test]
    fn collector_batch_serializes() {
        let batch = CollectorBatchV1 {
            timestamp: 1,
            device_id: "edge-1".to_string(),
            collector: "system".to_string(),
            agent_version: "0.2.0".to_string(),
            config_version: "cfg".to_string(),
            metrics: Vec::new(),
        };
        let encoded = serde_json::to_string(&batch).unwrap();
        assert!(encoded.contains("\"collector\":\"system\""));
    }

    #[test]
    fn status_serializes() {
        let status = StatusV1 {
            timestamp: 1,
            device_id: "edge-1".to_string(),
            state: "online".to_string(),
            agent_version: "0.2.0".to_string(),
            config_version: "cfg".to_string(),
        };
        let encoded = serde_json::to_string(&status).unwrap();
        assert!(encoded.contains("\"state\":\"online\""));
    }

    #[test]
    fn plugin_metrics_serializes() {
        let payload = PluginMetricsV1 {
            metrics: Vec::new(),
        };
        let encoded = serde_json::to_string(&payload).unwrap();
        assert_eq!(encoded, "{\"metrics\":[]}");
    }
}
