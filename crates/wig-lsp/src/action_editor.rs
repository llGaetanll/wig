use std::path::PathBuf;

use crate::answer::Answer;
use crate::diagnostic::Diagnostic;
use crate::encoding::Encoding;
use crate::request_id_editor::RequestIdEditor;

#[derive(Clone, Debug)]
pub enum ActionEditor {
    Initialized {
        request_id: RequestIdEditor,
        encoding: Encoding,
    },
    Answer {
        request_id: RequestIdEditor,
        answer: Answer,
    },
    Unsupported {
        request_id: RequestIdEditor,
    },
    ShutDown {
        request_id: RequestIdEditor,
    },
    Publish {
        path: PathBuf,
        diagnostics: Vec<Diagnostic>,
    },
}
