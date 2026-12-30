use wig_check::Error as Check;
use wig_compile::Error;
use wig_compile::Source;
use wig_compile::analyse;
use wig_compile::compile;
use wig_lex::Place;
use wig_mono::Error as Mono;
use wig_resolve::Error as Resolve;
use wig_tree::Node;
use wig_tree::Size;

const SIZE: &str = r#"
    class Size a where
        size : a -> Num
        double : a -> Num

        let double x = size x * 2
    end

    impl Size for Num where
        let size n = n
    end

    impl Size for Str where
        let size s = 3

        let double s = 100
    end
"#;

fn tree(sources: &[Source]) -> Node {
    let program = match compile(sources) {
        Ok(program) => program,
        Err(err) => panic!("{err}"),
    };

    match program.node("main") {
        Ok(tree) => tree,
        Err(err) => panic!("{err}"),
    }
}

fn width(source: &str) -> Size {
    tree(&[Source::root(source)]).style.width
}

fn refused(source: &str) -> Error {
    match compile(&[Source::root(source)]) {
        Ok(_) => panic!("the source was accepted"),
        Err(err) => err.inner().clone(),
    }
}

fn with_size(main: &str) -> String {
    format!("{SIZE}\n{main}")
}

#[test]
fn each_type_uses_its_own_impl() {
    let source = with_size(
        r#"
        let main = box { id = "a", width = px (size 4 + size "abc"), height = px 1 } []
    "#,
    );

    assert_eq!(width(&source), Size::Px(7.0));
}

#[test]
fn a_method_an_impl_leaves_out_uses_the_class_default() {
    let source = with_size(
        r#"
        let main = box { id = "a", width = px (double 5 + double "x"), height = px 1 } []
    "#,
    );

    assert_eq!(width(&source), Size::Px(110.0));
}

#[test]
fn a_function_over_any_sized_type_is_specialised_for_each() {
    let source = with_size(
        r#"
        let both x y = size x + size y

        let main = box { id = "a", width = px (both 1 2 + both "a" 2), height = px 1 } []
    "#,
    );

    assert_eq!(width(&source), Size::Px(8.0));
}

#[test]
fn a_method_can_be_chosen_by_the_type_it_returns() {
    let source = r#"
        class Zero a where
            zero : a
        end

        impl Zero for Num where
            let zero = 0
        end

        impl Zero for Str where
            let zero = "zero"
        end

        let main = box { id = zero, width = px (zero + 5), height = px 1 } []
    "#;

    let built = tree(&[Source::root(source)]);

    assert_eq!(built.id, "zero");
    assert_eq!(built.style.width, Size::Px(5.0));
}

#[test]
fn a_method_waits_for_its_arguments_like_any_function() {
    let source = r#"
        let apply f x = f x

        let main = box { id = "a", width = px (if apply (eq 2) 2 then 1 else 0), height = px 1 } []
    "#;

    assert_eq!(width(source), Size::Px(1.0));
}

#[test]
fn operators_are_the_prelude_methods() {
    let source = r#"
        let main = box {
            id = "a",
            width = px (if 3 > 2 && 2 >= 2 && 2 <= 2 && !(2 < 2) && -1 < 0 then 10 / 2 - 1 else 0),
            height = px 1
        } []
    "#;

    assert_eq!(width(source), Size::Px(4.0));
}

#[test]
fn a_signature_states_its_constraints() {
    let source = r#"
        same : Eq a => a -> a -> Bool
        let same x y = x == y

        let main = box { id = "a", width = px (if same "x" "x" then 1 else 0), height = px 1 } []
    "#;

    assert_eq!(width(source), Size::Px(1.0));
}

#[test]
fn a_signature_that_leaves_out_a_constraint_is_refused() {
    let found = refused("same : a -> a -> Bool let same x y = x == y");

    assert!(matches!(
        found,
        Error::Check(Check::MissingConstraint { .. })
    ));
}

#[test]
fn a_type_without_an_impl_is_refused() {
    let found = refused(&with_size("let big = size true"));

    assert!(matches!(found, Error::Check(Check::NoImpl { .. })));
}

