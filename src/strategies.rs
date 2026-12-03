//! Strategy management for vampirat-anti-dpi
//!
//! Handles discovery, testing, and management of anti-DPI strategies.
//! Inspired by pnpm's strategy discovery approach.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt;
use std::time::Duration;
use tracing::{debug, info, warn};

/// Strategy repository - manages all available strategies
pub struct Repository {
    /// Cached strategies
    strategies: Vec<Strategy>,
    
    /// Last update timestamp
    last_updated: Option<chrono::DateTime<chrono::Utc>>,
    
    /// Whether repository has been loaded
    loaded: bool,
}

impl Repository {
    /// Create a new strategy repository
    pub fn new() -> Self {
        Self {
            strategies: Vec::new(),
            last_updated: None,
            loaded: false,
        }
    }

    /// Load strategies from the repository
    pub async fn load(&mut self, _config: &super::config::Config) -> Result<()> {
        debug!("Loading strategies from repository");
        
        // TODO: Implement actual repository loading
        // This would typically fetch from an API or local cache
        
        self.loaded = true;
        self.last_updated = Some(chrono::Utc::now());
        
        Ok(())
    }

    /// Discover available strategies
    pub fn discover(&self) -> Result<Vec<Strategy>> {
        if !self.loaded {
            warn!("Repository not loaded");
        }
        Ok(self.strategies.clone())
    }

    /// Add a strategy to the repository
    pub fn add(&mut self, strategy: Strategy) {
        self.strategies.push(strategy);
    }

    /// Get a strategy by name
    pub fn get(&self, name: &str) -> Option<&Strategy> {
        self.strategies.iter().find(|s| s.name == name)
    }

    /// Get a strategy by name (mutable)
    pub fn get_mut(&mut self, name: &str) -> Option<&mut Strategy> {
        self.strategies.iter_mut().find(|s| s.name == name)
    }

    /// Remove a strategy by name
    pub fn remove(&mut self, name: &str) -> Option<Strategy> {
        self.strategies
            .retain(|s| s.name != name);
        self.strategies.iter().find(|s| s.name == name).cloned()
    }

    /// Test a strategy against targets
    pub async fn test(&self, strategy: &Strategy, targets: &[Target]) -> Result<TestResult> {
        info!("Testing strategy: {}", strategy.name);
        
        // TODO: Implement actual testing logic
        // This would involve running the strategy against targets
        
        Ok(TestResult {
            strategy: strategy.name.clone(),
            success_rate: 0.0, // Placeholder
            test_time: Duration::ZERO,
            results: Vec::new(),
        })
    }
}

impl Default for Repository {
    fn default() -> Self {
        Self::new()
    }
}

/// A strategy for DPI evasion
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Strategy {
    /// Unique identifier
    pub name: String,
    
    /// Display name
    pub title: String,
    
    /// Description
    pub description: String,
    
    /// Strategy type (http, tls, udp, mixed, custom)
    pub strategy_type: StrategyType,
    
    /// Target platforms
    pub platforms: Vec<Platform>,
    
    /// Required dependencies
    pub dependencies: Vec<String>,
    
    /// Optional dependencies
    pub optional: Vec<String>,
    
    /// Whether the strategy is compatible with the current platform
    pub compatible: bool,
    
    /// Version information
    pub version: String,
    
    /// Author
    pub author: String,
    
    /// License
    pub license: String,
    
    /// Tags for categorization
    pub tags: Vec<String>,
    
    /// Configuration schema
    pub config_schema: Option<serde_json::Value>,
    
    /// Installation path (if local)
    pub path: Option<String>,
    
    /// Source repository
    pub source: Option<String>,
}

impl Strategy {
    /// Create a new strategy
    pub fn new(name: &str, title: &str, description: &str) -> Self {
        Self {
            name: name.to_string(),
            title: title.to_string(),
            description: description.to_string(),
            strategy_type: StrategyType::Mixed,
            platforms: vec![Platform::Linux],
            dependencies: Vec::new(),
            optional: Vec::new(),
            compatible: true,
            version: "1.0.0".to_string(),
            author: "Unknown".to_string(),
            license: "MIT".to_string(),
            tags: Vec::new(),
            config_schema: None,
            path: None,
            source: None,
        }
    }

    /// Check if this strategy is compatible with the current platform
    pub fn is_compatible(&self, platform: &Platform) -> bool {
        self.platforms.contains(platform)
    }
}

/// Strategy type classification
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub enum StrategyType {
    /// HTTP-specific strategies
    Http,
    /// TLS-specific strategies
    Tls,
    /// UDP-specific strategies
    Udp,
    /// Mixed protocol strategies
    Mixed,
    /// Custom user-defined strategies
    Custom,
}

impl fmt::Display for StrategyType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StrategyType::Http => write!(f, "http"),
            StrategyType::Tls => write!(f, "tls"),
            StrategyType::Udp => write!(f, "udp"),
            StrategyType::Mixed => write!(f, "mixed"),
            StrategyType::Custom => write!(f, "custom"),
        }
    }
}

impl std::str::FromStr for StrategyType {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "http" => Ok(StrategyType::Http),
            "tls" => Ok(StrategyType::Tls),
            "udp" => Ok(StrategyType::Udp),
            "mixed" => Ok(StrategyType::Mixed),
            "custom" => Ok(StrategyType::Custom),
            _ => Err("Invalid strategy type"),
        }
    }
}

/// Supported platforms
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Platform {
    /// Linux
    Linux,
    /// macOS / Darwin
    Darwin,
    /// Windows
    Windows,
    /// FreeBSD
    FreeBSD,
    /// OpenBSD
    OpenBSD,
    /// NetBSD
    NetBSD,
}

