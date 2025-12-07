// Autosuggestion plugin - provides fish-style inline suggestions

use super::traits::{Plugin, InputAction, InputEvent, TerminalEvent, RenderContext};
use crate::config::plugins::AutosuggestionConfig;
use crate::display::color::Rgb;
use std::collections::VecDeque;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;

pub struct AutosuggestionPlugin {
    config: AutosuggestionConfig,
    history: VecDeque<String>,
    current_input: String,
    current_suggestion: Option<String>,
    cursor_position: usize,
}

impl AutosuggestionPlugin {
    pub fn new(config: &AutosuggestionConfig) -> Self {
        Self {
            config: config.clone(),
            history: VecDeque::new(),
            current_input: String::new(),
            current_suggestion: None,
            cursor_position: 0,
        }
    }

    fn load_history(&mut self) {
        let history_path = self.config.history_file.clone().or_else(|| {
            // Auto-detect history file
            let home = std::env::var("HOME").ok()?;
            let zsh_history = PathBuf::from(&home).join(".zsh_history");
            let bash_history = PathBuf::from(&home).join(".bash_history");

            if zsh_history.exists() {
                Some(zsh_history)
            } else if bash_history.exists() {
                Some(bash_history)
            } else {
                None
            }
        });

        if let Some(path) = history_path {
            if let Ok(file) = File::open(path) {
                let reader = BufReader::new(file);
                for line in reader.lines().flatten() {
                    // Parse zsh extended history format: ": timestamp:0;command"
                    let cmd = if line.starts_with(':') {
                        line.split(';').nth(1).unwrap_or(&line).to_string()
                    } else {
                        line
                    };

                    if !cmd.is_empty() && !cmd.starts_with('#') {
                        self.history.push_back(cmd);
                    }
                }

                // Keep only last 10000 entries
                while self.history.len() > 10000 {
                    self.history.pop_front();
                }
            }
        }
    }

    fn update_suggestion(&mut self) {
        if self.current_input.is_empty() {
            self.current_suggestion = None;
            return;
        }

        // Find first history entry that starts with current input
        for entry in self.history.iter().rev() {
            if entry.starts_with(&self.current_input) && entry != &self.current_input {
                self.current_suggestion = Some(entry.clone());
                return;
            }
        }

        self.current_suggestion = None;
    }

    fn handle_char(&mut self, c: char) {
        self.current_input.push(c);
        self.cursor_position += 1;
        self.update_suggestion();
    }

    fn handle_backspace(&mut self) {
        if !self.current_input.is_empty() {
            self.current_input.pop();
            self.cursor_position = self.cursor_position.saturating_sub(1);
            self.update_suggestion();
        }
    }

    fn handle_enter(&mut self) {
        // Command executed, add to history and reset
        if !self.current_input.is_empty() {
            self.history.push_back(self.current_input.clone());
        }
        self.current_input.clear();
        self.current_suggestion = None;
        self.cursor_position = 0;
    }

    fn accept_suggestion(&mut self) -> Option<String> {
        if let Some(suggestion) = self.current_suggestion.take() {
            let remaining = &suggestion[self.current_input.len()..];
            self.current_input = suggestion;
            self.cursor_position = self.current_input.len();
            Some(remaining.to_string())
        } else {
            None
        }
    }
}

impl Plugin for AutosuggestionPlugin {
    fn name(&self) -> &str {
        "autosuggestion"
    }

    fn initialize(&mut self) {
        self.load_history();
    }

    fn on_terminal_event(&mut self, event: &TerminalEvent) {
        // Reset on certain events
        if matches!(event, TerminalEvent::Exit) {
            self.current_input.clear();
            self.current_suggestion = None;
        }
    }

    fn on_input(&mut self, input: &InputEvent) -> InputAction {
        match input {
            InputEvent::Char(c) => {
                self.handle_char(*c);
                InputAction::Continue
            }
            InputEvent::Key { key, .. } => {
                match key.as_str() {
                    "Backspace" => {
                        self.handle_backspace();
                        InputAction::Continue
                    }
                    "Enter" | "Return" => {
                        self.handle_enter();
                        InputAction::Continue
                    }
                    "Right" | "ArrowRight" => {
                        // Accept suggestion with right arrow
                        if let Some(text) = self.accept_suggestion() {
                            InputAction::Inject(text)
                        } else {
                            InputAction::Continue
                        }
                    }
                    "Escape" => {
                        // Clear suggestion
                        self.current_suggestion = None;
                        InputAction::Continue
                    }
                    _ => InputAction::Continue
                }
            }
            _ => InputAction::Continue
        }
    }

    fn on_render(&mut self, context: &mut RenderContext) {
        if let Some(suggestion) = &self.current_suggestion {
            let remaining = &suggestion[self.current_input.len()..];

            if !remaining.is_empty() {
                // Calculate position to render suggestion
                // This is a simplified version - in reality we'd need to know the exact cursor position
                let size_info = context.size_info;
                let suggestion_color = self.config.suggestion_color;

                // Note: Actual text rendering would require access to draw_string
                // For now, we'll just draw a placeholder rect to show it's working
                // In a full implementation, we'd use:
                // context.renderer.draw_string(..., suggestion_color, ...)

                // Draw a subtle indicator that suggestion is available
                use crate::renderer::rects::RenderRect;
                let indicator = RenderRect::new(
                    size_info.width() - 20.0,
                    size_info.height() - size_info.cell_height(),
                    15.0,
                    size_info.cell_height(),
                    suggestion_color,
                    0.3,
                );
                context.rects.push(indicator);
            }
        }
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
