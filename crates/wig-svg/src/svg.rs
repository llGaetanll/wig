use std::fmt::Write;

use wig_tree::Color;
use wig_tree::Content;
use wig_tree::Placed;

pub fn to_svg(root: &Placed) -> String {
    let (width, height) = (root.width, root.height);

    let mut out = String::new();
    let _ = writeln!(
        out,
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}">"#
    );
    push(root, &mut out, 1, &mut 0);
    out.push_str("</svg>\n");

    out
}

fn push(node: &Placed, out: &mut String, depth: usize, next: &mut usize) {
    let pad = "  ".repeat(depth);
    let opacity = if node.opacity < 1.0 {
        format!(r#" opacity="{}""#, node.opacity)
    } else {
        String::new()
    };
    let _ = writeln!(
        out,
        r#"{pad}<g id="{}" transform="translate({}, {})"{opacity}>"#,
        escape(&node.id),
        node.x,
        node.y
    );

    push_shadows(node, out, &pad, next);

    if let Some(background) = visible(node.background) {
        let _ = writeln!(
            out,
            r#"{pad}  <rect width="{}" height="{}" rx="{}" fill="{}" fill-opacity="{}"/>"#,
            node.width,
            node.height,
            node.border_radius,
            rgb(background),
            background.a
        );
    }

    if node.border.width > 0.0 && node.border.color.a > 0.0 {
        let _ = writeln!(
            out,
            r#"{pad}  <path d="{}" fill-rule="evenodd" fill="{}" fill-opacity="{}"/>"#,
            ring(node),
            rgb(node.border.color),
            node.border.color.a
        );
    }

    match &node.content {
        Content::Children(children) => {
            for child in children {
                push(child, out, depth + 1, next);
            }
        }
        Content::Text(paragraph) => {
            for line in &paragraph.lines {
                let _ = writeln!(
                    out,
                    r#"{pad}  <text x="0" y="{}" font-family="'{}'" font-size="{}" font-weight="{}" fill="{}" fill-opacity="{}" xml:space="preserve">{}</text>"#,
                    line.baseline,
                    escape(&paragraph.font),
                    paragraph.size,
                    paragraph.weight,
                    rgb(paragraph.color),
                    paragraph.color.a,
                    escape(&line.text)
                );
            }
        }
    }

    let _ = writeln!(out, "{pad}</g>");
}

fn push_shadows(node: &Placed, out: &mut String, pad: &str, next: &mut usize) {
    if node.shadow.is_empty() {
        return;
    }

    let id = *next;
    *next += 1;

    let (width, height) = (f64::from(node.width), f64::from(node.height));
    let reach = node
        .shadow
        .iter()
        .map(|shadow| {
            shadow.x.abs().max(shadow.y.abs()) + shadow.spread.max(0.0) + 2.0 * shadow.blur
        })
        .fold(0.0, f64::max)
        .ceil();
    let (across, along) = (width + 2.0 * reach, height + 2.0 * reach);

    let _ = writeln!(
        out,
        r#"{pad}  <clipPath id="outside-{id}"><path clip-rule="evenodd" d="M-{reach} -{reach}h{across}v{along}h-{across}z {}"/></clipPath>"#,
        outline(node, 0.0, node.border_radius)
    );
    let _ = writeln!(out, r#"{pad}  <g clip-path="url(#outside-{id})">"#);

    for (at, shadow) in node.shadow.iter().enumerate().rev() {
        let spread = shadow.spread;
        let radius = match node.border_radius > 0.0 {
            true => (node.border_radius + spread).max(0.0),
            false => 0.0,
        };
        let filter = match shadow.blur > 0.0 {
            true => {
                let _ = writeln!(
                    out,
                    r#"{pad}    <filter id="blur-{id}-{at}" filterUnits="userSpaceOnUse" x="-{reach}" y="-{reach}" width="{across}" height="{along}" color-interpolation-filters="sRGB"><feGaussianBlur stdDeviation="{}"/></filter>"#,
                    shadow.blur / 2.0
                );

                format!(r#" filter="url(#blur-{id}-{at})""#)
            }
            false => String::new(),
        };

        let _ = writeln!(
            out,
            r#"{pad}    <rect x="{}" y="{}" width="{}" height="{}" rx="{radius}" fill="{}" fill-opacity="{}"{filter}/>"#,
            shadow.x - spread,
            shadow.y - spread,
            (width + 2.0 * spread).max(0.0),
            (height + 2.0 * spread).max(0.0),
            rgb(shadow.color),
            shadow.color.a
        );
    }

    let _ = writeln!(out, "{pad}  </g>");
}

fn ring(node: &Placed) -> String {
    let inset = node.border.width;
    let outer = outline(node, 0.0, node.border_radius);
    let inner = outline(node, inset, (node.border_radius - inset).max(0.0));

    format!("{outer} {inner}")
}

fn outline(node: &Placed, inset: f64, radius: f64) -> String {
    let right = f64::from(node.width) - inset;
    let bottom = f64::from(node.height) - inset;
    let across = right - inset - 2.0 * radius;
    let along = bottom - inset - 2.0 * radius;
    let corner = |x: f64, y: f64| format!("a{radius} {radius} 0 0 1 {x} {y}");

    format!(
        "M{} {inset}h{across}{}v{along}{}h{}{}v{}{}z",
        inset + radius,
        corner(radius, radius),
        corner(-radius, radius),
        -across,
        corner(-radius, -radius),
        -along,
        corner(radius, -radius),
    )
}

fn visible(background: Option<Color>) -> Option<Color> {
    background.filter(|colour| colour.a > 0.0)
}

fn rgb(colour: Color) -> String {
    format!("rgb({}, {}, {})", colour.r, colour.g, colour.b)
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use crate::svg::to_svg;
    use wig_tree::Border;
    use wig_tree::Color;
    use wig_tree::Content;
    use wig_tree::Line;
    use wig_tree::Paragraph;
    use wig_tree::Placed;
    use wig_tree::Shadow;

    fn placed(id: &str, background: Color, content: Content) -> Placed {
        Placed {
            id: id.into(),
            x: 0,
            y: 0,
            width: 40,
            height: 20,
            border: Border::default(),
            border_radius: 4.0,
            shadow: Vec::new(),
            background: Some(background),
            opacity: 1.0,
            content,
        }
    }

    #[test]
    fn renders_a_box_with_a_text_child() {
        let greeting = Placed {
            x: 2,
            y: 3,
            background: None,
            ..placed(
                "greeting",
                Color::rgb(0, 0, 0),
                Content::Text(Paragraph {
                    font: "Liberation Sans".into(),
                    size: 14.0,
                    weight: 400.0,
                    color: Color::rgb(0, 0, 0),
                    lines: vec![Line {
                        text: "hi".into(),
                        baseline: 13,
                    }],
                }),
            )
        };
        let tree = placed(
            "root",
            Color::rgb(255, 0, 0),
            Content::Children(vec![greeting]),
        );

        assert_eq!(
            to_svg(&tree),
            concat!(
                "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"40\" height=\"20\" viewBox=\"0 0 40 20\">\n",
                "  <g id=\"root\" transform=\"translate(0, 0)\">\n",
                "    <rect width=\"40\" height=\"20\" rx=\"4\" fill=\"rgb(255, 0, 0)\" fill-opacity=\"1\"/>\n",
                "    <g id=\"greeting\" transform=\"translate(2, 3)\">\n",
                "      <text x=\"0\" y=\"13\" font-family=\"'Liberation Sans'\" font-size=\"14\" font-weight=\"400\" fill=\"rgb(0, 0, 0)\" fill-opacity=\"1\" xml:space=\"preserve\">hi</text>\n",
                "    </g>\n",
                "  </g>\n",
                "</svg>\n",
            )
        );
    }

    #[test]
    fn a_fill_that_cannot_be_seen_is_not_drawn() {
        let tree = placed(
            "root",
            Color::rgba(0, 0, 0, 0.0),
            Content::Children(Vec::new()),
        );

        assert!(!to_svg(&tree).contains("<rect"));
    }

    #[test]
    fn a_border_is_a_ring_inside_the_edge() {
        let tree = Placed {
            border: Border {
                width: 1.0,
                color: Color::rgb(0, 0, 255),
            },
            ..placed(
                "root",
                Color::rgba(0, 0, 0, 0.0),
                Content::Children(Vec::new()),
            )
        };
        let svg = to_svg(&tree);

        assert!(svg.contains("M4 0h32a4 4 0 0 1 4 4v12"));
        assert!(svg.contains("M4 1h32a3 3 0 0 1 3 3v12"));
    }

    #[test]
    fn the_first_shadow_is_painted_over_the_others_and_none_under_the_box() {
        let shade = |y, blur| Shadow {
            y,
            blur,
            color: Color::rgb(0, 0, 0),
            ..Shadow::default()
        };
        let tree = Placed {
            shadow: vec![shade(1.0, 0.0), shade(2.0, 6.0)],
            ..placed(
                "root",
                Color::rgb(255, 255, 255),
                Content::Children(Vec::new()),
            )
        };
        let svg = to_svg(&tree);
        let first = svg.find(r#"y="1""#).expect("the first shadow is drawn");
        let second = svg.find(r#"y="2""#).expect("the second shadow is drawn");

        assert!(second < first);
        assert!(svg.contains(r#"stdDeviation="3""#));
        assert!(svg.contains(r#"clip-path="url(#outside-0)""#));
    }
}
