//! vampirat-anti-dpi - Console interface for zapret2 with cross-platform strategy discovery
//!
//! Inspired by pnpm and pip, this tool provides a unified interface for:
//! - Managing zapret2 DPI evasion strategies
//! - Discovering and testing anti-DPI strategies automatically
//! - Installing and configuring anti-DPI solutions

pub mod common;
pub mod config;
pub mod strategies;
pub mod zapret;
pub mod cli;
// pub mod ui; // TODO: Enable when UI implementation is complete

// #[cfg(feature = "ui")]
// pub mod ui;

use anyhow::Result;

/// Main library exports
pub struct Vampirat {
    /// Configuration manager
    pub config: config::Config,
    /// Strategy repository
    pub strategies: strategies::Repository,
}

impl Vampirat {
    /// Create a new vampirat-anti-dpi instance with default configuration
    pub fn new() -> Result<Self> {
        Ok(Self {
            config: config::Config::default(),
            strategies: strategies::Repository::new(),
        })
    }

    /// Load configuration from file
    pub fn with_config(config_path: &std::path::Path) -> Result<Self> {
        Ok(Self {
            config: config::Config::load(config_path)?,
            strategies: strategies::Repository::new(),
        })
    }

    /// Initialize the anti-DPI system with current configuration
    pub async fn init(&self) -> Result<zapret::ZapretManager> {
        zapret::ZapretManager::initialize(&self.config)
    }

    /// Discover available anti-DPI strategies
    pub fn discover_strategies(&self) -> Result<Vec<strategies::Strategy>> {
        self.strategies.discover()
    }

    /// Test a specific strategy against target domains
    pub async fn test_strategy(
        &self,
        strategy: &strategies::Strategy,
        targets: &[strategies::Target],
    ) -> Result<strategies::TestResult> {
        self.strategies.test(strategy, targets).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_loading() {
        let config = config::Config::default();
        assert!(config.is_ok());
    }
}
