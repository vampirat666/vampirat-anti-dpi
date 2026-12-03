//! vampirat-anti-dpi - Console interface for zapret2
//! 
//! A cross-platform tool for discovering anti-DPI strategies, inspired by pnpm and pip.
//! Provides a unified CLI interface for managing zapret2 DPI evasion configurations.

mod cli;

use anyhow::Result;
use clap::Parser;
use tracing_subscriber;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing subscriber for logging
    tracing_subscriber::fmt()
        .with_thread_ids(false)
        .with_target(true)
        .with_level(true)
        .init();

    // Parse command-line arguments
    let args = cli::Commands::parse();

    // Execute the selected command
    match args {
        cli::Commands::Install(args) => cli::install(args).await,
        cli::Commands::Uninstall(args) => cli::uninstall(args).await,
        cli::Commands::List(args) => cli::list(args),
        cli::Commands::Search(args) => cli::search(args).await,
        cli::Commands::Test(args) => cli::test(args).await,
        cli::Commands::Configure(args) => cli::configure(args).await,
        cli::Commands::Status(args) => cli::status(args).await,
        cli::Commands::Update(args) => cli::update(args).await,
        cli::Commands::Help(args) => cli::help(args),
    }
}
