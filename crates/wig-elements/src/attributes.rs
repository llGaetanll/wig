use crate::attribute::Attribute;
use wig_ast::Expr;
use wig_ast::Kind;
use wig_ast::Type;
use wig_ast::TypeField;
use wig_lex::Span;
use wig_prelude::INTRINSIC;
use wig_tree::Border;
use wig_tree::Color;
use wig_tree::FONT_FAMILY;
use wig_tree::FONT_SIZE;
use wig_tree::FONT_WEIGHT;
use wig_tree::TEXT_COLOR;

pub const ELEMENTS: [&str; 4] = ["box", "row", "col", "text"];

pub fn signature(element: &str) -> Option<Type> {
    let fields = attributes(element)?
        .into_iter()
        .map(|attribute| TypeField {
            name: attribute.name.to_owned(),
            of: attribute.of,
            default: attribute.default,
        })
        .collect();

    let result = named("Node");

    let of = match takes_children(element) {
        true => Type::Function(
            Box::new(Type::List(Box::new(named("Node")))),
            Box::new(result),
        ),
        false => result,
    };

    Some(Type::Function(
        Box::new(Type::Record(fields, None)),
        Box::new(of),
    ))
}

pub fn attributes(element: &str) -> Option<Vec<Attribute>> {
    let mut out = vec![
        required("id", named("Str")),
        defaulted("opacity", named("Num"), number(1.0)),
    ];

    match element {
        "box" => {
            out.push(defaulted("direction", named("Direction"), builtin("down")));
            out.extend(container());
        }
        "row" | "col" => out.extend(container()),
        "text" => {
            out.push(required("content", named("Str")));
            out.push(defaulted("font", named("Str"), text(FONT_FAMILY)));
            out.push(defaulted("size", named("Num"), number(FONT_SIZE)));
            out.push(defaulted("weight", named("Num"), number(FONT_WEIGHT)));
            out.push(defaulted("color", named("Color"), colour(TEXT_COLOR)));
        }
        _ => return None,
    }

    Some(out)
}

pub fn takes_children(element: &str) -> bool {
    matches!(element, "box" | "row" | "col")
}

fn container() -> Vec<Attribute> {
    vec![
        defaulted("width", named("Size"), builtin("auto")),
        defaulted("height", named("Size"), builtin("auto")),
        defaulted("grow", named("Num"), number(0.0)),
        defaulted("gap", named("Num"), number(0.0)),
        defaulted("padding", sides(), spelled(Kind::Record(Vec::new()))),
        defaulted("align", named("Align"), builtin("stretch")),
        defaulted("justify", named("Align"), builtin("start")),
        defaulted("border", edge(), no_edge()),
        defaulted("radius", named("Num"), number(0.0)),
        defaulted(
            "background",
            named("Color"),
            colour(Color::rgba(0, 0, 0, 0.0)),
        ),
    ]
}

pub fn named(name: &str) -> Type {
    Type::Name(name.to_owned())
}

fn edge() -> Type {
    Type::Record(
        vec![
            TypeField {
                name: "width".to_owned(),
                of: named("Num"),
                default: Some(number(1.0)),
            },
            TypeField {
                name: "color".to_owned(),
                of: named("Color"),
                default: None,
            },
        ],
        None,
    )
}

fn no_edge() -> Expr {
    let Border { width, color } = Border::default();

    spelled(Kind::Record(vec![
        ("width".to_owned(), number(width)),
        ("color".to_owned(), colour(color)),
    ]))
}

fn sides() -> Type {
    Type::Record(vec![side("x"), side("y")], None)
}

fn side(name: &str) -> TypeField {
    TypeField {
        name: name.to_owned(),
        of: named("Num"),
        default: Some(number(0.0)),
    }
}

fn builtin(name: &str) -> Expr {
    spelled(Kind::Name(format!("{INTRINSIC}::{name}")))
}

fn number(value: f64) -> Expr {
    spelled(Kind::Number(value))
}

fn text(value: &str) -> Expr {
    spelled(Kind::Text(value.to_owned()))
}

fn colour(value: Color) -> Expr {
    spelled(Kind::Colour(value))
}

fn spelled(kind: Kind) -> Expr {
    Expr {
        kind,
        span: Span::default(),
    }
}

fn required(name: &'static str, of: Type) -> Attribute {
    Attribute {
        name,
        of,
        default: None,
    }
}

fn defaulted(name: &'static str, of: Type, default: Expr) -> Attribute {
    Attribute {
        name,
        of,
        default: Some(default),
    }
}
