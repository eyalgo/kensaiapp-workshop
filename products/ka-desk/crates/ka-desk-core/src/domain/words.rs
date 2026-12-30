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

/// The placeholder for the open project's name, as typed.
pub const PROJECT_NAME: &str = "{project name}";
/// The placeholder for the time of day a reading was made.
pub const TIME_READ: &str = "{time read}";
/// The placeholder for the trail's count of stations.
pub const TRAIL_COUNT: &str = "{trail count}";

/// The placeholders of *Running now*, each filled with the value the server gave.
pub const CHANGE_KEY: &str = "{change key}";
pub const STEP_NAME: &str = "{step name}";
pub const RUN_NAME: &str = "{run name}";
pub const ROW_NUMBER: &str = "{row number}";
pub const MOVE: &str = "{move}";
pub const DOCUMENT: &str = "{document}";

/// The placeholders of *Where the project stands*.
pub const STATION_NAME: &str = "{station name}";
pub const REACHED_WHEN_TEXT: &str = "{reached-when text}";
pub const SEED_FILE_NAME: &str = "{seed file name}";
pub const TICKED_COUNT: &str = "{ticked count}";
pub const STATION_COUNT: &str = "{station count}";

/// The placeholders of a change line's relative age: the age's words, and the whole number in them.
pub const AGE: &str = "{age}";
pub const AGE_COUNT: &str = "{age count}";

/// The placeholder for a refusal's reason, as the server gave it.
pub const REASON: &str = "{reason}";

/// Fills a string's placeholders in one pass. A value is never read for a placeholder again, so a
/// project named `{time read}` shows as typed.
///
/// ```
/// use ka_desk_core::words::{PROJECT_NAME, TIME_READ, fill};
/// assert_eq!(
///     fill("{project name} at {time read}", &[(TIME_READ, "{project name}"), (PROJECT_NAME, "a")]),
///     "a at {project name}"
/// );
/// ```
pub fn fill(template: &str, values: &[(&str, &str)]) -> String {
    let mut shown = String::with_capacity(template.len());
    let mut rest = template;
    'scan: while let Some(next) = rest.chars().next() {
        for (placeholder, value) in values {
            if let Some(after) = rest.strip_prefix(placeholder) {
                shown.push_str(value);
                rest = after;
                continue 'scan;
            }
        }
        shown.push(next);
        rest = &rest[next.len_utf8()..];
    }
    shown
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

// The header's pause control, and the line that stands beside it for each thing stopping motion.
pub const PAUSE_MOTION: &str = "Pause motion";
pub const MOTION_PAUSED: &str = "Motion paused";
pub const MOTION_REDUCED: &str = "Motion reduced by macOS";

// The title of macOS's folder chooser on each of its two uses.
pub const CHOOSER_INSTANCE_TITLE: &str = "Choose a KensaiApp instance folder";
pub const CHOOSER_CORE_TITLE: &str = "Choose KensaiApp's folder for \"{instance name}\"";

// The project list's "Project name" field and "Open the project" control.
pub const FIELD_LABEL: &str = "Project name";
pub const FIELD_LABEL_FOR: &str = "Project name for {instance name}";
pub const OPEN_CONTROL: &str = "Open the project";
pub const OPEN_CONTROL_FOR: &str = "Open the project for {instance name}";
pub const READING_PROJECT: &str = "Reading the journey of \"{project name}\"";
pub const WITHDRAWN_UNREACHABLE: &str = "ka-desk can't reach KensaiApp's journey server, the program it reads this instance's journeys from. You can open a project once it answers.";
pub const WITHDRAWN_NOT_OFFERED: &str = "This instance's KensaiApp can't read a project yet.";
pub const REFUSAL: &str =
    "KensaiApp's journey server refused to read \"{project name}\". It answered: {reason}";
pub const UNUSABLE: &str = "ka-desk couldn't use KensaiApp's answer for \"{project name}\".";
pub const OPEN_NOW: &str = "\"{project name}\" is open now.";

// The project view's five parts.
pub const HEADING_WAITS: &str = "What waits on you";
pub const HEADING_RUNNING: &str = "Running now";
pub const HEADING_STANDS: &str = "Where the project stands";
pub const HEADING_NEXT: &str = "Seeds not yet picked";
pub const HEADING_WALKED: &str = "Walked so far";

