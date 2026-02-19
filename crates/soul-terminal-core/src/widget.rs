use crate::command::CommandBuffer;
use crate::event::{Event, EventResponse};
use crate::rect::{Rect, SizeConstraint};
use crate::style::BlockStyle;
use crate::theme::Theme;

/// Measured size from a widget's `measure` pass.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MeasuredSize {
    pub width: f32,
    pub height: f32,
}

impl MeasuredSize {
    pub fn new(width: f32, height: f32) -> Self {
        Self { width, height }
    }

    pub fn zero() -> Self {
        Self {
            width: 0.0,
            height: 0.0,
        }
    }
}

/// The core widget trait. All visual elements implement this.
pub trait Widget {
    /// Unique identifier for this widget instance.
    fn id(&self) -> &str;

    /// Measure the widget's desired size given constraints.
    fn measure(&self, constraint: SizeConstraint, theme: &Theme) -> MeasuredSize;

    /// Render the widget into the command buffer at the given rect.
    fn render(&self, rect: Rect, theme: &Theme, commands: &mut CommandBuffer);

    /// Handle an input event. Return Consumed if handled.
    fn on_event(&mut self, _event: &Event, _rect: Rect) -> EventResponse {
        EventResponse::Ignored
    }

    /// Optional block-level style.
    fn block_style(&self) -> Option<&BlockStyle> {
        None
    }

    /// Child widgets for layout traversal.
    fn children(&self) -> &[Box<dyn Widget>] {
        &[]
    }

    /// Mutable child access for event propagation.
    fn children_mut(&mut self) -> &mut [Box<dyn Widget>] {
        &mut []
    }
}

/// Helper to render block-level decorations (background, border, shadow)
/// before a widget's content.
pub fn render_block_decorations(
    style: &BlockStyle,
    rect: Rect,
    commands: &mut CommandBuffer,
) {
    // Shadow first (drawn behind)
    if style.shadow.has_shadow() {
        commands.push(crate::command::RenderCommand::DrawShadow {
            rect,
            color: style.shadow.color,
            offset_x: style.shadow.offset_x,
            offset_y: style.shadow.offset_y,
            blur_radius: style.shadow.blur_radius,
            corner_radius: style.corner_radius,
        });
    }

    // Background
    if style.background.a > 0.0 {
        commands.fill_rect(rect, style.background, style.corner_radius);
    }

    // Border
    if style.border.has_border() {
        commands.draw_border(rect, style.border);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn measured_size_zero() {
        let s = MeasuredSize::zero();
        assert_eq!(s.width, 0.0);
        assert_eq!(s.height, 0.0);
    }
}
