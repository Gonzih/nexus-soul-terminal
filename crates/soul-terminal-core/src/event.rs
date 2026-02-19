use serde::{Deserialize, Serialize};

/// Keyboard modifier flags.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Modifiers {
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub meta: bool,
}

impl Modifiers {
    pub const NONE: Self = Self {
        shift: false,
        ctrl: false,
        alt: false,
        meta: false,
    };

    pub fn any(&self) -> bool {
        self.shift || self.ctrl || self.alt || self.meta
    }
}

/// Mouse button.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
}

/// Named keys (non-character).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Key {
    Escape,
    Enter,
    Tab,
    Backspace,
    Delete,
    ArrowUp,
    ArrowDown,
    ArrowLeft,
    ArrowRight,
    Home,
    End,
    PageUp,
    PageDown,
    F(u8),
    Space,
}

/// Keyboard event data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum KeyEvent {
    Char(char),
    Named(Key),
}

/// Scroll direction.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ScrollDelta {
    pub x: f32,
    pub y: f32,
}

/// Input events from the windowing system.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Event {
    /// Key pressed.
    KeyDown {
        key: KeyEvent,
        modifiers: Modifiers,
    },
    /// Key released.
    KeyUp {
        key: KeyEvent,
        modifiers: Modifiers,
    },
    /// Mouse button pressed.
    MouseDown {
        button: MouseButton,
        x: f32,
        y: f32,
        modifiers: Modifiers,
    },
    /// Mouse button released.
    MouseUp {
        button: MouseButton,
        x: f32,
        y: f32,
        modifiers: Modifiers,
    },
    /// Mouse moved.
    MouseMove {
        x: f32,
        y: f32,
        modifiers: Modifiers,
    },
    /// Mouse scroll.
    Scroll {
        delta: ScrollDelta,
        x: f32,
        y: f32,
        modifiers: Modifiers,
    },
    /// Window gained focus.
    FocusGained,
    /// Window lost focus.
    FocusLost,
    /// Window resized.
    Resize {
        width: f32,
        height: f32,
        scale_factor: f32,
    },
}

/// Result of handling an event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventResponse {
    /// Event was consumed by this widget.
    Consumed,
    /// Event was not handled, propagate to parent.
    Ignored,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modifiers_none() {
        assert!(!Modifiers::NONE.any());
    }

    #[test]
    fn modifiers_any() {
        let m = Modifiers {
            ctrl: true,
            ..Modifiers::NONE
        };
        assert!(m.any());
    }
}
