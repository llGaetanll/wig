use wig_ast::Type;

pub const INTRINSIC: &str = "intrinsic";

pub const INTRINSICS: [&str; 17] = [
    "same", "same_by", "less", "before", "add", "subtract", "multiply", "divide", "negate", "auto",
    "px", "down", "over", "start", "center", "finish", "stretch",
];

pub fn intrinsic(name: &str) -> Option<Type> {
    let named = |name: &str| Type::Name(name.to_owned());
    let var = || Type::Var("a".to_owned());
    let to = |from: Type, to: Type| Type::Function(Box::new(from), Box::new(to));
    let binary = |of: Type, result: Type| to(of.clone(), to(of, result));

    Some(match name {
        "same" => binary(var(), named("Bool")),
        "same_by" => to(
            binary(var(), named("Bool")),
            binary(Type::List(Box::new(var())), named("Bool")),
        ),
        "less" => binary(named("Num"), named("Bool")),
        "before" => binary(named("Str"), named("Bool")),
        "add" | "subtract" | "multiply" | "divide" => binary(named("Num"), named("Num")),
        "negate" => to(named("Num"), named("Num")),
        "auto" => named("Size"),
        "px" => to(named("Num"), named("Size")),
        "down" | "over" => named("Direction"),
        "start" | "center" | "finish" | "stretch" => named("Align"),
        _ => return None,
    })
}