/// The mark on a line that keeps an earlier reading.
pub const OLD_READ_AT: &str = "Old · read at {time read}";

// What waits on you.
pub const WAITS_LEAD: &str = "Nothing waits on you that ka-desk can show.";
pub const WAITS_STOPPED: &str = "Stopped questions can't be shown yet.";
pub const WAITS_GONE: &str = "Walks KensaiApp reports as gone can't be shown yet.";
pub const WAITS_CHOICES: &str = "Choices only you can make can't be shown yet.";
pub const WAITS_DOCUMENTS: &str = "Open questions in the product documents can't be shown yet.";

// Running now, when the journey server cannot be reached and a reading was never taken.
pub const CHANGE_UNREACHABLE: &str = "Whether a change is in flight can't be shown, because ka-desk can't reach KensaiApp's journey server.";
pub const WALKS_UNREACHABLE: &str = "Which walks are running can't be shown, because ka-desk can't reach KensaiApp's journey server.";

// Running now.
pub const READING_JOURNEY: &str = "Reading the journey";
pub const NOTHING_RUNNING: &str = "Nothing is running.";
pub const CHANGE_IN_FLIGHT: &str = "Change in flight: {change key}";
pub const CHANGE_IN_FLIGHT_NO_KEY: &str = "A change is in flight, but its name can't be shown.";
pub const STEP: &str = "Step: {step name}";
pub const STEP_RUN: &str = "Identified as {run name}";
pub const STEP_PLACE: &str = "Its place in the chain can't be shown yet.";
pub const STEP_DONE: &str = "done";
pub const WALK_RUNNING: &str = "The walk is running.";
pub const CHANGE_WALK_RUNNING: &str = "The change is running.";
pub const OWED_RUNNING: &str = "The owed moves are running.";
pub const DOCUMENTS_RUNNING: &str = "Writing the product documents is running.";
pub const OWED_MOVE: &str = "Owed move {row number}: {move}";
pub const OWED_MOVE_NO_MOVE: &str = "Owed move {row number}";
pub const DOCUMENT_LINE: &str = "Document: {document}";
pub const NO_STEP: &str = "No step is under way.";
pub const CHANGE_STATE_FILE: &str = "The change's state can't be shown from this file:";
pub const WALK_STATE_FILE: &str = "The walk's state can't be shown from this file:";
pub const OWED_STATE_FILE: &str = "The owed moves' state can't be shown from this file:";
pub const DOCUMENTS_STATE_FILE: &str =
    "The state of writing the product documents can't be shown from this file:";
pub const CHANGE_CANNOT_BE_SHOWN: &str = "Whether a change is in flight can't be shown yet.";
pub const WALKS_CANNOT_BE_SHOWN: &str = "Which walks are running can't be shown yet.";

// Where the project stands.
pub const OPEN_STATION: &str = "Open station: {station name}";
pub const REACHED_WHEN: &str = "Reached when: {reached-when text}";
pub const NO_REACHED_WHEN: &str = "This station doesn't say when it's reached.";
pub const NO_STATION_OPEN: &str = "No station is open.";
pub const PICKED_SEED: &str = "Picked seed: {seed file name}";
pub const SEED_NO_NAME: &str = "A seed is picked, but its name can't be shown.";
pub const SEED_STATION_TICKED: &str = "{station name} · ticked";
pub const SEED_STATION_NOT_TICKED: &str = "{station name} · not ticked";
pub const SEED_STATION_OPEN_TICKED: &str = "{station name} · open · ticked";
pub const SEED_STATION_OPEN_NOT_TICKED: &str = "{station name} · open · not ticked";
pub const SEED_COUNT: &str = "{ticked count} of {station count} stations ticked";
pub const SEED_COUNT_ONE: &str = "{ticked count} of 1 station ticked";
pub const SEED_NO_STATIONS: &str = "This seed lists no stations.";
pub const NO_SEED_PICKED: &str = "No seed is picked.";
pub const FINISH_LINE_CANNOT_BE_SHOWN: &str = "The finish line can't be shown yet.";
pub const STANDS_CANNOT_BE_SHOWN: &str =
    "Which stations are open and which seed is picked can't be shown yet.";
