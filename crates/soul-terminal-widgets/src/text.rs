use soul_terminal_core::*;

/// A text widget that renders one or more lines of styled text.
pub struct TextWidget {
    id: String,
    content: String,
    style: TextStyle,
    block_style: BlockStyle,
}

impl TextWidget {
    pub fn new(id: impl Into<String>, content: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            content: content.into(),
            style: TextStyle::default(),
            block_style: BlockStyle::default(),
        }
    }

    pub fn with_style(mut self, style: TextStyle) -> Self {
        self.style = style;
        self
    }

    pub fn with_block_style(mut self, style: BlockStyle) -> Self {
        self.block_style = style;
        self
    }

    pub fn with_color(mut self, color: Color) -> Self {
        self.style.color = color;
        self
    }

    pub fn with_font_size(mut self, size: f32) -> Self {
        self.style.font_size = size;
        self
    }

    pub fn with_bold(mut self, bold: bool) -> Self {
        self.style.bold = bold;
        self
    }

    pub fn content(&self) -> &str {
        &self.content
    }

    pub fn set_content(&mut self, content: impl Into<String>) {
        self.content = content.into();
    }

    fn line_height(&self) -> f32 {
        self.style.font_size * self.style.line_height
    }
}

impl Widget for TextWidget {
    fn id(&self) -> &str {
        &self.id
    }

    fn measure(&self, constraint: SizeConstraint, _theme: &Theme) -> MeasuredSize {
        let char_width = self.style.font_size * 0.6; // approximate monospace width
        let lh = self.line_height();
        let padding = &self.block_style.padding;

        let lines: Vec<&str> = self.content.lines().collect();
        let max_line_chars = lines.iter().map(|l| l.len()).max().unwrap_or(0);

        let content_width = max_line_chars as f32 * char_width;
        let content_height = lines.len().max(1) as f32 * lh;

        let total_width = content_width + padding.horizontal();
        let total_height = content_height + padding.vertical();

        MeasuredSize::new(
            constraint.constrain_width(total_width),
            constraint.constrain_height(total_height),
        )
    }

    fn render(&self, rect: Rect, _theme: &Theme, commands: &mut CommandBuffer) {
        render_block_decorations(&self.block_style, rect, commands);

        let inner = rect.inset(&self.block_style.padding);
        let lh = self.line_height();

        for (i, line) in self.content.lines().enumerate() {
            if !line.is_empty() {
                commands.draw_text(
                    line,
                    inner.x,
                    inner.y + i as f32 * lh,
                    self.style.color,
                    self.style.font_size,
                    self.style.bold,
                    self.style.italic,
                    self.style.monospace,
                );
            }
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
    fn text_measure() {
        let w = TextWidget::new("t1", "hello");
        let size = w.measure(SizeConstraint::unbounded(), &Theme::dark());
        assert!(size.width > 0.0);
        assert!(size.height > 0.0);
    }

    #[test]
    fn text_multiline() {
        let w = TextWidget::new("t2", "line1\nline2\nline3");
        let size = w.measure(SizeConstraint::unbounded(), &Theme::dark());
        let single = TextWidget::new("t3", "line1");
        let single_size = single.measure(SizeConstraint::unbounded(), &Theme::dark());
        assert!(size.height > single_size.height);
    }

    #[test]
    fn text_render_commands() {
        let w = TextWidget::new("t4", "hello\nworld");
        let mut buf = CommandBuffer::new();
        w.render(Rect::new(0.0, 0.0, 200.0, 100.0), &Theme::dark(), &mut buf);
        // Should have 2 DrawText commands
        let text_count = buf
            .commands
            .iter()
            .filter(|c| matches!(c, RenderCommand::DrawText { .. }))
            .count();
        assert_eq!(text_count, 2);
    }
}
