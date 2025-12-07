// Plugin trait definitions and supporting types

use alacritty_terminal::event::EventListener;
use alacritty_terminal::term::Term;
use crate::display::SizeInfo;
use crate::renderer::Renderer;
use crate::renderer::GlyphCache;  // Re-exported from text module
use crate::renderer::rects::RenderRect;
use crossfont::Metrics;  // Metrics comes from crossfont crate
use std::path::Path;

/// Core plugin trait that all plugins must implement
pub trait Plugin: Send + Sync {
    /// Returns the plugin name
    fn name(&self) -> &str;

    /// Initialize the plugin with configuration
    fn initialize(&mut self);

    /// Called when a terminal event occurs
    fn on_terminal_event(&mut self, _event: &TerminalEvent) {}

    /// Called when input is received (before key bindings)
    /// Returns InputAction to indicate how the input should be handled
    fn on_input(&mut self, _input: &InputEvent) -> InputAction {
        InputAction::Continue
    }

    /// Called during the rendering phase
    fn on_render(&mut self, _context: &mut RenderContext) {}

    /// Called when the working directory changes
    fn on_directory_change(&mut self, _path: &Path) {}

    /// Called when the plugin is shutting down
    fn shutdown(&mut self) {}

    /// Downcast to Any for type-specific access
    fn as_any_mut(&mut self) -> &mut dyn std::any::Any;
}

/// Action to take after plugin processes input
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputAction {
    /// Let the input pass through to normal processing
    Continue,
    /// Plugin consumed the input, don't process further
    Consume,
    /// Plugin wants to inject text into the terminal
    Inject(String),
}

/// Context passed to plugins during rendering
pub struct RenderContext<'a> {
    pub renderer: &'a mut Renderer,
    pub size_info: &'a SizeInfo,
    pub glyph_cache: &'a mut GlyphCache,
    pub metrics: &'a Metrics,
    pub rects: &'a mut Vec<RenderRect>,
}

/// Context passed to plugins during events and input
pub struct PluginContext<'a, T: EventListener> {
    pub terminal: &'a mut Term<T>,
    pub display_offset: usize,
    pub size_info: &'a SizeInfo,
}

/// Terminal events that plugins can observe
#[derive(Debug, Clone)]
pub enum TerminalEvent {
    /// Window title changed
    TitleChanged(String),
    /// Terminal bell rang
    Bell,
    /// Clipboard operation
    ClipboardStore(String),
    /// Terminal exited
    Exit,
    /// Generic wakeup event
    Wakeup,
}

/// Input events for plugins
#[derive(Debug, Clone)]
pub enum InputEvent {
    /// Character input
    Char(char),
    /// Key press with key name
    Key { key: String, mods: Modifiers },
    /// Mouse event
    Mouse(MouseEvent),
}

/// Keyboard modifiers
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Modifiers {
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub logo: bool,
}

/// Mouse event details
#[derive(Debug, Clone)]
pub enum MouseEvent {
    Click { button: MouseButton, position: (usize, usize) },
    Move { position: (usize, usize) },
    Scroll { delta: i32 },
}

/// Mouse buttons
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
}
