// Git plugin - provides git integration

use super::traits::{Plugin, InputAction, InputEvent, TerminalEvent, RenderContext};
use crate::config::plugins::GitPluginConfig;
use crate::display::color::Rgb;
use crate::renderer::rects::RenderRect;
use alacritty_terminal::index::{Column, Line};
use alacritty_terminal::term::cell::Flags;

#[cfg(feature = "plugin-git")]
use git2::{Repository, StatusOptions, Status, BranchType};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

pub struct GitPlugin {
    config: GitPluginConfig,
    repo_path: Option<PathBuf>,
    current_path: PathBuf,
    status_cache: Option<GitStatus>,
    last_check: Instant,
    show_overlay: bool,
    overlay_content: Vec<String>,
}

#[derive(Clone, Debug)]
struct GitStatus {
    branch: String,
    ahead: usize,
    behind: usize,
    modified: Vec<String>,
    added: Vec<String>,
    deleted: Vec<String>,
    untracked: Vec<String>,
    conflicted: Vec<String>,
}

impl GitPlugin {
    pub fn new(config: &GitPluginConfig) -> Self {
        Self {
            config: config.clone(),
            repo_path: None,
            current_path: PathBuf::new(),
            status_cache: None,
            last_check: Instant::now(),
            show_overlay: false,
            overlay_content: Vec::new(),
        }
    }

    fn detect_repository(&mut self, path: &Path) {
        if !self.config.auto_detect {
            return;
        }

        // Only check every 2 seconds to avoid performance issues
        if self.last_check.elapsed() < Duration::from_secs(2) {
            return;
        }
        self.last_check = Instant::now();

        if let Ok(repo) = Repository::discover(path) {
            self.repo_path = repo.path().parent().map(|p| p.to_path_buf());
            self.current_path = path.to_path_buf();
            // Invalidate cache when repo changes
            self.status_cache = None;
        } else {
            self.repo_path = None;
            self.status_cache = None;
        }
    }

    fn get_status(&mut self) -> Option<GitStatus> {
        let repo_path = self.repo_path.as_ref()?;
        let repo = Repository::open(repo_path).ok()?;

        let mut opts = StatusOptions::new();
        opts.include_untracked(true);
        opts.recurse_untracked_dirs(false);

        let statuses = repo.statuses(Some(&mut opts)).ok()?;

        let mut status = GitStatus {
            branch: String::new(),
            ahead: 0,
            behind: 0,
            modified: Vec::new(),
            added: Vec::new(),
            deleted: Vec::new(),
            untracked: Vec::new(),
            conflicted: Vec::new(),
        };

        // Get branch name
        if let Ok(head) = repo.head() {
            if let Some(name) = head.shorthand() {
                status.branch = name.to_string();
            } else {
                status.branch = "detached".to_string();
            }

            // Get ahead/behind counts
            if let Ok(local_oid) = head.target().ok_or("no target") {
                if let Ok(upstream) = repo.branch_upstream_name(head.name().unwrap_or("")) {
                    if let Ok(upstream_ref) = repo.find_reference(&upstream.as_str().unwrap()) {
                        if let Some(upstream_oid) = upstream_ref.target() {
                            if let Ok((ahead, behind)) = repo.graph_ahead_behind(local_oid, upstream_oid) {
                                status.ahead = ahead;
                                status.behind = behind;
                            }
                        }
                    }
                }
            }
        }

        // Collect file statuses
        for entry in statuses.iter() {
            let path = entry.path().unwrap_or("").to_string();
            let status_flags = entry.status();

            if status_flags.contains(Status::CONFLICTED) {
                status.conflicted.push(path.clone());
            }

            if status_flags.contains(Status::WT_MODIFIED) || status_flags.contains(Status::INDEX_MODIFIED) {
                status.modified.push(path.clone());
            } else if status_flags.contains(Status::INDEX_NEW) || status_flags.contains(Status::WT_NEW) {
                if status_flags.contains(Status::INDEX_NEW) {
                    status.added.push(path.clone());
                } else {
                    status.untracked.push(path.clone());
                }
            } else if status_flags.contains(Status::WT_DELETED) || status_flags.contains(Status::INDEX_DELETED) {
                status.deleted.push(path.clone());
            }
        }

        Some(status)
    }

