use soul_terminal_core::*;

/// A clickable button widget.
pub struct Button {
    id: String,
    label: String,
    block_style: BlockStyle,
    font_size: f32,
    hovered: bool,
    pressed: bool,
    on_click: Option<Box<dyn FnMut()>>,
}

impl Button {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            block_style: BlockStyle::default()
                .with_padding(Spacing::symmetric(8.0, 16.0))
                .with_corner_radius(4.0),
            font_size: 14.0,
            hovered: false,
            pressed: false,
            on_click: None,
        }
    }

    pub fn with_block_style(mut self, style: BlockStyle) -> Self {
        self.block_style = style;
        self
    }

    pub fn with_on_click(mut self, f: impl FnMut() + 'static) -> Self {
        self.on_click = Some(Box::new(f));
        self
    }
}

impl Widget for Button {
    fn id(&self) -> &str {
        &self.id
    }

    fn measure(&self, constraint: SizeConstraint, _theme: &Theme) -> MeasuredSize {
        let char_width = self.font_size * 0.6;
        let text_width = self.label.len() as f32 * char_width;
        let text_height = self.font_size * 1.4;

        MeasuredSize::new(
            constraint.constrain_width(text_width + self.block_style.padding.horizontal()),
            constraint.constrain_height(text_height + self.block_style.padding.vertical()),
        )
    }

    fn render(&self, rect: Rect, theme: &Theme, commands: &mut CommandBuffer) {
        let bg = if self.pressed {
            theme.accent
        } else if self.hovered {
            theme.surface_hover
        } else {
            theme.surface
        };

        let style = BlockStyle {
            background: bg,
            border: Border::rounded(theme.border, 1.0, self.block_style.corner_radius),
            ..self.block_style.clone()
        };

        render_block_decorations(&style, rect, commands);

        let inner = rect.inset(&self.block_style.padding);
        commands.draw_text(
            &self.label,
            inner.x,
            inner.y,
            theme.foreground,
            self.font_size,
            false,
            false,
            true,
        );
    }

    fn on_event(&mut self, event: &Event, rect: Rect) -> EventResponse {
        match event {
            Event::MouseMove { x, y, .. } => {
                self.hovered = rect.contains(*x, *y);
                if self.hovered {
                    EventResponse::Consumed
                } else {
                    EventResponse::Ignored
                }
            }
            Event::MouseDown {
                button: MouseButton::Left,
                x,
                y,
                ..
            } => {
                if rect.contains(*x, *y) {
                    self.pressed = true;
                    EventResponse::Consumed
                } else {
                    EventResponse::Ignored
                }
            }
            Event::MouseUp {
                button: MouseButton::Left,
                x,
                y,
                ..
            } => {
                if self.pressed && rect.contains(*x, *y) {
                    self.pressed = false;
                    if let Some(ref mut cb) = self.on_click {
                        cb();
                    }
                    EventResponse::Consumed
                } else {
                    self.pressed = false;
                    EventResponse::Ignored
                }
            }
            _ => EventResponse::Ignored,
        }
    }

    fn block_style(&self) -> Option<&BlockStyle> {
        Some(&self.block_style)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn button_measure() {
        let b = Button::new("btn1", "Click Me");
        let size = b.measure(SizeConstraint::unbounded(), &Theme::dark());
        assert!(size.width > 0.0);
        assert!(size.height > 0.0);
    }

    #[test]
    fn button_hover() {
        let mut b = Button::new("btn2", "Hover");
        let rect = Rect::new(0.0, 0.0, 100.0, 40.0);
        let event = Event::MouseMove {
            x: 50.0,
            y: 20.0,
            modifiers: Modifiers::NONE,
        };
        let resp = b.on_event(&event, rect);
        assert_eq!(resp, EventResponse::Consumed);
        assert!(b.hovered);
    }

    #[test]
    fn button_click() {
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::Arc;

        let clicked = Arc::new(AtomicBool::new(false));
        let clicked_clone = clicked.clone();

        let mut b = Button::new("btn3", "Click").with_on_click(move || {
            clicked_clone.store(true, Ordering::SeqCst);
        });

        let rect = Rect::new(0.0, 0.0, 100.0, 40.0);

        // Mouse down
        b.on_event(
            &Event::MouseDown {
                button: MouseButton::Left,
                x: 50.0,
                y: 20.0,
                modifiers: Modifiers::NONE,
            },
            rect,
        );

        // Mouse up
        b.on_event(
            &Event::MouseUp {
                button: MouseButton::Left,
                x: 50.0,
                y: 20.0,
                modifiers: Modifiers::NONE,
            },
            rect,
        );

        assert!(clicked.load(Ordering::SeqCst));
    }
}
