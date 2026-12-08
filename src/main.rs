use clap::{Parser, Subcommand};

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
        channel: Option<u8>,
    },
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match &cli.command {
        Commands::Listen {
            list,
            device: _,
            channel: _,
        } => {
            if *list {
                listen::list_inputs()?;
            }
        }
    }

    Ok(())
}
