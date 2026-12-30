use wig_animate::Animation;
use wig_tree::Align;
use wig_tree::Color;
use wig_tree::Element;
use wig_tree::Node;
use wig_tree::Padding;
use wig_tree::Size;
use wig_tree::Style;
use wig_tree::Text;

pub fn opening() -> Animation {
    match Animation::new(vec![card(0.0), card(1.0)]) {
        Ok(animation) => animation,
        Err(err) => unreachable!("the keyframes are built from one function: {err}"),
    }
}

fn card(at: f64) -> Node {
    Node {
        id: "card".into(),
        element: Element::Box,
        style: Style {
            width: Size::Px(320.0),
            height: Size::Px(200.0),
            gap: 72.0 - 32.0 * at,
            padding: Padding {
                x: 24.0,
                y: 24.0 + 16.0 * at,
            },
            align: Align::Start,
            border_radius: 16.0,
            background: Some(Color::rgb(236, 236, 240)),
            ..Style::default()
        },
        children: vec![
            Node {
                id: "swatch".into(),
                element: Element::Box,
                style: Style {
                    width: Size::Px(96.0 + 64.0 * at),
                    height: Size::Px(64.0),
                    border_radius: 12.0,
                    background: Some(if at < 0.5 {
                        Color::rgb(200, 75, 49)
                    } else {
                        Color::rgb(49, 110, 200)
                    }),
                    ..Style::default()
                },
                children: Vec::new(),
            },
            Node {
                id: "label".into(),
                element: Element::Text(Text::new("wig")),
                style: Style {
                    opacity: at,
                    ..Style::default()
                },
                children: Vec::new(),
            },
        ],
    }
}
