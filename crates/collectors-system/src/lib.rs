use std::collections::BTreeMap;

use anyhow::Result;
use luminitor_core::{unix_timestamp_secs, AppConfig, MetricRecord, MetricValue, Snapshot};
use sysinfo::{Disks, Networks, System};

pub struct SystemCollector {
    sys: System,
    disks: Disks,
    networks: Networks,
}

impl SystemCollector {
    pub fn new() -> Self {
        Self {
            sys: System::new_all(),
            disks: Disks::new_with_refreshed_list(),
            networks: Networks::new_with_refreshed_list(),
        }
    }

    pub fn collect(&mut self, config: &AppConfig) -> Result<Snapshot> {
        self.sys.refresh_all();
        self.disks.refresh(true);
        self.networks.refresh(true);

        let timestamp = unix_timestamp_secs();
        let device_id = config.device.device_id.clone();
        let mut metrics = Vec::new();

        metrics.push(metric_number(
            &device_id,
            timestamp,
            "system",
            "cpu.usage_percent",
            self.sys.global_cpu_usage() as f64,
        ));
        metrics.push(metric_integer(
            &device_id,
            timestamp,
            "system",
            "memory.total_bytes",
            self.sys.total_memory() as i64,
        ));
        metrics.push(metric_integer(
            &device_id,
            timestamp,
            "system",
            "memory.used_bytes",
            self.sys.used_memory() as i64,
        ));
        metrics.push(metric_integer(
            &device_id,
            timestamp,
            "system",
            "swap.total_bytes",
            self.sys.total_swap() as i64,
        ));
        metrics.push(metric_integer(
            &device_id,
            timestamp,
            "system",
            "swap.used_bytes",
            self.sys.used_swap() as i64,
        ));
        metrics.push(metric_integer(
            &device_id,
            timestamp,
            "system",
            "uptime_secs",
            System::uptime() as i64,
        ));

        for disk in self.disks.list() {
            let mut labels = BTreeMap::new();
            labels.insert(
                "mount".to_string(),
                disk.mount_point().display().to_string(),
            );
            labels.insert(
                "name".to_string(),
                disk.name().to_string_lossy().to_string(),
            );
            metrics.push(MetricRecord {
                timestamp,
                device_id: device_id.clone(),
                collector: "system".to_string(),
                metric: "disk.total_bytes".to_string(),
                value: MetricValue::Integer(disk.total_space() as i64),
                labels: labels.clone(),
            });
            metrics.push(MetricRecord {
                timestamp,
                device_id: device_id.clone(),
                collector: "system".to_string(),
                metric: "disk.available_bytes".to_string(),
                value: MetricValue::Integer(disk.available_space() as i64),
                labels,
            });
        }

        for (interface, network) in &self.networks {
            let mut labels = BTreeMap::new();
            labels.insert("interface".to_string(), interface.to_string());
            metrics.push(MetricRecord {
                timestamp,
                device_id: device_id.clone(),
                collector: "system".to_string(),
                metric: "network.received_bytes".to_string(),
                value: MetricValue::Integer(network.total_received() as i64),
                labels: labels.clone(),
            });
            metrics.push(MetricRecord {
                timestamp,
                device_id: device_id.clone(),
                collector: "system".to_string(),
                metric: "network.transmitted_bytes".to_string(),
                value: MetricValue::Integer(network.total_transmitted() as i64),
                labels,
            });
        }

        for process in self
            .sys
            .processes()
            .values()
            .take(config.collector.process_limit)
        {
            let mut labels = BTreeMap::new();
            labels.insert("pid".to_string(), process.pid().to_string());
            labels.insert(
                "name".to_string(),
                process.name().to_string_lossy().to_string(),
            );
            metrics.push(MetricRecord {
                timestamp,
                device_id: device_id.clone(),
                collector: "process".to_string(),
                metric: "process.cpu_usage_percent".to_string(),
                value: MetricValue::Number(process.cpu_usage() as f64),
                labels: labels.clone(),
            });
            metrics.push(MetricRecord {
                timestamp,
                device_id: device_id.clone(),
                collector: "process".to_string(),
                metric: "process.memory_bytes".to_string(),
                value: MetricValue::Integer(process.memory() as i64),
                labels,
            });
        }

        append_host_metadata(&self.sys, &device_id, timestamp, &mut metrics);

        Ok(Snapshot {
            timestamp,
            device_id,
            agent_version: String::new(),
            config_version: config.config_version.clone(),
            metrics,
        })
    }
}

fn append_host_metadata(
    _system: &System,
    device_id: &str,
    timestamp: u64,
    metrics: &mut Vec<MetricRecord>,
) {
    let mut push_text_metric = |metric: &str, value: Option<String>| {
        if let Some(value) = value {
            metrics.push(MetricRecord {
                timestamp,
                device_id: device_id.to_string(),
                collector: "host".to_string(),
                metric: metric.to_string(),
                value: MetricValue::Text(value),
                labels: BTreeMap::new(),
            });
        }
    };

    push_text_metric("host.name", System::host_name());
    push_text_metric("host.os_name", System::name());
    push_text_metric("host.os_version", System::os_version());
    push_text_metric("host.kernel_version", System::kernel_version());
    push_text_metric("host.long_os_version", System::long_os_version());
}

fn metric_number(
    device_id: &str,
    timestamp: u64,
    collector: &str,
    metric: &str,
    value: f64,
) -> MetricRecord {
    MetricRecord {
        timestamp,
        device_id: device_id.to_string(),
        collector: collector.to_string(),
        metric: metric.to_string(),
        value: MetricValue::Number(value),
        labels: BTreeMap::new(),
    }
}

fn metric_integer(
    device_id: &str,
    timestamp: u64,
    collector: &str,
    metric: &str,
    value: i64,
) -> MetricRecord {
    MetricRecord {
        timestamp,
        device_id: device_id.to_string(),
        collector: collector.to_string(),
        metric: metric.to_string(),
        value: MetricValue::Integer(value),
        labels: BTreeMap::new(),
    }
}
