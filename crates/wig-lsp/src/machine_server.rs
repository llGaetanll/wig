use std::collections::BTreeMap;
use std::path::Path;
use std::path::PathBuf;

use wig_compile::Analysis;
use wig_compile::Location;
use wig_compile::Occurrence;
use wig_compile::Source;
use wig_compile::analyse;
use wig_fmt::Formatter;
use wig_fmt::Settings;
use wig_lex::Span;
use wig_project::MAIN;
use wig_project::SOURCES;
use wig_project::module;

use crate::action::Action;
use crate::action_editor::ActionEditor;
use crate::action_process::ActionProcess;
use crate::action_project::ActionProject;
use crate::answer::Answer;
use crate::diagnostic::Diagnostic;
use crate::edit::Edit;
use crate::encoding::Encoding;
use crate::event::Event;
use crate::event_editor::EventEditor;
use crate::event_project::EventProject;
use crate::file::File;
use crate::hover::Hover;
use crate::position::Position;
use crate::query::Query;
use crate::range::Range;
use crate::request_id_editor::RequestIdEditor;
use crate::request_id_project::RequestIdProject;
use crate::site::Site;

#[derive(Debug, Default)]
pub struct MachineServer {
    phase: StateServer,
    encoding: Encoding,
    open: BTreeMap<PathBuf, String>,
    project: StateProject,
    load: StateLoad,
    minted: u64,
    questions: Vec<(RequestIdEditor, Query)>,
    unsupported: Vec<RequestIdEditor>,
    published: BTreeMap<PathBuf, Vec<Diagnostic>>,
    analysis: Option<Analysis>,
}

#[derive(Debug, Default)]
enum StateServer {
    #[default]
    Waiting,
    Initializing {
        request_id: RequestIdEditor,
    },
    Running,
    ShuttingDown {
        request_id: Option<RequestIdEditor>,
    },
    Exiting {
        code: i32,
    },
    Exited,
}

#[derive(Debug, Default)]
enum StateProject {
    #[default]
    None,
    Loaded {
        root: PathBuf,
        format: Settings,
        files: Vec<File>,
    },
    Failed {
        path: PathBuf,
        reason: String,
    },
}

#[derive(Debug, Default)]
enum StateLoad {
    #[default]
    Idle,
    Wanted {
        path: PathBuf,
    },
    Waiting {
        request_id: RequestIdProject,
        path: PathBuf,
        again: Option<PathBuf>,
    },
}

impl MachineServer {
    pub fn handle_events(&mut self, events: &[Event]) {
        for event in events {
            self.handle_event(event);
        }
    }

    pub fn emit_actions(&mut self, actions: &mut Vec<Action>) {
        if let StateServer::Exiting { code } = self.phase {
            actions.push(Action::ToProcess {
                action: ActionProcess::Exit { code },
            });
            self.phase = StateServer::Exited;

            return;
        }

        if let StateServer::Exited = self.phase {
            return;
        }

        if let StateServer::Initializing { request_id } = &self.phase {
            actions.push(Action::ToEditor {
                action: ActionEditor::Initialized {
                    request_id: request_id.clone(),
                    encoding: self.encoding,
                },
            });
            self.phase = StateServer::Running;
        }

        if let StateLoad::Wanted { path } = &self.load {
            self.minted += 1;
            let request_id = RequestIdProject(self.minted);
            let path = path.clone();

            actions.push(Action::ToProject {
                request_id,
                action: ActionProject::Load { path: path.clone() },
            });
            self.load = StateLoad::Waiting {
                request_id,
                path,
                again: None,
            };
        }

        self.emit_diagnostics(actions);

        for (request_id, query) in std::mem::take(&mut self.questions) {
            let answer = self.answer(&query);
            actions.push(Action::ToEditor {
                action: ActionEditor::Answer { request_id, answer },
            });
        }

        for request_id in std::mem::take(&mut self.unsupported) {
            actions.push(Action::ToEditor {
                action: ActionEditor::Unsupported { request_id },
            });
        }

        if let StateServer::ShuttingDown { request_id } = &mut self.phase
            && let Some(request_id) = request_id.take()
        {
            actions.push(Action::ToEditor {
                action: ActionEditor::ShutDown { request_id },
            });
        }
    }

