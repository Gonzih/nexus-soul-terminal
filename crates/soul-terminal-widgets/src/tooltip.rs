use soul_terminal_core::*;

/// A tooltip that wraps a child widget and shows a popup on hover.
pub struct Tooltip {
    id: String,
    text: String,
    child: Box<dyn Widget>,
    visible: bool,
    mouse_x: f32,
    mouse_y: f32,
}

impl Tooltip {
    pub fn new(id: impl Into<String>, text: impl Into<String>, child: Box<dyn Widget>) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            child,
            visible: false,
            mouse_x: 0.0,
            mouse_y: 0.0,
        }
    }
}

impl Widget for Tooltip {
    fn id(&self) -> &str {
        &self.id
    }

    fn measure(&self, constraint: SizeConstraint, theme: &Theme) -> MeasuredSize {
        self.child.measure(constraint, theme)
    }

    fn render(&self, rect: Rect, theme: &Theme, commands: &mut CommandBuffer) {
        self.child.render(rect, theme, commands);

        if self.visible {
            let font_size = 12.0;
            let char_width = font_size * 0.6;
            let padding = 6.0;
            let tip_width = self.text.len() as f32 * char_width + padding * 2.0;
            let tip_height = font_size * 1.4 + padding * 2.0;

            let tip_x = self.mouse_x;
            let tip_y = self.mouse_y - tip_height - 4.0;

            let tip_rect = Rect::new(tip_x, tip_y, tip_width, tip_height);

            // Shadow
            commands.push(RenderCommand::DrawShadow {
                rect: tip_rect,
                color: Color::BLACK.with_alpha(0.3),
                offset_x: 0.0,
                offset_y: 2.0,
                blur_radius: 4.0,
                corner_radius: 4.0,
            });

            // Background
            commands.fill_rect(tip_rect, theme.surface, 4.0);

            // Border
            commands.draw_border(
                tip_rect,
                Border::rounded(theme.border, 1.0, 4.0),
            );

            // Text
            commands.draw_text(
                &self.text,
                tip_x + padding,
                tip_y + padding,
                theme.foreground,
                font_size,
                false,
                false,
                true,
            );
        }
    }

    fn on_event(&mut self, event: &Event, rect: Rect) -> EventResponse {
        match event {
            Event::MouseMove { x, y, .. } => {
                self.visible = rect.contains(*x, *y);
                self.mouse_x = *x;
                self.mouse_y = *y;
                if self.visible {
                    EventResponse::Consumed
                } else {
                    EventResponse::Ignored
                }
            }
            _ => self.child.on_event(event, rect),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::TextWidget;

    #[test]
    fn tooltip_wraps_child() {
        let child = TextWidget::new("inner", "hover me");
        let tip = Tooltip::new("tip1", "This is a tooltip", Box::new(child));
        let size = tip.measure(SizeConstraint::unbounded(), &Theme::dark());
        assert!(size.width > 0.0);
    }
}
