//! Presentation of the supplied instance list.

use super::display_path::path_text;
use crate::domain::connections::Connection;
use crate::domain::session::{Listed, Presence, Session};
use crate::domain::setting::instance_name;
use crate::domain::view::{OpenNow, ProjectField, Removal, Row};
use crate::domain::words;

/// Every listed instance as a row, for the list and for the layer over the project view.
pub(super) fn rows_for(session: &Session) -> Vec<Row> {
    let several = session.instances().len() >= 2;
    session
        .instances()
        .iter()
        .map(|listed| row_for(session, listed, several))
        .collect()
}

fn row_for(session: &Session, listed: &Listed, several: bool) -> Row {
    let folder = &listed.entry.folder;
    let name = instance_name(folder);
    let missing = listed.presence == Presence::Missing;
    let no_core = several && !missing && listed.found_core.is_none();
    Row {
        id: path_text(folder),
        path: path_text(folder),
        missing: missing.then(|| words::MISSING.to_string()),
        projects_line: words::PROJECTS_LINE.into(),
        no_core: no_core.then(|| words::NO_CORE.to_string()),
        copy_path_name: several.then(|| words::with_instance(words::COPY_PATH_FOR, &name)),
        field: field_of(session, listed, several),
        open_now: open_now_of(session, listed),
        removal: removal_for(&name, several),
        name,
    }
}

pub(super) fn removal_for(name: &str, several: bool) -> Removal {
    Removal {
        label: words::REMOVE_FROM_LIST.into(),
        label_name: several.then(|| words::with_instance(words::REMOVE_FOR, name)),
        confirmation: words::with_instance(words::REMOVAL_CONFIRMATION, name),
        keep: words::KEEP_ON_LIST.into(),
        remove: words::REMOVE_IT.into(),
        removed_announcement: words::with_instance(words::REMOVED_ANNOUNCEMENT, name),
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

#[cfg(test)]
mod tests;