    fn handle_event(&mut self, event: &Event) {
        match event {
            Event::FromEditor { event } => self.handle_event_editor(event),
            Event::FromProject { request_id, event } => {
                self.handle_event_project(*request_id, event)
            }
        }
    }

    fn handle_event_editor(&mut self, event: &EventEditor) {
        match event {
            EventEditor::Initialize {
                request_id,
                encodings,
            } => {
                if !matches!(self.phase, StateServer::Waiting) {
                    self.unsupported.push(request_id.clone());
                    return;
                }

                if encodings
                    .iter()
                    .any(|encoding| matches!(encoding, Encoding::Utf32))
                {
                    self.encoding = Encoding::Utf32;
                }

                self.phase = StateServer::Initializing {
                    request_id: request_id.clone(),
                };
            }
            EventEditor::Opened { path, text } => {
                self.open.insert(path.clone(), text.clone());

                if !self.covers(path) {
                    self.want(path);
                }
            }
            EventEditor::Changed { path, text } => {
                self.open.insert(path.clone(), text.clone());
            }
            EventEditor::Saved { path } => self.want(path),
            EventEditor::Closed { path } => {
                self.open.remove(path);
            }
            EventEditor::Asked { request_id, query } => {
                self.questions.push((request_id.clone(), query.clone()));
            }
            EventEditor::Unsupported { request_id } => {
                self.unsupported.push(request_id.clone());
            }
            EventEditor::Shutdown { request_id } => {
                self.phase = StateServer::ShuttingDown {
                    request_id: Some(request_id.clone()),
                };
            }
            EventEditor::Exit => {
                let code = match self.phase {
                    StateServer::ShuttingDown { .. } => 0,
                    _ => 1,
                };

                self.phase = StateServer::Exiting { code };
            }
        }
    }

    fn handle_event_project(&mut self, request_id: RequestIdProject, event: &EventProject) {
        let StateLoad::Waiting {
            request_id: waiting,
            path,
            again,
        } = &mut self.load
        else {
            return;
        };

        if waiting.0 != request_id.0 {
            return;
        }

        self.project = match event {
            EventProject::Loaded {
                root,
                format,
                files,
            } => StateProject::Loaded {
                root: root.clone(),
                format: *format,
                files: files.clone(),
            },
            EventProject::Failed { reason } => StateProject::Failed {
                path: path.clone(),
                reason: reason.clone(),
            },
        };

        self.load = match again.take() {
            Some(path) => StateLoad::Wanted { path },
            None => StateLoad::Idle,
        };
    }

    fn covers(&self, path: &Path) -> bool {
        match &self.project {
            StateProject::Loaded { root, .. } => path.starts_with(root),
            StateProject::None | StateProject::Failed { .. } => false,
        }
    }

    fn want(&mut self, path: &Path) {
        match &mut self.load {
            StateLoad::Waiting { again, .. } => *again = Some(path.to_owned()),
            load => {
                *load = StateLoad::Wanted {
                    path: path.to_owned(),
                }
            }
        }
    }

    fn emit_diagnostics(&mut self, actions: &mut Vec<Action>) {
        let current = self.diagnostics();

        for (path, diagnostics) in &current {
            if self.published.get(path) != Some(diagnostics) {
                actions.push(Action::ToEditor {
                    action: ActionEditor::Publish {
                        path: path.clone(),
                        diagnostics: diagnostics.clone(),
                    },
                });
            }
        }

        for path in self.published.keys() {
            if !current.contains_key(path) {
                actions.push(Action::ToEditor {
                    action: ActionEditor::Publish {
                        path: path.clone(),
                        diagnostics: Vec::new(),
                    },
                });
            }
        }

        self.published = current;
    }

    fn diagnostics(&mut self) -> BTreeMap<PathBuf, Vec<Diagnostic>> {
        let mut out = BTreeMap::new();

        let root = match &self.project {
            StateProject::None => return out,
            StateProject::Failed { path, reason } => {
                out.insert(
                    path.clone(),
                    vec![Diagnostic {
                        range: Range::default(),
                        message: reason.clone(),
                    }],
                );

                return out;
            }
            StateProject::Loaded { root, .. } => root.clone(),
        };

        let sources = self.sources(&root);

        for source in &sources {
            out.insert(root.join(&source.path), Vec::new());
        }

        match analyse(&sources) {
            Ok((_, analysis)) => self.analysis = Some(analysis),
            Err(err) => {
                let path = match err.path() {
                    Some(path) => root.join(path),
                    None => root.join(SOURCES).join(MAIN),
                };
                let range = match err.span() {
                    Some(span) => self.range(&path, span),
                    None => Range::default(),
                };

                out.entry(path).or_default().push(Diagnostic {
                    range,
                    message: err.message(),
                });
            }
        }

        out
    }

