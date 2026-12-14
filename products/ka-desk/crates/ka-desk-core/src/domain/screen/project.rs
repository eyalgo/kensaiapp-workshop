//! The project view's body and what each listed instance shows about projects: the "Project name"
//! field, its lines and the open-now line (CP-59 to CP-70, CP-90).

use super::{instance_name, path_text, rows};
use crate::domain::change_marks::{ChangeMarks, Drawing};
use crate::domain::connections::Connection;
use crate::domain::project_screen::project_screen;
use crate::domain::readings::Offers;
use crate::domain::scene::scene_of;
use crate::domain::session::{Listed, Presence, Session};
use crate::domain::view::{Body, InstanceRef, OpenNow, ProjectField};
use crate::domain::words;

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
        list: rows(session),
        scene: scene_of(project, offers),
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

/// The field, for an instance that is present and has a core (CP-61).
pub(super) fn field_of(session: &Session, listed: &Listed, several: bool) -> Option<ProjectField> {
    let core = listed.found_core.as_ref()?;
    if listed.presence != Presence::Present {
        return None;
    }
    let folder = &listed.entry.folder;
    let name = instance_name(folder);
    let asked = session.asked_name_of(folder).unwrap_or_default();
    Some(ProjectField {
        label: words::FIELD_LABEL.into(),
        label_name: several.then(|| words::with_instance(words::FIELD_LABEL_FOR, &name)),
        open: words::OPEN_CONTROL.into(),
        open_name: several.then(|| words::with_instance(words::OPEN_CONTROL_FOR, &name)),
        offered: session.connections.offers_read_journey(core),
        withdrawn: withdrawn_line(session.connections.state(core)),
        reading: reading_line(session, folder),
        refusal: session.refusal_of(folder).map(|reason| {
            words::fill(
                words::REFUSAL,
                &[(words::PROJECT_NAME, asked), (words::REASON, reason)],
            )
        }),
        unusable: session
            .unusable_of(folder)
            .then(|| words::fill(words::UNUSABLE, &[(words::PROJECT_NAME, asked)])),
    })
}

/// Why the control is withdrawn. A core not yet asked gives no line and no control.
fn withdrawn_line(connection: Connection) -> Option<String> {
    match connection {
        Connection::Unreachable => Some(words::WITHDRAWN_UNREACHABLE.into()),
        Connection::Connected { offers, .. } if !offers.journey => {
            Some(words::WITHDRAWN_NOT_OFFERED.into())
        }
        Connection::NotYet | Connection::Connected { .. } => None,
    }
}

/// The line that names the name being read: the opening's, or the one ka-desk reopens.
fn reading_line(session: &Session, folder: &std::path::Path) -> Option<String> {
    let name = if session.is_reading(folder) {
        session.opening()?.name.clone()
    } else if session.pending_reopening() == Some(folder) {
        session.last_open()?.project.clone()
    } else {
        return None;
    };
    Some(words::fill(
        words::READING_PROJECT,
        &[(words::PROJECT_NAME, &name)],
    ))
}

/// The open-now line, on the open project's instance only (CP-70).
pub(super) fn open_now_of(session: &Session, listed: &Listed) -> Option<OpenNow> {
    let project = session.project.as_ref()?;
    (project.instance == listed.entry.folder).then(|| OpenNow {
        project: project.name.clone(),
        text: words::fill(words::OPEN_NOW, &[(words::PROJECT_NAME, &project.name)]),
    })
}
