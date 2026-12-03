//! Zapret2 integration module
//!
//! Provides management and control for zapret2 DPI evasion tool.
//! Handles installation, configuration, lifecycle management, and active strategy tracking.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use tracing::{debug, info, warn, error};

use crate::common;
use crate::config;

/// StrategyInfo - information about an active strategy
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StrategyInfo {
    /// Strategy name
    pub name: String,
    
    /// Strategy type
    pub strategy_type: String,
    
    /// Description
    pub description: String,
    
    /// Number of targets
    pub targets: usize,
    
    /// Status (active/inactive)
    pub status: String,
}

impl StrategyInfo {
    /// Create a new strategy info
    pub fn new(name: &str, strategy_type: &str, description: &str, targets: usize) -> Self {
        Self {
            name: name.to_string(),
            strategy_type: strategy_type.to_string(),
            description: description.to_string(),
            targets,
            status: "Active".to_string(),
        }
    }
}

/// Get the path to active strategies file
fn get_active_strategies_path() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("~/.config"))
        .join("vampirat-anti-dpi")
        .join("active_strategies.json")
}

/// Load active strategies from file
fn load_active_strategies() -> Result<HashMap<String, StrategyInfo>> {
    let path = get_active_strategies_path();
    
    if !path.exists() {
        return Ok(HashMap::new());
    }
    
    let content = fs::read_to_string(&path)
        .context("Failed to read active strategies file")?;
    
    let strategies: HashMap<String, StrategyInfo> = serde_json::from_str(&content)
        .context("Failed to parse active strategies")?;
    
    Ok(strategies)
}

/// Save active strategies to file
fn save_active_strategies(strategies: &HashMap<String, StrategyInfo>) -> Result<()> {
    let path = get_active_strategies_path();
    
    // Ensure parent directory exists
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).ok();
    }
    
    let content = serde_json::to_string_pretty(strategies)
        .context("Failed to serialize active strategies")?;
    
    fs::write(&path, content)
        .context("Failed to write active strategies file")?;
    
    Ok(())
}

pub struct ZapretManager {
    /// Configuration
    config: config::Config,
    
    /// Whether system uses systemd
    uses_systemd: bool,
    
    /// Whether zapret2 is installed
    installed: bool,
    
    /// Current profile name
    current_profile: String,
}

impl ZapretManager {
    /// Initialize zapret manager
    pub fn initialize(config: &config::Config) -> Result<Self> {
        info!("Initializing ZapretManager");
        
        Ok(Self {
            config: config.clone(),
            uses_systemd: Self::check_systemd(),
            installed: Self::check_installed(),
            current_profile: "default".to_string(),
        })
    }

    /// Check if system uses systemd
    fn check_systemd() -> bool {
        Path::new("/run/systemd/system").exists()
    }

    /// Check if zapret2 is installed
    fn check_installed() -> bool {
        // Check common locations
        let candidates = [
            "/usr/local/bin/zapret2",
            "/usr/bin/zapret2",
            "/opt/zapret2/bin/zapret2",
            "/usr/bin/blockcheck2",
        ];

        for candidate in &candidates {
            if Path::new(candidate).exists() {
                debug!("Found zapret2 at: {}", candidate);
                return true;
            }
        }

        // Check PATH
        if let Ok(path) = std::env::var("PATH") {
            for dir in path.split(':') {
                let p = PathBuf::from(dir).join("zapret2");
                if p.exists() {
                    debug!("Found zapret2 in PATH: {:?}", p);
                    return true;
                }
            }
        }

        false
    }

    /// Check if zapret2 is installed
    pub fn is_installed(&self) -> bool {
        self.installed
    }

    /// Get zapret2 version
    pub fn version() -> Result<String> {
        let output = Command::new("zapret2")
            .arg("--version")
            .output()
            .context("Failed to execute zapret2 --version")?;

        if output.status.success() {
            let version = String::from_utf8_lossy(&output.stdout);
            Ok(version.trim().to_string())
        } else {
            Err(anyhow::anyhow!("Failed to get zapret2 version"))
        }
    }

