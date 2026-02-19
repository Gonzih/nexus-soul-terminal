use soul_terminal_core::*;

/// A scrollable container for content that exceeds visible area.
pub struct ScrollView {
    id: String,
    child: Box<dyn Widget>,
    scroll_offset: f32,
    block_style: BlockStyle,
}

impl ScrollView {
    pub fn new(id: impl Into<String>, child: Box<dyn Widget>) -> Self {
        Self {
            id: id.into(),
            child,
            scroll_offset: 0.0,
            block_style: BlockStyle::default(),
        }
    }

    pub fn with_block_style(mut self, style: BlockStyle) -> Self {
        self.block_style = style;
        self
    }

    pub fn scroll_offset(&self) -> f32 {
        self.scroll_offset
    }

    pub fn set_scroll_offset(&mut self, offset: f32) {
        self.scroll_offset = offset.max(0.0);
    }
}

impl Widget for ScrollView {
    fn id(&self) -> &str {
        &self.id
    }

    fn measure(&self, constraint: SizeConstraint, theme: &Theme) -> MeasuredSize {
        // The scroll view takes its constrained size, not child's full size
        let child_size = self.child.measure(
            SizeConstraint::loose(constraint.max_width, f32::INFINITY),
            theme,
        );
        MeasuredSize::new(
            constraint.constrain_width(child_size.width),
            constraint.constrain_height(child_size.height),
        )
    }

    fn render(&self, rect: Rect, theme: &Theme, commands: &mut CommandBuffer) {
        render_block_decorations(&self.block_style, rect, commands);

        let inner = rect.inset(&self.block_style.padding);
        commands.push_clip(inner);

        // Render child offset by scroll position
        let child_size = self.child.measure(
            SizeConstraint::loose(inner.width, f32::INFINITY),
            theme,
        );
        let child_rect = Rect::new(
            inner.x,
            inner.y - self.scroll_offset,
            inner.width,
            child_size.height,
        );
        self.child.render(child_rect, theme, commands);

        // Scrollbar
        if child_size.height > inner.height {
            let scrollbar_height = (inner.height / child_size.height * inner.height).max(20.0);
            let max_scroll = child_size.height - inner.height;
            let scrollbar_y =
                inner.y + (self.scroll_offset / max_scroll) * (inner.height - scrollbar_height);
            let scrollbar_width = 4.0;

            commands.fill_rect(
                Rect::new(
                    inner.right() - scrollbar_width - 2.0,
                    scrollbar_y,
                    scrollbar_width,
                    scrollbar_height,
                ),
                theme.dim.with_alpha(0.5),
                2.0,
            );
        }

        commands.pop_clip();
    }

    fn on_event(&mut self, event: &Event, rect: Rect) -> EventResponse {
        let inner = rect.inset(&self.block_style.padding);
        match event {
            Event::Scroll { delta, x, y, .. } => {
                if inner.contains(*x, *y) {
                    let child_size = self.child.measure(
                        SizeConstraint::loose(inner.width, f32::INFINITY),
                        &Theme::dark(),
                    );
                    let max_scroll = (child_size.height - inner.height).max(0.0);
                    self.scroll_offset =
                        (self.scroll_offset - delta.y * 20.0).clamp(0.0, max_scroll);
                    EventResponse::Consumed
                } else {
                    EventResponse::Ignored
                }
            }
            _ => {
                // Translate event coordinates for child
                let child_size = self.child.measure(
                    SizeConstraint::loose(inner.width, f32::INFINITY),
                    &Theme::dark(),
                );
                let child_rect = Rect::new(
                    inner.x,
                    inner.y - self.scroll_offset,
                    inner.width,
                    child_size.height,
                );
                self.child.on_event(event, child_rect)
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
    use crate::TextWidget;

    #[test]
    fn scroll_offset() {
        let child = TextWidget::new("t1", "line\n".repeat(100).trim());
        let mut sv = ScrollView::new("sv1", Box::new(child));
        assert_eq!(sv.scroll_offset(), 0.0);
        sv.set_scroll_offset(50.0);
        assert_eq!(sv.scroll_offset(), 50.0);
    }

    #[test]
    fn scroll_no_negative() {
        let child = TextWidget::new("t2", "hello");
        let mut sv = ScrollView::new("sv2", Box::new(child));
        sv.set_scroll_offset(-10.0);
        assert_eq!(sv.scroll_offset(), 0.0);
    }
}
