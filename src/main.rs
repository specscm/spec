use clap::{Parser, Subcommand};

mod commands;
mod specbook;

/// A CLI tool for scanning project files and generating spec documents
#[derive(Parser)]
#[command(name = "spec", version, about, long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Scan project files and generate spec documentation
    Scan {
        /// Path to the project directory to scan
        #[arg(default_value = ".")]
        path: String,
    },
    /// Compare spec documents and show differences
    Diff {
        /// Path to the first spec file
        source: String,
        /// Path to the second spec file
        target: String,
    },
}

fn main() {
    let cli = Cli::parse();

    match &cli.command {
        Commands::Scan { path } => {
            commands::scan::execute(path);
        }
        Commands::Diff { source, target } => {
            commands::diff::execute(source, target);
        }
    }
}
