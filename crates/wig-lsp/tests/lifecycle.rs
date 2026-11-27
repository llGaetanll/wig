use eval::eval;
use wig_lsp::Action;
use wig_lsp::ActionEditor;
use wig_lsp::ActionProcess;
use wig_lsp::Encoding;
use wig_lsp::Event;
use wig_lsp::EventEditor;
use wig_lsp::MachineServer;
use wig_lsp::RequestIdEditor;

#[test]
fn a_server_starts_and_stops_when_asked() {
    let mut machine = MachineServer::default();

    eval!(&mut machine,
        < Event::FromEditor {
            event: EventEditor::Initialize {
                request_id: RequestIdEditor::Number(1),
                encodings: vec![Encoding::Utf16, Encoding::Utf32],
            },
        },
        > Action::ToEditor {
            action: ActionEditor::Initialized {
                request_id: RequestIdEditor::Number(1),
                encoding: Encoding::Utf32,
            },
        },

        < Event::FromEditor {
            event: EventEditor::Shutdown {
                request_id: RequestIdEditor::Number(2),
            },
        },
        > Action::ToEditor {
            action: ActionEditor::ShutDown {
                request_id: RequestIdEditor::Number(2),
            },
        },

        < Event::FromEditor { event: EventEditor::Exit },
        > Action::ToProcess { action: ActionProcess::Exit { code: 0 } },
    );
}

#[test]
fn an_editor_that_offers_no_encoding_gets_utf16() {
    let mut machine = MachineServer::default();

    eval!(&mut machine,
        < Event::FromEditor {
            event: EventEditor::Initialize {
                request_id: RequestIdEditor::Number(1),
                encodings: vec![],
            },
        },
        > Action::ToEditor {
            action: ActionEditor::Initialized {
                encoding: Encoding::Utf16,
                ..
            },
        },
    );
}

#[test]
fn an_exit_without_a_shutdown_fails() {
    let mut machine = MachineServer::default();

    eval!(&mut machine,
        < Event::FromEditor { event: EventEditor::Exit },
        > Action::ToProcess { action: ActionProcess::Exit { code: 1 } },
    );
}

#[test]
fn a_request_the_server_does_not_know_is_refused() {
    let mut machine = MachineServer::default();

    eval!(&mut machine,
        < Event::FromEditor {
            event: EventEditor::Unsupported {
                request_id: RequestIdEditor::Text("a".to_owned()),
            },
        },
        > Action::ToEditor {
            action: ActionEditor::Unsupported {
                request_id: RequestIdEditor::Text(..),
            },
        },
    );
}

#[test]
fn nothing_is_said_once_the_server_has_exited() {
    let mut machine = MachineServer::default();

    eval!(&mut machine,
        < Event::FromEditor { event: EventEditor::Exit },
        > Action::ToProcess { action: ActionProcess::Exit { .. } },

        < Event::FromEditor {
            event: EventEditor::Unsupported {
                request_id: RequestIdEditor::Number(3),
            },
        },
    );
}
