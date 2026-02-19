use soul_terminal_core::*;

/// A code block with optional syntax highlighting and line numbers.
pub struct CodeBlock {
    id: String,
    code: String,
    language: Option<String>,
    show_line_numbers: bool,
    block_style: BlockStyle,
    font_size: f32,
}

impl CodeBlock {
    pub fn new(id: impl Into<String>, code: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            code: code.into(),
            language: None,
            show_line_numbers: true,
            block_style: BlockStyle::default()
                .with_padding(Spacing::all(12.0))
                .with_corner_radius(6.0),
            font_size: 13.0,
        }
    }

    pub fn with_language(mut self, lang: impl Into<String>) -> Self {
        self.language = Some(lang.into());
        self
    }

    pub fn with_line_numbers(mut self, show: bool) -> Self {
        self.show_line_numbers = show;
        self
    }

    pub fn with_font_size(mut self, size: f32) -> Self {
        self.font_size = size;
        self
    }

    pub fn with_block_style(mut self, style: BlockStyle) -> Self {
        self.block_style = style;
        self
    }

    fn line_height(&self) -> f32 {
        self.font_size * 1.5
    }

    fn gutter_width(&self) -> f32 {
        if !self.show_line_numbers {
            return 0.0;
        }
        let line_count = self.code.lines().count();
        let digits = format!("{}", line_count).len();
        (digits as f32 + 1.0) * self.font_size * 0.6 + 8.0
    }
}

impl Widget for CodeBlock {
    fn id(&self) -> &str {
        &self.id
    }

    fn measure(&self, constraint: SizeConstraint, _theme: &Theme) -> MeasuredSize {
        let char_width = self.font_size * 0.6;
        let lh = self.line_height();
        let lines: Vec<&str> = self.code.lines().collect();
        let max_chars = lines.iter().map(|l| l.len()).max().unwrap_or(0);
        let gutter = self.gutter_width();

        let content_width = max_chars as f32 * char_width + gutter;
        let content_height = lines.len().max(1) as f32 * lh;

        let total_width = content_width + self.block_style.padding.horizontal();
        let total_height = content_height + self.block_style.padding.vertical();

        MeasuredSize::new(
            constraint.constrain_width(total_width),
            constraint.constrain_height(total_height),
        )
    }

    fn render(&self, rect: Rect, theme: &Theme, commands: &mut CommandBuffer) {
        // Use surface color for code block background
        let bg_style = BlockStyle {
            background: theme.surface,
            ..self.block_style.clone()
        };
        render_block_decorations(&bg_style, rect, commands);

        let inner = rect.inset(&self.block_style.padding);
        let lh = self.line_height();
        let gutter = self.gutter_width();

        commands.push_clip(inner);

        for (i, line) in self.code.lines().enumerate() {
            let y = inner.y + i as f32 * lh;

            // Line number
            if self.show_line_numbers {
                let num = format!("{}", i + 1);
                commands.draw_text(
                    &num,
                    inner.x,
                    y,
                    theme.dim,
                    self.font_size,
                    false,
                    false,
                    true,
                );
            }

            // Code line
            if !line.is_empty() {
                commands.draw_text(
                    line,
                    inner.x + gutter,
                    y,
                    theme.foreground,
                    self.font_size,
                    false,
                    false,
                    true,
                );
            }
        }

        commands.pop_clip();
    }

    fn block_style(&self) -> Option<&BlockStyle> {
        Some(&self.block_style)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code_block_measure() {
        let cb = CodeBlock::new("cb1", "fn main() {\n    println!(\"hello\");\n}");
        let size = cb.measure(SizeConstraint::unbounded(), &Theme::dark());
        assert!(size.width > 0.0);
        assert!(size.height > 0.0);
    }

    #[test]
    fn code_block_with_language() {
        let cb = CodeBlock::new("cb2", "let x = 42;").with_language("rust");
        let mut buf = CommandBuffer::new();
        cb.render(Rect::new(0.0, 0.0, 400.0, 200.0), &Theme::dark(), &mut buf);
        assert!(!buf.is_empty());
    }

    #[test]
    fn code_block_no_line_numbers() {
        let cb = CodeBlock::new("cb3", "hello").with_line_numbers(false);
        assert_eq!(cb.gutter_width(), 0.0);
    }
}
