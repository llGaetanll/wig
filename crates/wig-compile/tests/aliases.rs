use wig_check::Error as Check;
use wig_compile::Error;
use wig_compile::Source;
use wig_compile::compile;
use wig_resolve::Error as Resolve;
use wig_tree::Node;
use wig_tree::Padding;
use wig_tree::Size;

const THEME: &str = r#"
    pub type Look = { fill : Color, width : Size = px (side * 2), inset : Inset = {} }

    pub type Inset = { x : Num = edge, y : Num = 3 }

    type Hidden = Num

    let side = 5

    let edge = side + 2
"#;

fn sources(main: &str, theme: &str) -> [Source; 2] {
    [
        Source::root(main),
        Source::new("theme", "src/theme.wig", theme),
    ]
}

fn tree(main: &str) -> Node {
    let program = match compile(&sources(main, THEME)) {
        Ok(program) => program,
        Err(err) => panic!("{err}"),
    };

    program.node("main").expect("the tree builds")
}

fn refused(main: &str, theme: &str) -> Error {
    match compile(&sources(main, theme)) {
        Ok(_) => panic!("the source was accepted"),
        Err(err) => err,
    }
}

#[test]
fn an_alias_is_a_name_for_the_type_it_stands_for() {
    let tree = tree(
        r#"
        type Id = Str

        type Make = Id -> Node

        make : Make
        let make id = box { id } []

        name : Str
        let name = "a"

        let main = make name
        "#,
    );

    assert_eq!(tree.id, "a");
}

#[test]
fn a_default_is_worked_out_where_the_alias_is_written() {
    let tree = tree(
        r#"
        side : Num
        let side = 1000

        tile : { id : Str, look : theme::Look } -> Node
        let tile { id, look } =
            box { id, width = look.width, padding = look.inset, background = look.fill } []

        let main = tile { id = "t", look = { fill = #fff } }
        "#,
    );

    assert_eq!(tree.style.width, Size::Px(10.0));
    assert_eq!(tree.style.padding, Padding { x: 7.0, y: 3.0 });
}

#[test]
fn a_field_that_is_given_beats_the_default_of_an_alias() {
    let tree = tree(
        r#"
        tile : theme::Inset -> Node
        let tile padding = box { id = "t", padding } []

        let main = tile { x = 1 }
        "#,
    );

    assert_eq!(tree.style.padding, Padding { x: 1.0, y: 3.0 });
}

#[test]
fn an_alias_reaches_a_list_a_class_and_an_impl() {
    let tree = tree(
        r#"
        type Many = [theme::Inset]

        type Amount = Num

        class Wide a where
            wide : a -> Amount
        end

        impl Wide for Amount where
            let wide n = n * 2
        end

        none : Many
        let none = []

        let main = box { id = "t", width = px (wide 4) } []
        "#,
    );

    assert_eq!(tree.style.width, Size::Px(8.0));
}

#[test]
fn an_impl_for_an_alias_of_a_record_is_refused() {
    let found = refused(
        "impl Eq for theme::Look where let eq a b = true end let main = text { id = \"t\", content = \"x\" }",
        THEME,
    );

    assert!(matches!(
        found.inner(),
        Error::Resolve(Resolve::Head { .. })
    ));
}

#[test]
fn an_alias_that_is_not_pub_is_kept_to_its_module() {
    let found = refused("one : theme::Hidden let one = 1", THEME);

    assert!(matches!(
        found.inner(),
        Error::Resolve(Resolve::Private { .. })
    ));
}

#[test]
fn an_alias_for_itself_is_refused() {
    let found = refused("type A = [B] type B = { a : A }", THEME);

    assert!(matches!(
        found.inner(),
        Error::Resolve(Resolve::AliasCycle { .. })
    ));
}

#[test]
fn an_alias_cannot_leave_a_type_open() {
    for source in ["type A = [a]", "type A = { x : Num | r }"] {
        assert!(matches!(
            refused(source, THEME).inner(),
            Error::Resolve(Resolve::AliasVar { .. })
        ));
    }
}

#[test]
fn an_alias_cannot_take_the_name_of_a_type_or_another_alias() {
    assert!(matches!(
        refused("type Num = Str", THEME).inner(),
        Error::Resolve(Resolve::Prelude { .. })
    ));
    assert!(matches!(
        refused("type A = Str type A = Num", THEME).inner(),
        Error::Resolve(Resolve::Duplicate { .. })
    ));
}

#[test]
fn a_mistake_in_an_alias_is_reported_in_its_own_file() {
    let main = "tile : theme::Look -> Num let tile look = 1";
    let unknown = refused(main, "pub type Look = { fill : Colour }");
    let wrong = refused(main, "pub type Look = { fill : Color = 1 + 2 }");
    let literal = refused(main, "pub type Look = { fill : Color = 4 }");

    assert_eq!(
        unknown.to_string(),
        "src/theme.wig:1:1: no type is called Colour"
    );
    assert!(matches!(
        wrong.inner(),
        Error::Check(Check::Mismatch { .. })
    ));

    for found in [wrong, literal] {
        assert_eq!(
            found.to_string(),
            "src/theme.wig:1:34: wanted Color, found Num"
        );
    }
}
