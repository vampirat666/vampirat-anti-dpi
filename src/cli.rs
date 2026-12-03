//! Command-line interface for vampirat-anti-dpi
//! 
//! CLI structure inspired by pnpm and pip, with commands for:
//! - Installing anti-DPI strategies
//! - Searching and discovering available strategies
//! - Testing strategies against targets
//! - Managing zapret2 configuration

use anyhow::{Context, Result};
use clap::{ArgAction, Parser, Subcommand};

use crate::strategies;
use crate::zapret;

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
    /// Install zapret2 and anti-DPI strategies
    Install(InstallArgs),

    /// Uninstall anti-DPI strategies or zapret2
    Uninstall(UninstallArgs),

    /// Run anti-DPI strategies against targets
    Run(RunArgs),

    /// Manage active strategies
    Select(SelectArgs),

    /// Manage zapret2 service
    Zapret(ZapretArgs),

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

/// Run arguments for executing strategies
#[derive(Parser, Debug)]
pub struct RunArgs {
    /// Strategy name to run (or "all" for all available)
    #[arg(name = "strategy", required = false)]
    pub strategy: Option<String>,

    /// Target domain(s) to test against
    #[arg(short = 't', long, required = true)]
    pub targets: Vec<String>,

    /// Timeout in seconds for each target
    #[arg(short = 'T', long, default_value = "30")]
    pub timeout: u64,

    /// Run in background (don't wait)
    #[arg(short, long)]
    pub background: bool,

    /// Continuous testing
    #[arg(short, long)]
    pub continuous: bool,

    /// Output as JSON
    #[arg(short, long)]
    pub json: bool,
}

/// Select arguments for choosing active strategies
#[derive(Parser, Debug)]
pub struct SelectArgs {
    /// Subcommand for select operation
    #[command(subcommand)]
    pub operation: SelectOperation,
}

/// Select subcommands
#[derive(Subcommand, Debug)]
pub enum SelectOperation {
    /// List active strategies
    List,

    /// Add a strategy to active list
    Add {
        /// Strategy name to add
        name: String,
    },

    /// Remove a strategy from active list
    Remove {
        /// Strategy name to remove
        name: String,
    },

    /// Set specific strategies as active
    Set {
        /// Strategy names to activate
        names: Vec<String>,
    },

    /// Activate all available strategies
    All,

    /// Show currently active strategies with details
    Status,
}

/// Zapret2 management arguments
#[derive(Parser, Debug)]
pub struct ZapretArgs {
    #[command(subcommand)]
    pub command: ZapretCommand,
}

/// Zapret2 subcommands
#[derive(Subcommand, Debug)]
pub enum ZapretCommand {
    /// Install zapret2
    Install,

    /// Remove zapret2
    Remove,

    /// Start zapret2 service
    Start,

    /// Stop zapret2 service
    Stop,

    /// Restart zapret2 service
    Restart,

    /// Reload zapret2 configuration
    Reload,

    /// Show zapret2 service status
    Status,

    /// List available zapret2 profiles
    Profiles,

    /// Set active zapret2 profile
    SetProfile {
        /// Profile name
        name: String,
    },

    /// Show active zapret2 profile
    GetProfile,

