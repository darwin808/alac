// Plugin configuration structures

use alacritty_config_derive::ConfigDeserialize;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::display::color::Rgb;

/// Main plugins configuration
#[derive(ConfigDeserialize, Serialize, Clone, Debug, PartialEq, Eq)]
pub struct PluginsConfig {
    #[cfg(feature = "plugin-git")]
    #[serde(default)]
    pub git: GitPluginConfig,

    #[cfg(feature = "plugin-ghost-suggestions")]
    #[serde(default)]
    pub ghost_suggestions: GhostSuggestionsConfig,

    #[cfg(feature = "plugin-syntax-highlighting")]
    #[serde(default)]
    pub syntax_highlighting: SyntaxHighlightingConfig,

    #[cfg(feature = "plugin-autosuggestion")]
    #[serde(default)]
    pub autosuggestion: AutosuggestionConfig,

    #[cfg(feature = "plugin-starship")]
    #[serde(default)]
    pub starship: StarshipPluginConfig,
}

impl Default for PluginsConfig {
    fn default() -> Self {
        Self {
            #[cfg(feature = "plugin-git")]
            git: GitPluginConfig::default(),

            #[cfg(feature = "plugin-ghost-suggestions")]
            ghost_suggestions: GhostSuggestionsConfig::default(),

            #[cfg(feature = "plugin-syntax-highlighting")]
            syntax_highlighting: SyntaxHighlightingConfig::default(),

            #[cfg(feature = "plugin-autosuggestion")]
            autosuggestion: AutosuggestionConfig::default(),

            #[cfg(feature = "plugin-starship")]
            starship: StarshipPluginConfig::default(),
        }
    }
}

// Git Plugin Configuration
#[cfg(feature = "plugin-git")]
#[derive(ConfigDeserialize, Serialize, Clone, Debug, PartialEq, Eq)]
pub struct GitPluginConfig {
    /// Enable the git plugin
    pub enabled: bool,

    /// Auto-detect git repositories
    pub auto_detect: bool,

    /// Show git status on prompt (future feature)
    pub show_status_on_prompt: bool,
}

#[cfg(feature = "plugin-git")]
impl Default for GitPluginConfig {
    fn default() -> Self {
        Self { enabled: true, auto_detect: true, show_status_on_prompt: false }
    }
}

// Ghost Suggestions Plugin Configuration
#[cfg(feature = "plugin-ghost-suggestions")]
#[derive(ConfigDeserialize, Serialize, Clone, Debug, PartialEq, Eq)]
pub struct GhostSuggestionsConfig {
    /// Enable the ghost suggestions plugin
    pub enabled: bool,

    /// Maximum number of suggestions to show
    pub max_suggestions: usize,

    /// Path to shell history file (auto-detected if None)
    pub history_file: Option<PathBuf>,
}

#[cfg(feature = "plugin-ghost-suggestions")]
impl Default for GhostSuggestionsConfig {
    fn default() -> Self {
        Self { enabled: true, max_suggestions: 10, history_file: None }
    }
}

// Syntax Highlighting Plugin Configuration
#[cfg(feature = "plugin-syntax-highlighting")]
#[derive(ConfigDeserialize, Serialize, Clone, Debug, PartialEq, Eq)]
pub struct SyntaxHighlightingConfig {
    /// Enable the syntax highlighting plugin
    pub enabled: bool,

    /// Color for commands
    pub command_color: Rgb,

    /// Color for arguments
    pub argument_color: Rgb,

    /// Color for flags
    pub flag_color: Rgb,

    /// Color for strings
    pub string_color: Rgb,

    /// Color for paths
    pub path_color: Rgb,
}

#[cfg(feature = "plugin-syntax-highlighting")]
impl Default for SyntaxHighlightingConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            command_color: Rgb::new(0x5f, 0xaf, 0xff),    // Blue
            argument_color: Rgb::new(0xff, 0xff, 0xff),   // White
            flag_color: Rgb::new(0xaf, 0x87, 0xff),       // Purple
            string_color: Rgb::new(0x87, 0xd7, 0x87),     // Green
            path_color: Rgb::new(0xff, 0xd7, 0x87),       // Yellow
        }
    }
}

// Autosuggestion Plugin Configuration
#[cfg(feature = "plugin-autosuggestion")]
#[derive(ConfigDeserialize, Serialize, Clone, Debug, PartialEq, Eq)]
pub struct AutosuggestionConfig {
    /// Enable the autosuggestion plugin
    pub enabled: bool,

    /// Path to shell history file (auto-detected if None)
    pub history_file: Option<PathBuf>,

    /// Color for suggestions
    pub suggestion_color: Rgb,
}

#[cfg(feature = "plugin-autosuggestion")]
impl Default for AutosuggestionConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            history_file: None,
            suggestion_color: Rgb::new(0x80, 0x80, 0x80), // Gray
        }
    }
}

// Starship Prompt Plugin Configuration
#[cfg(feature = "plugin-starship")]
#[derive(ConfigDeserialize, Serialize, Clone, Debug, PartialEq, Eq)]
pub struct StarshipPluginConfig {
    /// Enable the starship plugin
    pub enabled: bool,

    /// Show git branch in prompt
    pub show_git: bool,

    /// Show current directory
    pub show_directory: bool,

    /// Show time
    pub show_time: bool,

    /// Show username@hostname
    pub show_user_host: bool,

    /// Prompt symbol
    pub prompt_symbol: String,

    /// Error symbol (when last command failed)
    pub error_symbol: String,

    /// Directory color
    pub directory_color: Rgb,

    /// Git color
    pub git_color: Rgb,

    /// Time color
    pub time_color: Rgb,

    /// User color
    pub user_color: Rgb,

    /// Symbol color
    pub symbol_color: Rgb,
}

#[cfg(feature = "plugin-starship")]
impl Default for StarshipPluginConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            show_git: true,
            show_directory: true,
            show_time: false,
            show_user_host: false,
            prompt_symbol: "❯".to_string(),
            error_symbol: "✗".to_string(),
            directory_color: Rgb::new(0x89, 0xb4, 0xfa), // Blue
            git_color: Rgb::new(0xf3, 0x8b, 0xa8),       // Mauve
            time_color: Rgb::new(0x94, 0xe2, 0xd5),      // Teal
            user_color: Rgb::new(0xa6, 0xe3, 0xa1),      // Green
            symbol_color: Rgb::new(0xf5, 0xc2, 0xe7),    // Pink
        }
    }
}
