use crate::lerp::color;
use crate::lerp::scalar;
use crate::mismatch::Mismatch;
use wig_tree::Border;
use wig_tree::Element;
use wig_tree::Node;
use wig_tree::Padding;
use wig_tree::Shadow;
use wig_tree::Size;
use wig_tree::Style;
use wig_tree::Text;

pub struct Animation {
    keyframes: Vec<Node>,
}

impl Animation {
    pub fn new(keyframes: Vec<Node>) -> Result<Self, Mismatch> {
        let Some(first) = keyframes.first() else {
            return Err(Mismatch::TooFewKeyframes);
        };

        if keyframes.len() < 2 {
            return Err(Mismatch::TooFewKeyframes);
        }

        for keyframe in &keyframes[1..] {
            check(first, keyframe, &first.id)?;
        }

        Ok(Self { keyframes })
    }

    pub fn keyframes(&self) -> &[Node] {
        &self.keyframes
    }

    pub fn sample(&self, p: f64) -> Node {
        let p = p.clamp(0.0, 1.0);
        let last = self.keyframes.len() - 1;
        let scaled = p * last as f64;
        let segment = (scaled.floor() as usize).min(last - 1);
        let t = scaled - segment as f64;

        blend(&self.keyframes[segment], &self.keyframes[segment + 1], t)
    }
}

fn check(a: &Node, b: &Node, path: &str) -> Result<(), Mismatch> {
    if a.id != b.id {
        return Err(Mismatch::Id {
            path: path.to_owned(),
            found: b.id.clone(),
        });
    }

    if !alike(&a.element, &b.element) {
        return Err(Mismatch::Element {
            path: path.to_owned(),
        });
    }

    if a.children.len() != b.children.len() {
        return Err(Mismatch::Children {
            path: path.to_owned(),
            counts: (a.children.len(), b.children.len()),
        });
    }

    for (property, set) in [
        ("width", matching(a.style.width, b.style.width)),
        ("height", matching(a.style.height, b.style.height)),
        ("shadow", a.style.shadow.len() == b.style.shadow.len()),
        ("direction", a.style.direction == b.style.direction),
        ("align", a.style.align == b.style.align),
        ("justify", a.style.justify == b.style.justify),
        (
            "background",
            a.style.background.is_some() == b.style.background.is_some(),
        ),
    ] {
        if !set {
            return Err(Mismatch::Property {
                path: path.to_owned(),
                property,
            });
        }
    }

    for (left, right) in a.children.iter().zip(b.children.iter()) {
        check(left, right, &format!("{path}/{}", left.id))?;
    }

    Ok(())
}

fn alike(a: &Element, b: &Element) -> bool {
    match (a, b) {
        (Element::Box, Element::Box) => true,
        (Element::Text(a), Element::Text(b)) => {
            a.content == b.content && a.font == b.font && a.weight == b.weight
        }
        _ => false,
    }
}

fn matching(a: Size, b: Size) -> bool {
    matches!(
        (a, b),
        (Size::Auto, Size::Auto) | (Size::Px(_), Size::Px(_))
    )
}

fn blend(a: &Node, b: &Node, t: f64) -> Node {
    Node {
        id: a.id.clone(),
        element: blend_element(&a.element, &b.element, t),
        style: blend_style(&a.style, &b.style, t),
        children: a
            .children
            .iter()
            .zip(b.children.iter())
            .map(|(left, right)| blend(left, right, t))
            .collect(),
    }
}

fn blend_element(a: &Element, b: &Element, t: f64) -> Element {
    match (a, b) {
        (Element::Text(a), Element::Text(b)) => Element::Text(Text {
            size: scalar(a.size, b.size, t),
            color: color(a.color, b.color, t),
            ..a.clone()
        }),
        _ => a.clone(),
    }
}

fn blend_style(a: &Style, b: &Style, t: f64) -> Style {
    Style {
        width: blend_size(a.width, b.width, t),
        height: blend_size(a.height, b.height, t),
        border: Border {
            width: scalar(a.border.width, b.border.width, t),
            color: color(a.border.color, b.border.color, t),
        },
        border_radius: scalar(a.border_radius, b.border_radius, t),
        background: match (a.background, b.background) {
            (Some(left), Some(right)) => Some(color(left, right, t)),
            _ => a.background,
        },
        opacity: scalar(a.opacity, b.opacity, t),
        grow: scalar(a.grow, b.grow, t),
        gap: scalar(a.gap, b.gap, t),
        padding: Padding {
            x: scalar(a.padding.x, b.padding.x, t),
            y: scalar(a.padding.y, b.padding.y, t),
        },
        shadow: a
            .shadow
            .iter()
            .zip(&b.shadow)
            .map(|(left, right)| Shadow {
                x: scalar(left.x, right.x, t),
                y: scalar(left.y, right.y, t),
                blur: scalar(left.blur, right.blur, t),
                spread: scalar(left.spread, right.spread, t),
                color: color(left.color, right.color, t),
            })
            .collect(),
        direction: a.direction,
        align: a.align,
        justify: a.justify,
    }
}

fn blend_size(a: Size, b: Size, t: f64) -> Size {
    match (a, b) {
        (Size::Px(left), Size::Px(right)) => Size::Px(scalar(left, right, t)),
        _ => a,
    }
}
