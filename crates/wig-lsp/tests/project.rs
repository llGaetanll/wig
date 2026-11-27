use std::path::PathBuf;

use eval::eval;
use wig_fmt::Settings;
use wig_lsp::Action;
use wig_lsp::ActionEditor;
use wig_lsp::ActionProject;
use wig_lsp::Event;
use wig_lsp::EventEditor;
use wig_lsp::EventProject;
use wig_lsp::File;
use wig_lsp::MachineServer;
use wig_lsp::RequestIdProject;

#[test]
fn opening_a_file_loads_its_project_and_reports_its_errors() {
    let mut machine = MachineServer::default();

    eval!(&mut machine,
        < Event::FromEditor {
            event: EventEditor::Opened {
                path: PathBuf::from("/p/src/main.wig"),
                text: "let main = 4\n".to_owned(),
            },
        },
        > Action::ToProject {
            request_id: RequestIdProject(1),
            action: ActionProject::Load { .. },
        },

        < Event::FromProject {
            request_id: RequestIdProject(1),
            event: EventProject::Loaded {
                root: PathBuf::from("/p"),
                format: Settings::default(),
                files: vec![File {
                    path: PathBuf::from("/p/src/main.wig"),
                    module: String::new(),
                    text: "let main = 4\n".to_owned(),
                }],
            },
        },
        > Action::ToEditor {
            action: ActionEditor::Publish { diagnostics, .. },
        } => {
            assert_eq!(diagnostics.len(), 1);
            assert_eq!(diagnostics[0].message, "main must be a Node, found Num");
        },
    );
}

#[test]
fn an_edit_that_fixes_the_error_clears_it() {
    let mut machine = MachineServer::default();

    eval!(&mut machine,
        < Event::FromEditor {
            event: EventEditor::Opened {
                path: PathBuf::from("/p/src/main.wig"),
                text: "let main = 4\n".to_owned(),
            },
        },
        > Action::ToProject { .. },

        < Event::FromProject {
            request_id: RequestIdProject(1),
            event: EventProject::Loaded {
                root: PathBuf::from("/p"),
                format: Settings::default(),
                files: vec![File {
                    path: PathBuf::from("/p/src/main.wig"),
                    module: String::new(),
                    text: "let main = 4\n".to_owned(),
                }],
            },
        },
        > Action::ToEditor { action: ActionEditor::Publish { .. } },

        < Event::FromEditor {
            event: EventEditor::Changed {
                path: PathBuf::from("/p/src/main.wig"),
                text: "let main = text { id = \"t\", content = \"x\" }\n"
                    .to_owned(),
            },
        },
        > Action::ToEditor {
            action: ActionEditor::Publish { diagnostics, .. },
        } => {
            assert_eq!(diagnostics.len(), 0);
        },

        < Event::FromEditor {
            event: EventEditor::Changed {
                path: PathBuf::from("/p/src/main.wig"),
                text: "let main = text { id = \"u\", content = \"x\" }\n"
                    .to_owned(),
            },
        },
    );
}

#[test]
fn a_project_that_does_not_load_says_why() {
    let mut machine = MachineServer::default();

    eval!(&mut machine,
        < Event::FromEditor {
            event: EventEditor::Opened {
                path: PathBuf::from("/q/loose.wig"),
                text: "let main = 4\n".to_owned(),
            },
        },
        > Action::ToProject { .. },

        < Event::FromProject {
            request_id: RequestIdProject(1),
            event: EventProject::Failed {
                reason: "no wig.toml in /q or above".to_owned(),
            },
        },
        > Action::ToEditor {
            action: ActionEditor::Publish { diagnostics, .. },
        } => {
            assert_eq!(diagnostics[0].message, "no wig.toml in /q or above");
        },
    );
}

#[test]
fn a_save_during_a_load_loads_again_once_it_lands() {
    let mut machine = MachineServer::default();

    eval!(&mut machine,
        < Event::FromEditor {
            event: EventEditor::Opened {
                path: PathBuf::from("/p/src/main.wig"),
                text: "let main = 4\n".to_owned(),
            },
        },
        > Action::ToProject { request_id: RequestIdProject(1), .. },

        < Event::FromEditor {
            event: EventEditor::Saved {
                path: PathBuf::from("/p/src/main.wig"),
            },
        },

        < Event::FromProject {
            request_id: RequestIdProject(1),
            event: EventProject::Failed {
                reason: "src/main.wig does not exist".to_owned(),
            },
        },
        > Action::ToProject { request_id: RequestIdProject(2), .. },
        > Action::ToEditor { action: ActionEditor::Publish { .. } },
    );
}

#[test]
fn a_load_nobody_is_waiting_for_is_ignored() {
    let mut machine = MachineServer::default();

    eval!(&mut machine,
        < Event::FromProject {
            request_id: RequestIdProject(7),
            event: EventProject::Failed {
                reason: "stale".to_owned(),
            },
        },
    );
}
