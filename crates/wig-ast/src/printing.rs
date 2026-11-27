use crate::expr::Expr;
use crate::expr::Kind;
use crate::level::Level;
use crate::operator::Operator;
use crate::parameter::Parameter;

pub fn single(expr: &Expr) -> String {
    match &expr.kind {
        Kind::Number(value) => format!("{value}"),
        Kind::Bool(value) => format!("{value}"),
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
        Kind::Not(inner) => format!("!{}", wrap(inner, Level::Apply)),
        Kind::If {
            condition,
            then,
            otherwise,
        } => format!(
            "if {} then {} else {}",
            single(condition),
            single(then),
            single(otherwise)
        ),
        Kind::Binary {
            operator,
            left,
            right,
        } => {
            let own = level_of(*operator);
            let first = match own {
                Level::Compare => tighter(own),
                _ => own,
            };

            format!(
                "{} {operator} {}",
                wrap(left, first),
                wrap(right, tighter(own))
            )
        }
    }
}

pub fn pattern(parameter: &Parameter) -> String {
    match parameter {
        Parameter::Name(name) => name.text.clone(),
        Parameter::Fields(fields) => {
            let names: Vec<&str> = fields.iter().map(|field| field.text.as_str()).collect();

            format!("{{ {} }}", names.join(", "))
        }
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
        Kind::Negate(_) | Kind::Not(_) => Level::Negate,
        Kind::If { .. } => Level::Condition,
        Kind::Binary { operator, .. } => level_of(*operator),
        _ => Level::Atom,
    }
}

fn level_of(operator: Operator) -> Level {
    match operator {
        Operator::Multiply | Operator::Divide => Level::Product,
        Operator::Add | Operator::Subtract => Level::Sum,
        Operator::Equal
        | Operator::NotEqual
        | Operator::Less
        | Operator::LessEqual
        | Operator::Greater
        | Operator::GreaterEqual => Level::Compare,
        Operator::And => Level::And,
        Operator::Or => Level::Or,
    }
}

fn tighter(level: Level) -> Level {
    match level {
        Level::Or => Level::And,
        Level::And => Level::Compare,
        Level::Compare => Level::Sum,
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
