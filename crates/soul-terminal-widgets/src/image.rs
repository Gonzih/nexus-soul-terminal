use soul_terminal_core::*;

/// An image widget that references a texture by ID.
pub struct ImageWidget {
    id: String,
    texture_id: u64,
    width: f32,
    height: f32,
    block_style: BlockStyle,
}

impl ImageWidget {
    pub fn new(id: impl Into<String>, texture_id: u64, width: f32, height: f32) -> Self {
        Self {
            id: id.into(),
            texture_id,
            width,
            height,
            block_style: BlockStyle::default(),
        }
    }

    pub fn with_block_style(mut self, style: BlockStyle) -> Self {
        self.block_style = style;
        self
    }

    pub fn set_texture(&mut self, texture_id: u64) {
        self.texture_id = texture_id;
    }
}

impl Widget for ImageWidget {
    fn id(&self) -> &str {
        &self.id
    }

    fn measure(&self, constraint: SizeConstraint, _theme: &Theme) -> MeasuredSize {
        let w = self.width + self.block_style.padding.horizontal();
        let h = self.height + self.block_style.padding.vertical();
        MeasuredSize::new(constraint.constrain_width(w), constraint.constrain_height(h))
    }

    fn render(&self, rect: Rect, _theme: &Theme, commands: &mut CommandBuffer) {
        render_block_decorations(&self.block_style, rect, commands);
        let inner = rect.inset(&self.block_style.padding);
        commands.push(RenderCommand::DrawImage {
            rect: inner,
            texture_id: self.texture_id,
        });
    }

    fn block_style(&self) -> Option<&BlockStyle> {
        Some(&self.block_style)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn image_measure() {
        let w = ImageWidget::new("img1", 1, 128.0, 64.0);
        let size = w.measure(SizeConstraint::unbounded(), &Theme::dark());
        assert_eq!(size.width, 128.0);
        assert_eq!(size.height, 64.0);
    }
}
