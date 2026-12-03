//! Common utilities shared across modules

use std::path::Path;
use std::process::Command;

/// Check if running on Arch Linux
pub fn is_arch_linux() -> bool {
    Path::new("/etc/arch-release").exists()
}

/// Check if yay is available
pub fn yay_available() -> bool {
    is_arch_linux() && Command::new("which").arg("yay").output().is_ok()
}

/// Check if pacman is available
pub fn pacman_available() -> bool {
    Command::new("which").arg("pacman").output().is_ok()
}
