//! Builds the view from the session: one ordered decision picks the body (CP-2), and every word
//! comes from `words` (CP-4).

use std::path::Path;

use super::command::Revision;
use super::session::{Listed, NoticeKind, Presence, SaveMode, Session};
use super::tools::Tool;
use super::view::{Body, Controls, InstanceRef, Notice, Removal, Row, ToolEntry, View};
use super::words;
use crate::ports::KENSAIAPP_ADDRESS;

/// The view of this session at this revision.
pub fn screen(session: &Session, revision: Revision) -> View {
    let (title, body) = body_and_title(session);
    View {
        revision,
        title: title.to_string(),
        header: words::HEADER.to_string(),
        notice: notice(session),
        list_status: list_status(session),
        body,
        controls: controls(),
        kensaiapp_address: KENSAIAPP_ADDRESS.to_string(),
    }
}

/// The body in CP-2's order, with the title that belongs to the body alone.
fn body_and_title(session: &Session) -> (&'static str, Body) {
    let listed = session.instances();
    if !session.first_look_ended {
        return (
            words::TITLE_CHECKING,
            Body::CheckingTools {
                message: words::CHECKING_BODY.into(),
            },
        );
    }
    if !session.missing_tools.is_empty() {
        return (words::TITLE_MISSING_TOOLS, missing_tools_body(session));
    }
    if listed.is_empty() {
        return (words::TITLE_FIRST_USE, first_use_body());
    }
    if let Some(folder) = &session.looking_for {
        let body = Body::LookingForCore {
            instance_name: name_of(folder),
            message: words::LOOKING_STATUS.into(),
        };
        return (words::TITLE_LOOKING, body);
    }
    match listed {
        [only] if only.presence == Presence::Present && only.found_core.is_none() => (
            words::TITLE_CORE_CHOOSING,
            core_choosing_body(session, only),
        ),
        _ => (words::TITLE_PROJECT_LIST, project_list_body(session)),
    }
}

fn missing_tools_body(session: &Session) -> Body {
    let tools = session
        .missing_tools
        .iter()
        .map(|tool| ToolEntry {
            name: shown_name(*tool).into(),
            how_to_get: words::with_tool(words::HOW_TO_GET_TOOL, shown_name(*tool)),
        })
        .collect();
    Body::MissingTools {
        message: words::MISSING_TOOLS_MESSAGE.into(),
        tools,
        check_again: words::CHECK_AGAIN.into(),
        looking: session
            .looking_again
            .then(|| words::CHECKING_AGAIN.to_string()),
    }
}

fn shown_name(tool: Tool) -> &'static str {
    match tool {
        Tool::Claude => words::TOOL_CLAUDE_CODE,
        Tool::Git => words::TOOL_GIT,
        Tool::Uv => words::TOOL_UV,
    }
}

fn first_use_body() -> Body {
    Body::FirstUse {
        heading: words::FIRST_USE_HEADING.into(),
        explanation: words::FIRST_USE_EXPLANATION.into(),
        choose: words::CHOOSE_INSTANCE_FOLDER.into(),
        no_kensaiapp: words::NO_KENSAIAPP_YET.into(),
    }
}

fn core_choosing_body(session: &Session, only: &Listed) -> Body {
    let name = name_of(&only.entry.folder);
    Body::CoreChoosing {
        instance: InstanceRef {
            id: path_text(&only.entry.folder),
            name: name.clone(),
        },
        message: words::with_instance(words::CORE_CHOOSING_MESSAGE, &name),
        kept_unusable: only.kept_unusable.then(|| words::KEPT_UNUSABLE.to_string()),
        refusal: only
            .refused_choice
            .then(|| words::CHOSEN_FOLDER_REFUSED.to_string()),
        checking: session
            .checking_core
            .is_some()
            .then(|| words::CHECKING_CHOSEN_FOLDER.to_string()),
        choose: words::CHOOSE_KENSAIAPP_FOLDER.into(),
        removal: Box::new(removal(&name, false)),
    }
}

fn project_list_body(session: &Session) -> Body {
    let several = session.instances().len() >= 2;
    let instances = session
        .instances()
        .iter()
        .map(|listed| row(listed, several))
        .collect();
    Body::ProjectList { instances }
}

fn row(listed: &Listed, several: bool) -> Row {
    let folder = &listed.entry.folder;
    let name = name_of(folder);
    let missing = listed.presence == Presence::Missing;
    let no_core = several && !missing && listed.found_core.is_none();
    Row {
        id: path_text(folder),
        path: path_text(folder),
        missing: missing.then(|| words::MISSING.to_string()),
        projects_line: words::PROJECTS_LINE.into(),
        no_core: no_core.then(|| words::NO_CORE.to_string()),
        copy_path_name: several.then(|| words::with_instance(words::COPY_PATH_FOR, &name)),
        field: None,
        open_now: None,
        removal: removal(&name, several),
        name,
    }
}

fn removal(name: &str, several: bool) -> Removal {
    Removal {
        label: words::REMOVE_FROM_LIST.into(),
        label_name: several.then(|| words::with_instance(words::REMOVE_FOR, name)),
        confirmation: words::with_instance(words::REMOVAL_CONFIRMATION, name),
        keep: words::KEEP_ON_LIST.into(),
        remove: words::REMOVE_IT.into(),
        removed_announcement: words::with_instance(words::REMOVED_ANNOUNCEMENT, name),
    }
}

fn notice(session: &Session) -> Option<Notice> {
    session.notice.as_ref().map(|notice| Notice {
        message: match notice.kind {
            NoticeKind::SetAside => words::NOTICE_SET_ASIDE,
            NoticeKind::NotSetAside => words::NOTICE_NOT_SET_ASIDE,
        }
        .into(),
        path: path_text(&notice.path),
    })
}

fn list_status(session: &Session) -> Option<String> {
    if session.save_mode() == SaveMode::Refusing {
        Some(words::SAVES_BLOCKED.into())
    } else {
        session.save_failed.then(|| words::SAVE_FAILED.into())
    }
}

fn controls() -> Controls {
    Controls {
        copy_path: words::COPY_PATH.into(),
        copied: words::COPIED.into(),
        copy_address: words::COPY_ADDRESS.into(),
        close_notice: words::CLOSE_NOTICE.into(),
        path_copied: words::PATH_COPIED.into(),
        address_copied: words::ADDRESS_COPIED.into(),
    }
}

/// An instance's name: the last component of its folder, exactly as the folder is named.
pub(super) fn name_of(folder: &Path) -> String {
    folder.file_name().map_or_else(
        || path_text(folder),
        |name| name.to_string_lossy().into_owned(),
    )
}

pub(super) fn path_text(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

#[cfg(test)]
mod tests;
