// Ghost suggestions plugin - provides zsh-style suggestion menu

use super::traits::{Plugin, InputAction, InputEvent, TerminalEvent, RenderContext};
use crate::config::plugins::GhostSuggestionsConfig;
use crate::display::color::Rgb;
use crate::renderer::rects::RenderRect;
use std::collections::VecDeque;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;

pub struct GhostSuggestionsPlugin {
    config: GhostSuggestionsConfig,
    history: VecDeque<String>,
    current_input: String,
    suggestions: Vec<String>,
    selected_index: usize,
    menu_visible: bool,
}

impl GhostSuggestionsPlugin {
    pub fn new(config: &GhostSuggestionsConfig) -> Self {
        Self {
            config: config.clone(),
            history: VecDeque::new(),
            current_input: String::new(),
            suggestions: Vec::new(),
            selected_index: 0,
            menu_visible: false,
        }
    }

    fn load_history(&mut self) {
        let history_path = self.config.history_file.clone().or_else(|| {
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
                    let cmd = if line.starts_with(':') {
                        line.split(';').nth(1).unwrap_or(&line).to_string()
                    } else {
                        line
                    };

                    if !cmd.is_empty() && !cmd.starts_with('#') {
                        self.history.push_back(cmd);
                    }
                }

                while self.history.len() > 10000 {
                    self.history.pop_front();
                }
            }
        }
    }

    fn update_suggestions(&mut self) {
        self.suggestions.clear();

        if self.current_input.is_empty() {
            // Show recent commands
            self.suggestions = self.history
                .iter()
                .rev()
                .take(self.config.max_suggestions)
                .cloned()
                .collect();
        } else {
            // Filter by prefix
            for entry in self.history.iter().rev() {
                if entry.starts_with(&self.current_input) {
                    if !self.suggestions.contains(entry) {
                        self.suggestions.push(entry.clone());
                        if self.suggestions.len() >= self.config.max_suggestions {
                            break;
                        }
                    }
                }
            }
        }

        self.selected_index = 0;
    }

    fn show_menu(&mut self) {
        self.update_suggestions();
        self.menu_visible = !self.suggestions.is_empty();
    }

    fn hide_menu(&mut self) {
        self.menu_visible = false;
        self.suggestions.clear();
    }

    fn select_next(&mut self) {
        if !self.suggestions.is_empty() {
            self.selected_index = (self.selected_index + 1) % self.suggestions.len();
        }
    }

    fn select_prev(&mut self) {
        if !self.suggestions.is_empty() {
            self.selected_index = if self.selected_index == 0 {
                self.suggestions.len() - 1
            } else {
                self.selected_index - 1
            };
        }
    }

    fn accept_selection(&mut self) -> Option<String> {
        if self.menu_visible && !self.suggestions.is_empty() {
            let selected = self.suggestions[self.selected_index].clone();
            self.hide_menu();
            // Clear current input and replace with selection
            let input_len = self.current_input.len();
            let backspaces = "\x08".repeat(input_len); // Backspace characters
            self.current_input = selected.clone();
            Some(format!("{}{}", backspaces, selected))
        } else {
            None
        }
    }

    fn handle_char(&mut self, c: char) {
        self.current_input.push(c);
        if self.menu_visible {
            self.update_suggestions();
        }
    }

    fn handle_backspace(&mut self) {
        if !self.current_input.is_empty() {
            self.current_input.pop();
            if self.menu_visible {
                self.update_suggestions();
            }
        }
    }

    fn handle_enter(&mut self) {
        if !self.current_input.is_empty() {
            self.history.push_back(self.current_input.clone());
        }
        self.current_input.clear();
        self.hide_menu();
    }
}

impl Plugin for GhostSuggestionsPlugin {
    fn name(&self) -> &str {
        "ghost_suggestions"
    }

    fn initialize(&mut self) {
        self.load_history();
    }

    fn on_terminal_event(&mut self, _event: &TerminalEvent) {
        // Could react to events if needed
    }

    fn on_input(&mut self, input: &InputEvent) -> InputAction {
        // If menu is visible, handle navigation first
        if self.menu_visible {
            match input {
                InputEvent::Key { key, .. } => match key.as_str() {
                    "Down" | "ArrowDown" => {
                        self.select_next();
                        return InputAction::Consume;
                    }
                    "Up" | "ArrowUp" => {
                        self.select_prev();
                        return InputAction::Consume;
                    }
                    "Enter" | "Return" => {
                        if let Some(text) = self.accept_selection() {
                            return InputAction::Inject(text);
                        }
                    }
                    "Escape" => {
                        self.hide_menu();
                        return InputAction::Consume;
                    }
                    _ => {}
                },
                _ => {}
            }
        }

        // Normal input handling
        match input {
            InputEvent::Char(c) => {
                self.handle_char(*c);
                InputAction::Continue
            }
            InputEvent::Key { key, .. } => match key.as_str() {
                "Tab" => {
                    self.show_menu();
                    InputAction::Consume
                }
                "Backspace" => {
                    self.handle_backspace();
                    InputAction::Continue
                }
                "Enter" | "Return" => {
                    self.handle_enter();
                    InputAction::Continue
                }
                _ => InputAction::Continue,
            },
            _ => InputAction::Continue,
        }
    }

    fn on_render(&mut self, context: &mut RenderContext) {
        if !self.menu_visible || self.suggestions.is_empty() {
            return;
        }

        let size_info = context.size_info;

        // Calculate menu dimensions
        let max_width = self.suggestions
            .iter()
            .map(|s| s.chars().count())
            .max()
            .unwrap_or(50)
            .min(80);

        let menu_width = (max_width as f32 * size_info.cell_width()).min(size_info.width() - 40.0);
        let menu_height = (self.suggestions.len() as f32 * size_info.cell_height()).min(300.0);

        // Position at bottom-left
        let x = 20.0;
        let y = size_info.height() - menu_height - 40.0;

        // Draw background
        let bg_rect = RenderRect::new(
            x - 5.0,
            y - 5.0,
            menu_width + 10.0,
            menu_height + 10.0,
            Rgb::new(0x1e, 0x1e, 0x2e),
            0.95,
        );
        context.rects.push(bg_rect);

        // Draw border
        let border_rect = RenderRect::new(
            x - 7.0,
            y - 7.0,
            menu_width + 14.0,
            menu_height + 14.0,
            Rgb::new(0x89, 0xb4, 0xfa),
            0.3,
        );
        context.rects.push(border_rect);

        // Draw each suggestion
        for (i, _suggestion) in self.suggestions.iter().enumerate() {
            let item_y = y + (i as f32 * size_info.cell_height());

            // Highlight selected item
            if i == self.selected_index {
                let highlight = RenderRect::new(
                    x,
                    item_y,
                    menu_width,
                    size_info.cell_height(),
                    Rgb::new(0x89, 0xb4, 0xfa),
                    0.5,
                );
                context.rects.push(highlight);
            }

            // Note: Actual text rendering would use draw_string
            // For now, we're just drawing the menu background and highlights
        }

        // Draw header
        let header_rect = RenderRect::new(
            x - 5.0,
            y - 25.0,
            menu_width + 10.0,
            20.0,
            Rgb::new(0x89, 0xb4, 0xfa),
            0.7,
        );
        context.rects.push(header_rect);
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
