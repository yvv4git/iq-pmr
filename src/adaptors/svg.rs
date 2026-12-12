use crate::domain::{Cell, Fill, Shape};
use crate::ports::Renderer;

const STROKE: &str = "#1f2937";

pub struct SvgRenderer;

impl Renderer for SvgRenderer {
    fn render_cell(&self, cell: &Cell) -> String {
        render_cell(cell)
    }
}

pub fn render_cell(cell: &Cell) -> String {
    let style = match cell.fill {
        Fill::Outline => format!(r#"fill="none" stroke="{STROKE}" stroke-width="2""#),
        Fill::Solid => format!(r#"fill="{STROKE}" stroke="{STROKE}" stroke-width="2""#),
        Fill::Dashed => {
            format!(r#"fill="none" stroke="{STROKE}" stroke-width="2" stroke-dasharray="6 4""#)
        }
    };

    let radius = if cell.count >= 3 { 11 } else { 15 };
    let mut shapes = String::new();
    for (cx, cy) in positions(cell.count) {
        shapes.push_str(&shape_markup(
            cell.shape,
            cx,
            cy,
            radius,
            cell.rotation,
            &style,
        ));
        shapes.push('\n');
    }

    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100" role="img" aria-label="matrix cell">{shapes}</svg>"#
    )
}

fn positions(count: u8) -> Vec<(i32, i32)> {
    match count {
        1 => vec![(50, 50)],
        2 => vec![(33, 50), (67, 50)],
        3 => vec![(25, 50), (50, 50), (75, 50)],
        _ => vec![(33, 33), (67, 33), (33, 67), (67, 67)],
    }
}

fn shape_markup(shape: Shape, cx: i32, cy: i32, r: i32, rotation: u8, style: &str) -> String {
    let body = match shape {
        Shape::Circle => format!(r#"<circle cx="{cx}" cy="{cy}" r="{r}" {style}/>"#),
        Shape::Square => format!(
            r#"<rect x="{}" y="{}" width="{}" height="{}" {style}/>"#,
            cx - r,
            cy - r,
            r * 2,
            r * 2
        ),
        Shape::Triangle => format!(
            r#"<polygon points="{cx},{}, {},{} {},{}" {style}/>"#,
            cy - r,
            cx - r,
            cy + r,
            cx + r,
            cy + r
        ),
        Shape::Diamond => {
            let points = [(cx, cy - r), (cx + r, cy), (cx, cy + r), (cx - r, cy)];
            let points = points
                .iter()
                .map(|(x, y)| format!("{x},{y}"))
                .collect::<Vec<_>>()
                .join(" ");
            format!(r#"<polygon points="{points}" {style}/>"#)
        }
        Shape::Hexagon => {
            let points = [
                (cx + r, cy),
                (cx + r / 2, cy - r),
                (cx - r / 2, cy - r),
                (cx - r, cy),
                (cx - r / 2, cy + r),
                (cx + r / 2, cy + r),
            ];
            let points = points
                .iter()
                .map(|(x, y)| format!("{x},{y}"))
                .collect::<Vec<_>>()
                .join(" ");
            format!(r#"<polygon points="{points}" {style}/>"#)
        }
    };

    if rotation == 0 {
        format!(r#"<g>{body}</g>"#)
    } else {
        let angle = rotation as i32 * 90;
        format!(r#"<g transform="rotate({angle} {cx} {cy})">{body}</g>"#)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_valid_svg() {
        let cell = Cell {
            shape: Shape::Circle,
            count: 2,
            rotation: 1,
            fill: Fill::Solid,
        };

        let svg = render_cell(&cell);
        assert!(svg.starts_with("<svg"));
        assert!(svg.ends_with("</svg>"));
        assert!(svg.contains("<circle"));
        assert!(svg.contains("rotate(90 33 50)"));
    }

    #[test]
    fn renders_each_shape() {
        for shape in [
            Shape::Circle,
            Shape::Square,
            Shape::Triangle,
            Shape::Diamond,
            Shape::Hexagon,
        ] {
            let svg = render_cell(&Cell {
                shape,
                count: 4,
                rotation: 0,
                fill: Fill::Outline,
            });
            assert!(svg.contains("<svg"));
            assert!(svg.contains("</svg>"));
        }
    }
}
