use std::path::Path;
use std::path::PathBuf;
use std::str::FromStr;

use lsp_server::Connection;
use lsp_server::ErrorCode;
use lsp_server::Message;
use lsp_server::Notification;
use lsp_server::Request;
use lsp_server::RequestId;
use lsp_server::Response;
use lsp_types::DiagnosticSeverity;
use lsp_types::DidChangeTextDocumentParams;
use lsp_types::DidCloseTextDocumentParams;
use lsp_types::DidOpenTextDocumentParams;
use lsp_types::DidSaveTextDocumentParams;
use lsp_types::DocumentFormattingParams;
use lsp_types::GotoDefinitionParams;
use lsp_types::GotoDefinitionResponse;
use lsp_types::HoverContents;
use lsp_types::HoverParams;
use lsp_types::HoverProviderCapability;
use lsp_types::InitializeParams;
use lsp_types::InitializeResult;
use lsp_types::MarkupContent;
use lsp_types::MarkupKind;
use lsp_types::OneOf;
use lsp_types::PositionEncodingKind;
use lsp_types::PublishDiagnosticsParams;
use lsp_types::ReferenceParams;
use lsp_types::ServerCapabilities;
use lsp_types::ServerInfo;
use lsp_types::TextDocumentSyncCapability;
use lsp_types::TextDocumentSyncKind;
use lsp_types::TextDocumentSyncOptions;
use lsp_types::TextDocumentSyncSaveOptions;
use lsp_types::TextEdit;
use lsp_types::Uri;
use serde::de::DeserializeOwned;
use tracing::error;
use tracing::info;
use tracing::trace;
use wig_project::Project;

use crate::action::Action;
use crate::action_editor::ActionEditor;
use crate::action_process::ActionProcess;
use crate::action_project::ActionProject;
use crate::answer::Answer;
use crate::encoding::Encoding;
use crate::event::Event;
use crate::event_editor::EventEditor;
use crate::event_project::EventProject;
use crate::file::File;
use crate::machine_server::MachineServer;
use crate::position::Position;
use crate::query::Query;
use crate::range::Range;
use crate::request_id_editor::RequestIdEditor;
use crate::request_id_project::RequestIdProject;
use crate::site::Site;

const BUILD: &str = env!("WIG_BUILD");

pub struct RuntimeServer {
    connection: Connection,
    machine: MachineServer,
    turn: u64,
}

impl RuntimeServer {
    pub fn run() -> i32 {
        let (connection, threads) = Connection::stdio();
        let mut runtime = Self {
            connection,
            machine: MachineServer::default(),
            turn: 0,
        };

        info!(build = BUILD, "serving");
        let code = runtime.serve();
        drop(runtime);

        if let Err(err) = threads.join() {
            error!(build = BUILD, %err, "the connection did not close cleanly");
        }

        code
    }

    fn serve(&mut self) -> i32 {
        let mut events = Vec::new();
        let mut actions = Vec::new();

        loop {
            if events.is_empty() {
                let Ok(message) = self.connection.receiver.recv() else {
                    return 1;
                };

                receive(message, &mut events);

                while let Ok(message) = self.connection.receiver.try_recv() {
                    receive(message, &mut events);
                }

                if events.is_empty() {
                    continue;
                }
            }

            self.turn += 1;
            trace!(
                build = BUILD,
                id = self.turn,
                n = events.len(),
                "-> events {events:?}"
            );

            self.machine.handle_events(&events);
            actions.clear();
            self.machine.emit_actions(&mut actions);

            trace!(
                build = BUILD,
                id = self.turn,
                n = actions.len(),
                "<- actions {actions:?}"
            );

            events.clear();

            if let Some(code) = self.perform_actions(&actions, &mut events) {
                return code;
            }
        }
    }

    fn perform_actions(&mut self, actions: &[Action], events: &mut Vec<Event>) -> Option<i32> {
        let mut code = None;

        for action in actions {
            if let Some(exit) = self.perform_action(action, events) {
                code = Some(exit);
            }
        }

        code
    }

