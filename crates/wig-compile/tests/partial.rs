use wig_check::Error as Check;
use wig_compile::Error;
use wig_compile::Source;
use wig_compile::compile;

fn width(source: &str) -> f64 {
    let program = match compile(&[Source::root(source)]) {
        Ok(program) => program,
        Err(err) => panic!("{err}"),
    };

    match program.node("main") {
        Ok(tree) => tree.style.width.unwrap_or_default(),
        Err(err) => panic!("{err}"),
    }
}

#[test]
fn a_definition_given_some_of_its_arguments_waits_for_the_rest() {
    let source = r#"
        let add a b = a + b
        let more = add 10

        let main = box { id = "a", width = more 5, height = 1 } []
    "#;

    assert_eq!(width(source), 15.0);
}

#[test]
fn a_function_waiting_for_arguments_can_be_passed_on() {
    let source = r#"
        let add a b = a + b
        let twice f x = f (f x)

        let main = box { id = "a", width = twice (add 3) 1, height = 1 } []
    "#;

    assert_eq!(width(source), 7.0);
}

#[test]
fn an_element_can_be_given_its_attributes_and_its_children_later() {
    let source = r#"
        let tile = box { id = "a", width = 4, height = 1 }

        let main = tile []
    "#;

    assert_eq!(width(source), 4.0);
}

#[test]
fn a_function_that_returns_a_function_can_be_given_both_at_once() {
    let source = r#"
        let add a b = a + b
        let adder n = add n

        let main = box { id = "a", width = adder 2 3, height = 1 } []
    "#;

    assert_eq!(width(source), 5.0);
}

#[test]
fn defaults_still_apply_to_a_record_given_early() {
    let source = r#"
        tile : { id : Str, width : Num = 9 } -> Num -> Node
        let tile { id, width } height = box { id, width, height } []

        let half = tile { id = "a" }

        let main = half 1
    "#;

    assert_eq!(width(source), 9.0);
}

#[test]
fn functions_waiting_for_arguments_cannot_be_compared() {
    let source = "let add a b = a + b let odd = add 1 == add 1";

    match compile(&[Source::root(source)]) {
        Err(err) => assert!(matches!(
            err.inner(),
            Error::Check(Check::Incomparable { .. })
        )),
        Ok(_) => panic!("the source was accepted"),
    }
}
