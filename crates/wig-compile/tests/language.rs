use wig_ast::Type;
use wig_check::Error as Check;
use wig_compile::Error;
use wig_compile::Program;
use wig_compile::Source;
use wig_compile::compile;
use wig_eval::Error as Eval;
use wig_parse::Error as Parse;
use wig_tree::Element;

const UI: &str = include_str!("../../../components/src/ui.wig");
const MAIN: &str = include_str!("../../../components/src/main.wig");
const CARD: &str = include_str!("../../../examples/card.wig");

fn parse(source: &str) -> Program {
    match compile(&[Source::root(source)]) {
        Ok(program) => program,
        Err(err) => panic!("{err}"),
    }
}

fn refuse(source: &str) -> Error {
    match compile(&[Source::root(source)]) {
        Ok(_) => panic!("the source was accepted"),
        Err(err) => err.inner().clone(),
    }
}

fn fail(program: &Program, entry: &str) -> Eval {
    match program.node(entry) {
        Ok(_) => panic!("the tree was built"),
        Err(err) => err.inner().clone(),
    }
}

#[test]
fn builds_a_tree_from_a_signature_a_component_and_children() {
    let program = parse(
        r#"
        let accent : Color
        let accent = #c84b31

        let swatch : Str -> Color -> Node
        let swatch id fill =
            box { id, background = fill, width = 96, height = 64, at = { x = 4, y = 8 } } []

        let main : Node
        let main =
            box { id = "root", width = 320, height = 200 } [
                swatch "swatch" accent,
                text { id = "t", content = "hi" } ]
        "#,
    );

    let tree = program.node("main").expect("the tree builds");

    assert_eq!(tree.id, "root");
    assert_eq!(tree.style.height, Some(200.0));
    assert_eq!(tree.children.len(), 2);
    assert_eq!(tree.children[0].id, "swatch");
    assert_eq!(tree.children[0].style.width, Some(96.0));
    assert_eq!(tree.children[0].style.position.x, 4.0);
    assert_eq!(
        tree.children[0].style.background.map(|colour| colour.r),
        Some(200)
    );
    assert_eq!(tree.children[1].element, Element::Text("hi".into()));
}

#[test]
fn a_binding_holds_for_the_body_that_follows_it() {
    let program = parse(
        r#"
        let main : Node
        let main = let name = "root" in box { id = name, width = 1, height = 1 } []
        "#,
    );

    assert_eq!(program.node("main").expect("the tree builds").id, "root");
}

#[test]
fn a_field_may_be_punned_and_a_parameter_destructured() {
    let program = parse(
        r#"
        let dot : { id : Str, at : { x : Num, y : Num } } -> Node
        let dot { id, at } = box { id, at, width = 10, height = 10 } []

        let main : Node
        let main = dot { id = "dot", at = { x = 3, y = 4 } }
        "#,
    );

    let tree = program.node("main").expect("the tree builds");

    assert_eq!(tree.id, "dot");
    assert_eq!(tree.style.width, Some(10.0));
    assert_eq!(tree.style.position.y, 4.0);
}

#[test]
fn a_comment_runs_across_lines() {
    let program = parse(
        r#"
        --[[ a comment
             that keeps
             going ]]--
        let main : Node
        let main = box { id = "root", width = 1, height = 1 } [] -- and one that does not
        "#,
    );

    assert_eq!(program.node("main").expect("the tree builds").id, "root");
}

