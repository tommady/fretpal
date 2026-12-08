use std::ops::Deref;

use clap::{Parser, Subcommand};
use cpal::traits::StreamTrait;

mod listen;
mod music;

#[derive(Parser)]
#[command(version, about, long_about = None)]
#[command(propagate_version = true)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Listen {
        #[arg(short, long, conflicts_with_all = ["device", "channel"])]
        list: bool,

        #[arg(short, long)]
        device_id: Option<String>,

        #[arg(short, long)]
        channel: Option<u16>,
    },
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match &cli.command {
        Commands::Listen {
            list,
            device_id,
            channel,
        } => {
            if *list {
                listen::list_inputs()?;
                return Ok(());
            }

            let d = device_id.as_deref().unwrap_or_default();
            let c = channel.unwrap_or(1);
            let stream = listen::listen(d, c)?;
            stream.play()?;
        }
    }

    Ok(())
}