pub const STANDS_WITHDRAWN: &str = "No longer given by KensaiApp's journey server · {age}";
pub const STANDS_BACK: &str = "Station and seed details shown again · {age}";

// Seeds not yet picked.
pub const NEXT_CANNOT_BE_SHOWN: &str = "The seeds not yet picked can't be shown yet.";

// Walked so far.
pub const WALKED_STATIONS: &str = "{trail count} stations";
pub const WALKED_ONE_STATION: &str = "1 station";
pub const WALKED_SEEDS_CANNOT_BE_SHOWN: &str = "Seeds walked so far can't be shown yet.";
pub const WALKED_CHANGES_CANNOT_BE_SHOWN: &str = "Changes walked so far can't be shown yet.";
pub const WALKED_COUNT_CANNOT_BE_SHOWN: &str = "Stations walked so far can't be shown yet.";
pub const WALKED_WITHDRAWN: &str = "No longer given by KensaiApp's journey server · {age}";
pub const WALKED_BACK: &str = "Stations walked so far shown again · {age}";

// The two newer readings, each said to be withdrawn or given again (CP-578). Words from the change's
// `change_text.md`; the age counts from when ka-desk first said it.
pub const CHANGE_STEP_WITHDRAWN: &str = "Whether a change is in flight is no longer given by KensaiApp's journey server. ka-desk first said so · {age}";
pub const CHANGE_STEP_BACK: &str = "Whether a change is in flight is given again by KensaiApp's journey server. ka-desk first said so · {age}";
pub const WALK_STATES_WITHDRAWN: &str = "Which walks are running is no longer given by KensaiApp's journey server. ka-desk first said so · {age}";
pub const WALK_STATES_BACK: &str = "Which walks are running is given again by KensaiApp's journey server. ka-desk first said so · {age}";

// How long ago a part changed: each is the whole of `{age}`, chosen by the time that has passed.
pub const AGE_JUST_NOW: &str = "just now";
pub const AGE_MINUTES: &str = "{age count} min ago";
pub const AGE_HOURS: &str = "{age count} hr ago";
pub const AGE_ONE_DAY: &str = "1 day ago";
pub const AGE_DAYS: &str = "{age count} days ago";

// The marks on what changed on the project view, and the line for what is no longer given.
pub const MARK_NEW: &str = "New · {age}";
pub const MARK_CHANGED: &str = "Updated · {age}";
pub const STATE_MARK: &str = "Updated · {age}";
// The header's marks for `read_walk_states` no longer given and given again (CP-592). Words from
// the change's `change_text.md`; the age counts from when ka-desk first showed the mark here.
pub const HEADER_MARK_WITHDRAWN: &str = "Which walks are running is no longer given by KensaiApp's journey server. ka-desk first said so here · {age}";
pub const HEADER_MARK_BACK: &str = "Which walks are running is given again by KensaiApp's journey server. ka-desk first said so here · {age}";
pub const PART_GONE: &str = "Something shown here before is no longer given · {age}";

// The header's state and its old mark.
pub const STATE_WALK_RUNNING: &str = "Walk running";
pub const STATE_CANNOT_BE_SHOWN: &str = "State cannot be shown yet";
pub const OLD: &str = "Old";

// The line under the header.
pub const LOST_LINE: &str = "ka-desk can't reach KensaiApp's journey server for \"{instance name}\". This screen was last read at {time read}.";
pub const READING_AGAIN: &str =
    "Reading again. KensaiApp's journey server for \"{instance name}\" is connected.";

// The window's title on the project view.
pub const TITLE_PROJECT_WALK_RUNNING: &str = "{project name} — Walk running";
pub const TITLE_PROJECT_CANNOT_BE_SHOWN: &str = "{project name} — State cannot be shown yet";
pub const TITLE_PROJECT_WALK_RUNNING_OLD: &str = "{project name} — Walk running · Old";
pub const TITLE_PROJECT_CANNOT_BE_SHOWN_OLD: &str =
    "{project name} — State cannot be shown yet · Old";

// The words on a stone whose step is the audit (CP-701, CP-702), from the change's
// `change_text.md`.
pub const AUDITED_STEP_WORDS: &str = "{audited step words}";
pub const AUDIT: &str = "Audit";
pub const AUDIT_OF: &str = "{audited step words} Audit";
