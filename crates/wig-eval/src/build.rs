use crate::error::Error;
use crate::value::Value;
use wig_elements::takes_children;
use wig_lex::Span;
use wig_tree::Align;
use wig_tree::Border;
use wig_tree::Color;
use wig_tree::Direction;
use wig_tree::Element;
use wig_tree::Node;
use wig_tree::Padding;
use wig_tree::Shadow;
use wig_tree::Size;
use wig_tree::Style;
use wig_tree::Text;

pub fn element(
    name: &'static str,
    fields: Vec<(String, Value)>,
    given: Option<Value>,
    span: Span,
) -> Result<Node, Error> {
    let mut id = None;
    let mut content = None;
    let mut words = Text::new("");
    let mut style = Style::default();

    if name == "row" {
        style.direction = Direction::Over;
    }

    let children = match given {
        None => Vec::new(),
        Some(value) if takes_children(name) => nodes(value, span)?,
        Some(_) => {
            return Err(Error::Arity {
                span,
                name: name.to_owned(),
                wanted: 1,
                found: 2,
            });
        }
    };

    for (field, value) in fields {
        match (name, field.as_str()) {
            (_, "id") => id = Some(text(value, span)?),
            (_, "opacity") => style.opacity = number(value, span)?,
            ("text", "content") => content = Some(text(value, span)?),
            ("text", "font") => words.font = text(value, span)?,
            ("text", "size") => words.size = number(value, span)?,
            ("text", "weight") => words.weight = number(value, span)?,
            ("text", "color") => words.color = colour(value, span)?,
            ("box", "direction") => style.direction = direction(value, span)?,
            ("box" | "row" | "col", "width") => style.width = size(value, span)?,
            ("box" | "row" | "col", "height") => style.height = size(value, span)?,
            ("box" | "row" | "col", "grow") => style.grow = number(value, span)?,
            ("box" | "row" | "col", "gap") => style.gap = number(value, span)?,
            ("box" | "row" | "col", "padding") => style.padding = padding(value, span)?,
            ("box" | "row" | "col", "align") => style.align = align(value, span)?,
            ("box" | "row" | "col", "justify") => style.justify = justify(value, span)?,
            ("box" | "row" | "col", "border") => style.border = border(value, span)?,
            ("box" | "row" | "col", "shadow") => style.shadow = shadows(value, span)?,
            ("box" | "row" | "col", "radius") => style.border_radius = number(value, span)?,
            ("box" | "row" | "col", "background") => {
                style.background = Some(colour(value, span)?);
            }
            _ => {
                return Err(Error::UnknownField {
                    span,
                    element: name,
                    field,
                });
            }
        }
    }

    let Some(id) = id else {
        return Err(Error::MissingField {
            span,
            element: name,
            field: "id",
        });
    };

    let element = match name {
        "text" => match content {
            Some(content) => Element::Text(Text { content, ..words }),
            None => {
                return Err(Error::MissingField {
                    span,
                    element: name,
                    field: "content",
                });
            }
        },
        _ => Element::Box,
    };

    Ok(Node {
        id,
        element,
        style,
        children,
    })
}

fn number(value: Value, span: Span) -> Result<f64, Error> {
    match value {
        Value::Number(number) => Ok(number),
        found => Err(Error::WrongType {
            span,
            wanted: "a number",
            found: found.name(),
        }),
    }
}

fn text(value: Value, span: Span) -> Result<String, Error> {
    match value {
        Value::Text(text) => Ok(text),
        found => Err(Error::WrongType {
            span,
            wanted: "a string",
            found: found.name(),
        }),
    }
}

fn colour(value: Value, span: Span) -> Result<Color, Error> {
    match value {
        Value::Colour(colour) => Ok(colour),
        found => Err(Error::WrongType {
            span,
            wanted: "a colour",
            found: found.name(),
        }),
    }
}

fn size(value: Value, span: Span) -> Result<Size, Error> {
    match value {
        Value::Size(size) => Ok(size),
        found => Err(Error::WrongType {
            span,
            wanted: "a size",
            found: found.name(),
        }),
    }
}

fn direction(value: Value, span: Span) -> Result<Direction, Error> {
    match value {
        Value::Direction(direction) => Ok(direction),
        found => Err(Error::WrongType {
            span,
            wanted: "a direction",
            found: found.name(),
        }),
    }
}

fn align(value: Value, span: Span) -> Result<Align, Error> {
    match value {
        Value::Align(align) => Ok(align),
        found => Err(Error::WrongType {
            span,
            wanted: "an alignment",
            found: found.name(),
        }),
    }
}