    fn sources(&self, root: &Path) -> Vec<Source> {
        let StateProject::Loaded { files, .. } = &self.project else {
            return Vec::new();
        };

        let mut out: Vec<Source> = files
            .iter()
            .map(|file| {
                let text = self.open.get(&file.path).unwrap_or(&file.text);

                Source::new(&file.module, &relative(root, &file.path), text)
            })
            .collect();

        for (path, text) in &self.open {
            let known = files.iter().any(|file| file.path == *path);
            let under = path.strip_prefix(root).ok().and_then(module);

            if let (false, Some(module)) = (known, under) {
                out.push(Source::new(&module, &relative(root, path), text));
            }
        }

        out
    }

    fn answer(&self, query: &Query) -> Answer {
        match query {
            Query::Hover { path, position } => Answer::Hover {
                hover: self.occurrence(path, *position).and_then(|occurrence| {
                    let ty = occurrence.ty.as_ref()?;

                    Some(Hover {
                        range: self.range(path, occurrence.at.span),
                        text: format!("```wig\n{ty}\n```"),
                    })
                }),
            },
            Query::Definition { path, position } => Answer::Definition {
                site: self
                    .occurrence(path, *position)
                    .and_then(|occurrence| occurrence.target.as_ref())
                    .map(|target| self.site(target)),
            },
            Query::References {
                path,
                position,
                declaration,
            } => Answer::References {
                sites: self.references(path, *position, *declaration),
            },
            Query::Format { path } => Answer::Format {
                edits: self.format(path),
            },
        }
    }

    fn occurrence(&self, path: &Path, position: Position) -> Option<&Occurrence> {
        let StateProject::Loaded { root, .. } = &self.project else {
            return None;
        };

        let text = self.text(path)?;
        let place = self.encoding.place(text, position);

        self.analysis.as_ref()?.at(&relative(root, path), place)
    }

    fn references(&self, path: &Path, position: Position, declaration: bool) -> Vec<Site> {
        let Some(analysis) = &self.analysis else {
            return Vec::new();
        };

        let Some(target) = self
            .occurrence(path, position)
            .and_then(|occurrence| occurrence.target.clone())
        else {
            return Vec::new();
        };

        analysis
            .references(&target)
            .into_iter()
            .filter(|occurrence| declaration || occurrence.at != target)
            .map(|occurrence| self.site(&occurrence.at))
            .collect()
    }

    fn format(&self, path: &Path) -> Vec<Edit> {
        let StateProject::Loaded { format, .. } = &self.project else {
            return Vec::new();
        };

        let Some(text) = self.text(path) else {
            return Vec::new();
        };

        match Formatter::new(*format).format(text) {
            Ok(formatted) if formatted != text => vec![Edit {
                range: Range {
                    start: Position::default(),
                    end: self.encoding.end(text),
                },
                text: formatted,
            }],
            Ok(_) | Err(_) => Vec::new(),
        }
    }

    fn site(&self, location: &Location) -> Site {
        let path = match &self.project {
            StateProject::Loaded { root, .. } => root.join(&location.path),
            StateProject::None | StateProject::Failed { .. } => PathBuf::from(&location.path),
        };

        Site {
            range: self.range(&path, location.span),
            path,
        }
    }

    fn range(&self, path: &Path, span: Span) -> Range {
        let Some(text) = self.text(path) else {
            return Range::default();
        };

        Range {
            start: self.encoding.position(text, span.start),
            end: self.encoding.position(text, span.end),
        }
    }

    fn text(&self, path: &Path) -> Option<&str> {
        if let Some(text) = self.open.get(path) {
            return Some(text);
        }

        let StateProject::Loaded { files, .. } = &self.project else {
            return None;
        };

        files
            .iter()
            .find(|file| file.path == path)
            .map(|file| file.text.as_str())
    }
}

fn relative(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .display()
        .to_string()
}
