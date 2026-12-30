use wig_check::Error as Check;
use wig_compile::Error;
use wig_compile::Source;
use wig_compile::compile;
use wig_parse::Error as Parse;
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

fn refused(source: &str) -> Error {
    match compile(&[Source::root(source)]) {
        Ok(_) => panic!("the source was accepted"),
        Err(err) => err.inner().clone(),
    }
}

#[test]
fn a_condition_picks_a_branch() {
    let source = r#"
        let pick n = if n > 2 then 10 else 20

        let main = box { id = "a", width = px (pick 3 + pick 1), height = px 1 } []
    "#;

    assert_eq!(width(source), Size::Px(30.0));
}

#[test]
fn only_the_branch_taken_is_evaluated() {
    let source = r#"
        let main = box { id = "a", width = px (if true then 1 else 1 / 0), height = px 1 } []
    "#;

    assert_eq!(width(source), Size::Px(1.0));
}

#[test]
fn and_and_or_stop_once_the_answer_is_known() {
    let source = r#"
        let safe = false && 1 / 0 == 1 || true

        let main = box { id = "a", width = px (if safe then 4 else 5), height = px 1 } []
    "#;

    assert_eq!(width(source), Size::Px(4.0));
}

#[test]
fn comparison_binds_looser_than_arithmetic_and_tighter_than_logic() {
    let source = r#"
        let holds = 1 + 1 == 2 && 2 < 3 || false

        let main = box { id = "a", width = px (if holds then 1 else 2), height = px 1 } []
    "#;

    assert_eq!(width(source), Size::Px(1.0));
}

#[test]
fn records_cannot_be_compared() {
    let found = refused(r#"let same = { a = 1, b = "x" } == { b = "x", a = 1 }"#);

    assert!(matches!(found, Error::Check(Check::NoImpl { .. })));
}

#[test]
fn lists_are_equal_when_their_items_are() {
    let source = r#"
        let same = [[1, 2], [3]] == [[1, 2], [3]] && [1] != [2] && "x" != "y"

        let main = box { id = "a", width = px (if same then 1 else 2), height = px 1 } []
    "#;

    assert_eq!(width(source), Size::Px(1.0));
}

#[test]
fn a_negation_turns_a_boolean_around() {
    let source = r#"
        let main = box { id = "a", width = px (if !(1 > 2) then 1 else 2), height = px 1 } []
    "#;

    assert_eq!(width(source), Size::Px(1.0));
}

#[test]
fn a_signature_may_name_bool() {
    let source = r#"
        positive : Num -> Bool
        let positive n = n > 0

        let main = box { id = "a", width = px (if positive 3 then 7 else 8), height = px 1 } []
    "#;

    assert_eq!(width(source), Size::Px(7.0));
}

#[test]
fn branches_of_different_types_are_refused() {
    let found = refused(r#"let main = if true then text { id = "t", content = "x" } else 1"#);

    assert!(matches!(found, Error::Check(Check::Mismatch { .. })));
}

#[test]
fn a_condition_that_is_not_a_boolean_is_refused() {
    let found = refused("let pick = if 1 then 2 else 3");

    assert!(matches!(found, Error::Check(Check::Mismatch { .. })));
}

#[test]
fn strings_are_ordered_alphabetically() {
    let source = r#"
        let main = box { id = "a", width = px (if "apple" < "banana" then 1 else 2), height = px 1 } []
    "#;

    assert_eq!(width(source), Size::Px(1.0));
}

#[test]
fn booleans_are_not_ordered() {
    let found = refused("let first = true < false");

    assert!(matches!(found, Error::Check(Check::NoImpl { .. })));
}

#[test]
fn two_functions_cannot_be_compared() {
    let found = refused("let same x = x let odd = same == same");

    assert!(matches!(found, Error::Check(Check::NoImpl { .. })));
}

#[test]
fn comparisons_do_not_chain() {
    let found = refused("let between n = 1 < n < 3");

    assert!(matches!(found, Error::Parse(Parse::Chained { .. })));
}

#[test]
fn true_and_false_cannot_be_defined() {
    let found = refused("let true = 1");

    assert!(matches!(found, Error::Parse(Parse::Unexpected { .. })));
}