    pub fn show_git_status(&mut self) {
        if let Some(status) = self.get_status() {
            let mut lines = Vec::new();

            // Header
            lines.push(format!("╭─ Git Status ─────────────────────────────────────╮"));
            lines.push(format!("│ Branch: {} {}{}",
                status.branch,
                if status.ahead > 0 { format!("↑{} ", status.ahead) } else { String::new() },
                if status.behind > 0 { format!("↓{} ", status.behind) } else { String::new() }
            ));
            lines.push(format!("├──────────────────────────────────────────────────┤"));

            // Changes
            if !status.modified.is_empty() {
                lines.push(format!("│ Modified ({}):", status.modified.len()));
                for file in status.modified.iter().take(10) {
                    lines.push(format!("│   M {}", file));
                }
                if status.modified.len() > 10 {
                    lines.push(format!("│   ... and {} more", status.modified.len() - 10));
                }
            }

            if !status.added.is_empty() {
                lines.push(format!("│ Added ({}):", status.added.len()));
                for file in status.added.iter().take(10) {
                    lines.push(format!("│   A {}", file));
                }
            }

            if !status.deleted.is_empty() {
                lines.push(format!("│ Deleted ({}):", status.deleted.len()));
                for file in status.deleted.iter().take(10) {
                    lines.push(format!("│   D {}", file));
                }
            }

            if !status.untracked.is_empty() {
                lines.push(format!("│ Untracked ({}):", status.untracked.len()));
                for file in status.untracked.iter().take(10) {
                    lines.push(format!("│   ? {}", file));
                }
            }

            if !status.conflicted.is_empty() {
                lines.push(format!("│ Conflicted ({}):", status.conflicted.len()));
                for file in status.conflicted.iter() {
                    lines.push(format!("│   ! {}", file));
                }
            }

            if status.modified.is_empty() && status.added.is_empty() &&
               status.deleted.is_empty() && status.untracked.is_empty() {
                lines.push(format!("│ Working tree clean ✓"));
            }

            lines.push(format!("╰──────────────────────────────────────────────────╯"));
            lines.push(format!("Press Esc to close"));

            self.overlay_content = lines;
            self.show_overlay = true;
        } else {
            self.overlay_content = vec![
                "╭─ Git Status ─────────────────────────────────────╮".to_string(),
                "│ Not a git repository                             │".to_string(),
                "╰──────────────────────────────────────────────────╯".to_string(),
                "Press Esc to close".to_string(),
            ];
            self.show_overlay = true;
        }
    }

    pub fn get_branch_info(&self) -> Option<String> {
        if !self.config.show_status_on_prompt {
            return None;
        }

        let status = self.status_cache.as_ref()?;

        let mut info = format!(" {}", status.branch);

        if status.ahead > 0 {
            info.push_str(&format!(" ↑{}", status.ahead));
        }
        if status.behind > 0 {
            info.push_str(&format!(" ↓{}", status.behind));
        }

        let changes = status.modified.len() + status.added.len() + status.deleted.len();
        if changes > 0 {
            info.push_str(&format!(" ~{}", changes));
        }

        Some(info)
    }
}

impl Plugin for GitPlugin {
    fn name(&self) -> &str {
        "git"
    }

    fn initialize(&mut self) {
        // Try to detect repository in current directory
        if let Ok(current_dir) = std::env::current_dir() {
            self.detect_repository(&current_dir);
        }
    }

    fn on_terminal_event(&mut self, _event: &TerminalEvent) {
        // Could refresh status on certain events
    }

    fn on_input(&mut self, input: &InputEvent) -> InputAction {
        // Handle overlay dismissal
        if self.show_overlay {
            match input {
                InputEvent::Key { key, .. } if key == "Escape" => {
                    self.show_overlay = false;
                    return InputAction::Consume;
                }
                _ => {}
            }
        }

        InputAction::Continue
    }

    fn on_render(&mut self, context: &mut RenderContext) {
        if !self.show_overlay {
            return;
        }

        let size_info = context.size_info;

        // Calculate overlay size and position (centered)
        let max_width = self.overlay_content.iter()
            .map(|line| line.chars().count())
            .max()
            .unwrap_or(50);

        let overlay_width = (max_width as f32 * size_info.cell_width()).min(size_info.width() - 100.0);
        let overlay_height = self.overlay_content.len() as f32 * size_info.cell_height();

        let x = (size_info.width() - overlay_width) / 2.0;
        let y = (size_info.height() - overlay_height) / 2.0;

        // Draw semi-transparent background
        let bg_rect = RenderRect::new(
            x - 10.0,
            y - 10.0,
            overlay_width + 20.0,
            overlay_height + 20.0,
            Rgb::new(0x1e, 0x1e, 0x2e),
            0.95,
        );
        context.rects.push(bg_rect);

        // Draw border
        let border_rect = RenderRect::new(
            x - 12.0,
            y - 12.0,
            overlay_width + 24.0,
            overlay_height + 24.0,
            Rgb::new(0x89, 0xb4, 0xfa),
            0.3,
        );
        context.rects.push(border_rect);

        // Draw text lines
        for (i, line) in self.overlay_content.iter().enumerate() {
            let line_y = y + (i as f32 * size_info.cell_height());
            let text_x = x;

            // Draw each character (this is a simplified version - in reality we'd use draw_string)
            // For now, we'll just draw the background rects for each line
            let line_rect = RenderRect::new(
                text_x,
                line_y,
                overlay_width,
                size_info.cell_height(),
                Rgb::new(0x1e, 0x1e, 0x2e),
                0.0, // Transparent background for text
            );
            context.rects.push(line_rect);
        }

        // Note: Actual text rendering would require access to the renderer's draw_string method
        // which we can add to RenderContext if needed
    }

    fn on_directory_change(&mut self, path: &Path) {
        self.detect_repository(path);
    }

    fn as_any_mut(&mut self) -> &mut dyn std::any::Any {
        self
    }
}
