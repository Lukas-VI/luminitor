use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::Once;
use std::time::Duration;

use anyhow::Result;
use luminitor_core::{AppConfig, CollectorBatchV1, StatusV1};
use rustls::crypto::ring;
use rumqttc::{
    AsyncClient, Event, EventLoop, LastWill, MqttOptions, Outgoing, Packet, QoS, Transport,
};
use tokio::sync::{mpsc, oneshot, RwLock};
use tokio::task::JoinHandle;
use tracing::{debug, error, warn};

#[derive(Clone)]
pub struct MqttPublisher {
    tx: mpsc::Sender<MqttMessage>,
}

pub struct MqttHandle {
    publisher: MqttPublisher,
    shutdown_tx: Option<oneshot::Sender<()>>,
    join_handle: JoinHandle<()>,
}

#[derive(Debug, Clone)]
pub enum MqttMessage {
    Batch(CollectorBatchV1),
    Status(StatusV1),
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct BufferedPublish {
    topic: String,
    payload: Vec<u8>,
    retain: bool,
}

impl MqttHandle {
    pub fn publisher(&self) -> MqttPublisher {
        self.publisher.clone()
    }

    pub async fn shutdown(mut self) {
        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(());
        }
        let _ = tokio::time::timeout(Duration::from_secs(2), &mut self.join_handle).await;
    }
}

impl MqttPublisher {
    pub async fn publish_batch(&self, batch: CollectorBatchV1) {
        let _ = self.tx.send(MqttMessage::Batch(batch)).await;
    }

    pub async fn publish_status(&self, status: StatusV1) {
        let _ = self.tx.send(MqttMessage::Status(status)).await;
    }
}

pub async fn spawn(config: AppConfig) -> Result<Option<MqttHandle>> {
    if !config.mqtt.enabled {
        return Ok(None);
    }

    let qos = qos_from_u8(config.mqtt.qos);
    let offline_status = StatusV1 {
        timestamp: 0,
        device_id: config.device.device_id.clone(),
        state: "offline".to_string(),
        agent_version: env!("CARGO_PKG_VERSION").to_string(),
        config_version: config.config_version.clone(),
    };

    let mut mqtt_options = MqttOptions::new(
        config.mqtt.client_id.clone(),
        config.mqtt.host.clone(),
        config.mqtt.port,
    );
    mqtt_options.set_keep_alive(Duration::from_secs(config.collector.heartbeat_secs.max(5)));
    mqtt_options.set_last_will(LastWill::new(
        status_topic(&config),
        serde_json::to_vec(&offline_status)?,
        qos,
        true,
    ));
    if let Some(username) = &config.mqtt.username {
        mqtt_options.set_credentials(username, config.mqtt.password.clone().unwrap_or_default());
    }
    if config.mqtt.tls {
        ensure_rustls_provider();
        mqtt_options.set_transport(Transport::tls_with_default_config());
    }

    let (client, eventloop) = AsyncClient::new(mqtt_options, 32);
    let (tx, rx) = mpsc::channel(128);
    let (shutdown_tx, shutdown_rx) = oneshot::channel();
    let join_handle = tokio::spawn(run_loop(
        config.clone(),
        client,
        eventloop,
        rx,
        shutdown_rx,
        Arc::new(RwLock::new(VecDeque::new())),
        qos,
    ));

    Ok(Some(MqttHandle {
        publisher: MqttPublisher { tx },
        shutdown_tx: Some(shutdown_tx),
        join_handle,
    }))
}

fn ensure_rustls_provider() {
    static INIT: Once = Once::new();
    INIT.call_once(|| {
        let _ = ring::default_provider().install_default();
    });
}

async fn run_loop(
    config: AppConfig,
    client: AsyncClient,
    mut eventloop: EventLoop,
    mut rx: mpsc::Receiver<MqttMessage>,
    mut shutdown_rx: oneshot::Receiver<()>,
    buffer: Arc<RwLock<VecDeque<BufferedPublish>>>,
    qos: QoS,
) {
    loop {
        tokio::select! {
            _ = &mut shutdown_rx => {
                break;
            }
            Some(message) = rx.recv() => {
                let publish = match encode_message(&config, &message) {
                    Ok(payload) => payload,
                    Err(error) => {
                        error!(?error, "failed to encode mqtt message");
                        continue;
                    }
                };
                if let Err(error) = client.publish(
                    publish.topic.clone(),
                    qos,
                    publish.retain,
                    publish.payload.clone(),
                ).await {
                    warn!(?error, "mqtt publish failed, buffering payload");
                    push_buffer(&buffer, publish, config.mqtt.buffer_limit).await;
                }
            }
            event = eventloop.poll() => {
                match event {
                    Ok(Event::Incoming(Packet::ConnAck(_))) => {
                        flush_buffer(&client, &buffer, qos).await;
                    }
                    Ok(Event::Outgoing(Outgoing::PingReq)) => {
                        debug!("mqtt ping");
                    }
                    Ok(_) => {}
                    Err(error) => {
                        warn!(?error, "mqtt eventloop error");
                        tokio::time::sleep(Duration::from_secs(2)).await;
                    }
                }
            }
        }
    }
}

