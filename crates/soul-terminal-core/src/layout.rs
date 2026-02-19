use serde::{Deserialize, Serialize};

use crate::rect::{Rect, SizeConstraint};
use crate::widget::MeasuredSize;

/// Layout direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Direction {
    /// Children arranged horizontally (left to right).
    Row,
    /// Children arranged vertically (top to bottom).
    Column,
}

impl Default for Direction {
    fn default() -> Self {
        Self::Column
    }
}

/// Cross-axis alignment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Align {
    Start,
    Center,
    End,
    Stretch,
}

impl Default for Align {
    fn default() -> Self {
        Self::Start
    }
}

/// Main-axis content justification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Justify {
    Start,
    Center,
    End,
    SpaceBetween,
    SpaceAround,
    SpaceEvenly,
}

impl Default for Justify {
    fn default() -> Self {
        Self::Start
    }
}

/// Layout configuration for a container.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LayoutConfig {
    pub direction: Direction,
    pub align: Align,
    pub justify: Justify,
    pub gap: f32,
    pub wrap: bool,
}

impl Default for LayoutConfig {
    fn default() -> Self {
        Self {
            direction: Direction::Column,
            align: Align::Stretch,
            justify: Justify::Start,
            gap: 0.0,
            wrap: false,
        }
    }
}

/// A resolved child rect from layout.
#[derive(Debug, Clone, Copy)]
pub struct LayoutChild {
    pub rect: Rect,
    pub index: usize,
}

/// Resolve layout for a list of measured children inside a container.
pub fn resolve_layout(
    config: &LayoutConfig,
    container: Rect,
    children: &[MeasuredSize],
) -> Vec<LayoutChild> {
    if children.is_empty() {
        return Vec::new();
    }

    let mut result = Vec::with_capacity(children.len());

    match config.direction {
        Direction::Column => {
            layout_axis(
                config,
                container,
                children,
                &mut result,
                true, // vertical
            );
        }
        Direction::Row => {
            layout_axis(
                config,
                container,
                children,
                &mut result,
                false, // horizontal
            );
        }
    }

    result
}

fn layout_axis(
    config: &LayoutConfig,
    container: Rect,
    children: &[MeasuredSize],
    result: &mut Vec<LayoutChild>,
    vertical: bool,
) {
    let container_main = if vertical { container.height } else { container.width };
    let container_cross = if vertical { container.width } else { container.height };

    // Total main-axis space consumed by children + gaps
    let total_children_main: f32 = children
        .iter()
        .map(|c| if vertical { c.height } else { c.width })
        .sum();
    let total_gaps = config.gap * (children.len().saturating_sub(1)) as f32;
    let remaining = (container_main - total_children_main - total_gaps).max(0.0);

    // Starting offset based on justification
    let (mut main_offset, extra_gap) = match config.justify {
        Justify::Start => (0.0, 0.0),
        Justify::End => (remaining, 0.0),
        Justify::Center => (remaining / 2.0, 0.0),
        Justify::SpaceBetween => {
            if children.len() > 1 {
                (0.0, remaining / (children.len() - 1) as f32)
            } else {
                (0.0, 0.0)
            }
        }
        Justify::SpaceAround => {
            let space = remaining / children.len() as f32;
            (space / 2.0, space)
        }
        Justify::SpaceEvenly => {
            let space = remaining / (children.len() + 1) as f32;
            (space, space)
        }
    };

    for (i, child) in children.iter().enumerate() {
        let child_main = if vertical { child.height } else { child.width };
        let child_cross = if vertical { child.width } else { child.height };

        // Cross-axis alignment
        let cross_offset = match config.align {
            Align::Start => 0.0,
            Align::End => container_cross - child_cross,
            Align::Center => (container_cross - child_cross) / 2.0,
            Align::Stretch => 0.0,
        };

        let cross_size = if config.align == Align::Stretch {
            container_cross
        } else {
            child_cross
        };

        let rect = if vertical {
            Rect::new(
                container.x + cross_offset,
                container.y + main_offset,
                cross_size,
                child_main,
            )
        } else {
            Rect::new(
                container.x + main_offset,
                container.y + cross_offset,
                child_main,
                cross_size,
            )
        };

        result.push(LayoutChild { rect, index: i });
        main_offset += child_main + config.gap + extra_gap;
    }
}

