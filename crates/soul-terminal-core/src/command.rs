use crate::color::Color;
use crate::rect::Rect;
use crate::style::Border;

/// Low-level render commands produced by widgets, consumed by the render backend.
#[derive(Debug, Clone)]
pub enum RenderCommand {
    /// Fill a rectangle with a solid color (supports rounded corners).
    FillRect {
        rect: Rect,
        color: Color,
        corner_radius: f32,
    },

    /// Draw a border around a rectangle.
    DrawBorder {
        rect: Rect,
        border: Border,
    },

    /// Draw a text string at a position.
    DrawText {
        text: String,
        x: f32,
        y: f32,
        color: Color,
        font_size: f32,
        bold: bool,
        italic: bool,
        monospace: bool,
    },

    /// Draw an image from a texture handle.
    DrawImage {
        rect: Rect,
        texture_id: u64,
    },

    /// Push a clip rectangle (intersects with current clip).
    PushClip {
        rect: Rect,
    },

    /// Pop the most recent clip rectangle.
    PopClip,

    /// Draw a shadow behind a rectangle.
    DrawShadow {
        rect: Rect,
        color: Color,
        offset_x: f32,
        offset_y: f32,
        blur_radius: f32,
        corner_radius: f32,
    },

    /// Draw a line between two points.
    DrawLine {
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        color: Color,
        width: f32,
    },
}

/// Collects render commands from widget rendering.
#[derive(Debug, Default)]
pub struct CommandBuffer {
    pub commands: Vec<RenderCommand>,
}

impl CommandBuffer {
    pub fn new() -> Self {
        Self {
            commands: Vec::new(),
        }
    }

    pub fn push(&mut self, cmd: RenderCommand) {
        self.commands.push(cmd);
    }

    pub fn fill_rect(&mut self, rect: Rect, color: Color, corner_radius: f32) {
        self.push(RenderCommand::FillRect {
            rect,
            color,
            corner_radius,
        });
    }

    pub fn draw_border(&mut self, rect: Rect, border: Border) {
        if border.has_border() {
            self.push(RenderCommand::DrawBorder { rect, border });
        }
    }

    pub fn draw_text(
        &mut self,
        text: impl Into<String>,
        x: f32,
        y: f32,
        color: Color,
        font_size: f32,
        bold: bool,
        italic: bool,
        monospace: bool,
    ) {
        self.push(RenderCommand::DrawText {
            text: text.into(),
            x,
            y,
            color,
            font_size,
            bold,
            italic,
            monospace,
        });
    }

    pub fn push_clip(&mut self, rect: Rect) {
        self.push(RenderCommand::PushClip { rect });
    }

    pub fn pop_clip(&mut self) {
        self.push(RenderCommand::PopClip);
    }

    pub fn clear(&mut self) {
        self.commands.clear();
    }

    pub fn len(&self) -> usize {
        self.commands.len()
    }

    pub fn is_empty(&self) -> bool {
        self.commands.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_buffer_basics() {
        let mut buf = CommandBuffer::new();
        assert!(buf.is_empty());

        buf.fill_rect(Rect::new(0.0, 0.0, 100.0, 50.0), Color::RED, 0.0);
        assert_eq!(buf.len(), 1);

        buf.draw_text("hello", 10.0, 20.0, Color::WHITE, 14.0, false, false, true);
        assert_eq!(buf.len(), 2);

        buf.clear();
        assert!(buf.is_empty());
    }

    #[test]
    fn draw_border_skips_none() {
        let mut buf = CommandBuffer::new();
        buf.draw_border(Rect::ZERO, Border::NONE);
        assert!(buf.is_empty());
    }
}
