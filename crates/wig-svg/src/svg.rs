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
    push(root, &mut out, 1);
    out.push_str("</svg>\n");

    out
}

fn push(node: &Placed, out: &mut String, depth: usize) {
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

    match &node.content {
        Content::Children(children) => {
            for child in children {
                push(child, out, depth + 1);
            }
        }
        Content::Text(paragraph) => {
            for line in &paragraph.lines {
                let _ = writeln!(
                    out,
                    r#"{pad}  <text x="0" y="{}" font-family="'{}'" font-size="{}" fill="{}" fill-opacity="{}" xml:space="preserve">{}</text>"#,
                    line.baseline,
                    escape(&paragraph.font),
                    paragraph.size,
                    rgb(paragraph.color),
                    paragraph.color.a,
                    escape(&line.text)
                );
            }
        }
    }

    let _ = writeln!(out, "{pad}</g>");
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
    use wig_tree::Color;
    use wig_tree::Content;
    use wig_tree::Line;
    use wig_tree::Paragraph;
    use wig_tree::Placed;

    fn placed(id: &str, background: Color, content: Content) -> Placed {
        Placed {
            id: id.into(),
            x: 0,
            y: 0,
            width: 40,
            height: 20,
            border_radius: 4.0,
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
                "      <text x=\"0\" y=\"13\" font-family=\"'Liberation Sans'\" font-size=\"14\" fill=\"rgb(0, 0, 0)\" fill-opacity=\"1\" xml:space=\"preserve\">hi</text>\n",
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
}
