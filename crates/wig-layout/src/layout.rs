use taffy::AlignItems;
use taffy::AvailableSpace;
use taffy::Dimension;
use taffy::Display;
use taffy::FlexDirection;
use taffy::JustifyContent;
use taffy::NodeId;
use taffy::Rect;
use taffy::TaffyTree;
use taffy::compute_leaf_layout;
use taffy::prelude::TaffyMaxContent;
use taffy::style_helpers::auto;
use taffy::style_helpers::length;

use crate::error::Error;
use crate::font::weight;
use crate::typesetter::Typesetter;
use wig_tree::Align;
use wig_tree::Border;
use wig_tree::Content;
use wig_tree::Direction;
use wig_tree::Element;
use wig_tree::Node;
use wig_tree::Placed;
use wig_tree::Shadow;
use wig_tree::Size;
use wig_tree::Style;
use wig_tree::Text;

pub fn layout(root: &Node) -> Result<Placed, Error> {
    let typesetter = Typesetter::new();
    let mut tree = TaffyTree::new();
    let id = add(root, &typesetter, &mut tree)?;

    tree.compute_layout_with_measure(
        id,
        taffy::Size::MAX_CONTENT,
        |inputs, _, text: Option<&mut Text>, style| {
            compute_leaf_layout(
                inputs,
                style,
                |_, _| 0.0,
                |known, available| match text {
                    Some(text) => {
                        let (width, height) =
                            typesetter.measure(text, room(known.width, available.width));

                        taffy::Size { width, height }
                    }
                    None => taffy::Size::ZERO,
                },
            )
        },
    )
    .map_err(solver)?;

    place(root, id, &typesetter, &tree)
}

fn add(node: &Node, typesetter: &Typesetter, tree: &mut TaffyTree<Text>) -> Result<NodeId, Error> {
    let style = translate(&node.style);

    if let Element::Text(text) = &node.element {
        if !typesetter.has(&text.font) {
            return Err(Error::NoFont {
                id: node.id.clone(),
                font: text.font.clone(),
            });
        }

        if !text.size.is_finite() || text.size <= 0.0 {
            return Err(Error::TextSize {
                id: node.id.clone(),
                size: text.size,
            });
        }

        if weight(text.weight).is_none() {
            return Err(Error::TextWeight {
                id: node.id.clone(),
                weight: text.weight,
            });
        }

        return tree
            .new_leaf_with_context(style, text.clone())
            .map_err(solver);
    }

    let children = node
        .children
        .iter()
        .map(|child| add(child, typesetter, tree))
        .collect::<Result<Vec<NodeId>, Error>>()?;

    tree.new_with_children(style, &children).map_err(solver)
}

fn place(
    node: &Node,
    id: NodeId,
    typesetter: &Typesetter,
    tree: &TaffyTree<Text>,
) -> Result<Placed, Error> {
    let found = tree.layout(id).map_err(solver)?;

    let content = match &node.element {
        Element::Text(text) => {
            Content::Text(typesetter.paragraph(text, tree.unrounded_layout(id).size.width))
        }
        Element::Box => {
            let ids = tree.children(id).map_err(solver)?;

            Content::Children(
                node.children
                    .iter()
                    .zip(ids)
                    .map(|(child, id)| place(child, id, typesetter, tree))
                    .collect::<Result<Vec<Placed>, Error>>()?,
            )
        }
    };

    Ok(Placed {
        id: node.id.clone(),
        x: found.location.x as i32,
        y: found.location.y as i32,
        width: found.size.width as i32,
        height: found.size.height as i32,
        border: Border {
            width: thickness(&node.style),
            color: node.style.border.color,
        },
        border_radius: node
            .style
            .border_radius
            .min(f64::from(found.size.width.min(found.size.height)) / 2.0),
        shadow: node
            .style
            .shadow
            .iter()
            .map(|shadow| Shadow {
                blur: shadow.blur.max(0.0),
                ..*shadow
            })
            .collect(),
        background: node.style.background,
        opacity: node.style.opacity,
        content,
    })
}

fn translate(style: &Style) -> taffy::Style {
    taffy::Style {
        display: Display::Flex,
        flex_direction: match style.direction {
            Direction::Down => FlexDirection::Column,
            Direction::Over => FlexDirection::Row,
        },
        size: taffy::Size {
            width: extent(style.width),
            height: extent(style.height),
        },
        flex_grow: style.grow as f32,
        gap: taffy::Size {
            width: length(style.gap),
            height: length(style.gap),
        },
        padding: Rect {
            left: length(style.padding.x),
            right: length(style.padding.x),
            top: length(style.padding.y),
            bottom: length(style.padding.y),
        },
        border: Rect {
            left: length(thickness(style)),
            right: length(thickness(style)),
            top: length(thickness(style)),
            bottom: length(thickness(style)),
        },
        align_items: match style.align {
            Align::Start => AlignItems::FLEX_START,
            Align::Center => AlignItems::CENTER,
            Align::Finish => AlignItems::FLEX_END,
            Align::Stretch => AlignItems::STRETCH,
        },
        justify_content: match style.justify {
            Align::Start | Align::Stretch => JustifyContent::FLEX_START,
            Align::Center => JustifyContent::CENTER,
            Align::Finish => JustifyContent::FLEX_END,
        },
        ..taffy::Style::default()
    }
}

fn thickness(style: &Style) -> f64 {
    style.border.width.round().max(0.0)
}

fn extent(size: Size) -> Dimension {
    match size {
        Size::Auto => auto(),
        Size::Px(size) => length(size),
    }
}

fn room(known: Option<f32>, available: AvailableSpace) -> Option<f32> {
    known.or(match available {
        AvailableSpace::Definite(width) => Some(width),
        AvailableSpace::MinContent => Some(0.0),
        AvailableSpace::MaxContent => None,
    })
}

fn solver(err: taffy::TaffyError) -> Error {
    Error::Solver(err.to_string())
}
