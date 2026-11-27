use crate::edit::Edit;
use crate::hover::Hover;
use crate::site::Site;

#[derive(Clone, Debug)]
pub enum Answer {
    Hover { hover: Option<Hover> },
    Definition { site: Option<Site> },
    References { sites: Vec<Site> },
    Format { edits: Vec<Edit> },
}
