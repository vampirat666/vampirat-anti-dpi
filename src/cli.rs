//! Command-line interface for vampirat-anti-dpi
//! 
//! CLI structure inspired by pnpm and pip, with commands for:
//! - Installing anti-DPI strategies
//! - Searching and discovering available strategies
//! - Testing strategies against targets
//! - Managing zapret2 configuration

use anyhow::{Context, Result};
use clap::{ArgAction, Parser, Subcommand};

/// vampirat-anti-dpi - Anti-DPI strategy discovery and management tool
#[derive(Parser, Debug)]
#[command(name = "vampirat-anti-dpi")]
#[command(author, version, about, long_about = None)]
pub struct Commands {
    #[command(subcommand)]
    pub command: Command,

    #[arg(long, short, global = true, default_value = "info")]
    pub log_level: String,

    #[arg(long, global = true)]
    pub config: Option<String>,

    #[arg(long, global = true, help = "Use system-wide configuration")]
    pub system: bool,

    #[arg(long, global = true, short = 'y', action = ArgAction::SetTrue)]
    pub yes: bool,
}

/// Available commands
#[derive(Subcommand, Debug)]
pub enum Command {
    /// Install anti-DPI strategies or the zapret2 package
    Install(InstallArgs),

    /// Uninstall anti-DPI strategies
    Uninstall(UninstallArgs),

    /// List available strategies and installed packages
    List(ListArgs),

    /// Search for anti-DPI strategies in the repository
    Search(SearchArgs),

    /// Test a strategy against specified targets
    Test(TestArgs),

    /// Configure anti-DPI settings
    Configure(ConfigArgs),

    /// Show current status of the anti-DPI system
    Status(StatusArgs),

    /// Update the package database and installed packages
    Update(UpdateArgs),

    /// Display help information
    Help(HelpArgs),
}

/// Install arguments
#[derive(Parser, Debug)]
pub struct InstallArgs {
    /// Strategy name(s) to install
    #[arg(name = "strategy", required = false)]
    pub strategies: Vec<String>,

    /// Use the latest available version
    #[arg(long, short)]
    pub latest: bool,

    /// Install from local path
    #[arg(long, short = 'p')]
    pub path: Option<String>,

    /// Force installation even if dependencies are missing
    #[arg(long)]
    pub force: bool,
}

/// Uninstall arguments
#[derive(Parser, Debug)]
pub struct UninstallArgs {
    /// Strategy name(s) to uninstall
    #[arg(name = "strategy", required = true)]
    pub strategies: Vec<String>,

    /// Remove configuration files
    #[arg(long, short)]
    pub purge: bool,

    /// Remove only the strategy, keep zapret2
    #[arg(long)]
    pub no_remove_zapret: bool,
}

/// List arguments
#[derive(Parser, Debug)]
pub struct ListArgs {
    /// Show only installed strategies
    #[arg(long, short)]
    pub installed: bool,

    /// Show only available strategies
    #[arg(long, short = 'a')]
    pub available: bool,

    /// Display detailed information
    #[arg(long, short)]
    pub verbose: bool,

    /// Format output as table, json, or list
    #[arg(long, short, default_value = "table")]
    pub format: String,
}

/// Search arguments
#[derive(Parser, Debug)]
pub struct SearchArgs {
    /// Search query
    #[arg(name = "query")]
    pub query: String,

    /// Search in description only
    #[arg(long)]
    pub description_only: bool,

    /// Maximum results to display
    #[arg(long, short = 'n', default_value = "20")]
    pub limit: usize,

    /// Filter by OS type
    #[arg(long, value_parser = ["linux", "freebsd", "windows", "all"])]
    pub os: Option<String>,

    /// Filter by strategy type
    #[arg(long, value_parser = ["http", "tls", "udp", "mixed", "custom"])]
    pub type_: Option<String>,
}

