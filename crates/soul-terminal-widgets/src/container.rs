use soul_terminal_core::*;

/// A container that lays out children according to a layout config.
pub struct Container {
    id: String,
    block_style: BlockStyle,
    layout: LayoutConfig,
    children: Vec<Box<dyn Widget>>,
}

impl Container {
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            block_style: BlockStyle::default(),
            layout: LayoutConfig::default(),
            children: Vec::new(),
        }
    }

    pub fn with_block_style(mut self, style: BlockStyle) -> Self {
        self.block_style = style;
        self
    }

    pub fn with_layout(mut self, layout: LayoutConfig) -> Self {
        self.layout = layout;
        self
    }

    pub fn with_direction(mut self, direction: Direction) -> Self {
        self.layout.direction = direction;
        self
    }

    pub fn with_gap(mut self, gap: f32) -> Self {
        self.layout.gap = gap;
        self
    }

    pub fn with_align(mut self, align: Align) -> Self {
        self.layout.align = align;
        self
    }

    pub fn with_justify(mut self, justify: Justify) -> Self {
        self.layout.justify = justify;
        self
    }

    pub fn add_child(mut self, child: Box<dyn Widget>) -> Self {
        self.children.push(child);
        self
    }

    pub fn push(&mut self, child: Box<dyn Widget>) {
        self.children.push(child);
    }
}

impl Widget for Container {
    fn id(&self) -> &str {
        &self.id
    }

    fn measure(&self, constraint: SizeConstraint, theme: &Theme) -> MeasuredSize {
        let inner_constraint = SizeConstraint::loose(
            constraint.max_width - self.block_style.padding.horizontal(),
            constraint.max_height - self.block_style.padding.vertical(),
        );

        let child_sizes: Vec<MeasuredSize> = self
            .children
            .iter()
            .map(|c| c.measure(inner_constraint, theme))
            .collect();

        let content = measure_container(&self.layout, &child_sizes, inner_constraint);

        MeasuredSize::new(
            constraint.constrain_width(content.width + self.block_style.padding.horizontal()),
            constraint.constrain_height(content.height + self.block_style.padding.vertical()),
        )
    }

    fn render(&self, rect: Rect, theme: &Theme, commands: &mut CommandBuffer) {
        render_block_decorations(&self.block_style, rect, commands);

        let inner = rect.inset(&self.block_style.padding);

        let child_sizes: Vec<MeasuredSize> = self
            .children
            .iter()
            .map(|c| c.measure(SizeConstraint::loose(inner.width, inner.height), theme))
            .collect();

        let layout_children = resolve_layout(&self.layout, inner, &child_sizes);

        commands.push_clip(inner);
        for lc in &layout_children {
            self.children[lc.index].render(lc.rect, theme, commands);
        }
        commands.pop_clip();
    }

    fn on_event(&mut self, event: &Event, rect: Rect) -> EventResponse {
        let inner = rect.inset(&self.block_style.padding);
        let child_sizes: Vec<MeasuredSize> = self
            .children
            .iter()
            .map(|c| c.measure(SizeConstraint::loose(inner.width, inner.height), &Theme::dark()))
            .collect();
        let layout_children = resolve_layout(&self.layout, inner, &child_sizes);

        // Propagate events to children in reverse order (top-most first)
        for lc in layout_children.iter().rev() {
            if self.children[lc.index].on_event(event, lc.rect) == EventResponse::Consumed {
                return EventResponse::Consumed;
            }
        }
        EventResponse::Ignored
    }

    fn block_style(&self) -> Option<&BlockStyle> {
        Some(&self.block_style)
    }

    fn children(&self) -> &[Box<dyn Widget>] {
        &self.children
    }

    fn children_mut(&mut self) -> &mut [Box<dyn Widget>] {
        &mut self.children
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::TextWidget;

    #[test]
    fn container_with_children() {
        let c = Container::new("c1")
            .with_gap(8.0)
            .add_child(Box::new(TextWidget::new("t1", "hello")))
            .add_child(Box::new(TextWidget::new("t2", "world")));

        let size = c.measure(SizeConstraint::loose(400.0, 800.0), &Theme::dark());
        assert!(size.width > 0.0);
        assert!(size.height > 0.0);
    }

    #[test]
    fn container_renders_children() {
        let c = Container::new("c2")
            .add_child(Box::new(TextWidget::new("t1", "hello")));

        let mut buf = CommandBuffer::new();
        c.render(Rect::new(0.0, 0.0, 400.0, 200.0), &Theme::dark(), &mut buf);
        // Should have PushClip + DrawText + PopClip at minimum
        assert!(buf.len() >= 3);
    }
}
