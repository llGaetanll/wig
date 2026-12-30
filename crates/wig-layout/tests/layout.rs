use wig_layout::Error;
use wig_layout::layout;
use wig_tree::Align;
use wig_tree::Border;
use wig_tree::Content;
use wig_tree::Direction;
use wig_tree::Element;
use wig_tree::Node;
use wig_tree::Padding;
use wig_tree::Placed;
use wig_tree::Size;
use wig_tree::Style;
use wig_tree::Text;

fn node(id: &str, style: Style, children: Vec<Node>) -> Node {
    Node {
        id: id.to_owned(),
        element: Element::Box,
        style,
        children,
    }
}

fn text(content: &str) -> Node {
    Node {
        id: "text".to_owned(),
        element: Element::Text(Text::new(content)),
        style: Style::default(),
        children: Vec::new(),
    }
}

fn sized(width: f64, height: f64) -> Style {
    Style {
        width: Size::Px(width),
        height: Size::Px(height),
        ..Style::default()
    }
}

fn over() -> Style {
    Style {
        direction: Direction::Over,
        ..Style::default()
    }
}

fn place(root: &Node) -> Placed {
    layout(root).expect("the tree has a layout")
}

fn children(placed: &Placed) -> &[Placed] {
    match &placed.content {
        Content::Children(children) => children,
        Content::Text(_) => panic!("{} is text", placed.id),
    }
}

fn lines(placed: &Placed) -> Vec<&str> {
    match &placed.content {
        Content::Text(paragraph) => paragraph
            .lines
            .iter()
            .map(|line| line.text.as_str())
            .collect(),
        Content::Children(_) => panic!("{} is not text", placed.id),
    }
}

fn rect(placed: &Placed) -> (i32, i32, i32, i32) {
    (placed.x, placed.y, placed.width, placed.height)
}

#[test]
fn a_box_stacks_down_and_is_as_large_as_what_it_holds() {
    let root = place(&node(
        "root",
        Style {
            gap: 5.0,
            padding: Padding { x: 3.0, y: 4.0 },
            ..Style::default()
        },
        vec![
            node("a", sized(10.0, 20.0), vec![]),
            node("b", sized(30.0, 7.0), vec![]),
        ],
    ));

    assert_eq!(rect(&root), (0, 0, 36, 40));
    assert_eq!(rect(&children(&root)[0]), (3, 4, 10, 20));
    assert_eq!(rect(&children(&root)[1]), (3, 29, 30, 7));
}

#[test]
fn growing_children_share_the_space_that_is_left() {
    let grow = |grow| Style {
        grow,
        ..Style::default()
    };
    let root = place(&node(
        "root",
        Style {
            direction: Direction::Over,
            ..sized(100.0, 10.0)
        },
        vec![
            node("fixed", sized(10.0, 4.0), vec![]),
            node("one", grow(1.0), vec![]),
            node("two", grow(2.0), vec![]),
        ],
    ));
    let placed = children(&root);

    assert_eq!(rect(&placed[1]), (10, 0, 30, 10));
    assert_eq!(rect(&placed[2]), (40, 0, 60, 10));
}

#[test]
fn children_are_aligned_across_and_justified_along() {
    let root = place(&node(
        "root",
        Style {
            align: Align::Center,
            justify: Align::Finish,
            ..sized(100.0, 50.0)
        },
        vec![node("a", sized(20.0, 10.0), vec![])],
    ));

    assert_eq!(rect(&children(&root)[0]), (40, 40, 20, 10));
}

#[test]
fn thirds_land_on_whole_pixels_without_a_seam() {
    let third = || {
        node(
            "third",
            Style {
                grow: 1.0,
                ..Style::default()
            },
            vec![],
        )
    };
    let root = place(&node(
        "root",
        Style {
            direction: Direction::Over,
            ..sized(100.0, 10.0)
        },
        vec![third(), third(), third()],
    ));
    let placed = children(&root);

    assert_eq!(placed[0].x + placed[0].width, placed[1].x);
    assert_eq!(placed[1].x + placed[1].width, placed[2].x);
    assert_eq!(placed[2].x + placed[2].width, 100);
}

#[test]
fn text_stays_on_one_line_when_there_is_room() {
    let root = place(&node("root", over(), vec![text("one two three")]));

    assert_eq!(lines(&children(&root)[0]), ["one two three"]);
}

#[test]
fn text_wraps_between_words_and_pushes_down_what_follows() {
    let root = place(&node(
        "root",
        Style {
            width: Size::Px(60.0),
            ..Style::default()
        },
        vec![
            text("one two three four"),
            node("after", sized(5.0, 5.0), vec![]),
        ],
    ));
    let placed = children(&root);

    assert!(lines(&placed[0]).len() > 1);
    assert_eq!(lines(&placed[0]).join(" "), "one two three four");
    assert_eq!(placed[1].y, placed[0].height);
}

#[test]
fn a_font_that_is_not_installed_is_refused() {
    let mut root = text("hi");
    root.element = Element::Text(Text {
        font: "No Such Font".to_owned(),
        ..Text::new("hi")
    });

    assert_eq!(
        layout(&root),
        Err(Error::NoFont {
            id: "text".to_owned(),
            font: "No Such Font".to_owned(),
        })
    );
}

#[test]
fn text_without_a_size_is_refused() {
    let mut root = text("hi");
    root.element = Element::Text(Text {
        size: 0.0,
        ..Text::new("hi")
    });

    assert!(matches!(layout(&root), Err(Error::TextSize { .. })));
}

#[test]
fn heavier_text_is_measured_as_heavier() {
    let weighed = |weight| {
        let mut node = text("some words of text");
        node.element = Element::Text(Text {
            weight,
            ..Text::new("some words of text")
        });

        layout(&node)
    };

    let normal = weighed(400.0).expect("the tree has a layout");
    let bold = weighed(700.0).expect("the tree has a layout");

    assert!(bold.width > normal.width);
    assert!(matches!(weighed(450.0), Err(Error::TextWeight { .. })));
}

#[test]
fn a_radius_is_at_most_half_of_the_shorter_side() {
    let root = place(&node(
        "root",
        Style {
            border_radius: 50.0,
            ..sized(40.0, 21.0)
        },
        vec![],
    ));

    assert_eq!(root.border_radius, 10.5);
}

#[test]
fn a_border_takes_whole_pixels_inside_the_box() {
    let root = place(&node(
        "root",
        Style {
            border: Border {
                width: 1.6,
                ..Border::default()
            },
            padding: Padding { x: 3.0, y: 0.0 },
            ..sized(40.0, 20.0)
        },
        vec![node("a", Style::default(), vec![])],
    ));

    assert_eq!(root.border.width, 2.0);
    assert_eq!(rect(&children(&root)[0]), (5, 2, 30, 0));
}