/// Test arguments
#[derive(Parser, Debug)]
pub struct TestArgs {
    /// Strategy name to test
    #[arg(name = "strategy")]
    pub strategy: String,

    /// Target domains to test against
    #[arg(name = "target", short = 't')]
    pub targets: Vec<String>,

    /// Test mode: quick, full, or stress
    #[arg(long, short, default_value = "quick")]
    pub mode: String,

    /// Timeout in seconds for each test
    #[arg(long, short, default_value = "30")]
    pub timeout: u64,

    /// Continue on first failure
    #[arg(long)]
    pub continuous: bool,

    /// Output test results in JSON format
    #[arg(long, short)]
    pub json: bool,
}

/// Configuration arguments
#[derive(Parser, Debug)]
pub struct ConfigArgs {
    /// Configuration key to set
    #[arg(long, short = 'k')]
    pub key: Option<String>,

    /// Configuration value to set
    #[arg(long, short = 'v')]
    pub value: Option<String>,

    /// Load configuration from file
    #[arg(long, short = 'f')]
    pub file: Option<String>,

    /// Show configuration file path
    #[arg(long)]
    pub path_only: bool,

    /// Reset to default configuration
    #[arg(long)]
    pub reset: bool,
}

/// Status arguments
#[derive(Parser, Debug)]
pub struct StatusArgs {
    /// Detailed status information
    #[arg(long, short)]
    pub verbose: bool,

    /// Show only errors
    #[arg(long)]
    pub errors: bool,

    /// Output as JSON
    #[arg(long, short)]
    pub json: bool,
}

/// Update arguments
#[derive(Parser, Debug)]
pub struct UpdateArgs {
    /// Update only specific strategy
    #[arg(name = "strategy")]
    pub strategy: Option<String>,

    /// Force update even if dependencies fail
    #[arg(long)]
    pub force: bool,

    /// Download only, don't install
    #[arg(long)]
    pub download_only: bool,
}

/// Help arguments
#[derive(Parser, Debug)]
pub struct HelpArgs {
    /// Command to show help for
    pub command: Option<String>,
}

/// Main entry point for CLI execution
pub async fn main() -> Result<()> {
    let args = Commands::parse();
    let cmd = match args.command {
        Command::Install(install) => install.into(),
        Command::Uninstall(uninstall) => uninstall.into(),
        Command::List(list) => list.into(),
        Command::Search(search) => search.into(),
        Command::Test(test) => test.into(),
        Command::Configure(config) => config.into(),
        Command::Status(status) => status.into(),
        Command::Update(update) => update.into(),
        Command::Help(help) => help.into(),
    };

    match cmd {
        CliCommand::Install(args) => install(args).await,
        CliCommand::Uninstall(args) => uninstall(args).await,
        CliCommand::List(args) => list(args),
        CliCommand::Search(args) => search(args).await,
        CliCommand::Test(args) => test(args).await,
        CliCommand::Configure(args) => configure(args).await,
        CliCommand::Status(args) => status(args).await,
        CliCommand::Update(args) => update(args).await,
        CliCommand::Help(args) => help(args),
    }
}

/// Convert InstallArgs to CliCommand
impl From<InstallArgs> for CliCommand {
    fn from(args: InstallArgs) -> Self {
        CliCommand::Install(args)
    }
}

/// Convert UninstallArgs to CliCommand
impl From<UninstallArgs> for CliCommand {
    fn from(args: UninstallArgs) -> Self {
        CliCommand::Uninstall(args)
    }
}

/// Convert ListArgs to CliCommand
impl From<ListArgs> for CliCommand {
    fn from(args: ListArgs) -> Self {
        CliCommand::List(args)
    }
}

/// Convert SearchArgs to CliCommand
impl From<SearchArgs> for CliCommand {
    fn from(args: SearchArgs) -> Self {
        CliCommand::Search(args)
    }
}

