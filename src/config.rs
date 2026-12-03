//! Configuration management for vampirat-anti-dpi
//!
//! Handles loading, saving, and validating configuration files.
//! Supports multiple configuration sources with priority order:
//! 1. Command-line arguments
//! 2. Environment variables
//! 3. User configuration file
//! 4. System-wide configuration
//! 5. Default values

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

/// Main configuration structure
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Config {
    /// General settings
    pub general: GeneralConfig,
    
    /// Zapret2 settings
    pub zapret: ZapretConfig,
    
    /// Strategy repository settings
    pub repository: RepositoryConfig,
    
    /// Logging settings
    pub logging: LoggingConfig,
    
    /// Platform-specific settings
    pub platform: PlatformConfig,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            general: GeneralConfig::default(),
            zapret: ZapretConfig::default(),
            repository: RepositoryConfig::default(),
            logging: LoggingConfig::default(),
            platform: PlatformConfig::default(),
        }
    }
}

impl Config {
    /// Load configuration from file
    pub fn load(path: &Path) -> Result<Self> {
        let content = fs::read_to_string(path)
            .with_context(|| format!("Failed to read config file: {}", path.display()))?;
        
        let mut config: Config = serde_json::from_str(&content)
            .with_context(|| format!("Failed to parse config file: {}", path.display()))?;
        
        // Override with environment variables
        config = Self::apply_env_vars(config);
        
        Ok(config)
    }

    /// Save configuration to file
    pub fn save(&self, path: &Path) -> Result<()> {
        let content = serde_json::to_string_pretty(self)
            .context("Failed to serialize configuration")?;
        
        fs::write(path, content)
            .with_context(|| format!("Failed to write config file: {}", path.display()))?;
        
        Ok(())
    }

    /// Get user config path
    pub fn user_config_path() -> PathBuf {
        let home = dirs::home_dir().expect("Unable to determine home directory");
        home.join(".config").join("vampirat-anti-dpi").join("config.json")
    }

    /// Get system config path
    pub fn system_config_path() -> PathBuf {
        PathBuf::from("/etc/vampirat-anti-dpi/config.json")
    }

    /// Apply environment variable overrides
    fn apply_env_vars(mut self) -> Self {
        // General settings
        if let Ok(value) = std::env::var("VAMPIRAT_ANTI_DPI_LOG_LEVEL") {
            self.logging.level = value;
        }
        
        if let Ok(value) = std::env::var("VAMPIRAT_ANTI_DPI_CONFIG") {
            // Override config path
        }
        
        // Zapret settings
        if let Ok(value) = std::env::var("VAMPIRAT_ANTI_DPI_ZAPRET_PATH") {
            self.zapret.path = Some(value);
        }
        
        // Repository settings
        if let Ok(value) = std::env::var("VAMPIRAT_ANTI_DPI_REPOSITORY") {
            self.repository.url = value;
        }
        
        self
    }
}

/// General configuration settings
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct GeneralConfig {
    /// Default log level
    pub log_level: String,
    
    /// Whether to show progress bars
    pub show_progress: bool,
    
    /// Whether to use colors in output
    pub colors: bool,
    
    /// Timeout for network operations (seconds)
    pub timeout: u64,
}

impl Default for GeneralConfig {
    fn default() -> Self {
        Self {
            log_level: "info".to_string(),
            show_progress: true,
            colors: true,
            timeout: 30,
        }
    }
}

/// Zapret2 configuration settings
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct ZapretConfig {
    /// Path to zapret2 installation
    pub path: Option<String>,
    
    /// Profile name to use
    pub profile: String,
    
    /// Whether to use nfqws2
    pub use_nfqws2: bool,
    
    /// User ID to run as (dropped after init)
    pub user_id: Option<u32>,
    
    /// Group ID to run as
    pub group_id: Option<u32>,
    
    /// Debug mode
    pub debug: bool,
    
    /// Debug log file
    pub debug_file: Option<String>,
}

impl Default for ZapretConfig {
    fn default() -> Self {
        Self {
            path: None,
            profile: "default".to_string(),
            use_nfqws2: true,
            user_id: Some(0x7FFFFFFF),
            group_id: None,
            debug: false,
            debug_file: None,
        }
    }
}

