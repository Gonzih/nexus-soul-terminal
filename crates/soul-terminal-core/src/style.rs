use serde::{Deserialize, Serialize};

use crate::color::Color;
use crate::rect::Spacing;

/// Border style for a widget.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Border {
    pub color: Color,
    pub width: f32,
    pub radius: f32,
}

impl Border {
    pub const NONE: Self = Self {
        color: Color::TRANSPARENT,
        width: 0.0,
        radius: 0.0,
    };

    pub fn new(color: Color, width: f32) -> Self {
        Self {
            color,
            width,
            radius: 0.0,
        }
    }

    pub fn rounded(color: Color, width: f32, radius: f32) -> Self {
        Self {
            color,
            width,
            radius,
        }
    }

    pub fn has_border(&self) -> bool {
        self.width > 0.0 && self.color.a > 0.0
    }
}

impl Default for Border {
    fn default() -> Self {
        Self::NONE
    }
}

/// Drop shadow.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Shadow {
    pub color: Color,
    pub offset_x: f32,
    pub offset_y: f32,
    pub blur_radius: f32,
}

impl Shadow {
    pub const NONE: Self = Self {
        color: Color::TRANSPARENT,
        offset_x: 0.0,
        offset_y: 0.0,
        blur_radius: 0.0,
    };

    pub fn new(color: Color, offset_x: f32, offset_y: f32, blur_radius: f32) -> Self {
        Self {
            color,
            offset_x,
            offset_y,
            blur_radius,
        }
    }

    pub fn has_shadow(&self) -> bool {
        self.color.a > 0.0 && (self.offset_x != 0.0 || self.offset_y != 0.0 || self.blur_radius > 0.0)
    }
}

impl Default for Shadow {
    fn default() -> Self {
        Self::NONE
    }
}

/// Text style.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TextStyle {
    pub color: Color,
    pub font_size: f32,
    pub bold: bool,
    pub italic: bool,
    pub monospace: bool,
    pub line_height: f32,
}

impl Default for TextStyle {
    fn default() -> Self {
        Self {
            color: Color::WHITE,
            font_size: 14.0,
            bold: false,
            italic: false,
            monospace: true,
            line_height: 1.4,
        }
    }
}

/// Cursor appearance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CursorStyle {
    Block,
    Line,
    Underline,
    Hidden,
}

impl Default for CursorStyle {
    fn default() -> Self {
        Self::Block
    }
}

/// Block-level style (background, border, padding, margin, shadow).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BlockStyle {
    pub background: Color,
    pub border: Border,
    pub padding: Spacing,
    pub margin: Spacing,
    pub shadow: Shadow,
    pub corner_radius: f32,
    pub min_width: Option<f32>,
    pub min_height: Option<f32>,
    pub max_width: Option<f32>,
    pub max_height: Option<f32>,
}

impl Default for BlockStyle {
    fn default() -> Self {
        Self {
            background: Color::TRANSPARENT,
            border: Border::NONE,
            padding: Spacing::ZERO,
            margin: Spacing::ZERO,
            shadow: Shadow::NONE,
            corner_radius: 0.0,
            min_width: None,
            min_height: None,
            max_width: None,
            max_height: None,
        }
    }
}

impl BlockStyle {
    pub fn with_background(mut self, color: Color) -> Self {
        self.background = color;
        self
    }

    pub fn with_padding(mut self, padding: Spacing) -> Self {
        self.padding = padding;
        self
    }

    pub fn with_margin(mut self, margin: Spacing) -> Self {
        self.margin = margin;
        self
    }

    pub fn with_border(mut self, border: Border) -> Self {
        self.border = border;
        self
    }

    pub fn with_corner_radius(mut self, radius: f32) -> Self {
        self.corner_radius = radius;
        self
    }

    pub fn with_shadow(mut self, shadow: Shadow) -> Self {
        self.shadow = shadow;
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn border_detection() {
        assert!(!Border::NONE.has_border());
        assert!(Border::new(Color::WHITE, 1.0).has_border());
        assert!(!Border::new(Color::TRANSPARENT, 1.0).has_border());
    }

    #[test]
    fn shadow_detection() {
        assert!(!Shadow::NONE.has_shadow());
        assert!(Shadow::new(Color::BLACK.with_alpha(0.5), 2.0, 2.0, 4.0).has_shadow());
    }

    #[test]
    fn block_style_builder() {
        let style = BlockStyle::default()
            .with_background(Color::BLACK)
            .with_padding(Spacing::all(8.0))
            .with_corner_radius(4.0);
        assert_eq!(style.background, Color::BLACK);
        assert_eq!(style.padding, Spacing::all(8.0));
        assert_eq!(style.corner_radius, 4.0);
    }
}
