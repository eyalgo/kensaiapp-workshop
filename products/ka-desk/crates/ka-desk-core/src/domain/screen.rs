//! Builds the view from the session: one ordered decision picks the body (CP-2), and every word
//! comes from `words` (CP-4).

mod display_path;
mod instance_rows;
mod project;

pub(super) use self::display_path::path_text;
use self::instance_rows::{removal_for, rows_for};

use super::change_marks::ChangeMarks;
use super::command::Revision;
use super::session::{Listed, NoticeKind, Presence, SaveMode, Session};
use super::setting::instance_name;
use super::tools::Tool;
use super::view::{Body, Controls, InstanceRef, Notice, ToolEntry, View};
use super::words;
use crate::ports::KENSAIAPP_ADDRESS;

/// The view of this session at this revision.
pub fn screen(session: &Session, revision: Revision) -> View {
    screen_and_marks(session, revision).0
}

/// The view, and the marks as they stand once it is drawn. Only the project view moves them, so
/// a screen that hides it leaves them as they were (CP-502, CP-508).
pub fn screen_and_marks(session: &Session, revision: Revision) -> (View, ChangeMarks) {
    let (title, body, marks) = match screen_before_projects(session) {
        Some((title, body)) => (title, body, None),
        None => match project::project_view(session) {
            Some((title, body, marks)) => (title, body, Some(marks)),
            None => (
                words::TITLE_PROJECT_LIST.to_string(),
                project_list_body(session),
                None,
            ),
        },
    };
    let view = View {
        revision,
        title,
        header: words::HEADER.to_string(),
        notice: notice(session),
        list_status: list_status(session),
        body,
        controls: controls(),
        kensaiapp_address: KENSAIAPP_ADDRESS.to_string(),
        reduced_motion: session.reduced_motion,
    };
    (view, marks.unwrap_or_else(|| session.marks.clone()))
}

/// The screens that come before any project in CP-2's order, each with the title that belongs to
/// its body alone.
fn screen_before_projects(session: &Session) -> Option<(String, Body)> {
    let listed = session.instances();
    if !session.first_look_ended {
        return Some((
            words::TITLE_CHECKING.to_string(),
            Body::CheckingTools {
                message: words::CHECKING_BODY.into(),
            },
        ));
    }
    if !session.missing_tools.is_empty() {
        return Some((
            words::TITLE_MISSING_TOOLS.to_string(),
            missing_tools_body(session),
        ));
    }
    if listed.is_empty() {
        return Some((words::TITLE_FIRST_USE.to_string(), first_use_body()));
    }
    if let Some(folder) = &session.looking_for {
        let body = Body::LookingForCore {
            instance_name: instance_name(folder),
            message: words::LOOKING_STATUS.into(),
        };
        return Some((words::TITLE_LOOKING.to_string(), body));
    }
    if let [only] = listed
        && only.presence == Presence::Present
        && only.found_core.is_none()
    {
        return Some((
            words::TITLE_CORE_CHOOSING.to_string(),
            core_choosing_body(session, only),
        ));
    }
    None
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
    let name = instance_name(&only.entry.folder);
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
        removal: Box::new(removal_for(&name, false)),
    }
}

fn project_list_body(session: &Session) -> Body {
    Body::ProjectList {
        instances: rows_for(session),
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
        pause_motion: words::PAUSE_MOTION.into(),
        motion_paused: words::MOTION_PAUSED.into(),
        motion_reduced: words::MOTION_REDUCED.into(),
    }
}

#[cfg(test)]
mod tests;
