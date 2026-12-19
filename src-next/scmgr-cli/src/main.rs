use clap::{CommandFactory, Parser, Subcommand};

use crate::actions::launch::{self, LaunchArgs};

mod actions;

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Return the version of both CLI and the core library
    Version {},

    /// Launch Star Citizen
    Launch(launch::LaunchArgs)
}

fn main() {
    let cli = Cli::parse();

    match &cli.command {
        Some(Commands::Version {}) => {
            println!("scmgr-cli (Star Citizen Manager) version {} (with scmgr-core version {})", env!("CARGO_PKG_VERSION"), scmgr_core::version());
        }
        Some(Commands::Launch(LaunchArgs)) => {
            
        }
        None => {
            Cli::command().print_help().unwrap();
            println!();
        }
    }
}