/// Convert TestArgs to CliCommand
impl From<TestArgs> for CliCommand {
    fn from(args: TestArgs) -> Self {
        CliCommand::Test(args)
    }
}

/// Convert ConfigArgs to CliCommand
impl From<ConfigArgs> for CliCommand {
    fn from(args: ConfigArgs) -> Self {
        CliCommand::Configure(args)
    }
}

/// Convert StatusArgs to CliCommand
impl From<StatusArgs> for CliCommand {
    fn from(args: StatusArgs) -> Self {
        CliCommand::Status(args)
    }
}

/// Convert UpdateArgs to CliCommand
impl From<UpdateArgs> for CliCommand {
    fn from(args: UpdateArgs) -> Self {
        CliCommand::Update(args)
    }
}

/// Convert HelpArgs to CliCommand
impl From<HelpArgs> for CliCommand {
    fn from(args: HelpArgs) -> Self {
        CliCommand::Help(args)
    }
}

/// Unified command enum
#[derive(Debug)]
pub enum CliCommand {
    Install(InstallArgs),
    Uninstall(UninstallArgs),
    List(ListArgs),
    Search(SearchArgs),
    Test(TestArgs),
    Configure(ConfigArgs),
    Status(StatusArgs),
    Update(UpdateArgs),
    Help(HelpArgs),
}

/// Execute the install command
pub async fn install(args: InstallArgs) -> Result<()> {
    tracing::info!("Installing strategies: {:?}", args.strategies);
    tracing::info!("Options: latest={}, path={:?}, force={}", args.latest, args.path, args.force);
    Ok(())
}

/// Execute the uninstall command
pub async fn uninstall(args: UninstallArgs) -> Result<()> {
    tracing::info!("Uninstalling strategies: {:?}", args.strategies);
    tracing::info!("Options: purge={}, no_remove_zapret={}", args.purge, args.no_remove_zapret);
    Ok(())
}

/// Execute the list command
pub fn list(args: ListArgs) -> Result<()> {
    tracing::info!("Listing strategies");
    tracing::info!("Options: installed={}, available={}, verbose={}, format={}",
                  args.installed, args.available, args.verbose, args.format);
    Ok(())
}

/// Execute the search command
pub async fn search(args: SearchArgs) -> Result<()> {
    tracing::info!("Searching for: {}", args.query);
    tracing::info!("Options: description_only={}, limit={}, os={:?}, type={:?}",
                  args.description_only, args.limit, args.os, args.type_);
    Ok(())
}

/// Execute the test command
pub async fn test(args: TestArgs) -> Result<()> {
    tracing::info!("Testing strategy: {}", args.strategy);
    tracing::info!("Targets: {:?}", args.targets);
    tracing::info!("Options: mode={}, timeout={}, continuous={}, json={}",
                  args.mode, args.timeout, args.continuous, args.json);
    Ok(())
}

/// Execute the configure command
pub async fn configure(args: ConfigArgs) -> Result<()> {
    tracing::info!("Configuring vampirat-anti-dpi");
    tracing::info!("Options: key={:?}, value={:?}, file={:?}, path_only={}, reset={}",
                  args.key, args.value, args.file, args.path_only, args.reset);
    Ok(())
}

/// Execute the status command
pub async fn status(args: StatusArgs) -> Result<()> {
    tracing::info!("Showing status");
    tracing::info!("Options: verbose={}, errors={}, json={}", args.verbose, args.errors, args.json);
    Ok(())
}

/// Execute the update command
pub async fn update(args: UpdateArgs) -> Result<()> {
    tracing::info!("Updating vampirat-anti-dpi");
    tracing::info!("Options: strategy={:?}, force={}, download_only={}",
                  args.strategy, args.force, args.download_only);
    Ok(())
}

/// Execute the help command
pub fn help(args: HelpArgs) -> Result<()> {
    tracing::info!("Showing help for: {:?}", args.command);
    Ok(())
}