    /// Start zapret2 service
    pub async fn start() -> Result<()> {
        info!("Starting zapret2");
        
        if !Self::check_installed() {
            return Err(anyhow::anyhow!("zapret2 is not installed. Please install it first."));
        }

        if Self::check_systemd() {
            // Use systemctl
            let status = Command::new("sudo")
                .args(&["systemctl", "start", "zapret2.service"])
                .status()
                .context("Failed to start zapret2 via systemctl")?;
            
            if !status.success() {
                return Err(anyhow::anyhow!("Failed to start zapret2 service"));
            }
        } else {
            // Try direct execution (for testing)
            info!("Systemd not detected, attempting direct execution");
            // Note: Direct execution requires root privileges
            let status = Command::new("sudo")
                .args(&["zapret2", "start"])
                .status()
                .context("Failed to start zapret2 directly")?;
            
            if !status.success() {
                warn!("Direct execution failed, service may not have started");
            }
        }

        info!("zapret2 started successfully");
        Ok(())
    }

    /// Stop zapret2 service
    pub async fn stop() -> Result<()> {
        info!("Stopping zapret2");
        
        if Self::check_systemd() {
            let status = Command::new("sudo")
                .args(&["systemctl", "stop", "zapret2.service"])
                .status()
                .context("Failed to stop zapret2 via systemctl")?;
            
            if !status.success() {
                return Err(anyhow::anyhow!("Failed to stop zapret2 service"));
            }
        } else {
            let status = Command::new("sudo")
                .args(&["zapret2", "stop"])
                .status()
                .context("Failed to stop zapret2 directly")?;
            
            if !status.success() {
                warn!("Direct stop failed");
            }
        }

        info!("zapret2 stopped");
        Ok(())
    }

    /// Reload zapret2 configuration
    pub async fn reload() -> Result<()> {
        info!("Reloading zapret2 configuration");
        
        if Self::check_systemd() {
            let status = Command::new("sudo")
                .args(&["systemctl", "reload", "zapret2.service"])
                .status()
                .context("Failed to reload zapret2 via systemctl")?;
            
            if !status.success() {
                // Try reload as fallback
                let status = Command::new("sudo")
                    .args(&["systemctl", "restart", "zapret2.service"])
                    .status()
                    .context("Failed to restart zapret2")?;
                
                if !status.success() {
                    return Err(anyhow::anyhow!("Failed to reload zapret2 configuration"));
                }
            }
        } else {
            let status = Command::new("sudo")
                .args(&["killall", "-HUP", "zapret2"])
                .status()
                .context("Failed to send HUP signal")?;
            
            if !status.success() {
                warn!("Failed to reload zapret2 configuration");
            }
        }

        info!("zapret2 configuration reloaded");
        Ok(())
    }

    /// Check service status
    pub fn status() -> Result<String> {
        if !Self::check_installed() {
            return Ok("zapret2 is not installed".to_string());
        }

        if Self::check_systemd() {
            let output = Command::new("systemctl")
                .args(&["status", "zapret2.service", "--no-pager"])
                .output()
                .context("Failed to get service status")?;
            
            let stdout = String::from_utf8_lossy(&output.stdout);
            Ok(stdout.lines().take(5).map(|l| l.trim()).filter(|l| !l.is_empty()).collect::<Vec<_>>().join("\n"))
        } else {
            Ok("Systemd not detected, status information limited".to_string())
        }
    }

    /// Install zapret2
    pub fn install() -> Result<String> {
        info!("Installing zapret2");
        
        // Check for package manager
        if common::pacman_available() {
            // First check if yay is available and try it first
            if common::yay_available() {
                info!("Using yay to install zapret2 from AUR");
                let output = Command::new("yay")
                    .args(&["-S", "--noconfirm", "zapret2"])
                    .output()
                    .context("Failed to run yay install")?;
                
                if output.status.success() {
                    info!("zapret2 installed successfully via yay");
                    Ok("zapret2 installed via yay (AUR)".to_string())
                } else {
                    // Try official repos as fallback
                    warn!("yay AUR install failed, trying pacman");
                    let output = Command::new("sudo")
                        .args(&["pacman", "-S", "--noconfirm", "zapret2"])
                        .output()
                        .context("Failed to run pacman install")?;
                    
                    if output.status.success() {
                        info!("zapret2 installed successfully via pacman");
                        Ok("zapret2 installed via pacman".to_string())
                    } else {
                        // Manual installation required
                        Err(anyhow::anyhow!("Could not install zapret2 via pacman or yay. Please install manually from https://github.com/bol-van/zapret2"))
                    }
                }
            } else {
                // No yay, try pacman
                info!("Using pacman to install zapret2");
                
                let output = Command::new("sudo")
                    .args(&["pacman", "-S", "--noconfirm", "zapret2"])
                    .output()
                    .context("Failed to run pacman install")?;
                
                if output.status.success() {
                    info!("zapret2 installed successfully via pacman");
                    Ok("zapret2 installed via pacman".to_string())
                } else {
                    Err(anyhow::anyhow!("Package not found in pacman repositories. Install yay and try again, or install manually from https://github.com/bol-van/zapret2"))
                }
            }
        } else if common::yay_available() {
            // Only yay available (not Arch)
            info!("Using yay to install zapret2 from AUR");
            let output = Command::new("yay")
                .args(&["-S", "--noconfirm", "zapret2"])
                .output()
                .context("Failed to run yay install")?;
            
            if output.status.success() {
                info!("zapret2 installed successfully via yay");
                Ok("zapret2 installed via yay (AUR)".to_string())
            } else {
                Err(anyhow::anyhow!("Failed to install zapret2 from AUR. Please install manually from https://github.com/bol-van/zapret2"))
            }
        } else {
            Err(anyhow::anyhow!("No package manager found. Please install zapret2 manually from https://github.com/bol-van/zapret2"))
        }
    }

