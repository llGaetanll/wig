use wig_ast::Type;

pub fn key(head: &Type) -> Option<String> {
    match head {
        Type::Name(name) => Some(name.clone()),
        Type::List(_) => Some("[]".to_owned()),
        _ => None,
    }
}

pub fn implementation(method: &str, key: &str) -> String {
    format!("{method} for {key}")
}

pub fn fallback(method: &str) -> String {
    format!("{method} by default")
}

pub fn instance(class: &str, key: &str) -> String {
    format!("impl {class} for {key}")
}
