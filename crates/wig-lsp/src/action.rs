use crate::action_editor::ActionEditor;
use crate::action_process::ActionProcess;
use crate::action_project::ActionProject;
use crate::request_id_project::RequestIdProject;

#[derive(Clone, Debug)]
pub enum Action {
    ToEditor {
        action: ActionEditor,
    },
    ToProject {
        request_id: RequestIdProject,
        action: ActionProject,
    },
    ToProcess {
        action: ActionProcess,
    },
}
