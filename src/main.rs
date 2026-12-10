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
        device: Option<String>,

        #[arg(short, long)]
        channel: Option<u16>,
    },
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match &cli.command {
        Commands::Listen {
            list,
            device,
            channel,
        } => {
            if *list {
                listen::list_inputs()?;
                return Ok(());
            }

            let (tx, rx) = std::sync::mpsc::channel();
            ctrlc::set_handler(move || tx.send(()).unwrap())?;

            let d = device.as_deref();
            let c = channel.unwrap_or(1);
            let stream = listen::listen(d, c)?;
            stream.play()?;

            println!("Listening. Press Ctrl+C to stop.");
            rx.recv()?;
        }
    }

    Ok(())
}
