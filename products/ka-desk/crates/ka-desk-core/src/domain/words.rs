//! Every string ka-desk publishes, verbatim from the change's `change_text.md`.
//!
//! A value filled in when a string is shown is a placeholder in braces, replaced by
//! [`with_instance`] and [`with_tool`].

/// The placeholder for an instance's name, the last part of its folder's path.
pub const INSTANCE_NAME: &str = "{instance name}";
/// The placeholder for a missing tool's name.
pub const TOOL_NAME: &str = "{tool name}";

/// Fills a string's `{instance name}` placeholder.
///
/// ```
/// use ka_desk_core::words::{REMOVED_ANNOUNCEMENT, with_instance};
/// assert_eq!(
///     with_instance(REMOVED_ANNOUNCEMENT, "alpha"),
///     "You removed \"alpha\" from the list."
/// );
/// ```
pub fn with_instance(template: &str, name: &str) -> String {
    template.replace(INSTANCE_NAME, name)
}

/// Fills a string's `{tool name}` placeholder.
///
/// ```
/// use ka_desk_core::words::{HOW_TO_GET_TOOL, with_tool};
/// assert_eq!(
///     with_tool(HOW_TO_GET_TOOL, "uv"),
///     "To get uv, start at KensaiApp's repository."
/// );
/// ```
pub fn with_tool(template: &str, name: &str) -> String {
    template.replace(TOOL_NAME, name)
}

// The window's title on each screen.
pub const TITLE_CHECKING: &str = "Checking for tools";
pub const TITLE_MISSING_TOOLS: &str = "Missing tools";
pub const TITLE_FIRST_USE: &str = "Add a KensaiApp instance";
pub const TITLE_LOOKING: &str = "Looking for KensaiApp";
pub const TITLE_CORE_CHOOSING: &str = "Choose KensaiApp's folder";
pub const TITLE_PROJECT_LIST: &str = "Project list";

/// The header, on every screen of this change.
pub const HEADER: &str = "KensaiApp";

/// The page's title before the first view arrives.
pub const PAGE_TITLE_BEFORE_VIEW: &str = "ka-desk";

// The checking body.
pub const CHECKING_BODY: &str = "Checking for the tools KensaiApp needs";

// The missing-tools screen.
pub const MISSING_TOOLS_MESSAGE: &str =
    "KensaiApp needs tools ka-desk can't find on this Mac. Get each one, then press Check again.";
pub const TOOL_CLAUDE_CODE: &str = "Claude Code";
pub const TOOL_GIT: &str = "git";
pub const TOOL_UV: &str = "uv";
pub const HOW_TO_GET_TOOL: &str = "To get {tool name}, start at KensaiApp's repository.";
pub const CHECK_AGAIN: &str = "Check again";
pub const CHECKING_AGAIN: &str = "Checking for the tools again";

// The first-use screen.
pub const FIRST_USE_HEADING: &str = "Add a KensaiApp instance";
pub const FIRST_USE_EXPLANATION: &str = "An instance is a KensaiApp folder that holds projects.";
pub const CHOOSE_INSTANCE_FOLDER: &str = "Choose an instance folder…";
pub const NO_KENSAIAPP_YET: &str = "If you don't have KensaiApp yet, get it from its repository.";

// The looking-for-its-KensaiApp body.
pub const LOOKING_STATUS: &str = "Looking for this instance's KensaiApp";

// The core-choosing screen.
pub const CORE_CHOOSING_MESSAGE: &str = "ka-desk can't find KensaiApp for \"{instance name}\". Choose KensaiApp's folder for this instance, or get KensaiApp from its repository.";
pub const KEPT_UNUSABLE: &str =
    "ka-desk can't use the KensaiApp folder you chose for this instance before.";
pub const CHECKING_CHOSEN_FOLDER: &str = "Checking KensaiApp's folder";
pub const CHOSEN_FOLDER_REFUSED: &str =
    "ka-desk can't use the folder you chose as KensaiApp's folder. Choose another folder.";
pub const CHOOSE_KENSAIAPP_FOLDER: &str = "Choose KensaiApp's folder…";

// The project list.
pub const MISSING: &str = "Missing";
pub const PROJECTS_LINE: &str = "This instance's projects can't be shown yet.";
pub const NO_CORE: &str = "ka-desk can't find KensaiApp for this instance.";
pub const COPY_PATH_FOR: &str = "Copy path for {instance name}";
pub const REMOVE_FOR: &str = "Remove from the list for {instance name}";

// The removal confirmation and what is announced after a removal.
pub const REMOVE_FROM_LIST: &str = "Remove from the list";
pub const REMOVAL_CONFIRMATION: &str = "Remove \"{instance name}\" from the list? ka-desk doesn't touch the folder. It forgets any KensaiApp folder you chose for this instance. A walk or run going in the instance keeps going, but ka-desk stops showing it.";
pub const KEEP_ON_LIST: &str = "Keep it on the list";
pub const REMOVE_IT: &str = "Remove it from the list";
pub const REMOVED_ANNOUNCEMENT: &str = "You removed \"{instance name}\" from the list.";

// The unreadable-setting notice.
pub const NOTICE_SET_ASIDE: &str = "ka-desk couldn't read its saved list of instances, so it started fresh. It moved the old file aside, unchanged, to this path:";
pub const NOTICE_NOT_SET_ASIDE: &str = "ka-desk couldn't read its saved list of instances, so it started fresh. It couldn't move that file aside, so the file is unchanged at this path:";
pub const CLOSE_NOTICE: &str = "Close notice";

// The lines saying a change could not be saved or will not be kept.
pub const SAVE_FAILED: &str = "ka-desk couldn't save the last change to the list. That change won't be there when ka-desk opens next.";
pub const SAVES_BLOCKED: &str = "ka-desk isn't saving changes to the list during this session. Changes you make won't be there when ka-desk opens next.";

// "Copy path", "Copied", the address's copy control and the copy announcements.
pub const COPY_PATH: &str = "Copy path";
pub const COPIED: &str = "Copied";
pub const COPY_ADDRESS: &str = "Copy address";
pub const PATH_COPIED: &str = "Path copied";
pub const ADDRESS_COPIED: &str = "KensaiApp's address copied";

// The title of macOS's folder chooser on each of its two uses.
pub const CHOOSER_INSTANCE_TITLE: &str = "Choose a KensaiApp instance folder";
pub const CHOOSER_CORE_TITLE: &str = "Choose KensaiApp's folder for \"{instance name}\"";
