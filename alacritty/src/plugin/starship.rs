// Starship-like prompt plugin

use super::traits::{Plugin, InputAction, InputEvent, TerminalEvent, RenderContext};
use crate::config::plugins::StarshipPluginConfig;
use crate::display::color::Rgb;
use crate::renderer::rects::RenderRect;

use std::env;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

#[cfg(feature = "plugin-starship")]
use git2::Repository;

pub struct StarshipPlugin {
    config: StarshipPluginConfig,
    current_dir: PathBuf,
    git_branch: Option<String>,
    last_exit_code: Option<i32>,
    username: String,
    hostname: String,
}

impl StarshipPlugin {
    pub fn new(config: &StarshipPluginConfig) -> Self {
        let username = env::var("USER")
            .or_else(|_| env::var("USERNAME"))
            .unwrap_or_else(|_| "user".to_string());

        let hostname = hostname::get()
            .ok()
            .and_then(|h| h.into_string().ok())
            .unwrap_or_else(|| "localhost".to_string());

        Self {
            config: config.clone(),
            current_dir: env::current_dir().unwrap_or_else(|_| PathBuf::from("/")),
            git_branch: None,
            last_exit_code: None,
            username,
            hostname,
        }
    }

    fn update_git_info(&mut self) {
        #[cfg(feature = "plugin-starship")]
        {
            if let Ok(repo) = Repository::discover(&self.current_dir) {
                if let Ok(head) = repo.head() {
                    self.git_branch = head.shorthand().map(|s| s.to_string());
                } else {
                    self.git_branch = None;
                }
            } else {
                self.git_branch = None;
            }
        }
    }

    fn get_short_path(&self) -> String {
        let home = env::var("HOME").ok().map(PathBuf::from);

        if let Some(home_dir) = home {
            if let Ok(relative) = self.current_dir.strip_prefix(&home_dir) {
                return format!("~/{}", relative.display());
            }
        }

        self.current_dir.display().to_string()
    }

    fn get_time_string(&self) -> String {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();

        let secs = now % 60;
        let mins = (now / 60) % 60;
        let hours = (now / 3600) % 24;

        format!("{:02}:{:02}:{:02}", hours, mins, secs)
    }

    fn build_prompt(&self) -> String {
        let mut prompt = String::new();

        // User@host
        if self.config.show_user_host {
            prompt.push_str(&format!("{}@{} ", self.username, self.hostname));
        }

        // Directory
        if self.config.show_directory {
            prompt.push_str(&self.get_short_path());
            prompt.push(' ');
        }

        // Git branch
        if self.config.show_git {
            if let Some(branch) = &self.git_branch {
                prompt.push_str("on  ");
                prompt.push_str(branch);
                prompt.push(' ');
            }
        }

        // Time
        if self.config.show_time {
            prompt.push_str("at ");
            prompt.push_str(&self.get_time_string());
            prompt.push(' ');
        }

        // Newline before symbol
        prompt.push('\n');

        // Prompt symbol
        if let Some(exit_code) = self.last_exit_code {
            if exit_code != 0 {
                prompt.push_str(&self.config.error_symbol);
            } else {
                prompt.push_str(&self.config.prompt_symbol);
            }
        } else {
            prompt.push_str(&self.config.prompt_symbol);
        }

        prompt.push(' ');

        prompt
    }
}

impl Plugin for StarshipPlugin {
    fn name(&self) -> &str {
        "starship"
    }

    fn initialize(&mut self) {
        self.update_git_info();
    }

    fn on_terminal_event(&mut self, event: &TerminalEvent) {
        // Update git info on certain events
        match event {
            TerminalEvent::Wakeup => {
                // Periodically update git info
            }
            _ => {}
        }
    }

    fn on_input(&mut self, _input: &InputEvent) -> InputAction {
        InputAction::Continue
    }

    fn on_render(&mut self, context: &mut RenderContext) {
        // For now, starship doesn't render an overlay
        // In a full implementation, we could render the prompt as an overlay
        // or inject it into the terminal output

        // This is a placeholder for future implementation where we might
        // render a status line at the bottom of the terminal
        let size_info = context.size_info;
        let _prompt = self.build_prompt();

        // Example: Draw a status line at the bottom
        // (This would require more integration with the terminal to actually show the prompt)
        let status_line_height = size_info.cell_height();
        let y = size_info.height() - status_line_height;

        let status_bg = RenderRect::new(
            0.0,
            y,
            size_info.width(),
            status_line_height,
            Rgb::new(0x1e, 0x1e, 0x2e),
            0.0, // Fully transparent for now
        );
        // context.rects.push(status_bg);  // Commented out to avoid visual artifact
    }

    fn on_directory_change(&mut self, path: &std::path::Path) {
        self.current_dir = path.to_path_buf();
        self.update_git_info();
    }

    fn shutdown(&mut self) {
        // Cleanup if needed
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