fn justify(value: Value, span: Span) -> Result<Align, Error> {
    match align(value, span)? {
        Align::Stretch => Err(Error::WrongType {
            span,
            wanted: "start, center or finish to justify by",
            found: "stretch",
        }),
        found => Ok(found),
    }
}

fn border(value: Value, span: Span) -> Result<Border, Error> {
    let Value::Record(fields) = value else {
        return Err(Error::WrongType {
            span,
            wanted: "a border",
            found: value.name(),
        });
    };

    let mut border = Border::default();

    for (field, value) in fields {
        match field.as_str() {
            "width" => border.width = number(value, span)?,
            "color" => border.color = colour(value, span)?,
            field => {
                return Err(Error::UnknownField {
                    span,
                    element: "a border",
                    field: field.to_owned(),
                });
            }
        }
    }

    Ok(border)
}

fn shadows(value: Value, span: Span) -> Result<Vec<Shadow>, Error> {
    let Value::List(items) = value else {
        return Err(Error::WrongType {
            span,
            wanted: "a list of shadows",
            found: value.name(),
        });
    };

    items.into_iter().map(|item| shadow(item, span)).collect()
}

fn shadow(value: Value, span: Span) -> Result<Shadow, Error> {
    let Value::Record(fields) = value else {
        return Err(Error::WrongType {
            span,
            wanted: "a shadow",
            found: value.name(),
        });
    };

    let mut shadow = Shadow::default();

    for (field, value) in fields {
        match field.as_str() {
            "x" => shadow.x = number(value, span)?,
            "y" => shadow.y = number(value, span)?,
            "blur" => shadow.blur = number(value, span)?,
            "spread" => shadow.spread = number(value, span)?,
            "color" => shadow.color = colour(value, span)?,
            field => {
                return Err(Error::UnknownField {
                    span,
                    element: "a shadow",
                    field: field.to_owned(),
                });
            }
        }
    }

    Ok(shadow)
}

fn padding(value: Value, span: Span) -> Result<Padding, Error> {
    let Value::Record(fields) = value else {
        return Err(Error::WrongType {
            span,
            wanted: "a padding",
            found: value.name(),
        });
    };

    let mut padding = Padding::default();

    for (field, value) in fields {
        match field.as_str() {
            "x" => padding.x = number(value, span)?,
            "y" => padding.y = number(value, span)?,
            field => {
                return Err(Error::UnknownField {
                    span,
                    element: "a padding",
                    field: field.to_owned(),
                });
            }
        }
    }

    Ok(padding)
}

fn nodes(value: Value, span: Span) -> Result<Vec<Node>, Error> {
    let Value::List(items) = value else {
        return Err(Error::WrongType {
            span,
            wanted: "a list of nodes",
            found: value.name(),
        });
    };

    items
        .into_iter()
        .map(|item| match item {
            Value::Element(node) => Ok(*node),
            found => Err(Error::WrongType {
                span,
                wanted: "a node",
                found: found.name(),
            }),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::build::element;
    use crate::value::Value;
    use wig_ast::Type;
    use wig_elements::ELEMENTS;
    use wig_elements::attributes;
    use wig_lex::Span;
    use wig_tree::Align;
    use wig_tree::Color;
    use wig_tree::Direction;
    use wig_tree::Size;

    fn sample(of: &Type) -> Value {
        match of {
            Type::Name(name) if name == "Num" => Value::Number(1.0),
            Type::Name(name) if name == "Str" => Value::Text("x".to_owned()),
            Type::Name(name) if name == "Color" => Value::Colour(Color::rgb(1, 2, 3)),
            Type::Name(name) if name == "Size" => Value::Size(Size::Px(1.0)),
            Type::Name(name) if name == "Direction" => Value::Direction(Direction::Over),
            Type::Name(name) if name == "Align" => Value::Align(Align::Center),
            Type::Record(fields, _) => Value::Record(
                fields
                    .iter()
                    .map(|field| (field.name.clone(), sample(&field.of)))
                    .collect(),
            ),
            Type::List(of) => Value::List(vec![sample(of)]),
            of => panic!("nothing samples {of}"),
        }
    }

    #[test]
    fn every_attribute_the_checker_knows_is_one_the_builder_takes() {
        for element_name in ELEMENTS {
            let declared = attributes(element_name).expect("the element has attributes");

            for attribute in &declared {
                let fields: Vec<(String, Value)> = declared
                    .iter()
                    .filter(|other| other.default.is_none() || other.name == attribute.name)
                    .map(|other| (other.name.to_owned(), sample(&other.of)))
                    .collect();

                let built = element(element_name, fields, None, Span::default());

                assert!(
                    built.is_ok(),
                    "{element_name} will not take {}",
                    attribute.name
                );
            }
        }
    }
}
