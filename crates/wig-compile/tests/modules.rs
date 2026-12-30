use wig_compile::Error;
use wig_compile::Program;
use wig_compile::Source;
use wig_compile::compile;
use wig_parse::Error as Parse;
use wig_resolve::Error as Resolve;
use wig_tree::Size;

const THEME: &str = r#"
    accent : Color
    pub let accent = shade

    shade : Color
    let shade = #c84b31
"#;

const UI: &str = r#"
    swatch : { id : Str, fill : Color = theme::accent } -> Node
    pub let swatch { id, fill } = box { id, width = px side, height = px side, background = fill } []

    side : Num
    let side = 10
"#;

fn modules(main: &str, others: &[(&str, &str)]) -> Result<Program, Error> {
    let mut sources = vec![Source::root(main)];

    for (module, text) in others {
        let path = format!("src/{}.wig", module.replace("::", "/"));
        sources.push(Source::new(module, &path, text));
    }

    compile(&sources)
}

fn refused(main: &str, others: &[(&str, &str)]) -> Error {
    match modules(main, others) {
        Ok(_) => panic!("the modules were accepted"),
        Err(err) => err,
    }
}

#[test]
fn a_definition_is_reached_by_the_path_of_its_module() {
    let program = modules(
        r#"main : Node let main = ui::swatch { id = "a" }"#,
        &[("ui", UI), ("theme", THEME)],
    )
    .expect("it compiles");
    let tree = program.node("main").expect("the tree builds");

    assert_eq!(tree.style.width, Size::Px(10.0));
    assert_eq!(tree.style.background.map(|colour| colour.r), Some(0xc8));
}

#[test]
fn a_module_in_a_directory_is_named_by_both() {
    let program = modules(
        "main : Node let main = widgets::dot::dot",
        &[(
            "widgets::dot",
            r#"dot : Node pub let dot = box { id = "d", width = px 1, height = px 1 } []"#,
        )],
    )
    .expect("it compiles");

    assert_eq!(program.node("main").expect("the tree builds").id, "d");
}

#[test]
fn a_definition_that_is_not_pub_cannot_be_reached_from_another_module() {
    let found = refused("main : Num let main = theme::shade", &[("theme", THEME)]);

    assert!(matches!(
        found.inner(),
        Error::Resolve(Resolve::Private { .. })
    ));
}

#[test]
fn a_name_from_another_module_needs_its_path() {
    let found = refused("main : Color let main = accent", &[("theme", THEME)]);

    assert!(matches!(
        found.inner(),
        Error::Resolve(Resolve::Unknown { .. })
    ));
}

#[test]
fn a_module_nothing_defines_is_refused() {
    let found = refused("main : Color let main = colours::accent", &[]);

    assert!(matches!(
        found.inner(),
        Error::Resolve(Resolve::NoModule { .. })
    ));
}

#[test]
fn a_path_to_something_its_module_does_not_define_is_refused() {
    let found = refused("main : Color let main = theme::paper", &[("theme", THEME)]);

    assert!(matches!(
        found.inner(),
        Error::Resolve(Resolve::Undefined { .. })
    ));
}

#[test]
fn modules_that_use_each_other_are_refused() {
    let found = refused(
        "main : Num let main = a::one",
        &[
            (
                "a",
                "one : Num pub let one = b::two three : Num pub let three = 3",
            ),
            ("b", "two : Num pub let two = a::three"),
        ],
    );

    match found {
        Error::Resolve(Resolve::Cycle { modules }) => assert_eq!(modules, ["a", "b", "a"]),
        other => panic!("{other}"),
    }
}

#[test]
fn definitions_in_one_module_may_use_each_other() {
    let program = modules(
        r#"let main = box { id = "a", width = px a::one, height = px 1 } []"#,
        &[("a", "one : Num pub let one = two two : Num let two = 2")],
    );

    assert!(program.is_ok());
}

#[test]
fn the_same_name_in_two_modules_is_two_definitions() {
    let program = modules(
        "side : Num let side = 4 main : Node let main = ui::swatch { id = \"a\", fill = #000 }",
        &[("ui", UI), ("theme", THEME)],
    )
    .expect("it compiles");

    assert_eq!(
        program.node("main").expect("the tree builds").style.width,
        Size::Px(10.0)
    );
}

#[test]
fn a_parameter_hides_a_definition_of_the_same_name() {
    let program = modules(
        r#"
        side : Num
        let side = 4

        square : Num -> Node
        let square side = box { id = "a", width = px side, height = px side } []

        main : Node
        let main = square 7
        "#,
        &[],
    )
    .expect("it compiles");

    assert_eq!(
        program.node("main").expect("the tree builds").style.width,
        Size::Px(7.0)
    );
}

#[test]
fn pub_in_main_is_refused() {
    let found = refused("main : Num pub let main = 1", &[]);

    assert!(matches!(
        found.inner(),
        Error::Resolve(Resolve::PublicInRoot { .. })
    ));
}

#[test]
fn pub_on_a_signature_is_refused() {
    let found = refused("pub main : Num let main = 1", &[]);

    assert!(matches!(
        found.inner(),
        Error::Parse(Parse::PublicSignature { .. })
    ));
}

#[test]
fn a_signature_written_with_let_is_refused() {
    let found = refused("let main : Num let main = 1", &[]);

    assert!(matches!(
        found.inner(),
        Error::Parse(Parse::LetSignature { .. })
    ));
}

#[test]
fn a_signature_ends_the_body_before_it() {
    let program = modules(
        r#"
        main : Node
        let main = wide 4

        wide : Num -> Node
        let wide w = box { id = "w", width = px w, height = px 1 } []
        "#,
        &[],
    )
    .expect("it compiles");

    assert_eq!(
        program.node("main").expect("the tree builds").style.width,
        Size::Px(4.0)
    );
}

#[test]
fn an_element_cannot_be_defined_again() {
    let found = refused(
        "main : Num let main = 1",
        &[("ui", "box : Num pub let box = 1")],
    );

    assert!(matches!(
        found.inner(),
        Error::Resolve(Resolve::Element { .. })
    ));
}

#[test]
fn a_name_defined_twice_in_a_module_is_refused() {
    let found = refused("main : Num let main = 1 main : Num let main = 2", &[]);

    assert!(matches!(
        found.inner(),
        Error::Resolve(Resolve::Duplicate { .. })
    ));
}

#[test]
fn an_error_names_the_file_it_is_in() {
    let found = refused(
        "main : Num let main = theme::shade",
        &[("theme", "shade : Num\npub let shade = #fff")],
    );

    assert_eq!(
        found.to_string(),
        "src/theme.wig:2:17: wanted Num, found Color"
    );
}
