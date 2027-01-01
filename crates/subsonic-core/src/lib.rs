//! Zero-dependency core types and helpers for SubsonicOS (AArch64).

pub mod config;
pub mod kernel;
pub mod theme;

pub use config::{atomic_write, ConfigError, SubsonicConfig};
pub use kernel::KernelTrack;
pub use theme::{AppearanceMode, DockPosition, ThemeTokens};

/// SubsonicOS targets ARM64 / AArch64 exclusively.
pub const TARGET_ARCH: &str = "aarch64";

/// Measured engineering objective (MB) for total idle desktop RSS/PSS (no apps open).
pub const IDLE_DESKTOP_RAM_BUDGET_MB: u32 = 345;

/// Default runtime directory path for SubsonicOS sockets.
pub const DEFAULT_RUNTIME_DIR: &str = "/run/subsonic";

/// Default system configuration directory.
pub const DEFAULT_CONFIG_DIR: &str = "/etc/subsonic";