impl fmt::Display for Platform {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Platform::Linux => write!(f, "linux"),
            Platform::Darwin => write!(f, "darwin"),
            Platform::Windows => write!(f, "windows"),
            Platform::FreeBSD => write!(f, "freebsd"),
            Platform::OpenBSD => write!(f, "openbsd"),
            Platform::NetBSD => write!(f, "netbsd"),
        }
    }
}

impl std::str::FromStr for Platform {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "linux" => Ok(Platform::Linux),
            "darwin" | "macos" => Ok(Platform::Darwin),
            "windows" => Ok(Platform::Windows),
            "freebsd" => Ok(Platform::FreeBSD),
            "openbsd" => Ok(Platform::OpenBSD),
            "netbsd" => Ok(Platform::NetBSD),
            _ => Err("Invalid platform"),
        }
    }
}

/// Test target
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Target {
    /// Domain name
    pub domain: String,
    
    /// IP address (optional)
    pub ip: Option<String>,
    
    /// Port (optional)
    pub port: Option<u16>,
    
    /// Protocol
    pub protocol: Protocol,
}

impl Target {
    /// Create a new target
    pub fn new(domain: &str) -> Self {
        Self {
            domain: domain.to_string(),
            ip: None,
            port: None,
            protocol: Protocol::Http,
        }
    }

    /// Create a target with IP and port
    pub fn with_ip(domain: &str, ip: &str) -> Self {
        Self {
            domain: domain.to_string(),
            ip: Some(ip.to_string()),
            port: None,
            protocol: Protocol::Http,
        }
    }
}

/// Test result
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TestResult {
    /// Strategy that was tested
    pub strategy: String,
    
    /// Success rate (0.0 to 1.0)
    pub success_rate: f64,
    
    /// Total test time
    pub test_time: Duration,
    
    /// Individual test results
    pub results: Vec<IndividualTestResult>,
}

/// Individual test result
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct IndividualTestResult {
    /// Target that was tested
    pub target: String,
    
    /// Whether the test succeeded
    pub success: bool,
    
    /// Error message (if failed)
    pub error: Option<String>,
    
    /// Test execution time
    pub duration: Duration,
    
    /// Additional metadata
    pub metadata: HashMap<String, String>,
}

/// Test protocol
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub enum Protocol {
    /// HTTP
    Http,
    /// HTTPS
    Https,
    /// TLS
    Tls,
    /// UDP
    Udp,
    /// All protocols
    All,
}

impl fmt::Display for Protocol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Protocol::Http => write!(f, "http"),
            Protocol::Https => write!(f, "https"),
            Protocol::Tls => write!(f, "tls"),
            Protocol::Udp => write!(f, "udp"),
            Protocol::All => write!(f, "all"),
        }
    }
}

impl std::str::FromStr for Protocol {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "http" => Ok(Protocol::Http),
            "https" => Ok(Protocol::Https),
            "tls" => Ok(Protocol::Tls),
            "udp" => Ok(Protocol::Udp),
            "all" => Ok(Protocol::All),
            _ => Err("Invalid protocol"),
        }
    }
}

/// Strategy configuration
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Config {
    /// Repository URL
    pub url: String,
    
    /// Cache directory
    pub cache_dir: Option<String>,
    
    /// Check for updates
    pub check_updates: bool,
    
    /// Maximum parallel operations
    pub max_parallel: u32,
    
    /// Custom strategy paths
    pub custom_paths: Vec<String>,
    
    /// Strategy whitelist (if any)
    pub whitelist: Vec<String>,
    
    /// Strategy blacklist
    pub blacklist: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            url: "https://api.vampirat.dev/v1/strategies".to_string(),
            cache_dir: None,
            check_updates: true,
            max_parallel: 4,
            custom_paths: Vec::new(),
            whitelist: Vec::new(),
            blacklist: Vec::new(),
        }
    }
}

/// Test mode
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub enum TestMode {
    /// Quick test (minimal targets)
    Quick,
    /// Full test (all targets)
    Full,
    /// Stress test (high load)
    Stress,
}

impl fmt::Display for TestMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TestMode::Quick => write!(f, "quick"),
            TestMode::Full => write!(f, "full"),
            TestMode::Stress => write!(f, "stress"),
        }
    }
}

impl std::str::FromStr for TestMode {
    type Err = &'static str;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "quick" => Ok(TestMode::Quick),
            "full" => Ok(TestMode::Full),
            "stress" => Ok(TestMode::Stress),
            _ => Err("Invalid test mode"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_strategy_creation() {
        let strategy = Strategy::new("test-strategy", "Test Strategy", "A test strategy");
        assert_eq!(strategy.name, "test-strategy");
        assert_eq!(strategy.title, "Test Strategy");
        assert_eq!(strategy.version, "1.0.0");
    }

    #[test]
    fn test_strategy_type_from_str() {
        assert_eq!(StrategyType::from_str("http").unwrap(), StrategyType::Http);
        assert_eq!(StrategyType::from_str("TLS").unwrap(), StrategyType::Tls);
        assert!(StrategyType::from_str("invalid").is_err());
    }

    #[test]
    fn test_platform_from_str() {
        assert_eq!(Platform::from_str("linux").unwrap(), Platform::Linux);
        assert_eq!(Platform::from_str("darwin").unwrap(), Platform::Darwin);
        assert_eq!(Platform::from_str("macos").unwrap(), Platform::Darwin);
        assert!(Platform::from_str("invalid").is_err());
    }
}
