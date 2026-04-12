use anyhow::{Context, Result};
use luminitor_core::{MetricRecord, PluginManifest};
use serde::{Deserialize, Serialize};
use tokio::io::{self, AsyncBufReadExt, AsyncWriteExt, BufReader, BufWriter, Stdin, Stdout};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum PluginToHost {
    Manifest { manifest: PluginManifest },
    Metrics { metrics: Vec<MetricRecord> },
    Event { message: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum HostToPlugin {
    Collect { timestamp: u64, device_id: String },
    Shutdown,
}

pub struct PluginIo {
    reader: BufReader<Stdin>,
    writer: BufWriter<Stdout>,
}

impl PluginIo {
    pub fn stdio() -> Self {
        Self {
            reader: BufReader::new(io::stdin()),
            writer: BufWriter::new(io::stdout()),
        }
    }

    pub async fn send(&mut self, message: &PluginToHost) -> Result<()> {
        let line = serde_json::to_string(message)?;
        self.writer.write_all(line.as_bytes()).await?;
        self.writer.write_all(b"\n").await?;
        self.writer.flush().await?;
        Ok(())
    }

    pub async fn recv(&mut self) -> Result<Option<HostToPlugin>> {
        let mut line = String::new();
        let bytes = self.reader.read_line(&mut line).await?;
        if bytes == 0 {
            return Ok(None);
        }
        let message = serde_json::from_str::<HostToPlugin>(line.trim())
            .context("failed to decode host message")?;
        Ok(Some(message))
    }
}
