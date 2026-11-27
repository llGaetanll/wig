use std::path::PathBuf;

use crate::encoding::Encoding;
use crate::query::Query;
use crate::request_id_editor::RequestIdEditor;

#[derive(Clone, Debug)]
pub enum EventEditor {
    Initialize {
        request_id: RequestIdEditor,
        encodings: Vec<Encoding>,
    },
    Opened {
        path: PathBuf,
        text: String,
    },
    Changed {
        path: PathBuf,
        text: String,
    },
    Saved {
        path: PathBuf,
    },
    Closed {
        path: PathBuf,
    },
    Asked {
        request_id: RequestIdEditor,
        query: Query,
    },
    Unsupported {
        request_id: RequestIdEditor,
    },
    Shutdown {
        request_id: RequestIdEditor,
    },
    Exit,
}