    /// Remove zapret2
    pub fn remove() -> Result<String> {
        info!("Removing zapret2");
        
        if common::pacman_available() {
            let status = Command::new("sudo")
                .args(&["pacman", "-R", "zapret2"])
                .status()
                .context("Failed to remove zapret2 via pacman")?;
            
            if status.success() {
                info!("zapret2 removed via pacman");
                Ok("zapret2 removed via pacman".to_string())
            } else {
                Err(anyhow::anyhow!("Failed to remove zapret2"))
            }
        } else if common::yay_available() {
            let status = Command::new("yay")
                .args(&["-R", "zapret2"])
                .status()
                .context("Failed to remove zapret2 via yay")?;
            
            if status.success() {
                info!("zapret2 removed via yay");
                Ok("zapret2 removed via yay".to_string())
            } else {
                Err(anyhow::anyhow!("Failed to remove zapret2"))
            }
        } else {
            Err(anyhow::anyhow!("No package manager found"))
        }
    }

    /// Get list of available zapret2 profiles
    pub fn list_profiles() -> Result<Vec<String>> {
        debug!("Listing zapret2 profiles");
        
        let mut profiles = vec!["default".to_string()];
        
        // Try to read profile files if they exist
        let profile_paths = [
            Path::new("/etc/zapret2/profiles"),
            Path::new("/opt/zapret2/profiles"),
        ];
        
        for path in &profile_paths {
            if path.exists() {
                let entries = fs::read_dir(path)
                    .context("Failed to read profile directory")?;
                
                for entry in entries {
                    let entry = entry.context("Failed to read directory entry")?;
                    let file_name = entry.file_name();
                    let name = file_name.to_string_lossy();
                    
                    if name.starts_with("profile") {
                        let name = name.strip_prefix("profile").unwrap_or("");
                        let name = name.trim_start_matches('-').trim();
                        if !name.is_empty() {
                            profiles.push(name.to_string());
                        }
                    }
                }
            }
        }
        
        Ok(profiles)
    }

    /// Set active profile
    pub fn set_profile(profile: &str) -> Result<()> {
        info!("Setting profile: {}", profile);
        
        // Create/update configuration file
        let config_path = Path::new("/etc/zapret2/config");
        
        if let Some(parent) = config_path.parent() {
            if let Err(e) = fs::create_dir_all(parent) {
                warn!("Failed to create config directory: {}", e);
            }
        }
        
        let content = format!("# Profile configuration\nPROFILE=\"{}\"\n", profile);
        
        if let Ok(mut file) = fs::File::create(config_path) {
            file.write_all(content.as_bytes())
                .context("Failed to write config file")?;
            info!("Profile set to: {}", profile);
        } else {
            // Try to write as root
            warn!("Need root permissions to write config file");
        }
        
        Ok(())
    }

    /// Get active profile
    pub fn get_profile() -> Result<String> {
        info!("Getting active profile");
        
        // Try common config locations
        let config_paths = [
            "/etc/zapret2/config",
            "/opt/zapret2/config",
        ];
        
        for config_path in &config_paths {
            if Path::new(config_path).exists() {
                let content = fs::read_to_string(config_path)
                    .context("Failed to read config file")?;
                
                if let Some(line) = content.lines().find(|l| l.starts_with("PROFILE=")) {
                    let profile = line.strip_prefix("PROFILE=").unwrap_or("");
                    return Ok(profile.trim().to_string());
                }
            }
        }
        
        // Return default if not found
        Ok("default".to_string())
    }