    /// Apply a strategy
    ApplyStrategy {
        /// Strategy name
        name: String,

        /// Target domain(s)
        #[arg(name = "target", short = 't')]
        targets: Vec<String>,
    },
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


/// Convert InstallArgs to CliCommand

/// Convert UninstallArgs to CliCommand

/// Convert ListArgs to CliCommand

/// Convert SearchArgs to CliCommand

/// Convert TestArgs to CliCommand

/// Convert ConfigArgs to CliCommand

/// Convert StatusArgs to CliCommand

/// Convert UpdateArgs to CliCommand

/// Execute the install command
pub async fn install(args: InstallArgs) -> Result<()> {
    tracing::info!("Installing strategies: {:?}", args.strategies);
    
    // Load the strategy repository
    let mut repo = strategies::Repository::new();
    repo.load_local().context("Failed to load strategy repository")?;
    
    // Check if any strategies were specified
    if args.strategies.is_empty() {
        // List available local strategies
        let strategies = repo.discover()?;
        let ru_strategies = repo.filter_ru();
        
        println!("Available strategies:");
        if !ru_strategies.is_empty() {
            println!("\nRussian Federation strategies:");
            for strategy in &ru_strategies {
                println!("  - {} ({}): {}", strategy.name, strategy.strategy_type, strategy.description);
            }
        }
        
        if !strategies.is_empty() {
            println!("\nAll available strategies:");
            for strategy in &strategies {
                println!("  - {} ({}): {}", strategy.name, strategy.strategy_type, strategy.description);
            }
        }
        
        println!("\nUse 'vampirat-anti-dpi install <strategy-name>' to install a strategy");
        Ok(())
    } else {
        // Install specified strategies
        let mut installed = 0;
        
        for strategy_name in &args.strategies {
            match repo.get(strategy_name) {
                Some(strategy) => {
                    println!("Installing strategy: {}", strategy.name);
                    
                    // Apply strategy to zapret2
                    if let Some(targets) = &strategy.targets {
                        match zapret::ZapretManager::apply_strategy(strategy.name.as_str(), targets) {
                            Ok(_) => {
                                println!("Strategy '{}' applied to {:?} targets", strategy.name, targets.len());
                            }
                            Err(e) => {
                                tracing::warn!("Failed to apply strategy: {}", e);
                            }
                        }
                    }
                    
                    installed += 1;
                }
                None => {
                    tracing::warn!("Strategy not found: {}", strategy_name);
                }
            }
        }
        
        if installed > 0 {
            println!("\nInstalled {} strategy/strategies", installed);
        } else {
            println!("\nNo strategies installed");
        }
        
        Ok(())
    }
}

/// Execute the uninstall command
pub async fn uninstall(args: UninstallArgs) -> Result<()> {
    tracing::info!("Uninstalling strategies: {:?}", args.strategies);
    tracing::info!("Options: purge={}, no_remove_zapret={}", args.purge, args.no_remove_zapret);
    Ok(())
}

/// Execute the run command
pub async fn run(args: RunArgs) -> Result<()> {
    tracing::info!("Running strategy: {:?}", args.strategy);
    tracing::info!("Targets: {:?}", args.targets);
    
    // Load strategy repository
    let mut repo = strategies::Repository::new();
    repo.load_local().context("Failed to load strategy repository")?;
    
    if args.strategy.is_none() || args.strategy.as_ref().map(|s| s.as_str()) == Some("all") {
        // Run all strategies against targets
        println!("Running all available strategies against: {:?}", args.targets);
        
        let strategies = repo.discover()?;
        let mut success = 0;
        let mut failed = 0;
        
        for strategy in &strategies {
            print!("Testing {}... ", strategy.name);
            
            match repo.test(strategy, &args.targets.iter().map(|t| strategies::Target::new(t)).collect::<Vec<_>>()).await {
                Ok(result) => {
                    if result.success_rate > 0.5 {
                        println!("✅ SUCCESS ({:.0}% rate)", result.success_rate * 100.0);
                        success += 1;
                    } else {
                        println!("❌ FAILED");
                        failed += 1;
                    }
                }
                Err(e) => {
                    println!("❌ ERROR: {}", e);
                    failed += 1;
                }
            }
        }
        
        println!("\nResults: {} passed, {} failed", success, failed);
        Ok(())
    } else {
        // Run specific strategy
        if let Some(strategy_name) = &args.strategy {
            match repo.get(strategy_name) {
                Some(strategy) => {
                    println!("Running strategy: {}", strategy.name);
                    println!("Targets: {:?}", args.targets);
                    println!("Timeout: {}s", args.timeout);
                    
                    let targets: Vec<strategies::Target> = args.targets
                        .iter()
                        .map(|t| strategies::Target::new(t))
                        .collect();
                    
                    match repo.test(strategy, &targets).await {
                        Ok(result) => {
                            if result.success_rate > 0.5 {
                                println!("\n✅ Strategy '{}' succeeded ({}% rate)", strategy.name, (result.success_rate * 100.0).round());
                            } else {
                                println!("\n❌ Strategy '{}' failed ({}% rate)", strategy.name, (result.success_rate * 100.0).round());
                            }
                            
                            if args.json {
                                let json = serde_json::to_string_pretty(&result)
                                    .unwrap_or_else(|_| "Error serializing result".to_string());
                                println!("{}", json);
                            }
                        }
                        Err(e) => {
                            tracing::error!("Failed to run strategy: {}", e);
                            println!("\n❌ Error: {}", e);
                        }
                    }
                }
                None => {
                    tracing::error!("Strategy not found: {}", strategy_name);
                    println!("Strategy '{}' not found", strategy_name);
                    
                    // Suggest available strategies
                    println!("\nAvailable strategies:");
                    for strategy in repo.discover()? {
                        println!("  - {}", strategy.name);
                    }
                }
            }
        }
        Ok(())
    }
}

/// Execute the select command
pub async fn select(args: SelectArgs) -> Result<()> {
    tracing::info!("Selecting strategies");
    
    match args.operation {
        SelectOperation::List => {
            // Show active strategies
            match zapret::ZapretManager::get_active_strategies() {
                Ok(strategies) => {
                    if strategies.is_empty() {
                        println!("No strategies currently active");
                    } else {
                        println!("Active strategies:");
                        for (name, info) in strategies {
                            println!("  - {} ({}): {}", name, info.strategy_type, info.description);
                        }
                    }
                    Ok(())
                }
                Err(e) => {
                    tracing::error!("Failed to get active strategies: {}", e);
                    Ok(())
                }
            }
        }
        SelectOperation::Add { name } => {
            // Add strategy to active list
            let mut repo = strategies::Repository::new();
            repo.load_local().context("Failed to load strategy repository")?;
            
            match repo.get(&name) {
                Some(strategy) => {
                    match zapret::ZapretManager::activate_strategy(&strategy) {
                        Ok(_) => {
                            println!("Strategy '{}' added to active list", strategy.name);
                            Ok(())
                        }
                        Err(e) => {
                            tracing::error!("Failed to activate strategy: {}", e);
                            Ok(())
                        }
                    }
                }
                None => {
                    tracing::error!("Strategy not found: {}", name);
                    println!("Strategy '{}' not found", name);
                    Ok(())
                }
            }
        }
        SelectOperation::Remove { name } => {
            // Remove strategy from active list
            match zapret::ZapretManager::deactivate_strategy(&name) {
                Ok(_) => {
                    println!("Strategy '{}' removed from active list", name);
                    Ok(())
                }
                Err(e) => {
                    tracing::error!("Failed to remove strategy: {}", e);
                    Ok(())
                }
            }
        }
        SelectOperation::Set { names } => {
            // Set specific strategies as active
            let mut repo = strategies::Repository::new();
            repo.load_local().context("Failed to load strategy repository")?;
            
            let mut activated = 0;
            for name in &names {
                if let Some(strategy) = repo.get(name) {
                    match zapret::ZapretManager::activate_strategy(strategy) {
                        Ok(_) => activated += 1,
                        Err(e) => tracing::warn!("Failed to activate {}: {}", name, e),
                    }
                }
            }
            
            println!("Set {} strategy/strategies as active", activated);
            Ok(())
        }
        SelectOperation::All => {
            // Activate all strategies
            let mut repo = strategies::Repository::new();
            repo.load_local().context("Failed to load strategy repository")?;
            
            let strategies = repo.discover()?;
            let mut activated = 0;
            
            for strategy in &strategies {
                match zapret::ZapretManager::activate_strategy(strategy) {
                    Ok(_) => activated += 1,
                    Err(_) => {}
                }
            }
            
            println!("Activated {} strategy/strategies", activated);
            Ok(())
        }
        SelectOperation::Status => {
            // Show detailed status
            match zapret::ZapretManager::get_active_strategies() {
                Ok(strategies) => {
                    println!("Active Strategy Status");
                    println!("======================\n");
                    
                    for (name, info) in strategies {
                        println!("Strategy: {}", name);
                        println!("  Type: {}", info.strategy_type);
                        println!("  Description: {}", info.description);
                        println!("  Targets: {}", info.targets);
                        println!("  Status: Active");
                        println!();
                    }
                    Ok(())
                }
                Err(e) => {
                    tracing::error!("Failed to get status: {}", e);
                    Ok(())
                }
            }
        }
    }
}

/// Execute the list command
pub fn list(args: ListArgs) -> Result<()> {
    tracing::info!("Listing strategies");
    
    // Load strategy repository
    let mut repo = strategies::Repository::new();
    repo.load_local().context("Failed to load strategy repository")?;
    
    let all_strategies = repo.discover()?;
    
    if args.verbose {
        // Show detailed list
        println!("Available strategies:");
        for strategy in &all_strategies {
            let tags = if !strategy.tags.is_empty() {
                format!("\n  Tags: {}", strategy.tags.join(", "))
            } else {
                String::new()
            };
            
            let region = if let Some(ref r) = strategy.region {
                format!("\n  Region: {}", r)
            } else {
                String::new()
            };
            
            let targets = if let Some(ref t) = strategy.targets {
                format!("\n  Targets: {}", t.join(", "))
            } else {
                String::new()
            };
            
            println!("  {} ({}) {}{}", 
                     strategy.name, 
                     strategy.strategy_type, 
                     strategy.description,
                     tags);
            println!("{}{}", region, targets);
        }
    } else if args.available {
        // Show only available strategies
        let available = repo.filter_by_type(strategies::StrategyType::Mixed);
        println!("Mixed protocol strategies:");
        for strategy in available {
            println!("  - {} - {}", strategy.name, strategy.description);
        }
    } else if args.installed {
        // In installed mode, show applied strategies (placeholder)
        println!("Installed strategies (placeholder - use 'zapret get-profile')");
        match zapret::ZapretManager::get_profile() {
            Ok(profile) => println!("  Current profile: {}", profile),
            Err(e) => println!("  Error: {}", e),
        }
    } else {
        // Show RU strategies first, then all others
        let ru_strategies = repo.filter_ru();
        
        if !ru_strategies.is_empty() {
            println!("Russian Federation strategies:");
            for strategy in &ru_strategies {
                println!("  - {} ({}) {}", 
                          strategy.name, 
                          strategy.strategy_type, 
                          strategy.description);
            }
        }
        
        if all_strategies.len() > ru_strategies.len() {
            println!("\nAll available strategies ({}):", all_strategies.len());
            for strategy in &all_strategies {
                if !ru_strategies.iter().any(|s| s.name == strategy.name) {
                    println!("  - {} ({}) {}", 
                              strategy.name, 
                              strategy.strategy_type, 
                              strategy.description);
                }
            }
        }
    }
    
    Ok(())
}

/// Execute the search command
pub async fn search(args: SearchArgs) -> Result<()> {
    tracing::info!("Searching for: {}", args.query);
    
    // Load strategy repository
    let mut local_repo = strategies::Repository::new();
    local_repo.load_local().context("Failed to load strategy repository")?;
    
    // Search in all strategies
    let results = local_repo.search(&args.query);
    
    // Filter by type if specified
    if let Some(type_str) = &args.type_ {
        let strategy_type = type_str.parse::<strategies::StrategyType>()
            .unwrap_or(strategies::StrategyType::Mixed);
        
        let filtered: Vec<&strategies::Strategy> = results.iter()
            .filter(|s| s.strategy_type == strategy_type)
            .copied()
            .collect();
        
        if !filtered.is_empty() {
            // Print filtered results
            let count = std::cmp::min(filtered.len(), args.limit);
            println!("Found {} strategy/strategies:", count);
            for strategy in filtered.iter().take(count) {
                let tags = if !strategy.tags.is_empty() {
                    format!(" [{}]", strategy.tags.join(", "))
                } else {
                    String::new()
                };
                println!("  - {} ({}){}: {}", 
                          strategy.name, 
                          strategy.strategy_type, 
                          tags, 
                          strategy.description);
            }
        } else {
            println!("No matching strategies found for type");
        }
    } else {
        // Show results
        let count = std::cmp::min(results.len(), args.limit);
        if count == 0 {
            println!("No strategies found matching: {}", args.query);
            return Ok(());
        }
        
        println!("Found {} strategy/strategies:", count);
        for strategy in results.iter().take(count) {
            let tags = if !strategy.tags.is_empty() {
                format!(" [{}]", strategy.tags.join(", "))
            } else {
                String::new()
            };
            
            println!("  - {} ({}){}: {}", 
                      strategy.name, 
                      strategy.strategy_type, 
                      tags, 
                      strategy.description);
        }
    }
    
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

/// Execute the zapret command
pub async fn zapret(args: ZapretArgs) -> Result<()> {
    match args.command {
        ZapretCommand::Install => {
            tracing::info!("Installing zapret2");
            match crate::zapret::ZapretManager::install() {
                Ok(msg) => {
                    println!("{}", msg);
                    Ok(())
                }
                Err(e) => {
                    tracing::error!("Failed to install zapret2: {}", e);
                    Err(e)
                }
            }
        }
        ZapretCommand::Remove => {
            tracing::info!("Removing zapret2");
            match crate::zapret::ZapretManager::remove() {
                Ok(msg) => {
                    println!("{}", msg);
                    Ok(())
                }
                Err(e) => {
                    tracing::error!("Failed to remove zapret2: {}", e);
                    Err(e)
                }
            }
        }
        ZapretCommand::Start => {
            tracing::info!("Starting zapret2");
            match crate::zapret::ZapretManager::start().await {
                Ok(_) => {
                    println!("zapret2 started successfully");
                    Ok(())
                }
                Err(e) => {
                    tracing::error!("Failed to start zapret2: {}", e);
                    Err(e)
                }
            }
        }
        ZapretCommand::Stop => {
            tracing::info!("Stopping zapret2");
            match crate::zapret::ZapretManager::stop().await {
                Ok(_) => {
                    println!("zapret2 stopped");
                    Ok(())
                }
                Err(e) => {
                    tracing::error!("Failed to stop zapret2: {}", e);
                    Err(e)
                }
            }
        }
        ZapretCommand::Restart => {
            tracing::info!("Restarting zapret2");
            match crate::zapret::ZapretManager::stop().await {
                Ok(_) => {
                    match crate::zapret::ZapretManager::start().await {
                        Ok(_) => {
                            println!("zapret2 restarted");
                            Ok(())
                        }
                        Err(e) => {
                            tracing::error!("Failed to start zapret2: {}", e);
                            Err(e)
                        }
                    }
                }
                Err(e) => {
                    tracing::error!("Failed to stop zapret2: {}", e);
                    Err(e)
                }
            }
        }
        ZapretCommand::Reload => {
            tracing::info!("Reloading zapret2");
            match crate::zapret::ZapretManager::reload().await {
                Ok(_) => {
                    println!("zapret2 configuration reloaded");
                    Ok(())
                }
                Err(e) => {
                    tracing::error!("Failed to reload zapret2: {}", e);
                    Err(e)
                }
            }
        }
        ZapretCommand::Status => {
            tracing::info!("Getting zapret2 status");
            match crate::zapret::ZapretManager::status() {
                Ok(status) => {
                    println!("zapret2 status:\n{}", status);
                    Ok(())
                }
                Err(e) => {
                    tracing::error!("Failed to get zapret2 status: {}", e);
                    Err(e)
                }
            }
        }
        ZapretCommand::Profiles => {
            tracing::info!("Listing zapret2 profiles");
            match crate::zapret::ZapretManager::list_profiles() {
                Ok(profiles) => {
                    println!("Available profiles:");
                    for profile in profiles {
                        println!("  - {}", profile);
                    }
                    Ok(())
                }
                Err(e) => {
                    tracing::error!("Failed to list profiles: {}", e);
                    Err(e)
                }
            }
        }
        ZapretCommand::SetProfile { name } => {
            tracing::info!("Setting profile to: {}", name);
            match crate::zapret::ZapretManager::set_profile(&name) {
                Ok(_) => {
                    println!("Profile set to: {}", name);
                    Ok(())
                }
                Err(e) => {
                    tracing::error!("Failed to set profile: {}", e);
                    Err(e)
                }
            }
        }
        ZapretCommand::GetProfile => {
            tracing::info!("Getting active profile");
            match crate::zapret::ZapretManager::get_profile() {
                Ok(profile) => {
                    println!("Active profile: {}", profile);
                    Ok(())
                }
                Err(e) => {
                    tracing::error!("Failed to get active profile: {}", e);
                    Err(e)
                }
            }
        }
        ZapretCommand::ApplyStrategy { name, targets } => {
            tracing::info!("Applying strategy: {} to targets: {:?}", name, targets);
            match crate::zapret::ZapretManager::apply_strategy(&name, &targets) {
                Ok(_) => {
                    println!("Strategy {} applied to {:?}", name, targets);
                    Ok(())
                }
                Err(e) => {
                    tracing::error!("Failed to apply strategy: {}", e);
                    Err(e)
                }
            }
        }
    }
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
