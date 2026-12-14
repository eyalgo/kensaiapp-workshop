//! The shapes of the server's three readings, checked whole before any part is used (QC-17, CP-77).
//! They mirror the output shapes in the server's source: every required field must be there, with
//! its type, and every closed value set is an enum. ka-desk does not compare the `outputSchema`
//! of `tools/list` at run time (QC-24).

use ka_desk_core::{
    ChangeStatus, ChangeStep, Journey, Offers, OpenStation, SeedState, SeedStation, StepRun,
    UnusableKind, Walk, WalkCase, WalkKind, WalkStates, WalkStep,
};
use serde_json::{Map, Value};

/// The tool names of the three readings, as the server lists them.
pub(super) const JOURNEY: &str = "read_journey";
pub(super) const CHANGE_STEP: &str = "read_change_step";
pub(super) const WALK_STATES: &str = "read_walk_states";

/// A part of an answer, or the kind of how it could not be used.
type Parsed<T> = Result<T, UnusableKind>;
type Fields = Map<String, Value>;

fn object(value: &Value) -> Parsed<&Fields> {
    value.as_object().ok_or(UnusableKind::WrongType)
}

fn field<'a>(fields: &'a Fields, key: &str) -> Parsed<&'a Value> {
    fields.get(key).ok_or(UnusableKind::MissingField)
}

fn string(fields: &Fields, key: &str) -> Parsed<String> {
    field(fields, key)?
        .as_str()
        .map(str::to_owned)
        .ok_or(UnusableKind::WrongType)
}

fn nullable_string(fields: &Fields, key: &str) -> Parsed<Option<String>> {
    match field(fields, key)? {
        Value::Null => Ok(None),
        Value::String(text) => Ok(Some(text.clone())),
        _ => Err(UnusableKind::WrongType),
    }
}

fn boolean(fields: &Fields, key: &str) -> Parsed<bool> {
    field(fields, key)?.as_bool().ok_or(UnusableKind::WrongType)
}

fn array<'a>(fields: &'a Fields, key: &str) -> Parsed<&'a Vec<Value>> {
    field(fields, key)?
        .as_array()
        .ok_or(UnusableKind::WrongType)
}

/// A string that must be one of a closed set, given as (word, value) pairs.
fn word<T: Copy>(fields: &Fields, key: &str, set: &[(&str, T)]) -> Parsed<T> {
    let found = string(fields, key)?;
    set.iter()
        .find(|(name, _)| *name == found)
        .map(|(_, value)| *value)
        .ok_or(UnusableKind::WrongType)
}

/// What the tool list offers: whether each of the three readings is listed by name.
pub(super) fn offers_of(result: &Value) -> Parsed<Offers> {
    let tools = array(object(result)?, "tools")?;
    let mut names = Vec::new();
    for tool in tools {
        names.push(string(object(tool)?, "name")?);
    }
    let listed = |name: &str| names.iter().any(|listed| listed == name);
    Ok(Offers {
        journey: listed(JOURNEY),
        change_step: listed(CHANGE_STEP),
        walk_states: listed(WALK_STATES),
    })
}

/// What a `tools/call` result says.
pub(super) enum ToolResult {
    Refused(String),
    Structured(Value),
}

/// A refusal's text is its `text` items joined with nothing added; otherwise the structured
/// content is the answer.
pub(super) fn tool_result(result: &Value) -> Parsed<ToolResult> {
    let fields = object(result)?;
    let refused = match fields.get("isError") {
        None => false,
        Some(flag) => flag.as_bool().ok_or(UnusableKind::WrongType)?,
    };
    if refused {
        let mut text = String::new();
        for item in array(fields, "content")? {
            let item = object(item)?;
            if item.get("type").and_then(Value::as_str) == Some("text") {
                text.push_str(&string(item, "text")?);
            }
        }
        return Ok(ToolResult::Refused(text));
    }
    Ok(ToolResult::Structured(
        field(fields, "structuredContent")?.clone(),
    ))
}

/// `read_journey`'s answer.
pub(super) fn journey(answer: &Value) -> Parsed<Journey> {
    let fields = object(answer)?;
    for key in ["project", "instance_root", "journey"] {
        string(fields, key)?;
    }
    let picked = boolean(fields, "seed_picked")?;
    let path = nullable_string(fields, "seed_path")?;
    let stations = seed_stations(fields)?;
    let trail_entries = trail_entries(fields)?;
    let open_stations = open_stations(fields)?;
    let seed = if picked {
        SeedState::Picked { path, stations }
    } else {
        SeedState::NotPicked
    };
    Ok(Journey {
        seed,
        trail_entries,
        open_stations,
    })
}

fn seed_stations(fields: &Fields) -> Parsed<Vec<SeedStation>> {
    array(fields, "stations")?
        .iter()
        .map(|station| {
            let station = object(station)?;
            Ok(SeedStation {
                name: string(station, "name")?,
                ticked: boolean(station, "ticked")?,
                path: string(station, "path")?,
            })
        })
        .collect()
}

