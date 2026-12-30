use wig_ast::Type;
use wig_check::Error as Check;
use wig_compile::Error;
use wig_compile::Program;
use wig_compile::Source;
use wig_compile::compile;
use wig_eval::Error as Eval;
use wig_parse::Error as Parse;
use wig_resolve::Error as Resolve;
use wig_tree::Align;
use wig_tree::Direction;
use wig_tree::Element;
use wig_tree::Padding;
use wig_tree::Size;
use wig_tree::Text;

const UI: &str = include_str!("../../../components/src/ui.wig");
const THEME: &str = include_str!("../../../components/src/theme.wig");
const ICON: &str = include_str!("../../../components/src/icon.wig");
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
        accent : Color
        let accent = #c84b31

        swatch : Str -> Color -> Node
        let swatch id fill =
            box { id, background = fill, width = px 96, height = px 64, padding = { x = 4, y = 8 } } []

        main : Node
        let main =
            box { id = "root", width = px 320, height = px 200 } [
                swatch "swatch" accent,
                text { id = "t", content = "hi" } ]
        "#,
    );

    let tree = program.node("main").expect("the tree builds");

    assert_eq!(tree.id, "root");
    assert_eq!(tree.style.height, Size::Px(200.0));
    assert_eq!(tree.children.len(), 2);
    assert_eq!(tree.children[0].id, "swatch");
    assert_eq!(tree.children[0].style.width, Size::Px(96.0));
    assert_eq!(tree.children[0].style.padding.x, 4.0);
    assert_eq!(
        tree.children[0].style.background.map(|colour| colour.r),
        Some(200)
    );
    assert_eq!(tree.children[1].element, Element::Text(Text::new("hi")));
}

#[test]
fn a_field_may_be_punned_and_a_parameter_destructured() {
    let program = parse(
        r#"
        dot : { id : Str, padding : { x : Num, y : Num } } -> Node
        let dot { id, padding } = box { id, padding, width = px 10, height = px 10 } []

        main : Node
        let main = dot { id = "dot", padding = { x = 3, y = 4 } }
        "#,
    );

    let tree = program.node("main").expect("the tree builds");

    assert_eq!(tree.id, "dot");
    assert_eq!(tree.style.width, Size::Px(10.0));
    assert_eq!(tree.style.padding.y, 4.0);
}

#[test]
fn a_comment_runs_across_lines() {
    let program = parse(
        r#"
        --[[ a comment
             that keeps
             going ]]--
        main : Node
        let main = box { id = "root", width = px 1, height = px 1 } [] -- and one that does not
        "#,
    );

    assert_eq!(program.node("main").expect("the tree builds").id, "root");
}

