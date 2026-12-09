//! The words beside a part saying the journey reading stopped being offered, or came back, and
//! how long ago (CP-439).

use super::OpenProject;
use crate::domain::view::{Line, PartKey};

pub(super) fn changed_line(_project: &OpenProject, _part: PartKey) -> Option<Line> {
    None
}