    fn perform_action(&mut self, action: &Action, events: &mut Vec<Event>) -> Option<i32> {
        match action {
            Action::ToEditor { action } => {
                self.perform_action_editor(action);

                None
            }
            Action::ToProject { request_id, action } => {
                perform_action_project(*request_id, action, events);

                None
            }
            Action::ToProcess { action } => match action {
                ActionProcess::Exit { code } => Some(*code),
            },
        }
    }

    fn perform_action_editor(&mut self, action: &ActionEditor) {
        let message = match action {
            ActionEditor::Initialized {
                request_id,
                encoding,
            } => Message::Response(Response::new_ok(
                request(request_id),
                capabilities(*encoding),
            )),
            ActionEditor::Answer { request_id, answer } => {
                Message::Response(answered(request(request_id), answer))
            }
            ActionEditor::Unsupported { request_id } => Message::Response(Response::new_err(
                request(request_id),
                ErrorCode::MethodNotFound as i32,
                "wig does not answer this".to_owned(),
            )),
            ActionEditor::ShutDown { request_id } => {
                Message::Response(Response::new_ok(request(request_id), ()))
            }
            ActionEditor::Publish { path, diagnostics } => {
                let Some(uri) = uri(path) else {
                    error!(build = BUILD, path = %path.display(), "no uri for a path");
                    return;
                };

                let params = PublishDiagnosticsParams {
                    uri,
                    version: None,
                    diagnostics: diagnostics
                        .iter()
                        .map(|diagnostic| lsp_types::Diagnostic {
                            range: range(diagnostic.range),
                            severity: Some(DiagnosticSeverity::ERROR),
                            source: Some("wig".to_owned()),
                            message: diagnostic.message.clone(),
                            ..lsp_types::Diagnostic::default()
                        })
                        .collect(),
                };

                Message::Notification(Notification::new(
                    "textDocument/publishDiagnostics".to_owned(),
                    params,
                ))
            }
        };

        if let Err(err) = self.connection.sender.send(message) {
            error!(build = BUILD, %err, "the editor went away");
        }
    }
}

fn perform_action_project(
    request_id: RequestIdProject,
    action: &ActionProject,
    events: &mut Vec<Event>,
) {
    let ActionProject::Load { path } = action;

    let event = match load(path) {
        Ok((root, format, files)) => EventProject::Loaded {
            root,
            format,
            files,
        },
        Err(reason) => EventProject::Failed { reason },
    };

    events.push(Event::FromProject { request_id, event });
}

fn load(path: &Path) -> Result<(PathBuf, wig_fmt::Settings, Vec<File>), String> {
    let project = Project::find(path).map_err(|err| err.to_string())?;
    let sources = project.sources().map_err(|err| err.to_string())?;

    let files = sources
        .into_iter()
        .map(|source| File {
            path: project.root.join(&source.path),
            module: source.module,
            text: source.text,
        })
        .collect();

    Ok((project.root, project.manifest.format, files))
}

fn receive(message: Message, events: &mut Vec<Event>) {
    let event = match message {
        Message::Request(request) => Some(from_request(request)),
        Message::Notification(notification) => from_notification(notification),
        Message::Response(_) => None,
    };

    if let Some(event) = event {
        events.push(Event::FromEditor { event });
    }
}