#[test]
fn a_field_is_read_from_a_record_and_from_one_inside_it() {
    let program = parse(
        r#"
        theme : { ink : { paper : Color }, size : Num }
        let theme = { ink = { paper = #ececf0 }, size = 32 }

        main : Node
        let main =
            box { id = "root", background = theme.ink.paper, width = px theme.size,
                  height = px 1 } []
        "#,
    );

    let tree = program.node("main").expect("the tree builds");

    assert_eq!(tree.style.background.map(|colour| colour.r), Some(236));
    assert_eq!(tree.style.width, Size::Px(32.0));
}

#[test]
fn a_field_binds_tighter_than_application() {
    let program = parse(
        r#"
        wrap : Str -> Node
        let wrap id = box { id, width = px 1, height = px 1 } []

        main : Node
        let main = wrap { name = "root" }.name
        "#,
    );

    assert_eq!(program.node("main").expect("the tree builds").id, "root");
}

#[test]
fn multiplication_binds_tighter_than_addition_and_parentheses_win() {
    let program = parse(
        r#"
        main : Node
        let main = box { id = "root", width = px (2 + 3 * 4), height = px ((2 + 3) * 4) } []
        "#,
    );

    let tree = program.node("main").expect("the tree builds");

    assert_eq!(tree.style.width, Size::Px(14.0));
    assert_eq!(tree.style.height, Size::Px(20.0));
}

#[test]
fn subtraction_is_left_associative() {
    let program = parse(
        r#"main : Node let main = box { id = "x", width = px (10 - 3 - 2), height = px 1 } []"#,
    );

    assert_eq!(
        program.node("main").expect("the tree builds").style.width,
        Size::Px(5.0)
    );
}

#[test]
fn application_binds_tighter_than_an_operator() {
    let program = parse(
        r#"
        half : Num -> Num
        let half n = n / 2

        main : Node
        let main = box { id = "root", width = px (half 20 + 4), height = px (half 20 -1) } []
        "#,
    );

    let tree = program.node("main").expect("the tree builds");

    assert_eq!(tree.style.width, Size::Px(14.0));
    assert_eq!(tree.style.height, Size::Px(9.0));
}

#[test]
fn a_minus_negates_where_a_value_is_expected() {
    let program = parse(
        r#"
        main : Node
        let main = box { id = "root", padding = { x = -4, y = 2 - -3 }, width = px 1, height = px 1 } []
        "#,
    );

    let tree = program.node("main").expect("the tree builds");

    assert_eq!(tree.style.padding.x, -4.0);
    assert_eq!(tree.style.padding.y, 5.0);
}

#[test]
fn a_division_by_zero_is_refused() {
    let program =
        parse(r#"main : Node let main = box { id = "x", width = px (10 / 0), height = px 1 } []"#);

    assert!(matches!(fail(&program, "main"), Eval::DivideByZero { .. }));
}

#[test]
fn arithmetic_on_something_that_is_not_a_number_is_refused() {
    let found = refuse(
        r#"main : Node let main = box { id = "x", width = px (#c84b31 + 1), height = px 1 } []"#,
    );

    assert!(matches!(found, Error::Check(Check::Mismatch { .. })));
}

#[test]
fn a_field_a_record_does_not_have_is_refused() {
    let found = refuse(
        r#"
        theme : { paper : Color }
        let theme = { paper = #ececf0 }

        main : Node
        let main = box { id = "root", background = theme.accent, width = px 1, height = px 1 } []
        "#,
    );

    assert!(matches!(found, Error::Check(Check::MissingArgument { .. })));
}

#[test]
fn a_field_of_something_that_is_not_a_record_is_refused() {
    let found =
        refuse(r#"main : Node let main = box { id = "x", width = px (10.x), height = px 1 } []"#);

    assert!(matches!(found, Error::Check(Check::Mismatch { .. })));
}

#[test]
fn a_padding_with_a_field_it_does_not_have_is_refused() {
    let found = refuse(
        r#"main : Node
           let main = box { id = "x", padding = { x = 1, z = 2 }, width = px 1, height = px 1 } []"#,
    );

    assert!(matches!(found, Error::Check(Check::ExtraField { .. })));
}

#[test]
fn a_field_left_out_takes_the_default_its_type_declares() {
    let program = parse(
        r#"
        paper : Color
        let paper = #ececf0

        tile : { id : Str, radius : Num = 16, fill : Color = paper } -> Node
        let tile { id, radius, fill } =
            box { id, radius, background = fill, width = px 1, height = px 1 } []

        main : Node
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
        tile : { id : Str, radius : Num = 16 } -> Node
        let tile { id, radius } = box { id, radius, width = px 1, height = px 1 } []

        main : Node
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
        tile : { id : Str, radius : Num = 16 } -> Node
        let tile attrs =
            box { id = attrs.id, radius = attrs.radius, width = px 1, height = px 1 } []

        main : Node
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
        tile : { id : Str, radius : Num = 16, fill : Color } -> Node
        let tile { id, radius, fill } =
            box { id, radius, background = fill, width = px 1, height = px 1 } []

        main : Node
        let main = tile { id = "tile" }
        "#,
    );

    assert!(matches!(found, Error::Check(Check::MissingArgument { .. })));
}

#[test]
fn a_record_missing_a_destructured_field_is_refused() {
    let found = refuse(
        r#"
        dot : { id : Str } -> Node
        let dot { id, fill } = box { id }

        main : Node
        let main = dot { id = "dot" }
        "#,
    );

    assert!(matches!(found, Error::Check(Check::MissingArgument { .. })));
}

#[test]
fn a_node_without_an_id_is_refused() {
    let found = refuse("main : Node let main = box { width = px 10, height = px 1 } []");

    assert!(matches!(found, Error::Check(Check::MissingArgument { .. })));
}

#[test]
fn children_given_to_text_are_refused() {
    let found = refuse(r#"main : Node let main = text { id = "t", content = "hi" } []"#);

    assert!(matches!(found, Error::Check(Check::Mismatch { .. })));
}

#[test]
fn a_definition_without_a_signature_has_its_type_inferred() {
    let program = parse(r#"let main = box { id = "root", width = px 1, height = px 1 } []"#);

    assert_eq!(program.node("main").expect("the tree builds").id, "root");
}

#[test]
fn a_signature_without_a_definition_is_refused() {
    assert!(matches!(
        refuse("main : Node other : Node let other = other"),
        Error::Parse(Parse::NoEquation { .. })
    ));
}

#[test]
fn a_signature_is_kept_for_the_definition_it_belongs_to() {
    let program = parse(
        r#"
        half : Num -> Num
        let half n = n / 2

        main : Node
        let main = box { id = "root", width = px (half 20), height = px 1 } []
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
        refuse("main : Node let main = 4"),
        Error::Check(Check::Mismatch { .. })
    ));
}

#[test]
fn a_type_nothing_defines_is_refused() {
    assert!(matches!(
        refuse("main : Thing let main = 4"),
        Error::Resolve(Resolve::UnknownType { .. })
    ));
}

#[test]
fn a_function_still_waiting_for_an_argument_is_not_a_number() {
    let found = refuse(
        r#"
        plus : Num -> Num -> Num
        let plus a b = a + b

        main : Node
        let main = box { id = "root", width = px (plus 1), height = px 1 } []
        "#,
    );

    assert_eq!(found.to_string(), "6:51: wanted Num, found Num -> Num");
}

#[test]
fn applying_something_that_is_not_a_function_is_refused() {
    assert!(matches!(
        refuse(r#"main : Node let main = box { id = "x", width = px (1 2), height = px 1 } []"#),
        Error::Check(Check::Mismatch { .. })
    ));
}

#[test]
fn more_parameters_than_the_signature_allows_is_refused() {
    assert!(matches!(
        refuse("one : Num let one n = n"),
        Error::Check(Check::Arity { .. })
    ));
}

#[test]
fn an_empty_list_where_a_number_belongs_is_refused() {
    assert!(matches!(
        refuse(r#"main : Node let main = box { id = "x", width = px [], height = px 1 } []"#),
        Error::Check(Check::Mismatch { .. })
    ));
}

#[test]
fn an_attribute_of_the_wrong_type_is_refused() {
    assert!(matches!(
        refuse("main : Node let main = box { id = 4, width = px 1, height = px 1 } []"),
        Error::Check(Check::Mismatch { .. })
    ));
}

#[test]
fn a_default_that_does_not_match_its_field_is_refused() {
    assert!(matches!(
        refuse(
            r#"
            tile : { id : Str, radius : Num = "big" } -> Node
            let tile { id, radius } = box { id, radius, width = px 1, height = px 1 } []

            main : Node
            let main = tile { id = "tile" }
            "#
        ),
        Error::Check(Check::Mismatch { .. })
    ));
}

#[test]
fn a_box_without_children_is_not_a_node() {
    let found = refuse(r#"main : Node let main = box { id = "x", width = px 1, height = px 1 }"#);

    assert_eq!(found.to_string(), "1:24: wanted Node, found [Node] -> Node");
}

#[test]
fn an_attribute_the_element_does_not_take_is_refused() {
    assert!(matches!(
        refuse(r#"main : Node let main = text { id = "t", content = "hi", width = px 1 }"#),
        Error::Check(Check::ExtraField { .. })
    ));
}

#[test]
fn a_box_left_without_a_background_gets_one_that_cannot_be_seen() {
    let program =
        parse(r#"main : Node let main = box { id = "x", width = px 1, height = px 1 } []"#);
    let tree = program.node("main").expect("the tree builds");

    assert_eq!(tree.style.background.map(|colour| colour.a), Some(0.0));
}

#[test]
fn a_definition_in_terms_of_itself_is_refused() {
    let program = parse("main : Node let main = main");

    assert!(matches!(fail(&program, "main"), Eval::Cycle { .. }));
}

#[test]
fn the_component_library_builds_its_gallery() {
    let sources = [
        Source::root(MAIN),
        Source::new("ui", "src/ui.wig", UI),
        Source::new("theme", "src/theme.wig", THEME),
        Source::new("icon", "src/icon.wig", ICON),
    ];
    let program = compile(&sources).expect("the library compiles");
    let tree = program.node("main").expect("the tree builds");

    assert_eq!(tree.id, "gallery");
    assert_eq!(tree.children.len(), 3);
    assert_eq!(tree.children[0].children[0].id, "buttons");
}

#[test]
fn the_card_example_builds() {
    let program = parse(CARD);
    let tree = program.node("card").expect("the tree builds");

    assert_eq!(tree.id, "card");
    assert_eq!(tree.children.len(), 2);
}

#[test]
fn what_a_box_leaves_out_follows_its_defaults() {
    let program = parse(r#"let main = box { id = "x" } []"#);
    let style = program.node("main").expect("the tree builds").style;

    assert_eq!(style.width, Size::Auto);
    assert_eq!(style.direction, Direction::Down);
    assert_eq!(style.align, Align::Stretch);
    assert_eq!(style.justify, Align::Start);
    assert_eq!(style.padding, Padding::default());
}

#[test]
fn a_row_and_a_col_are_boxes_with_their_direction_set() {
    let program = parse(
        r#"
        let main = row { id = "r", gap = 4 } [
            col { id = "c" } [],
            box { id = "b", direction = over } []
        ]
        "#,
    );
    let tree = program.node("main").expect("the tree builds");

    assert_eq!(tree.element, Element::Box);
    assert_eq!(tree.style.direction, Direction::Over);
    assert_eq!(tree.children[0].style.direction, Direction::Down);
    assert_eq!(tree.children[1].style.direction, Direction::Over);
}

#[test]
fn a_row_does_not_take_a_direction() {
    let found = refuse(r#"let main = row { id = "r", direction = down } []"#);

    assert!(matches!(found, Error::Check(Check::ExtraField { .. })));
}

#[test]
fn one_side_of_a_padding_may_be_left_out() {
    let program = parse(
        r#"
        tile : { id : Str, inset : { x : Num = 3, y : Num = 5 } } -> Node
        let tile { id, inset } = box { id, padding = inset } []

        let main = box { id = "r", padding = { x = 8 } } [tile { id = "t", inset = { x = 1 } }]
        "#,
    );
    let tree = program.node("main").expect("the tree builds");

    assert_eq!(tree.style.padding, Padding { x: 8.0, y: 0.0 });
    assert_eq!(tree.children[0].style.padding, Padding { x: 1.0, y: 5.0 });
}

#[test]
fn a_border_is_one_pixel_unless_it_says_otherwise() {
    let program = parse(
        r#"
        let main = row { id = "r" } [
            box { id = "none" } [],
            box { id = "thin", border = { color = #c84b31 } } [],
            box { id = "thick", border = { width = 3, color = #c84b31 } } []
        ]
        "#,
    );
    let tree = program.node("main").expect("the tree builds");
    let widths: Vec<f64> = tree
        .children
        .iter()
        .map(|child| child.style.border.width)
        .collect();

    assert_eq!(widths, [0.0, 1.0, 3.0]);
}

#[test]
fn a_bare_number_is_not_a_size() {
    let found = refuse(r#"let main = box { id = "x", width = 320 } []"#);

    assert_eq!(found.to_string(), "1:36: wanted Size, found Num");
}

#[test]
fn a_size_may_be_a_default_and_be_passed_on() {
    let program = parse(
        r#"
        tile : { id : Str, width : Size = px 9 } -> Node
        let tile { id, width } = box { id, width } []

        let main = box { id = "r" } [tile { id = "a" }, tile { id = "b", width = auto }]
        "#,
    );
    let tree = program.node("main").expect("the tree builds");

    assert_eq!(tree.children[0].style.width, Size::Px(9.0));
    assert_eq!(tree.children[1].style.width, Size::Auto);
}

#[test]
fn children_are_not_justified_by_stretching() {
    let program = parse(r#"let main = box { id = "x", justify = stretch } []"#);

    assert!(matches!(fail(&program, "main"), Eval::WrongType { .. }));
}

#[test]
fn shadows_are_a_list_and_each_has_defaults() {
    let program = parse(
        r#"
        small : [Shadow]
        let small = [{ y = 1, color = #000 }, { blur = 2, spread = -1, color = #000 }]

        let main = row { id = "r" } [
            box { id = "none" } [],
            box { id = "named", shadow = small } [],
            box { id = "written", shadow = [{ x = 4, color = #000 }] } []
        ]
        "#,
    );
    let tree = program.node("main").expect("the tree builds");
    let shadows: Vec<_> = tree
        .children
        .iter()
        .map(|child| child.style.shadow.clone())
        .collect();

    assert!(shadows[0].is_empty());
    assert_eq!((shadows[1][0].y, shadows[1][0].blur), (1.0, 0.0));
    assert_eq!((shadows[1][1].y, shadows[1][1].spread), (0.0, -1.0));
    assert_eq!(shadows[2][0].x, 4.0);
}

#[test]
fn a_default_is_there_on_a_definition_that_leaves_it_out() {
    let program = parse(
        r#"
        look : { side : Num = 7 }
        let look = {}

        make : Num -> { side : Num = 8 }
        let make n = {}

        let main = box { id = "x", width = px look.side, height = px (make 1).side } []
        "#,
    );
    let tree = program.node("main").expect("the tree builds");

    assert_eq!(tree.style.width, Size::Px(7.0));
    assert_eq!(tree.style.height, Size::Px(8.0));
}