/// Measure a container's size based on its children.
pub fn measure_container(
    config: &LayoutConfig,
    children: &[MeasuredSize],
    constraint: SizeConstraint,
) -> MeasuredSize {
    if children.is_empty() {
        return MeasuredSize::zero();
    }

    let total_gap = config.gap * (children.len().saturating_sub(1)) as f32;

    match config.direction {
        Direction::Column => {
            let max_width = children.iter().map(|c| c.width).fold(0.0f32, f32::max);
            let total_height: f32 = children.iter().map(|c| c.height).sum::<f32>() + total_gap;
            MeasuredSize::new(
                constraint.constrain_width(max_width),
                constraint.constrain_height(total_height),
            )
        }
        Direction::Row => {
            let total_width: f32 = children.iter().map(|c| c.width).sum::<f32>() + total_gap;
            let max_height = children.iter().map(|c| c.height).fold(0.0f32, f32::max);
            MeasuredSize::new(
                constraint.constrain_width(total_width),
                constraint.constrain_height(max_height),
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn column_layout_start() {
        let config = LayoutConfig {
            direction: Direction::Column,
            justify: Justify::Start,
            align: Align::Start,
            gap: 0.0,
            wrap: false,
        };
        let container = Rect::new(0.0, 0.0, 200.0, 400.0);
        let children = vec![
            MeasuredSize::new(100.0, 50.0),
            MeasuredSize::new(80.0, 30.0),
        ];
        let result = resolve_layout(&config, container, &children);
        assert_eq!(result.len(), 2);
        assert_eq!(result[0].rect.y, 0.0);
        assert_eq!(result[0].rect.height, 50.0);
        assert_eq!(result[1].rect.y, 50.0);
        assert_eq!(result[1].rect.height, 30.0);
    }

    #[test]
    fn row_layout_center() {
        let config = LayoutConfig {
            direction: Direction::Row,
            justify: Justify::Center,
            align: Align::Center,
            gap: 10.0,
            wrap: false,
        };
        let container = Rect::new(0.0, 0.0, 300.0, 100.0);
        let children = vec![
            MeasuredSize::new(50.0, 40.0),
            MeasuredSize::new(50.0, 60.0),
        ];
        let result = resolve_layout(&config, container, &children);
        assert_eq!(result.len(), 2);
        // Total content: 50 + 10 + 50 = 110, remaining 190, offset = 95
        assert!((result[0].rect.x - 95.0).abs() < 0.01);
    }

    #[test]
    fn column_stretch_alignment() {
        let config = LayoutConfig {
            direction: Direction::Column,
            align: Align::Stretch,
            ..Default::default()
        };
        let container = Rect::new(0.0, 0.0, 200.0, 400.0);
        let children = vec![MeasuredSize::new(80.0, 50.0)];
        let result = resolve_layout(&config, container, &children);
        assert_eq!(result[0].rect.width, 200.0); // stretched to container width
    }

    #[test]
    fn measure_column() {
        let config = LayoutConfig {
            direction: Direction::Column,
            gap: 5.0,
            ..Default::default()
        };
        let children = vec![
            MeasuredSize::new(100.0, 20.0),
            MeasuredSize::new(80.0, 30.0),
            MeasuredSize::new(120.0, 25.0),
        ];
        let size = measure_container(&config, &children, SizeConstraint::unbounded());
        assert_eq!(size.width, 120.0); // max width
        assert_eq!(size.height, 85.0); // 20+30+25 + 5*2 gaps
    }

    #[test]
    fn space_between() {
        let config = LayoutConfig {
            direction: Direction::Row,
            justify: Justify::SpaceBetween,
            align: Align::Start,
            gap: 0.0,
            wrap: false,
        };
        let container = Rect::new(0.0, 0.0, 300.0, 100.0);
        let children = vec![
            MeasuredSize::new(50.0, 40.0),
            MeasuredSize::new(50.0, 40.0),
            MeasuredSize::new(50.0, 40.0),
        ];
        let result = resolve_layout(&config, container, &children);
        assert!((result[0].rect.x - 0.0).abs() < 0.01);
        assert!((result[2].rect.x - 250.0).abs() < 0.01);
    }
}
