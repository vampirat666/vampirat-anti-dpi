//! vampirat-anti-dpi - Console interface for zapret2
//! 
//! A cross-platform tool for discovering anti-DPI strategies, inspired by pnpm and pip.
//! Provides a unified CLI interface for managing zapret2 DPI evasion configurations.

use anyhow::Result;
use clap::Parser;
use tracing_subscriber;
use vampirat_anti_dpi::{cli, common, config, strategies, zapret};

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
    match args.command {
        cli::Command::Install(install) => cli::install(install).await,
        cli::Command::Uninstall(uninstall) => cli::uninstall(uninstall).await,
        cli::Command::Run(run) => cli::run(run).await,
        cli::Command::Select(select) => cli::select(select).await,
        cli::Command::Zapret(zapret) => cli::zapret(zapret).await,
        cli::Command::List(list) => cli::list(list),
        cli::Command::Search(search) => cli::search(search).await,
        cli::Command::Test(test) => cli::test(test).await,
        cli::Command::Configure(config) => cli::configure(config).await,
        cli::Command::Status(status) => cli::status(status).await,
        cli::Command::Update(update) => cli::update(update).await,
        cli::Command::Help(help) => cli::help(help),
    }
}
