use wig_compile::Analysis;
use wig_compile::Source;
use wig_compile::analyse;
use wig_lex::Place;

const MAIN: &str = r#"let main =
    ui::card { id = "c", side = twice 4 }

let twice n = n * 2
"#;

const UI: &str = r#"pub let card { id, side } =
    box { id, width = px side, height = px side } []

let same x = x
"#;

fn analysed() -> Analysis {
    let sources = [Source::root(MAIN), Source::new("ui", "src/ui.wig", UI)];

    match analyse(&sources) {
        Ok((_, analysis)) => analysis,
        Err(err) => panic!("{err}"),
    }
}

fn place(source: &str, needle: &str, nth: usize) -> Place {
    let mut seen = 0;

    for (line, text) in source.lines().enumerate() {
        let mut from = 0;

        while let Some(found) = text[from..].find(needle) {
            let column = text[..from + found].chars().count();

            if seen == nth {
                return Place::new(line + 1, column + 1);
            }

            seen += 1;
            from += found + needle.len();
        }
    }

    panic!("{needle} appears fewer than {} times", nth + 1);
}

fn type_at(path: &str, source: &str, needle: &str, nth: usize) -> String {
    let analysis = analysed();
    let found = analysis.at(path, place(source, needle, nth));

    found
        .and_then(|occurrence| occurrence.ty.clone())
        .unwrap_or_else(|| panic!("nothing is typed at {needle}"))
}

#[test]
fn a_definition_shows_its_general_type() {
    assert_eq!(type_at("src/ui.wig", UI, "same", 0), "a -> a");
}

#[test]
fn a_definition_shows_the_type_its_body_settled() {
    assert_eq!(type_at("main.wig", MAIN, "twice", 1), "Num -> Num");
}

#[test]
fn a_parameter_shows_its_type_where_it_is_bound_and_where_it_is_used() {
    assert_eq!(type_at("src/ui.wig", UI, "side", 0), "Num");
    assert_eq!(type_at("src/ui.wig", UI, "side", 1), "Num");
}

#[test]
fn a_use_shows_the_type_it_has_there() {
    assert_eq!(type_at("main.wig", MAIN, "4", 0), "Num");
    assert_eq!(type_at("main.wig", MAIN, "twice", 0), "Num -> Num");
}

#[test]
fn a_path_goes_to_the_definition_in_its_module() {
    let analysis = analysed();
    let used = analysis
        .at("main.wig", place(MAIN, "card", 0))
        .expect("something is at the use");
    let target = used.target.clone().expect("it has a definition");

    assert_eq!(target.path, "src/ui.wig");
    assert_eq!(target.span.start, place(UI, "card", 0));
}

#[test]
fn a_parameter_goes_to_where_it_is_bound() {
    let analysis = analysed();
    let used = analysis
        .at("src/ui.wig", place(UI, "side", 2))
        .expect("something is at the use");
    let target = used.target.clone().expect("it is bound somewhere");

    assert_eq!(target.span.start, place(UI, "side", 0));
}

#[test]
fn an_element_has_a_type_and_nowhere_to_go() {
    let analysis = analysed();
    let used = analysis
        .at("src/ui.wig", place(UI, "box", 0))
        .expect("something is at the element");

    assert!(used.target.is_none());
    assert!(
        used.ty
            .as_deref()
            .is_some_and(|ty| ty.ends_with("-> [Node] -> Node"))
    );
}

#[test]
fn every_use_of_a_definition_is_found() {
    let analysis = analysed();
    let site = analysis
        .at("main.wig", place(MAIN, "twice", 1))
        .and_then(|occurrence| occurrence.target.clone())
        .expect("the definition is its own target");

    let found: Vec<Place> = analysis
        .references(&site)
        .iter()
        .map(|occurrence| occurrence.at.span.start)
        .collect();

    assert_eq!(found, [place(MAIN, "twice", 0), place(MAIN, "twice", 1)]);
}
