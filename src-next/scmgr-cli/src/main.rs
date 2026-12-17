use clap::{CommandFactory, Parser, Subcommand};

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Return the version of both CLI and the core library
    Version {}
}

fn main() {
    let cli = Cli::parse();

    match &cli.command {
        Some(Commands::Version {}) => {
            println!("scmgr-cli (Star Citizen Manager) version {} (with scmgr-core version {})", env!("CARGO_PKG_VERSION"), scmgr_core::version());
        }
        None => {
            Cli::command().print_help().unwrap();
            println!();
        }
    }
}
