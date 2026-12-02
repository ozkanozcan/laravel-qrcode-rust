use std::fmt::Write as _;

use crate::options::{Color, Style};
use crate::qr::{Matrix, RenderOptions};

pub(crate) fn render(matrix: &Matrix, options: &RenderOptions, prolog: bool) -> String {
    let margin = options.margin as usize;
    let total = matrix.width() + margin * 2;
    let size = options.size;
    let mut svg = String::with_capacity(total * total / 2 + 256);

    if prolog {
        svg.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    }
    let _ = write!(
        svg,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" version=\"1.1\" width=\"{size}\" height=\"{size}\" viewBox=\"0 0 {total} {total}\" shape-rendering=\"crispEdges\">"
    );

    if !options.background.is_transparent() {
        let _ = write!(
            svg,
            "<rect width=\"{total}\" height=\"{total}\"{}/>",
            fill(options.background)
        );
    }

    let _ = write!(svg, "<path{} d=\"", fill(options.foreground));

    for y in 0..matrix.width() {
        let mut x = 0;

        while x < matrix.width() {
            if !matrix.is_dark(x, y) {
                x += 1;
                continue;
            }

            if options.style == Style::Dot && !matrix.is_finder(x, y) {
                let _ = write!(
                    svg,
                    "M{},{}.5a.5,.5 0 1,0 1,0a.5,.5 0 1,0 -1,0z",
                    x + margin,
                    y + margin
                );
                x += 1;
                continue;
            }

            let start = x;
            while x < matrix.width()
                && matrix.is_dark(x, y)
                && (options.style == Style::Square || matrix.is_finder(x, y))
            {
                x += 1;
            }

            let _ = write!(
                svg,
                "M{},{}h{}v1h-{}z",
                start + margin,
                y + margin,
                x - start,
                x - start
            );
        }
    }

    svg.push_str("\"/></svg>");

    if prolog {
        svg.push('\n');
    }

    svg
}

fn fill(color: Color) -> String {
    if color.is_opaque() {
        format!(" fill=\"{}\"", color.rgb_hex())
    } else {
        format!(
            " fill=\"{}\" fill-opacity=\"{}\"",
            color.rgb_hex(),
            (f64::from(color.a) / 255.0 * 1000.0).round() / 1000.0
        )
    }
}
