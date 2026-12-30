use std::path::PathBuf;

use eval::eval;
use wig_fmt::Settings;
use wig_lsp::Action;
use wig_lsp::ActionEditor;
use wig_lsp::Answer;
use wig_lsp::Event;
use wig_lsp::EventEditor;
use wig_lsp::EventProject;
use wig_lsp::File;
use wig_lsp::MachineServer;
use wig_lsp::Position;
use wig_lsp::Query;
use wig_lsp::RequestIdEditor;
use wig_lsp::RequestIdProject;

const MAIN: &str = "let main = ui::card { id = \"c\" }\n";
const UI: &str = "pub let card { id } =\n    box { id, width = px 1, height = px 1 } []\n";

fn loaded() -> MachineServer {
    let mut machine = MachineServer::default();

    eval!(&mut machine,
        < Event::FromEditor {
            event: EventEditor::Opened {
                path: PathBuf::from("/p/src/main.wig"),
                text: MAIN.to_owned(),
            },
        },
        > Action::ToProject { .. },

        < Event::FromProject {
            request_id: RequestIdProject(1),
            event: EventProject::Loaded {
                root: PathBuf::from("/p"),
                format: Settings::default(),
                files: vec![
                    File {
                        path: PathBuf::from("/p/src/main.wig"),
                        module: String::new(),
                        text: MAIN.to_owned(),
                    },
                    File {
                        path: PathBuf::from("/p/src/ui.wig"),
                        module: "ui".to_owned(),
                        text: UI.to_owned(),
                    },
                ],
            },
        },
        > Action::ToEditor { action: ActionEditor::Publish { .. } },
        > Action::ToEditor { action: ActionEditor::Publish { .. } },
    );

    machine
}

#[test]
fn hovering_a_name_shows_its_type() {
    let mut machine = loaded();

    eval!(&mut machine,
        < Event::FromEditor {
            event: EventEditor::Asked {
                request_id: RequestIdEditor::Number(5),
                query: Query::Hover {
                    path: PathBuf::from("/p/src/ui.wig"),
                    position: Position { line: 1, character: 10 },
                },
            },
        },
        > Action::ToEditor {
            action: ActionEditor::Answer {
                answer: Answer::Hover { hover: Some(hover) },
                ..
            },
        } => {
            assert_eq!(hover.text, "```wig\nStr\n```");
        },
    );
}

#[test]
fn hovering_nothing_answers_nothing() {
    let mut machine = loaded();

    eval!(&mut machine,
        < Event::FromEditor {
            event: EventEditor::Asked {
                request_id: RequestIdEditor::Number(5),
                query: Query::Hover {
                    path: PathBuf::from("/p/src/ui.wig"),
                    position: Position { line: 9, character: 0 },
                },
            },
        },
        > Action::ToEditor {
            action: ActionEditor::Answer {
                answer: Answer::Hover { hover: None },
                ..
            },
        },
    );
}

#[test]
fn a_path_goes_to_the_file_it_names() {
    let mut machine = loaded();

    eval!(&mut machine,
        < Event::FromEditor {
            event: EventEditor::Asked {
                request_id: RequestIdEditor::Number(6),
                query: Query::Definition {
                    path: PathBuf::from("/p/src/main.wig"),
                    position: Position { line: 0, character: 16 },
                },
            },
        },
        > Action::ToEditor {
            action: ActionEditor::Answer {
                answer: Answer::Definition { site: Some(site) },
                ..
            },
        } => {
            assert_eq!(site.path, PathBuf::from("/p/src/ui.wig"));
            assert_eq!(site.range.start, Position { line: 0, character: 8 });
        },
    );
}

#[test]
fn the_uses_of_a_definition_are_found_in_every_file() {
    let mut machine = loaded();

    eval!(&mut machine,
        < Event::FromEditor {
            event: EventEditor::Asked {
                request_id: RequestIdEditor::Number(7),
                query: Query::References {
                    path: PathBuf::from("/p/src/ui.wig"),
                    position: Position { line: 0, character: 9 },
                    declaration: false,
                },
            },
        },
        > Action::ToEditor {
            action: ActionEditor::Answer {
                answer: Answer::References { sites },
                ..
            },
        } => {
            assert_eq!(sites.len(), 1);
            assert_eq!(sites[0].path, PathBuf::from("/p/src/main.wig"));
        },
    );
}

#[test]
fn formatting_replaces_the_file_with_its_one_spelling() {
    let mut machine = loaded();

    eval!(&mut machine,
        < Event::FromEditor {
            event: EventEditor::Changed {
                path: PathBuf::from("/p/src/main.wig"),
                text: "let main=ui::card {id=\"c\"}\n".to_owned(),
            },
        },
        < Event::FromEditor {
            event: EventEditor::Asked {
                request_id: RequestIdEditor::Number(8),
                query: Query::Format {
                    path: PathBuf::from("/p/src/main.wig"),
                },
            },
        },
        > Action::ToEditor {
            action: ActionEditor::Answer {
                answer: Answer::Format { edits },
                ..
            },
        } => {
            assert_eq!(edits.len(), 1);
            assert_eq!(edits[0].text, MAIN);
        },
    );
}
