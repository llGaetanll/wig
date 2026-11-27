use std::collections::HashMap;
use std::collections::HashSet;

use wig_ast::Definition;
use wig_ast::Expr;
use wig_ast::Kind;
use wig_ast::Type;

pub fn order(definitions: &HashMap<String, Definition>) -> Vec<Vec<String>> {
    let mut names: Vec<&str> = definitions.keys().map(String::as_str).collect();
    names.sort_unstable();

    let edges: HashMap<&str, Vec<&str>> = names
        .iter()
        .map(|name| (*name, uses(&definitions[*name], definitions)))
        .collect();

    let mut seen = HashMap::new();
    let mut stack = Vec::new();
    let mut out = Vec::new();

    for name in names {
        if !seen.contains_key(name) {
            visit(name, &edges, &mut seen, &mut stack, &mut out);
        }
    }

    out
}

fn visit<'a>(
    name: &'a str,
    edges: &HashMap<&'a str, Vec<&'a str>>,
    seen: &mut HashMap<&'a str, (usize, usize)>,
    stack: &mut Vec<&'a str>,
    out: &mut Vec<Vec<String>>,
) -> usize {
    let index = seen.len();
    seen.insert(name, (index, index));
    stack.push(name);

    let mut low = index;

    for next in &edges[name] {
        match seen.get(next) {
            None => low = low.min(visit(next, edges, seen, stack, out)),
            Some((other, _)) if stack.contains(next) => low = low.min(*other),
            Some(_) => {}
        }
    }

    seen.insert(name, (index, low));

    if low == index {
        let mut group = Vec::new();

        while let Some(member) = stack.pop() {
            group.push(member.to_owned());

            if member == name {
                break;
            }
        }

        group.sort_unstable();
        out.push(group);
    }

    low
}

fn uses<'a>(definition: &Definition, definitions: &'a HashMap<String, Definition>) -> Vec<&'a str> {
    let mut bound = HashSet::new();

    for parameter in &definition.parameters {
        bound.extend(parameter.names().into_iter().map(|name| name.text.clone()));
    }

    let mut found = Vec::new();
    names(&definition.body, &bound, &mut found);

    if let Some(signature) = &definition.signature {
        defaults(signature, &mut found);
    }

    let mut out: Vec<&str> = definitions
        .iter()
        .filter(|(name, other)| other.signature.is_none() && found.contains(name))
        .map(|(name, _)| name.as_str())
        .collect();
    out.sort_unstable();

    out
}

fn defaults(of: &Type, found: &mut Vec<String>) {
    match of {
        Type::Name(_) | Type::Var(_) => {}
        Type::Function(from, to) => {
            defaults(from, found);
            defaults(to, found);
        }
        Type::List(of) => defaults(of, found),
        Type::Record(fields, _) => {
            for field in fields {
                defaults(&field.of, found);

                if let Some(default) = &field.default {
                    names(default, &HashSet::new(), found);
                }
            }
        }
    }
}

fn names(expr: &Expr, bound: &HashSet<String>, found: &mut Vec<String>) {
    match &expr.kind {
        Kind::Name(name) if !bound.contains(name) => found.push(name.clone()),
        Kind::Record(fields) => {
            for (_, value) in fields {
                names(value, bound, found);
            }
        }
        Kind::List(items) => {
            for item in items {
                names(item, bound, found);
            }
        }
        Kind::Field { record, .. } => names(record, bound, found),
        Kind::Apply { function, argument } => {
            names(function, bound, found);
            names(argument, bound, found);
        }
        Kind::Binary { left, right, .. } => {
            names(left, bound, found);
            names(right, bound, found);
        }
        Kind::Negate(inner) | Kind::Not(inner) => names(inner, bound, found),
        Kind::If {
            condition,
            then,
            otherwise,
        } => {
            names(condition, bound, found);
            names(then, bound, found);
            names(otherwise, bound, found);
        }
        _ => {}
    }
}