#[test]
fn a_list_impl_needs_its_items_to_have_one() {
    let source = with_size(
        r#"
        impl Size a => Size for [a] where
            let size xs = 1
        end

        let fine = size [1, 2]

        let broken = size [true]
    "#,
    );

    let found = refused(&source);

    assert!(matches!(found, Error::Check(Check::NoImpl { .. })));
}

#[test]
fn a_type_nothing_decides_is_refused() {
    let source = r#"
        class Zero a where
            zero : a
        end

        impl Zero for Num where
            let zero = 0
        end

        let undecided = zero == zero
    "#;

    assert!(matches!(
        refused(source),
        Error::Check(Check::Ambiguous { .. })
    ));
}

#[test]
fn a_function_calling_itself_at_a_growing_type_is_refused() {
    let source = r#"
        grow : Eq a => a -> Bool
        let grow x = grow [x]

        let main = box { id = "a", width = px (if grow 1 then 1 else 0), height = px 1 } []
    "#;

    assert!(matches!(
        refused(source),
        Error::Mono(Mono::Recursive { .. })
    ));
}

#[test]
fn a_definition_named_like_the_prelude_is_refused() {
    let found = refused("let eq a b = 1");

    assert!(matches!(found, Error::Resolve(Resolve::Prelude { .. })));
}

#[test]
fn an_impl_must_define_what_the_class_does_not() {
    let found = refused(&with_size(
        "impl Size for Bool where\n    let double b = 1\nend",
    ));

    assert!(matches!(found, Error::Resolve(Resolve::Missing { .. })));
}

#[test]
fn an_impl_defines_only_methods_of_its_class() {
    let found = refused(&with_size(
        "impl Size for Bool where\n    let size b = 1\n\n    let width b = 1\nend",
    ));

    assert!(matches!(found, Error::Resolve(Resolve::NotMethod { .. })));
}

#[test]
fn a_type_has_at_most_one_impl_of_a_class() {
    let found = refused(&with_size(
        "impl Size for Num where\n    let size n = 0\nend",
    ));

    assert!(matches!(found, Error::Check(Check::Overlap { .. })));
}

#[test]
fn records_cannot_have_impls() {
    let found = refused(&with_size(
        "impl Size for { x : Num } where\n    let size r = 0\nend",
    ));

    assert!(matches!(found, Error::Resolve(Resolve::Head { .. })));
}

#[test]
fn a_class_and_its_methods_are_used_through_their_module() {
    let anim = r#"
        pub class Mix a where
            mix : a -> a -> Num -> a
        end

        impl Mix for Num where
            let mix a b t = a + (b - a) * t
        end
    "#;

    let main = r#"
        impl anim::Mix for Str where
            let mix a b t = if t < 0.5 then a else b
        end

        let fade from to t = anim::mix from to t

        let main = box { id = fade "a" "b" 1, width = px (fade 0 10 0.5), height = px 1 } []
    "#;

    let built = tree(&[
        Source::root(main),
        Source::new("anim", "src/anim.wig", anim),
    ]);

    assert_eq!(built.id, "b");
    assert_eq!(built.style.width, Size::Px(5.0));
}

#[test]
fn a_private_class_cannot_be_used_elsewhere() {
    let hidden = "class Hidden a where\n    hide : a -> Num\nend";
    let main = "impl hidden::Hidden for Num where\n    let hide n = n\nend";

    let found = compile(&[
        Source::root(main),
        Source::new("hidden", "src/hidden.wig", hidden),
    ]);

    assert!(matches!(
        found.map_err(|err| err.inner().clone()),
        Err(Error::Resolve(Resolve::Private { .. }))
    ));
}

#[test]
fn hovering_shows_the_constraints_a_definition_needs() {
    let source =
        "let same x y = x == y\nlet main = box { id = \"a\", width = px 1, height = px 1 } []";
    let (_, analysis) = match analyse(&[Source::root(source)]) {
        Ok(found) => found,
        Err(err) => panic!("{err}"),
    };

    let found = analysis
        .at("main.wig", Place::new(1, 5))
        .and_then(|occurrence| occurrence.ty.clone());

    assert_eq!(found.as_deref(), Some("Eq a => a -> a -> Bool"));
}