fn from_request(request: Request) -> EventEditor {
    let request_id = editor_request(&request.id);
    let unsupported = || EventEditor::Unsupported {
        request_id: request_id.clone(),
    };

    match request.method.as_str() {
        "initialize" => match params::<InitializeParams>(request.params) {
            Some(params) => EventEditor::Initialize {
                request_id: request_id.clone(),
                encodings: params
                    .capabilities
                    .general
                    .and_then(|general| general.position_encodings)
                    .unwrap_or_default()
                    .iter()
                    .filter_map(encoding)
                    .collect(),
            },
            None => unsupported(),
        },
        "textDocument/hover" => match params::<HoverParams>(request.params) {
            Some(params) => {
                let at = params.text_document_position_params;

                match path(&at.text_document.uri) {
                    Some(path) => EventEditor::Asked {
                        request_id: request_id.clone(),
                        query: Query::Hover {
                            path,
                            position: position(at.position),
                        },
                    },
                    None => unsupported(),
                }
            }
            None => unsupported(),
        },
        "textDocument/definition" => match params::<GotoDefinitionParams>(request.params) {
            Some(params) => {
                let at = params.text_document_position_params;

                match path(&at.text_document.uri) {
                    Some(path) => EventEditor::Asked {
                        request_id: request_id.clone(),
                        query: Query::Definition {
                            path,
                            position: position(at.position),
                        },
                    },
                    None => unsupported(),
                }
            }
            None => unsupported(),
        },
        "textDocument/references" => match params::<ReferenceParams>(request.params) {
            Some(params) => {
                let at = params.text_document_position;

                match path(&at.text_document.uri) {
                    Some(path) => EventEditor::Asked {
                        request_id: request_id.clone(),
                        query: Query::References {
                            path,
                            position: position(at.position),
                            declaration: params.context.include_declaration,
                        },
                    },
                    None => unsupported(),
                }
            }
            None => unsupported(),
        },
        "textDocument/formatting" => match params::<DocumentFormattingParams>(request.params) {
            Some(params) => match path(&params.text_document.uri) {
                Some(path) => EventEditor::Asked {
                    request_id: request_id.clone(),
                    query: Query::Format { path },
                },
                None => unsupported(),
            },
            None => unsupported(),
        },
        "shutdown" => EventEditor::Shutdown {
            request_id: request_id.clone(),
        },
        _ => unsupported(),
    }
}

fn from_notification(notification: Notification) -> Option<EventEditor> {
    match notification.method.as_str() {
        "textDocument/didOpen" => {
            let params = params::<DidOpenTextDocumentParams>(notification.params)?;

            Some(EventEditor::Opened {
                path: path(&params.text_document.uri)?,
                text: params.text_document.text,
            })
        }
        "textDocument/didChange" => {
            let params = params::<DidChangeTextDocumentParams>(notification.params)?;
            let change = params.content_changes.into_iter().last()?;

            Some(EventEditor::Changed {
                path: path(&params.text_document.uri)?,
                text: change.text,
            })
        }
        "textDocument/didSave" => {
            let params = params::<DidSaveTextDocumentParams>(notification.params)?;

            Some(EventEditor::Saved {
                path: path(&params.text_document.uri)?,
            })
        }
        "textDocument/didClose" => {
            let params = params::<DidCloseTextDocumentParams>(notification.params)?;

            Some(EventEditor::Closed {
                path: path(&params.text_document.uri)?,
            })
        }
        "exit" => Some(EventEditor::Exit),
        _ => None,
    }
}

fn params<P: DeserializeOwned>(params: serde_json::Value) -> Option<P> {
    match serde_json::from_value(params) {
        Ok(params) => Some(params),
        Err(err) => {
            error!(build = BUILD, %err, "a message did not parse");
            None
        }
    }
}

fn capabilities(encoding: Encoding) -> InitializeResult {
    let position_encoding = match encoding {
        Encoding::Utf16 => PositionEncodingKind::UTF16,
        Encoding::Utf32 => PositionEncodingKind::UTF32,
    };

    InitializeResult {
        capabilities: ServerCapabilities {
            position_encoding: Some(position_encoding),
            text_document_sync: Some(TextDocumentSyncCapability::Options(
                TextDocumentSyncOptions {
                    open_close: Some(true),
                    change: Some(TextDocumentSyncKind::FULL),
                    save: Some(TextDocumentSyncSaveOptions::Supported(true)),
                    ..TextDocumentSyncOptions::default()
                },
            )),
            hover_provider: Some(HoverProviderCapability::Simple(true)),
            definition_provider: Some(OneOf::Left(true)),
            references_provider: Some(OneOf::Left(true)),
            document_formatting_provider: Some(OneOf::Left(true)),
            ..ServerCapabilities::default()
        },
        server_info: Some(ServerInfo {
            name: "wig".to_owned(),
            version: Some(BUILD.to_owned()),
        }),
    }
}