/// Each trail entry is checked whole; only how many there are is held (QC-31).
fn trail_entries(fields: &Fields) -> Parsed<usize> {
    let entries = array(fields, "trail")?;
    for entry in entries {
        let entry = object(entry)?;
        string(entry, "name")?;
        string(entry, "path")?;
    }
    Ok(entries.len())
}

fn open_stations(fields: &Fields) -> Parsed<Vec<OpenStation>> {
    array(fields, "open_stations")?
        .iter()
        .map(|station| {
            let station = object(station)?;
            Ok(OpenStation {
                name: string(station, "name")?,
                path: string(station, "path")?,
                reached_when: nullable_string(station, "reached_when")?,
            })
        })
        .collect()
}

const CHANGE_STATUSES: [(&str, ChangeStatus); 6] = [
    ("running", ChangeStatus::Running),
    ("no-state-file", ChangeStatus::NoStateFile),
    ("unreadable", ChangeStatus::Unreadable),
    ("not-a-change-walk", ChangeStatus::NotAChangeWalk),
    ("ended", ChangeStatus::Ended),
    ("nothing-pending", ChangeStatus::NothingPending),
];

/// `read_change_step`'s answer.
pub(super) fn change_step(answer: &Value) -> Parsed<ChangeStep> {
    let fields = object(answer)?;
    for key in ["project", "instance_root"] {
        string(fields, key)?;
    }
    let mut steps = Vec::new();
    for step in array(fields, "steps")? {
        let step = object(step)?;
        steps.push(StepRun {
            step: string(step, "step")?,
            run: string(step, "run")?,
        });
    }
    Ok(ChangeStep {
        state_file: string(fields, "state_file")?,
        status: word(fields, "status", &CHANGE_STATUSES)?,
        change: nullable_string(fields, "change")?,
        steps,
    })
}

const WALK_KINDS: [(&str, WalkKind); 4] = [
    ("walk", WalkKind::Walk),
    ("change", WalkKind::Change),
    ("build-idea", WalkKind::BuildIdea),
    ("product-docs", WalkKind::ProductDocs),
];

const WALK_CASES: [(&str, WalkCase); 5] = [
    ("no-state-file", WalkCase::NoStateFile),
    ("unreadable", WalkCase::Unreadable),
    ("not-a-walk-of-its-kind", WalkCase::NotAWalkOfItsKind),
    ("ended", WalkCase::Ended),
    ("running", WalkCase::Running),
];

/// `read_walk_states`' answer.
pub(super) fn walk_states(answer: &Value) -> Parsed<WalkStates> {
    let fields = object(answer)?;
    for key in ["project", "instance_root"] {
        string(fields, key)?;
    }
    let mut walks = Vec::new();
    for walk in array(fields, "walks")? {
        walks.push(parse_walk(object(walk)?)?);
    }
    check_report(field(fields, "latest_report")?)?;
    for next in array(fields, "next_moves")? {
        let next = object(next)?;
        for key in ["number", "move", "whose", "command", "after", "from"] {
            nullable_string(next, key)?;
        }
    }
    Ok(WalkStates { walks })
}

fn parse_walk(walk: &Fields) -> Parsed<Walk> {
    field(walk, "end")?;
    nullable_string(walk, "reason")?;
    let mut steps = Vec::new();
    for step in array(walk, "steps")? {
        steps.push(parse_step(object(step)?)?);
    }
    Ok(Walk {
        kind: word(walk, "kind", &WALK_KINDS)?,
        state_file: string(walk, "state_file")?,
        case: word(walk, "case", &WALK_CASES)?,
        steps,
    })
}

/// A step is one of three shapes, so each property is optional. A property that is there is a
/// string, and only `move` may also be null.
fn parse_step(step: &Fields) -> Parsed<WalkStep> {
    let optional = |key: &str, nullable: bool| match step.get(key) {
        None => Ok(None),
        Some(Value::Null) if nullable => Ok(None),
        Some(Value::String(text)) => Ok(Some(text.clone())),
        Some(_) => Err(UnusableKind::WrongType),
    };
    Ok(WalkStep {
        step: optional("step", false)?,
        run: optional("run", false)?,
        row: optional("row", false)?,
        move_name: optional("move", true)?,
        document: optional("document", false)?,
    })
}

/// The kinds a latest report may be; nothing is held of which one it is.
const REPORT_KINDS: [(&str, ()); 2] = [("shukuba-refine", ()), ("nemawashi-refine", ())];

/// The latest report is null or a closed object; nothing of it is held.
fn check_report(report: &Value) -> Parsed<()> {
    if report.is_null() {
        return Ok(());
    }
    let report = object(report)?;
    string(report, "path")?;
    word(report, "kind", &REPORT_KINDS)?;
    nullable_string(report, "written_at")?;
    boolean(report, "readable")?;
    Ok(())
}
