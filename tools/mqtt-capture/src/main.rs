use std::path::PathBuf;
use std::time::{Duration, Instant};

use anyhow::Result;
use clap::Parser;
use rumqttc::{AsyncClient, Event, Incoming, MqttOptions, QoS};
use tokio::fs::OpenOptions;
use tokio::io::AsyncWriteExt;

#[derive(Debug, Parser)]
#[command(author, version, about = "Capture MQTT messages into a JSONL file")]
struct Cli {
    #[arg(long, default_value = "127.0.0.1")]
    host: String,
    #[arg(long, default_value_t = 1883)]
    port: u16,
    #[arg(long)]
    topic: Vec<String>,
    #[arg(long, default_value_t = 3)]
    count: usize,
    #[arg(long, default_value_t = 20)]
    timeout_secs: u64,
    #[arg(long, default_value = "target/mqtt-capture.jsonl")]
    output: PathBuf,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let mut options = MqttOptions::new("luminitor-mqtt-capture", cli.host, cli.port);
    options.set_keep_alive(Duration::from_secs(5));
    let (client, mut eventloop) = AsyncClient::new(options, 16);

    for topic in &cli.topic {
        client.subscribe(topic, QoS::AtLeastOnce).await?;
    }

    let mut file = OpenOptions::new()
        .create(true)
        .truncate(true)
        .write(true)
        .open(&cli.output)
        .await?;

    let deadline = Instant::now() + Duration::from_secs(cli.timeout_secs);
    let mut seen = 0usize;

    while seen < cli.count && Instant::now() < deadline {
        if let Ok(Ok(Event::Incoming(Incoming::Publish(publish)))) =
            tokio::time::timeout(Duration::from_secs(1), eventloop.poll()).await
        {
            let line = serde_json::json!({
                "topic": publish.topic,
                "retain": publish.retain,
                "payload": serde_json::from_slice::<serde_json::Value>(&publish.payload)
                    .unwrap_or_else(|_| serde_json::Value::String(String::from_utf8_lossy(&publish.payload).to_string()))
            });
            file.write_all(serde_json::to_string(&line)?.as_bytes())
                .await?;
            file.write_all(b"\n").await?;
            file.flush().await?;
            seen += 1;
        }
    }

    Ok(())
}
