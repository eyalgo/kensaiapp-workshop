//! The project view's body and what each listed instance shows about projects: the "Project name"
//! field, its lines and the open-now line (CP-59 to CP-70, CP-90).

use super::display_path::path_text;
use super::instance_rows::rows_for;
use crate::domain::change_marks::{ChangeMarks, Drawing};
use crate::domain::connections::Connection;
use crate::domain::project_screen::project_screen;
use crate::domain::scene::{scene_of, with_moves};
use crate::domain::session::{Listed, Session};
use crate::domain::setting::instance_name;
use crate::domain::view::{Body, InstanceRef};
use crate::ports::Offers;

/// The project view and its window title, while a project is open on a listed instance, with
/// the marks as they stand once it is drawn.
pub(super) fn project_view(session: &Session) -> Option<(String, Body, ChangeMarks)> {
    let project = session.project.as_ref()?;
    let listed = session
        .instances()
        .iter()
        .find(|listed| listed.entry.folder == project.instance)?;
    let offers = offers_of(session, listed);
    let screen = project_screen(project, offers);
    let folder = &listed.entry.folder;
    let marked = session.marks.mark(Drawing {
        instance: &project.instance,
        project: &project.name,
        now: project.seen_at.as_ref(),
        lost: project.lost_since.is_some(),
        parts: screen.parts,
        answered: screen.answered,
        state_from_answer: screen.state_from_answer.then_some(screen.state.as_str()),
    });
    let scene = with_moves(
        scene_of(project, offers),
        &marked.parts,
        &marked.first_given,
    );
    let body = Body::ProjectView {
        open_serial: project.open_serial,
        instance: InstanceRef {
            id: path_text(folder),
            name: instance_name(folder),
        },
        project: project.name.clone(),
        state: screen.state,
        state_mark: marked.state_mark,
        old: screen.old,
        lost: screen.lost,
        reading_again: screen.reading_again,
        parts: marked.parts,
        list: rows_for(session),
        scene,
    };
    Some((screen.title, body, marked.after))
}

/// What the instance's core lists now; nothing while it is not connected.
fn offers_of(session: &Session, listed: &Listed) -> Offers {
    let Some(core) = &listed.found_core else {
        return Offers::default();
    };
    match session.connections.state(core) {
        Connection::Connected { offers, .. } => offers,
        Connection::NotYet | Connection::Unreachable => Offers::default(),
    }
}
