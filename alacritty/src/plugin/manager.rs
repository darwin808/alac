// Plugin manager - coordinates all plugins

use super::traits::{Plugin, InputAction, InputEvent, TerminalEvent, PluginContext, RenderContext};
use crate::config::UiConfig;

/// Manages all active plugins
pub struct PluginManager {
    plugins: Vec<Box<dyn Plugin>>,
}

impl PluginManager {
    /// Create a new plugin manager with plugins based on config and features
    #[allow(unused_variables)]
    pub fn new(config: &UiConfig) -> Self {
        let mut plugins: Vec<Box<dyn Plugin>> = Vec::new();

        #[cfg(feature = "plugin-git")]
        if config.plugins.git.enabled {
            plugins.push(Box::new(super::git::GitPlugin::new(&config.plugins.git)));
        }

        #[cfg(feature = "plugin-ghost-suggestions")]
        if config.plugins.ghost_suggestions.enabled {
            plugins.push(Box::new(super::ghost_suggestions::GhostSuggestionsPlugin::new(
                &config.plugins.ghost_suggestions,
            )));
        }

        #[cfg(feature = "plugin-syntax-highlighting")]
        if config.plugins.syntax_highlighting.enabled {
            plugins.push(Box::new(super::syntax_highlighting::SyntaxHighlightingPlugin::new(
                &config.plugins.syntax_highlighting,
            )));
        }

        #[cfg(feature = "plugin-autosuggestion")]
        if config.plugins.autosuggestion.enabled {
            plugins.push(Box::new(super::autosuggestion::AutosuggestionPlugin::new(
                &config.plugins.autosuggestion,
            )));
        }

        #[cfg(feature = "plugin-starship")]
        if config.plugins.starship.enabled {
            plugins.push(Box::new(super::starship::StarshipPlugin::new(
                &config.plugins.starship,
            )));
        }

        // Initialize all plugins
        for plugin in &mut plugins {
            plugin.initialize();
        }

        Self { plugins }
    }

    /// Dispatch terminal event to all plugins
    pub fn on_terminal_event(&mut self, event: &TerminalEvent) {
        for plugin in &mut self.plugins {
            plugin.on_terminal_event(event);
        }
    }

    /// Dispatch input event to all plugins
    /// Returns the action from the first plugin that doesn't return Continue
    pub fn on_input(&mut self, input: &InputEvent) -> InputAction {
        for plugin in &mut self.plugins {
            let action = plugin.on_input(input);
            if action != InputAction::Continue {
                return action;
            }
        }
        InputAction::Continue
    }

    /// Call render hook for all plugins
    pub fn on_render(&mut self, context: &mut RenderContext) {
        for plugin in &mut self.plugins {
            plugin.on_render(context);
        }
    }

    /// Notify plugins of directory change
    pub fn on_directory_change(&mut self, path: &std::path::Path) {
        for plugin in &mut self.plugins {
            plugin.on_directory_change(path);
        }
    }

    /// Shutdown all plugins
    pub fn shutdown(&mut self) {
        for plugin in &mut self.plugins {
            plugin.shutdown();
        }
    }

    /// Trigger git status overlay
    #[cfg(feature = "plugin-git")]
    pub fn trigger_git_status(&mut self) {
        for plugin in &mut self.plugins {
            if plugin.name() == "git" {
                if let Some(git_plugin) = plugin.as_any_mut().downcast_mut::<super::git::GitPlugin>() {
                    git_plugin.show_git_status();
                }
                break;
            }
        }
    }

    /// Trigger git diff
    #[cfg(feature = "plugin-git")]
    pub fn trigger_git_diff(&mut self) {
        for plugin in &mut self.plugins {
            if plugin.name() == "git" {
                // TODO: Implement git diff functionality
                break;
            }
        }
    }

    /// Trigger git commit
    #[cfg(feature = "plugin-git")]
    pub fn trigger_git_commit(&mut self) {
        for plugin in &mut self.plugins {
            if plugin.name() == "git" {
                // TODO: Implement git commit functionality
                break;
            }
        }
    }

    /// Trigger git push
    #[cfg(feature = "plugin-git")]
    pub fn trigger_git_push(&mut self) {
        for plugin in &mut self.plugins {
            if plugin.name() == "git" {
                // TODO: Implement git push functionality
                break;
            }
        }
    }
}

impl Default for PluginManager {
    fn default() -> Self {
        Self { plugins: Vec::new() }
    }
}
