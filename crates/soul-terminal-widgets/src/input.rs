use soul_terminal_core::*;

/// A single-line text input widget.
pub struct InputWidget {
    id: String,
    value: String,
    placeholder: String,
    cursor_pos: usize,
    focused: bool,
    block_style: BlockStyle,
    font_size: f32,
}

impl InputWidget {
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            value: String::new(),
            placeholder: String::new(),
            cursor_pos: 0,
            focused: false,
            block_style: BlockStyle::default()
                .with_padding(Spacing::symmetric(6.0, 8.0))
                .with_corner_radius(4.0),
            font_size: 14.0,
        }
    }

    pub fn with_placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn with_value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self.cursor_pos = self.value.len();
        self
    }

    pub fn value(&self) -> &str {
        &self.value
    }

    pub fn set_value(&mut self, value: impl Into<String>) {
        self.value = value.into();
        self.cursor_pos = self.cursor_pos.min(self.value.len());
    }
}

impl Widget for InputWidget {
    fn id(&self) -> &str {
        &self.id
    }

    fn measure(&self, constraint: SizeConstraint, _theme: &Theme) -> MeasuredSize {
        let height = self.font_size * 1.4 + self.block_style.padding.vertical();
        MeasuredSize::new(
            constraint.constrain_width(200.0 + self.block_style.padding.horizontal()),
            constraint.constrain_height(height),
        )
    }

    fn render(&self, rect: Rect, theme: &Theme, commands: &mut CommandBuffer) {
        let bg = if self.focused {
            theme.surface_hover
        } else {
            theme.surface
        };
        let border_color = if self.focused {
            theme.accent
        } else {
            theme.border
        };

        let style = BlockStyle {
            background: bg,
            border: Border::rounded(border_color, 1.0, self.block_style.corner_radius),
            ..self.block_style.clone()
        };
        render_block_decorations(&style, rect, commands);

        let inner = rect.inset(&self.block_style.padding);

        if self.value.is_empty() && !self.placeholder.is_empty() {
            commands.draw_text(
                &self.placeholder,
                inner.x,
                inner.y,
                theme.dim,
                self.font_size,
                false,
                false,
                true,
            );
        } else {
            commands.draw_text(
                &self.value,
                inner.x,
                inner.y,
                theme.foreground,
                self.font_size,
                false,
                false,
                true,
            );
        }

        // Draw cursor
        if self.focused {
            let char_width = self.font_size * 0.6;
            let cursor_x = inner.x + self.cursor_pos as f32 * char_width;
            commands.push(RenderCommand::FillRect {
                rect: Rect::new(cursor_x, inner.y, 2.0, self.font_size * 1.2),
                color: theme.cursor,
                corner_radius: 0.0,
            });
        }
    }

    fn on_event(&mut self, event: &Event, rect: Rect) -> EventResponse {
        match event {
            Event::MouseDown { x, y, .. } => {
                self.focused = rect.contains(*x, *y);
                if self.focused {
                    let inner = rect.inset(&self.block_style.padding);
                    let char_width = self.font_size * 0.6;
                    let rel_x = x - inner.x;
                    self.cursor_pos = ((rel_x / char_width).round() as usize).min(self.value.len());
                    EventResponse::Consumed
                } else {
                    EventResponse::Ignored
                }
            }
            Event::KeyDown { key, .. } if self.focused => match key {
                KeyEvent::Char(c) => {
                    self.value.insert(self.cursor_pos, *c);
                    self.cursor_pos += 1;
                    EventResponse::Consumed
                }
                KeyEvent::Named(Key::Backspace) => {
                    if self.cursor_pos > 0 {
                        self.cursor_pos -= 1;
                        self.value.remove(self.cursor_pos);
                    }
                    EventResponse::Consumed
                }
                KeyEvent::Named(Key::Delete) => {
                    if self.cursor_pos < self.value.len() {
                        self.value.remove(self.cursor_pos);
                    }
                    EventResponse::Consumed
                }
                KeyEvent::Named(Key::ArrowLeft) => {
                    self.cursor_pos = self.cursor_pos.saturating_sub(1);
                    EventResponse::Consumed
                }
                KeyEvent::Named(Key::ArrowRight) => {
                    self.cursor_pos = (self.cursor_pos + 1).min(self.value.len());
                    EventResponse::Consumed
                }
                KeyEvent::Named(Key::Home) => {
                    self.cursor_pos = 0;
                    EventResponse::Consumed
                }
                KeyEvent::Named(Key::End) => {
                    self.cursor_pos = self.value.len();
                    EventResponse::Consumed
                }
                _ => EventResponse::Ignored,
            },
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
    fn input_typing() {
        let mut input = InputWidget::new("input1");
        let rect = Rect::new(0.0, 0.0, 200.0, 30.0);

        // Focus
        input.on_event(
            &Event::MouseDown {
                button: MouseButton::Left,
                x: 10.0,
                y: 10.0,
                modifiers: Modifiers::NONE,
            },
            rect,
        );
        assert!(input.focused);

        // Type "hi"
        input.on_event(
            &Event::KeyDown {
                key: KeyEvent::Char('h'),
                modifiers: Modifiers::NONE,
            },
            rect,
        );
        input.on_event(
            &Event::KeyDown {
                key: KeyEvent::Char('i'),
                modifiers: Modifiers::NONE,
            },
            rect,
        );
        assert_eq!(input.value(), "hi");

        // Backspace
        input.on_event(
            &Event::KeyDown {
                key: KeyEvent::Named(Key::Backspace),
                modifiers: Modifiers::NONE,
            },
            rect,
        );
        assert_eq!(input.value(), "h");
    }

    #[test]
    fn input_placeholder() {
        let input = InputWidget::new("input2").with_placeholder("Type here...");
        let mut buf = CommandBuffer::new();
        input.render(Rect::new(0.0, 0.0, 200.0, 30.0), &Theme::dark(), &mut buf);
        // Should render placeholder text
        let has_text = buf
            .commands
            .iter()
            .any(|c| matches!(c, RenderCommand::DrawText { text, .. } if text == "Type here..."));
        assert!(has_text);
    }
}