fn qos_from_u8(value: u8) -> QoS {
    match value {
        0 => QoS::AtMostOnce,
        2 => QoS::ExactlyOnce,
        _ => QoS::AtLeastOnce,
    }
}

fn encode_message(config: &AppConfig, message: &MqttMessage) -> Result<BufferedPublish> {
    match message {
        MqttMessage::Batch(batch) => Ok(BufferedPublish {
            topic: metrics_topic(config, &batch.collector),
            payload: serde_json::to_vec(batch)?,
            retain: false,
        }),
        MqttMessage::Status(status) => Ok(BufferedPublish {
            topic: status_topic(config),
            payload: serde_json::to_vec(status)?,
            retain: true,
        }),
    }
}

pub fn metrics_topic(config: &AppConfig, collector: &str) -> String {
    format!(
        "luminitor/{}/{}/metrics/{}",
        config.device.site, config.device.device_id, collector
    )
}

pub fn status_topic(config: &AppConfig) -> String {
    format!(
        "luminitor/{}/{}/status",
        config.device.site, config.device.device_id
    )
}

async fn push_buffer(
    buffer: &Arc<RwLock<VecDeque<BufferedPublish>>>,
    payload: BufferedPublish,
    byte_limit: usize,
) {
    let mut guard = buffer.write().await;
    push_buffer_inner(&mut guard, payload, byte_limit);
}

fn push_buffer_inner(
    buffer: &mut VecDeque<BufferedPublish>,
    payload: BufferedPublish,
    byte_limit: usize,
) {
    buffer.push_back(payload);
    let mut total_bytes = buffer_bytes(buffer);
    while total_bytes > byte_limit {
        if let Some(item) = buffer.pop_front() {
            total_bytes = total_bytes.saturating_sub(item.payload.len());
        } else {
            break;
        }
    }
}

fn buffer_bytes(buffer: &VecDeque<BufferedPublish>) -> usize {
    buffer.iter().map(|payload| payload.payload.len()).sum()
}

async fn flush_buffer(
    client: &AsyncClient,
    buffer: &Arc<RwLock<VecDeque<BufferedPublish>>>,
    qos: QoS,
) {
    let mut guard = buffer.write().await;
    while let Some(message) = guard.pop_front() {
        if let Err(error) = client
            .publish(message.topic, qos, message.retain, message.payload)
            .await
        {
            warn!(?error, "failed to flush mqtt buffer");
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::collections::VecDeque;

    use luminitor_core::{AppConfig, CollectorBatchV1, MetricRecord, MetricValue, StatusV1};

    use super::{
        encode_message, metrics_topic, push_buffer_inner, status_topic, BufferedPublish,
        MqttMessage,
    };

    fn sample_config() -> AppConfig {
        AppConfig {
            device: luminitor_core::DeviceConfig {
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
    fn metrics_topic_matches_contract() {
        let config = sample_config();
        assert_eq!(
            metrics_topic(&config, "system"),
            "luminitor/factory-a/edge-01/metrics/system"
        );
        assert_eq!(status_topic(&config), "luminitor/factory-a/edge-01/status");
    }

    #[test]
    fn batch_messages_are_not_retained() {
        let config = sample_config();
        let batch = CollectorBatchV1 {
            timestamp: 1,
            device_id: config.device.device_id.clone(),
            collector: "system".to_string(),
            agent_version: "0.2.0".to_string(),
            config_version: config.config_version.clone(),
            metrics: vec![MetricRecord {
                timestamp: 1,
                device_id: config.device.device_id.clone(),
                collector: "system".to_string(),
                metric: "cpu".to_string(),
                value: MetricValue::Number(1.0),
                labels: BTreeMap::new(),
            }],
        };

        let publish = encode_message(&config, &MqttMessage::Batch(batch)).unwrap();
        assert!(!publish.retain);
        assert!(publish.topic.ends_with("/metrics/system"));
    }

    #[test]
    fn status_messages_are_retained() {
        let config = sample_config();
        let status = StatusV1 {
            timestamp: 1,
            device_id: config.device.device_id.clone(),
            state: "online".to_string(),
            agent_version: "0.2.0".to_string(),
            config_version: config.config_version.clone(),
        };

        let publish = encode_message(&config, &MqttMessage::Status(status)).unwrap();
        assert!(publish.retain);
        assert!(publish.topic.ends_with("/status"));
    }

    #[test]
    fn buffer_is_trimmed_to_byte_limit() {
        let mut buffer = VecDeque::new();
        push_buffer_inner(
            &mut buffer,
            BufferedPublish {
                topic: "a".to_string(),
                payload: vec![1, 2, 3, 4],
                retain: false,
            },
            6,
        );
        push_buffer_inner(
            &mut buffer,
            BufferedPublish {
                topic: "b".to_string(),
                payload: vec![1, 2, 3, 4],
                retain: false,
            },
            6,
        );
        assert_eq!(buffer.len(), 1);
        assert_eq!(buffer.front().unwrap().topic, "b");
    }
}
