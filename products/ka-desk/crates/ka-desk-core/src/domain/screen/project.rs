//! The project view's body and what each listed instance shows about projects: the "Project name"
//! field, its lines and the open-now line (CP-59 to CP-70, CP-90).

use super::display_path::path_text;
use super::instance_rows::rows_for;
use crate::domain::change_marks::{ChangeMarks, Drawing, HeaderWords};
use crate::domain::connections::Connection;
use crate::domain::project::OpenProject;
use crate::domain::project_screen::project_screen;
use crate::domain::scene::{scene_of, with_moves};
use crate::domain::session::{Listed, Session};
use crate::domain::setting::instance_name;
use crate::domain::view::{Body, InstanceRef};
use crate::ports::{Offers, Reading};

/// The project view and its window title, while a project is open on a listed instance, with
/// the marks as they stand once it is drawn.
pub(super) fn project_view(session: &Session) -> Option<(String, Body, ChangeMarks)> {
    let project = session.project.as_ref()?;
    let listed = session
        .instances()
        .iter()
        .find(|listed| listed.entry.folder == project.instance)?;
    let offers = offers_of(session, listed, project);
    let screen = project_screen(project, offers);
    let folder = &listed.entry.folder;
    let marked = session.marks.mark(Drawing {
        instance: &project.instance,
        project: &project.name,
        now: project.seen_at.as_ref(),
        lost: project.lost_since.is_some(),
        parts: screen.parts,
        answered: screen.answered,
        state: header_words(&screen.state, screen.state_from_answer, screen.state_unread),
        walks_change: project.reading_changes.latest(Reading::WalkStates),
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
        state_kind: screen.state_kind,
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

/// The header's state words, with where they come from.
fn header_words(state: &str, from_answer: bool, unread: bool) -> HeaderWords<'_> {
    if from_answer {
        HeaderWords::FromAnswer(state)
    } else if unread {
        HeaderWords::Unread
    } else {
        HeaderWords::NotGiven(state)
    }
}

/// What the instance's core lists now. While its server is lost and the project is not marked
/// lost, the listing the project itself kept stands in, so a late loss changes nothing it
/// shows (CP-629); nothing otherwise while the core is not connected.
fn offers_of(session: &Session, listed: &Listed, project: &OpenProject) -> Offers {
    let Some(core) = &listed.found_core else {
        return Offers::default();
    };
    match session.connections.state(core) {
        Connection::Connected { offers, .. } => offers,
        Connection::Unreachable if project.lost_since.is_none() => project.listing(),
        Connection::NotYet | Connection::Unreachable => Offers::default(),
    }
}
