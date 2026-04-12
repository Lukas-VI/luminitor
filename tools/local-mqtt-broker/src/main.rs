use std::path::PathBuf;

use anyhow::Result;
use clap::Parser;
use rumqttd::{Broker, Config};

#[derive(Debug, Parser)]
#[command(author, version, about = "Local MQTT broker for Luminitor smoke tests")]
struct Cli {
    #[arg(short, long, default_value = "examples/test/rumqttd.toml")]
    config: PathBuf,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let config = config::Config::builder()
        .add_source(config::File::from(cli.config))
        .build()?
        .try_deserialize::<Config>()?;

    let mut broker = Broker::new(config);
    tokio::task::spawn_blocking(move || broker.start()).await??;
    Ok(())
}
