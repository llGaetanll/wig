use wig_check::Error as Check;
use wig_compile::Error;
use wig_compile::Program;
use wig_compile::Source;
use wig_compile::compile;

fn accepted(source: &str) -> Program {
    match compile(&[Source::root(source)]) {
        Ok(program) => program,
        Err(err) => panic!("{err}"),
    }
}

fn refused(source: &str) -> Check {
    match compile(&[Source::root(source)]) {
        Ok(_) => panic!("the source was accepted"),
        Err(err) => match err.inner() {
            Error::Check(err) => err.clone(),
            other => panic!("not a type error: {other}"),
        },
    }
}

#[test]
fn a_component_needs_no_signature() {
    let program = accepted(
        r#"
        let swatch { id, fill } =
            box { id, width = 96, height = 64, background = fill } []

        let main = swatch { id = "s", fill = #c84b31 }
        "#,
    );
    let tree = program.node("main").expect("the tree builds");

    assert_eq!(tree.style.width, Some(96.0));
}

#[test]
fn a_field_is_read_from_any_record_that_has_it() {
    let program = accepted(
        r#"
        let wide r = r.width

        let main =
            box { id = "a", width = wide { width = 3 }, height = wide { width = 4, depth = 1 } } []
        "#,
    );
    let tree = program.node("main").expect("the tree builds");

    assert_eq!(
        (tree.style.width, tree.style.height),
        (Some(3.0), Some(4.0))
    );
}

#[test]
fn a_definition_is_used_at_more_than_one_type() {
    let program = accepted(
        r#"
        let same x = x

        let main = text { id = same "t", content = same "hi", opacity = same 1 }
        "#,
    );

    assert_eq!(program.node("main").expect("the tree builds").id, "t");
}

#[test]
fn a_signature_may_name_a_type_variable() {
    accepted("same : a -> a let same x = x let main = text { id = same \"t\", content = \"x\" }");
}

#[test]
fn a_type_variable_in_a_signature_stands_for_every_type() {
    let found = refused("same : a -> a let same x = 1");

    assert!(matches!(found, Check::Mismatch { .. }));
}

#[test]
fn a_signature_may_leave_a_record_open() {
    accepted(
        r#"
        wide : { width : Num | r } -> Num
        let wide r = r.width

        let main = box { id = "a", width = wide { width = 3, height = 1 }, height = 1 } []
        "#,
    );
}

#[test]
fn a_field_the_record_given_does_not_have_is_refused_where_it_is_given() {
    let found = refused(
        r#"
        let wide r = r.width

        let main = box { id = "a", width = wide { height = 3 }, height = 1 } []
        "#,
    );

    assert!(matches!(found, Check::MissingArgument { field, .. } if field == "width"));
}

#[test]
fn a_field_taken_apart_must_be_given() {
    let found = refused(
        r#"
        let swatch { id, fill } = box { id, width = 1, height = 1, background = fill } []

        let main = swatch { id = "s", fil = #fff }
        "#,
    );

    assert!(matches!(found, Check::MissingArgument { field, .. } if field == "fill"));
}

#[test]
fn a_default_still_applies_through_a_definition_without_a_signature() {
    let program = accepted(
        r#"
        tile : { id : Str, radius : Num = 16 } -> Node
        let tile { id, radius } = box { id, radius, width = 1, height = 1 } []

        let card { id } = tile { id }

        let main = card { id = "c" }
        "#,
    );

    assert_eq!(
        program
            .node("main")
            .expect("the tree builds")
            .style
            .border_radius,
        16.0
    );
}

#[test]
fn definitions_that_use_each_other_are_inferred_together() {
    accepted(
        r#"
        let one n = two n
        let two n = one n

        let main = box { id = "a", width = one 1, height = 1 } []
        "#,
    );
}

#[test]
fn a_type_that_would_contain_itself_is_refused() {
    let found = refused("let twice x = x x");

    assert!(matches!(found, Check::Recursive { .. }));
}

#[test]
fn an_empty_list_takes_its_type_from_where_it_is_used() {
    let program = accepted(
        r#"
        let nothing = []

        let main = box { id = "a", width = 1, height = 1 } nothing
        "#,
    );

    assert!(
        program
            .node("main")
            .expect("the tree builds")
            .children
            .is_empty()
    );
}

#[test]
fn a_definition_given_too_many_arguments_is_refused() {
    let found = refused("let half n = n / 2 let main = half 1 2");

    assert!(matches!(found, Check::Arity { .. }));
}

#[test]
fn a_definition_given_too_few_arguments_is_refused() {
    let found = refused("let add a b = a + b let main = add 1");

    assert!(matches!(found, Check::Arity { .. }));
}

#[test]
fn main_must_be_a_node() {
    let found = refused("let main = 4");

    assert_eq!(found.to_string(), "1:1: main must be a Node, found Num");
}

#[test]
fn main_may_be_a_node_without_saying_so() {
    accepted(r#"let main = text { id = "t", content = "hi" }"#);
}

#[test]
fn a_main_that_is_a_function_is_refused() {
    let found = refused(r#"let main n = box { id = "b", width = n, height = n } []"#);

    assert!(matches!(found, Check::Entry { .. }));
}

#[test]
fn an_error_shows_the_types_it_inferred() {
    let found = refused("let main = text { id = 4, content = \"x\" }");

    assert_eq!(found.to_string(), "1:24: wanted Str, found Num");
}
