// Plugin system for Alacritty

pub mod traits;
pub mod manager;

// Plugin implementations
#[cfg(feature = "plugin-git")]
pub mod git;

#[cfg(feature = "plugin-ghost-suggestions")]
pub mod ghost_suggestions;

#[cfg(feature = "plugin-syntax-highlighting")]
pub mod syntax_highlighting;

#[cfg(feature = "plugin-autosuggestion")]
pub mod autosuggestion;

#[cfg(feature = "plugin-starship")]
pub mod starship;

// Re-export commonly used types
pub use traits::{RenderContext};
pub use manager::PluginManager;