    /// Apply a strategy to zapret2
    pub fn apply_strategy(strategy: &str, targets: &[String]) -> Result<()> {
        info!("Applying strategy: {}", strategy);
        
        // Get current profile
        let profile = Self::get_profile()?;
        
        // Create strategy config
        let strategy_config = format!(
            "strategies={{\n    \"{}\": {{\n        targets: [\"{}\"]\n    }}\n}}",
            strategy,
            targets.join("\", \"")
        );
        
        let config_path = Path::new("/etc/zapret2/strategies.json");
        
        if let Some(parent) = config_path.parent() {
            if let Err(e) = fs::create_dir_all(parent) {
                warn!("Failed to create config directory: {}", e);
            }
        }
        
        if let Ok(mut file) = fs::File::create(config_path) {
            file.write_all(strategy_config.as_bytes())
                .context("Failed to write strategy config")?;
            info!("Strategy {} applied to profile {}", strategy, profile);
        } else {
            warn!("Need root permissions to write strategy config");
        }
        
        Ok(())
    }
}

/// Profile structure for zapret2
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Profile {
    /// Profile name
    pub name: String,
    
    /// Profile description
    pub description: Option<String>,
    
    /// Strategy to use
    pub strategy: String,
    
    /// Filter settings
    pub filters: Vec<Filter>,
    
    /// Timeout settings
    pub timeouts: Timeouts,
}

impl Default for Profile {
    fn default() -> Self {
        Self {
            name: "default".to_string(),
            description: None,
            strategy: "default".to_string(),
            filters: Vec::new(),
            timeouts: Timeouts::default(),
        }
    }
}

/// Profile filter settings
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Filter {
    /// Type of filter
    pub r#type: String,
    
    /// Filter name
    pub name: String,
    
    /// Pattern or value
    pub pattern: Option<String>,
}

/// Timeout settings for profiles
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Timeouts {
    /// Connection timeout in seconds
    pub connection: u64,
    
    /// Read timeout in seconds
    pub read: u64,
    
    /// Write timeout in seconds
    pub write: u64,
    
    /// Idle timeout in seconds
    pub idle: u64,
}

impl Default for Timeouts {
    fn default() -> Self {
        Self {
            connection: 30,
            read: 60,
            write: 60,
            idle: 300,
        }
    }
}

/// Manage active strategies
impl ZapretManager {
    /// Activate a strategy
    pub fn activate_strategy(strategy: &crate::strategies::Strategy) -> Result<()> {
        info!("Activating strategy: {}", strategy.name);
        
        let mut strategies = load_active_strategies().unwrap_or_else(|_| HashMap::new());
        
        let info = StrategyInfo::new(
            &strategy.name,
            &format!("{}", strategy.strategy_type),
            &strategy.description,
            strategy.targets.as_ref().map(|t| t.len()).unwrap_or(0),
        );
        
        // Add to active list
        strategies.insert(strategy.name.clone(), info);
        
        // Save to file
        save_active_strategies(&strategies)?;
        
        Ok(())
    }

    /// Deactivate a strategy
    pub fn deactivate_strategy(name: &str) -> Result<()> {
        info!("Deactivating strategy: {}", name);
        
        let mut strategies = load_active_strategies().unwrap_or_else(|_| HashMap::new());
        
        // Remove from active list
        strategies.remove(name);
        
        // Save to file
        save_active_strategies(&strategies)?;
        
        Ok(())
    }

    /// Get list of active strategies
    pub fn get_active_strategies() -> Result<HashMap<String, StrategyInfo>> {
        load_active_strategies().map_err(|e| anyhow::anyhow!("Failed to load active strategies: {}", e))
    }

    /// Get strategy by name
    pub fn get_active_strategy(name: &str) -> Option<StrategyInfo> {
        match load_active_strategies() {
            Ok(strategies) => strategies.get(name).cloned(),
            Err(_) => None,
        }
    }

    /// List all active strategy names
    pub fn list_active_strategies() -> Vec<String> {
        match load_active_strategies() {
            Ok(strategies) => strategies.keys().cloned().collect(),
            Err(_) => Vec::new(),
        }
    }
}

/// Check if any strategy is active
pub fn is_any_strategy_active() -> bool {
    match load_active_strategies() {
        Ok(strategies) => !strategies.is_empty(),
        Err(_) => false,
    }
}
