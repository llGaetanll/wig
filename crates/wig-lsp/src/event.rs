use crate::event_editor::EventEditor;
use crate::event_project::EventProject;
use crate::request_id_project::RequestIdProject;

#[derive(Clone, Debug)]
pub enum Event {
    FromEditor {
        event: EventEditor,
    },
    FromProject {
        request_id: RequestIdProject,
        event: EventProject,
    },
}