fn answered(id: RequestId, answer: &Answer) -> Response {
    match answer {
        Answer::Hover { hover } => Response::new_ok(
            id,
            hover.as_ref().map(|hover| lsp_types::Hover {
                contents: HoverContents::Markup(MarkupContent {
                    kind: MarkupKind::Markdown,
                    value: hover.text.clone(),
                }),
                range: Some(range(hover.range)),
            }),
        ),
        Answer::Definition { site } => Response::new_ok(
            id,
            site.as_ref()
                .and_then(location)
                .map(GotoDefinitionResponse::Scalar),
        ),
        Answer::References { sites } => {
            let found: Vec<lsp_types::Location> = sites.iter().filter_map(location).collect();

            Response::new_ok(id, found)
        }
        Answer::Format { edits } => {
            let edits: Vec<TextEdit> = edits
                .iter()
                .map(|edit| TextEdit {
                    range: range(edit.range),
                    new_text: edit.text.clone(),
                })
                .collect();

            Response::new_ok(id, edits)
        }
    }
}

fn editor_request(id: &RequestId) -> RequestIdEditor {
    match serde_json::to_value(id) {
        Ok(serde_json::Value::Number(number)) => {
            RequestIdEditor::Number(number.as_i64().unwrap_or_default() as i32)
        }
        Ok(serde_json::Value::String(text)) => RequestIdEditor::Text(text),
        _ => RequestIdEditor::Text(String::new()),
    }
}

fn request(id: &RequestIdEditor) -> RequestId {
    match id {
        RequestIdEditor::Number(number) => RequestId::from(*number),
        RequestIdEditor::Text(text) => RequestId::from(text.clone()),
    }
}

fn encoding(kind: &PositionEncodingKind) -> Option<Encoding> {
    match kind.as_str() {
        "utf-16" => Some(Encoding::Utf16),
        "utf-32" => Some(Encoding::Utf32),
        _ => None,
    }
}

fn position(position: lsp_types::Position) -> Position {
    Position {
        line: position.line,
        character: position.character,
    }
}

fn range(range: Range) -> lsp_types::Range {
    lsp_types::Range {
        start: lsp_types::Position {
            line: range.start.line,
            character: range.start.character,
        },
        end: lsp_types::Position {
            line: range.end.line,
            character: range.end.character,
        },
    }
}

fn location(site: &Site) -> Option<lsp_types::Location> {
    Some(lsp_types::Location {
        uri: uri(&site.path)?,
        range: range(site.range),
    })
}

fn path(uri: &Uri) -> Option<PathBuf> {
    let encoded = uri.as_str().strip_prefix("file://")?;
    let bytes = encoded.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut at = 0;

    while at < bytes.len() {
        match bytes[at] {
            b'%' if at + 2 < bytes.len() => {
                let hex = std::str::from_utf8(&bytes[at + 1..at + 3]).ok()?;
                decoded.push(u8::from_str_radix(hex, 16).ok()?);
                at += 3;
            }
            byte => {
                decoded.push(byte);
                at += 1;
            }
        }
    }

    String::from_utf8(decoded).ok().map(PathBuf::from)
}

fn uri(path: &Path) -> Option<Uri> {
    let mut encoded = String::from("file://");

    for byte in path.to_str()?.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'/' | b'-' | b'_' | b'.' | b'~' => {
                encoded.push(byte as char)
            }
            byte => encoded.push_str(&format!("%{byte:02X}")),
        }
    }

    Uri::from_str(&encoded).ok()
}
