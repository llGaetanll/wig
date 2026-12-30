use wig_check::Error as Check;
use wig_compile::Error;
use wig_compile::Source;
use wig_compile::compile;
use wig_tree::Size;

fn width(source: &str) -> Size {
    let program = match compile(&[Source::root(source)]) {
        Ok(program) => program,
        Err(err) => panic!("{err}"),
    };

    match program.node("main") {
        Ok(tree) => tree.style.width,
        Err(err) => panic!("{err}"),
    }
}

#[test]
fn a_definition_given_some_of_its_arguments_waits_for_the_rest() {
    let source = r#"
        let plus a b = a + b
        let more = plus 10

        let main = box { id = "a", width = px (more 5), height = px 1 } []
    "#;

    assert_eq!(width(source), Size::Px(15.0));
}

#[test]
fn a_function_waiting_for_arguments_can_be_passed_on() {
    let source = r#"
        let plus a b = a + b
        let twice f x = f (f x)

        let main = box { id = "a", width = px (twice (plus 3) 1), height = px 1 } []
    "#;

    assert_eq!(width(source), Size::Px(7.0));
}

#[test]
fn an_element_can_be_given_its_attributes_and_its_children_later() {
    let source = r#"
        let tile = box { id = "a", width = px 4, height = px 1 }

        let main = tile []
    "#;

    assert_eq!(width(source), Size::Px(4.0));
}

#[test]
fn a_function_that_returns_a_function_can_be_given_both_at_once() {
    let source = r#"
        let plus a b = a + b
        let adder n = plus n

        let main = box { id = "a", width = px (adder 2 3), height = px 1 } []
    "#;

    assert_eq!(width(source), Size::Px(5.0));
}

#[test]
fn defaults_still_apply_to_a_record_given_early() {
    let source = r#"
        tile : { id : Str, width : Num = 9 } -> Num -> Node
        let tile { id, width } height = box { id, width = px width, height = px height } []

        let half = tile { id = "a" }

        let main = half 1
    "#;

    assert_eq!(width(source), Size::Px(9.0));
}

#[test]
fn functions_waiting_for_arguments_cannot_be_compared() {
    let source = "let plus a b = a + b let odd = plus 1 == plus 1";

    match compile(&[Source::root(source)]) {
        Err(err) => assert!(matches!(err.inner(), Error::Check(Check::NoImpl { .. }))),
        Ok(_) => panic!("the source was accepted"),
    }
}