#[test]
fn a_field_is_read_from_a_record_and_from_one_inside_it() {
    let program = parse(
        r#"
        let theme : { ink : { paper : Color }, size : Num }
        let theme = { ink = { paper = #ececf0 }, size = 32 }

        let main : Node
        let main =
            box { id = "root", background = theme.ink.paper, width = theme.size,
                  height = 1 } []
        "#,
    );

    let tree = program.node("main").expect("the tree builds");

    assert_eq!(tree.style.background.map(|colour| colour.r), Some(236));
    assert_eq!(tree.style.width, Some(32.0));
}

#[test]
fn a_field_binds_tighter_than_application() {
    let program = parse(
        r#"
        let wrap : Str -> Node
        let wrap id = box { id, width = 1, height = 1 } []

        let main : Node
        let main = wrap { name = "root" }.name
        "#,
    );

    assert_eq!(program.node("main").expect("the tree builds").id, "root");
}

#[test]
fn multiplication_binds_tighter_than_addition_and_parentheses_win() {
    let program = parse(
        r#"
        let main : Node
        let main = box { id = "root", width = 2 + 3 * 4, height = (2 + 3) * 4 } []
        "#,
    );

    let tree = program.node("main").expect("the tree builds");

    assert_eq!(tree.style.width, Some(14.0));
    assert_eq!(tree.style.height, Some(20.0));
}

#[test]
fn subtraction_is_left_associative() {
    let program =
        parse(r#"let main : Node let main = box { id = "x", width = 10 - 3 - 2, height = 1 } []"#);

    assert_eq!(
        program.node("main").expect("the tree builds").style.width,
        Some(5.0)
    );
}

#[test]
fn application_binds_tighter_than_an_operator() {
    let program = parse(
        r#"
        let half : Num -> Num
        let half n = n / 2

        let main : Node
        let main = box { id = "root", width = half 20 + 4, height = half 20 -1 } []
        "#,
    );

    let tree = program.node("main").expect("the tree builds");

    assert_eq!(tree.style.width, Some(14.0));
    assert_eq!(tree.style.height, Some(9.0));
}

#[test]
fn a_minus_negates_where_a_value_is_expected() {
    let program = parse(
        r#"
        let main : Node
        let main = box { id = "root", at = { x = -4, y = 2 - -3 }, width = 1, height = 1 } []
        "#,
    );

    let tree = program.node("main").expect("the tree builds");

    assert_eq!(tree.style.position.x, -4.0);
    assert_eq!(tree.style.position.y, 5.0);
}

#[test]
fn a_division_by_zero_is_refused() {
    let program =
        parse(r#"let main : Node let main = box { id = "x", width = 10 / 0, height = 1 } []"#);

    assert!(matches!(fail(&program, "main"), Eval::DivideByZero { .. }));
}

#[test]
fn arithmetic_on_something_that_is_not_a_number_is_refused() {
    let found = refuse(
        r#"let main : Node let main = box { id = "x", width = #c84b31 + 1, height = 1 } []"#,
    );

    assert!(matches!(found, Error::Check(Check::Mismatch { .. })));
}

#[test]
fn a_field_a_record_does_not_have_is_refused() {
    let found = refuse(
        r#"
        let theme : { paper : Color }
        let theme = { paper = #ececf0 }

        let main : Node
        let main = box { id = "root", background = theme.accent, width = 1, height = 1 } []
        "#,
    );

    assert!(matches!(found, Error::Check(Check::MissingArgument { .. })));
}

#[test]
fn a_field_of_something_that_is_not_a_record_is_refused() {
    let found =
        refuse(r#"let main : Node let main = box { id = "x", width = 10.x, height = 1 } []"#);

    assert!(matches!(found, Error::Check(Check::Mismatch { .. })));
}

#[test]
fn a_position_with_a_field_it_does_not_have_is_refused() {
    let found = refuse(
        r#"let main : Node
           let main = box { id = "x", at = { x = 1, z = 2 }, width = 1, height = 1 } []"#,
    );

    assert!(matches!(found, Error::Check(Check::ExtraField { .. })));
}

#[test]
fn a_field_left_out_takes_the_default_its_type_declares() {
    let program = parse(
        r#"
        let paper : Color
        let paper = #ececf0

        let tile : { id : Str, radius : Num = 16, fill : Color = paper } -> Node
        let tile { id, radius, fill } =
            box { id, radius, background = fill, width = 1, height = 1 } []

        let main : Node
        let main = tile { id = "tile" }
        "#,
    );

    let tree = program.node("main").expect("the tree builds");

    assert_eq!(tree.style.border_radius, 16.0);
    assert_eq!(tree.style.background.map(|colour| colour.r), Some(236));
}

#[test]
fn a_field_that_is_given_beats_the_default() {
    let program = parse(
        r#"
        let tile : { id : Str, radius : Num = 16 } -> Node
        let tile { id, radius } = box { id, radius, width = 1, height = 1 } []

        let main : Node
        let main = tile { id = "tile", radius = 4 }
        "#,
    );

    assert_eq!(
        program
            .node("main")
            .expect("the tree builds")
            .style
            .border_radius,
        4.0
    );
}

#[test]
fn a_default_reaches_a_whole_record_parameter() {
    let program = parse(
        r#"
        let tile : { id : Str, radius : Num = 16 } -> Node
        let tile attrs =
            box { id = attrs.id, radius = attrs.radius, width = 1, height = 1 } []

        let main : Node
        let main = tile { id = "tile" }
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
fn a_field_with_no_default_is_still_required() {
    let found = refuse(
        r#"
        let tile : { id : Str, radius : Num = 16, fill : Color } -> Node
        let tile { id, radius, fill } =
            box { id, radius, background = fill, width = 1, height = 1 } []

        let main : Node
        let main = tile { id = "tile" }
        "#,
    );

    assert!(matches!(found, Error::Check(Check::MissingArgument { .. })));
}

#[test]
fn a_record_missing_a_destructured_field_is_refused() {
    let found = refuse(
        r#"
        let dot : { id : Str } -> Node
        let dot { id, fill } = box { id }

        let main : Node
        let main = dot { id = "dot" }
        "#,
    );

    assert!(matches!(found, Error::Check(Check::MissingArgument { .. })));
}

#[test]
fn a_node_without_an_id_is_refused() {
    let found = refuse("let main : Node let main = box { width = 10, height = 1 } []");

    assert!(matches!(found, Error::Check(Check::MissingArgument { .. })));
}

#[test]
fn children_given_to_text_are_refused() {
    let found = refuse(r#"let main : Node let main = text { id = "t", content = "hi" } []"#);

    assert!(matches!(found, Error::Check(Check::Mismatch { .. })));
}

#[test]
fn a_definition_without_a_signature_is_refused() {
    assert!(matches!(
        refuse(r#"let main = box { id = "root" }"#),
        Error::Parse(Parse::NoSignature { .. })
    ));
}

#[test]
fn a_signature_without_a_definition_is_refused() {
    assert!(matches!(
        refuse("let main : Node let other : Node let other = other"),
        Error::Parse(Parse::NoEquation { .. })
    ));
}

#[test]
fn a_signature_is_kept_for_the_definition_it_belongs_to() {
    let program = parse(
        r#"
        let half : Num -> Num
        let half n = n / 2

        let main : Node
        let main = box { id = "root", width = half 20, height = 1 } []
        "#,
    );

    assert_eq!(
        program.signature("half").map(Type::to_string).as_deref(),
        Some("Num -> Num")
    );
    assert_eq!(
        program.signature("main").map(Type::to_string).as_deref(),
        Some("Node")
    );
}

#[test]
fn a_body_of_the_wrong_type_is_refused() {
    assert!(matches!(
        refuse("let main : Node let main = 4"),
        Error::Check(Check::Mismatch { .. })
    ));
}

#[test]
fn a_type_nothing_defines_is_refused() {
    assert!(matches!(
        refuse("let main : Thing let main = 4"),
        Error::Check(Check::UnknownType { .. })
    ));
}

#[test]
fn a_function_given_too_few_arguments_is_refused() {
    assert!(matches!(
        refuse(
            r#"
            let add : Num -> Num -> Num
            let add a b = a + b

            let main : Node
            let main = box { id = "root", width = add 1, height = 1 } []
            "#
        ),
        Error::Check(Check::Arity { .. })
    ));
}

#[test]
fn applying_something_that_is_not_a_function_is_refused() {
    assert!(matches!(
        refuse(r#"let main : Node let main = box { id = "x", width = 1 2, height = 1 } []"#),
        Error::Check(Check::Mismatch { .. })
    ));
}

#[test]
fn more_parameters_than_the_signature_allows_is_refused() {
    assert!(matches!(
        refuse("let one : Num let one n = n"),
        Error::Check(Check::Arity { .. })
    ));
}

#[test]
fn an_empty_list_with_nothing_to_tell_its_type_is_refused() {
    assert!(matches!(
        refuse(r#"let main : Node let main = box { id = "x", width = [], height = 1 } []"#),
        Error::Check(Check::EmptyList { .. })
    ));
}

#[test]
fn an_attribute_of_the_wrong_type_is_refused() {
    assert!(matches!(
        refuse("let main : Node let main = box { id = 4, width = 1, height = 1 } []"),
        Error::Check(Check::Mismatch { .. })
    ));
}

#[test]
fn a_default_that_does_not_match_its_field_is_refused() {
    assert!(matches!(
        refuse(
            r#"
            let tile : { id : Str, radius : Num = "big" } -> Node
            let tile { id, radius } = box { id, radius, width = 1, height = 1 } []

            let main : Node
            let main = tile { id = "tile" }
            "#
        ),
        Error::Check(Check::Mismatch { .. })
    ));
}

#[test]
fn a_box_without_children_is_refused() {
    assert!(matches!(
        refuse(r#"let main : Node let main = box { id = "x", width = 1, height = 1 }"#),
        Error::Check(Check::Arity { .. })
    ));
}

#[test]
fn an_attribute_the_element_does_not_take_is_refused() {
    assert!(matches!(
        refuse(r#"let main : Node let main = text { id = "t", content = "hi", width = 1 }"#),
        Error::Check(Check::ExtraField { .. })
    ));
}

#[test]
fn a_box_left_without_a_background_gets_one_that_cannot_be_seen() {
    let program = parse(r#"let main : Node let main = box { id = "x", width = 1, height = 1 } []"#);
    let tree = program.node("main").expect("the tree builds");

    assert_eq!(tree.style.background.map(|colour| colour.a), Some(0.0));
}

#[test]
fn a_definition_in_terms_of_itself_is_refused() {
    let program = parse("let main : Node let main = main");

    assert!(matches!(fail(&program, "main"), Eval::Cycle { .. }));
}

#[test]
fn the_component_library_builds_the_demo_screen() {
    let sources = [Source::root(MAIN), Source::new("ui", "src/ui.wig", UI)];
    let program = compile(&sources).expect("the library compiles");
    let tree = program.node("main").expect("the tree builds");

    assert_eq!(tree.id, "card");
    assert_eq!(tree.children.len(), 6);
    assert_eq!(tree.children[1].element, Element::Text("wig".into()));
}

#[test]
fn the_card_example_builds() {
    let program = parse(CARD);
    let tree = program.node("card").expect("the tree builds");

    assert_eq!(tree.id, "card");
    assert_eq!(tree.children.len(), 2);
}
