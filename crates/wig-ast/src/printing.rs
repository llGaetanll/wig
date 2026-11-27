use crate::expr::Expr;
use crate::expr::Kind;
use crate::level::Level;
use crate::operator::Operator;
use crate::parameter::Parameter;

pub fn single(expr: &Expr) -> String {
    match &expr.kind {
        Kind::Number(value) => format!("{value}"),
        Kind::Text(value) => format!("\"{value}\""),
        Kind::Colour(value) => value.to_string(),
        Kind::Name(name) => name.clone(),
        Kind::Record(fields) if fields.is_empty() => "{}".to_owned(),
        Kind::Record(fields) => {
            let written: Vec<String> = fields
                .iter()
                .map(|(name, value)| match punned(name, value) {
                    true => name.clone(),
                    false => format!("{name} = {}", single(value)),
                })
                .collect();

            format!("{{ {} }}", written.join(", "))
        }
        Kind::List(items) => {
            let written: Vec<String> = items.iter().map(single).collect();

            format!("[{}]", written.join(", "))
        }
        Kind::Field { record, name } => format!("{}.{name}", wrap(record, Level::Atom)),
        Kind::Apply { function, argument } => format!(
            "{} {}",
            wrap(function, Level::Apply),
            wrap(argument, Level::Atom)
        ),
        Kind::Negate(inner) => format!("-{}", wrap(inner, Level::Apply)),
        Kind::Binary {
            operator,
            left,
            right,
        } => {
            let own = level_of(*operator);

            format!(
                "{} {operator} {}",
                wrap(left, own),
                wrap(right, tighter(own))
            )
        }
        Kind::Let { name, value, body } => {
            format!("let {name} = {} in {}", single(value), single(body))
        }
    }
}

pub fn pattern(parameter: &Parameter) -> String {
    match parameter {
        Parameter::Name(name) => name.clone(),
        Parameter::Fields(fields) => format!("{{ {} }}", fields.join(", ")),
    }
}

pub fn punned(name: &str, value: &Expr) -> bool {
    matches!(&value.kind, Kind::Name(found) if found == name)
}

pub fn wrap(expr: &Expr, most: Level) -> String {
    let written = single(expr);

    match level(expr) > most {
        true => format!("({written})"),
        false => written,
    }
}

pub fn level(expr: &Expr) -> Level {
    match &expr.kind {
        Kind::Apply { .. } => Level::Apply,
        Kind::Negate(_) => Level::Negate,
        Kind::Binary { operator, .. } => level_of(*operator),
        Kind::Let { .. } => Level::Binding,
        _ => Level::Atom,
    }
}

fn level_of(operator: Operator) -> Level {
    match operator {
        Operator::Multiply | Operator::Divide => Level::Product,
        Operator::Add | Operator::Subtract => Level::Sum,
    }
}

fn tighter(level: Level) -> Level {
    match level {
        Level::Sum => Level::Product,
        Level::Product => Level::Negate,
        found => found,
    }
}

pub fn spine<'a>(expr: &'a Expr, arguments: &mut Vec<&'a Expr>) -> &'a Expr {
    match &expr.kind {
        Kind::Apply { function, argument } => {
            let head = spine(function, arguments);
            arguments.push(argument);

            head
        }
        _ => expr,
    }
}
