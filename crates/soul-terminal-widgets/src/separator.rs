use soul_terminal_core::*;

/// A horizontal or vertical separator line.
pub struct Separator {
    id: String,
    thickness: f32,
    color: Option<Color>,
    margin: Spacing,
}

impl Separator {
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            thickness: 1.0,
            color: None,
            margin: Spacing::symmetric(4.0, 0.0),
        }
    }

    pub fn with_thickness(mut self, thickness: f32) -> Self {
        self.thickness = thickness;
        self
    }

    pub fn with_color(mut self, color: Color) -> Self {
        self.color = Some(color);
        self
    }

    pub fn with_margin(mut self, margin: Spacing) -> Self {
        self.margin = margin;
        self
    }
}

impl Widget for Separator {
    fn id(&self) -> &str {
        &self.id
    }

    fn measure(&self, constraint: SizeConstraint, _theme: &Theme) -> MeasuredSize {
        let height = self.thickness + self.margin.vertical();
        MeasuredSize::new(constraint.constrain_width(0.0), height)
    }

    fn render(&self, rect: Rect, theme: &Theme, commands: &mut CommandBuffer) {
        let color = self.color.unwrap_or(theme.border);
        let inner = rect.inset(&self.margin);
        commands.push(RenderCommand::DrawLine {
            x1: inner.x,
            y1: inner.y + inner.height / 2.0,
            x2: inner.right(),
            y2: inner.y + inner.height / 2.0,
            color,
            width: self.thickness,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn separator_measure() {
        let s = Separator::new("sep1");
        let size = s.measure(SizeConstraint::unbounded(), &Theme::dark());
        assert!(size.height > 0.0);
    }

    #[test]
    fn separator_renders_line() {
        let s = Separator::new("sep2");
        let mut buf = CommandBuffer::new();
        s.render(Rect::new(0.0, 0.0, 200.0, 10.0), &Theme::dark(), &mut buf);
        assert_eq!(buf.len(), 1);
        assert!(matches!(buf.commands[0], RenderCommand::DrawLine { .. }));
    }
}