/// Repository configuration settings
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct RepositoryConfig {
    /// Repository URL
    pub url: String,
    
    /// Whether to check for updates
    pub check_updates: bool,
    
    /// Cache directory
    pub cache_dir: Option<String>,
    
    /// Max parallel downloads
    pub max_parallel: u32,
}

impl Default for RepositoryConfig {
    fn default() -> Self {
        Self {
            url: "https://api.example.com/v1/strategies".to_string(),
            check_updates: true,
            cache_dir: None,
            max_parallel: 4,
        }
    }
}

/// Logging configuration settings
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct LoggingConfig {
    /// Log level (trace, debug, info, warn, error)
    pub level: String,
    
    /// Log format (text, json, compact)
    pub format: String,
    
    /// Log file path
    pub file: Option<String>,
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            level: "info".to_string(),
            format: "text".to_string(),
            file: None,
        }
    }
}

/// Platform-specific configuration settings
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct PlatformConfig {
    /// Detected OS
    pub os: OsType,
    
    /// Detected architecture
    pub arch: Architecture,
    
    /// Whether running in WSL
    pub wsl: bool,
    
    /// Custom settings per platform
    pub custom: serde_json::Value,
}

impl Default for PlatformConfig {
    fn default() -> Self {
        Self {
            os: OsType::default(),
            arch: Architecture::default(),
            wsl: false,
            custom: serde_json::Value::Null,
        }
    }
}

/// Operating system type
#[derive(Clone, Copy, Debug, Serialize, Deserialize, Default)]
pub enum OsType {
    #[default]
    Unknown,
    Linux,
    Darwin,
    Windows,
    FreeBSD,
    OpenBSD,
    NetBSD,
}

impl OsType {
    /// Detect OS type from current platform
    pub fn detect() -> Self {
        if cfg!(target_os = "linux") {
            // Check for WSL
            if cfg!(target_arch = "x86_64") || cfg!(target_arch = "aarch64") {
                OsType::Linux
            } else {
                OsType::Unknown
            }
        } else if cfg!(target_os = "windows") {
            OsType::Windows
        } else if cfg!(target_os = "freebsd") {
            OsType::FreeBSD
        } else if cfg!(target_os = "openbsd") {
            OsType::OpenBSD
        } else if cfg!(target_os = "netbsd") {
            OsType::NetBSD
        } else if cfg!(target_os = "macos") {
            OsType::Darwin
        } else {
            OsType::Unknown
        }
    }
}

/// CPU architecture
#[derive(Clone, Copy, Debug, Serialize, Deserialize, Default)]
pub enum Architecture {
    #[default]
    Unknown,
    X86_64,
    Aarch64,
    Arm,
    Riscv64,
}

impl Architecture {
    /// Detect architecture from current platform
    pub fn detect() -> Self {
        if cfg!(target_arch = "x86_64") {
            Architecture::X86_64
        } else if cfg!(target_arch = "aarch64") {
            Architecture::Aarch64
        } else if cfg!(target_arch = "arm") {
            Architecture::Arm
        } else if cfg!(target_arch = "riscv64") {
            Architecture::Riscv64
        } else {
            Architecture::Unknown
        }
    }
}

/// Check if the current platform supports yay package manager
pub fn is_arch_linux() -> bool {
    matches!(OsType::detect(), OsType::Linux) && Path::new("/etc/arch-release").exists()
}

/// Check if yay is available
pub fn yay_available() -> bool {
    is_arch_linux() && which::which("yay").is_ok()
}

/// Check if pacman is available
pub fn pacman_available() -> bool {
    which::which("pacman").is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = Config::default();
        assert_eq!(config.general.log_level, "info");
        assert_eq!(config.zapret.profile, "default");
        assert_eq!(config.repository.check_updates, true);
    }

    #[test]
    fn test_os_detection() {
        let os = OsType::detect();
        match std::env::consts::OS {
            "linux" => assert_eq!(os, OsType::Linux),
            "windows" => assert_eq!(os, OsType::Windows),
            "macos" => assert_eq!(os, OsType::Darwin),
            "freebsd" => assert_eq!(os, OsType::FreeBSD),
            _ => assert_eq!(os, OsType::Unknown),
        }
    }
}
