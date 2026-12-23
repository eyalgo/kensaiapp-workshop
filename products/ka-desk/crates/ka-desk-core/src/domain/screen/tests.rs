use std::collections::HashSet;
use std::path::PathBuf;

use super::screen;
use crate::domain::words;
use crate::domain::{
    Body, NoticeKind, OpenProject, PartKey, Presence, Row, SaveMode, Session, SessionNotice, Tool,
    View,
};
use crate::ports::{
    Generation, InstanceEntry, KENSAIAPP_ADDRESS, LossCause, Offered, Offers, Setting,
};

fn session(folders: &[&str]) -> Session {
    let instances = folders
        .iter()
        .map(|folder| InstanceEntry {
            folder: PathBuf::from(folder),
            chosen_core: None,
        })
        .collect();
    let mut session = Session::new(
        Setting {
            instances,
            last_open: None,
        },
        SaveMode::Normal,
        None,
    );
    session.first_look_ended = true;
    for listed in session.instances_mut() {
        listed.presence = Presence::Present;
    }
    session
}

fn view_of(session: &Session) -> View {
    screen(session, 7)
}

fn tag(view: &View) -> String {
    let value = serde_json::to_value(&view.body).expect("a body serializes");
    value["screen"].as_str().expect("a screen tag").to_string()
}

fn rows(view: &View) -> &[crate::domain::Row] {
    match &view.body {
        Body::ProjectList { instances } => instances,
        other => panic!("expected the list, found {other:?}"),
    }
}

fn with_core(mut session: Session) -> Session {
    for listed in session.instances_mut() {
        listed.found_core = Some(PathBuf::from("/core"));
    }
    session
}

#[test]
fn the_checking_body_shows_until_the_first_look_ends() {
    let mut session = session(&["/a"]);
    session.first_look_ended = false;
    session.missing_tools = vec![Tool::Uv];
    let view = view_of(&session);
    assert_eq!(tag(&view), "checking_tools");
    assert_eq!(view.title, words::TITLE_CHECKING);
    assert!(
        matches!(&view.body, Body::CheckingTools { message } if message == words::CHECKING_BODY)
    );
}

#[test]
fn missing_tools_come_first_and_name_each_missing_tool_only() {
    let mut session = session(&["/a"]);
    session.missing_tools = vec![Tool::Claude, Tool::Uv];
    let view = view_of(&session);
    let Body::MissingTools {
        tools,
        check_again,
        looking,
        ..
    } = &view.body
    else {
        panic!("expected missing tools");
    };
    let names: Vec<&str> = tools.iter().map(|tool| tool.name.as_str()).collect();
    assert_eq!(names, vec!["Claude Code", "uv"]);
    assert_eq!(
        tools[1].how_to_get,
        "To get uv, start at KensaiApp's repository."
    );
    assert_eq!(check_again, words::CHECK_AGAIN);
    assert_eq!(*looking, None);
    session.looking_again = true;
    let again = view_of(&session);
    assert!(
        matches!(&again.body, Body::MissingTools { looking: Some(line), .. } if line == words::CHECKING_AGAIN)
    );
    assert_eq!(again.title, words::TITLE_MISSING_TOOLS);
}

#[test]
fn no_instance_gives_first_use_with_the_address_in_full() {
    let view = view_of(&session(&[]));
    assert_eq!(tag(&view), "first_use");
    assert_eq!(view.kensaiapp_address, KENSAIAPP_ADDRESS);
    assert_eq!(view.title, words::TITLE_FIRST_USE);
    assert!(
        matches!(&view.body, Body::FirstUse { choose, .. } if choose == words::CHOOSE_INSTANCE_FOLDER)
    );
}

#[test]
fn one_present_instance_with_no_core_gives_core_choosing() {
    let view = view_of(&session(&["/work/inst"]));
    assert_eq!(tag(&view), "core_choosing");
    let Body::CoreChoosing {
        instance,
        message,
        choose,
        removal,
        ..
    } = &view.body
    else {
        panic!("expected core choosing");
    };
    assert_eq!(instance.id, "/work/inst");
    assert_eq!(instance.name, "inst");
    assert!(message.contains("\"inst\""));
    assert_eq!(choose, words::CHOOSE_KENSAIAPP_FOLDER);
    assert_eq!(removal.label, words::REMOVE_FROM_LIST);
}

#[test]
fn one_missing_instance_gives_the_list() {
    let mut session = session(&["/a"]);
    session.instances_mut()[0].presence = Presence::Missing;
    assert_eq!(tag(&view_of(&session)), "project_list");
}

#[test]
fn two_instances_one_without_a_core_give_the_list_with_the_no_core_line() {
    let mut session = session(&["/a", "/b"]);
    session.instances_mut()[0].found_core = Some(PathBuf::from("/core"));
    let view = view_of(&session);
    let rows = rows(&view);
    assert_eq!(rows[0].no_core, None);
    assert_eq!(rows[1].no_core.as_deref(), Some(words::NO_CORE));
    assert_eq!(rows[0].copy_path_name.as_deref(), Some("Copy path for a"));
    assert_eq!(
        rows[1].removal.label_name.as_deref(),
        Some("Remove from the list for b")
    );
}

#[test]
fn a_just_added_instance_shows_the_looking_body() {
    let mut session = session(&["/work/inst"]);
    session.looking_for = Some(PathBuf::from("/work/inst"));
    let view = view_of(&session);
    assert_eq!(tag(&view), "looking_for_core");
    assert_eq!(view.title, words::TITLE_LOOKING);
    assert!(
        matches!(&view.body, Body::LookingForCore { instance_name, message }
        if instance_name == "inst" && message == words::LOOKING_STATUS)
    );
}

#[test]
fn core_choosing_while_a_chosen_folder_is_checked_says_so() {
    let mut session = session(&["/a"]);
    session.checking_core = Some(PathBuf::from("/chosen"));
    let view = view_of(&session);
    assert!(
        matches!(&view.body, Body::CoreChoosing { checking: Some(line), .. }
        if line == words::CHECKING_CHOSEN_FOLDER)
    );
    assert_eq!(view.title, words::TITLE_CORE_CHOOSING);
}

#[test]
fn a_kept_core_that_can_no_longer_be_used_says_so_on_core_choosing() {
    let mut session = session(&["/a"]);
    session.instances_mut()[0].kept_unusable = true;
    assert!(
        matches!(&view_of(&session).body, Body::CoreChoosing { kept_unusable: Some(line), .. }
        if line == words::KEPT_UNUSABLE)
    );
}

#[test]
fn a_refused_chosen_folder_says_it_cannot_serve_and_asks_again() {
    let mut session = session(&["/a"]);
    session.instances_mut()[0].refused_choice = true;
    assert!(matches!(&view_of(&session).body,
        Body::CoreChoosing { refusal: Some(line), choose, .. }
            if line == words::CHOSEN_FOLDER_REFUSED && choose == words::CHOOSE_KENSAIAPP_FOLDER));
}

#[test]
fn the_notice_leads_every_body_the_missing_tools_and_checking_bodies_included() {
    let notice = SessionNotice {
        kind: NoticeKind::SetAside,
        path: PathBuf::from("/s/old.json"),
    };
    let mut states = Vec::new();
    let mut checking = session(&[]);
    checking.first_look_ended = false;
    states.push(checking);
    let mut missing = session(&[]);
    missing.missing_tools = vec![Tool::Git];
    states.push(missing);
    states.push(session(&[]));
    states.push(session(&["/a"]));
    states.push(with_core(session(&["/a", "/b"])));
    for mut state in states {
        state.notice = Some(notice.clone());
        let view = view_of(&state);
        let shown = view.notice.expect("every body shows the notice");
        assert_eq!(shown.path, "/s/old.json");
        assert_eq!(shown.message, words::NOTICE_SET_ASIDE);
    }
    let mut unmoved = session(&[]);
    unmoved.notice = Some(SessionNotice {
        kind: NoticeKind::NotSetAside,
        path: PathBuf::from("/s/settings.json"),
    });
    assert_eq!(
        view_of(&unmoved).notice.expect("a notice").message,
        words::NOTICE_NOT_SET_ASIDE
    );
}

#[test]
fn the_failed_save_and_blocked_save_lines_show() {
    let mut failed = session(&["/a"]);
    failed.save_failed = true;
    assert_eq!(
        view_of(&failed).list_status.as_deref(),
        Some(words::SAVE_FAILED)
    );
    let refusing = Session::new(Setting::default(), SaveMode::Refusing, None);
    assert_eq!(
        view_of(&refusing).list_status.as_deref(),
        Some(words::SAVES_BLOCKED)
    );
    assert_eq!(view_of(&session(&["/a"])).list_status, None);
}

#[test]
fn the_six_bodies_have_six_titles_and_none_names_a_project_or_state_word() {
    let mut views = Vec::new();
    let mut checking = session(&[]);
    checking.first_look_ended = false;
    views.push(view_of(&checking));
    let mut missing = session(&[]);
    missing.missing_tools = vec![Tool::Uv];
    views.push(view_of(&missing));
    views.push(view_of(&session(&[])));
    let mut looking = session(&["/a"]);
    looking.looking_for = Some(PathBuf::from("/a"));
    views.push(view_of(&looking));
    views.push(view_of(&session(&["/a"])));
    views.push(view_of(&with_core(session(&["/a"]))));
    let titles: HashSet<&str> = views.iter().map(|view| view.title.as_str()).collect();
    assert_eq!(titles.len(), 6);
    for view in &views {
        assert_eq!(view.header, words::HEADER);
        let lowered = view.title.to_lowercase();
        for state_word in ["waiting", "running", "walk", "idle", "done"] {
            assert!(
                !lowered.contains(state_word),
                "{} holds {state_word}",
                view.title
            );
        }
    }
}

#[test]
fn a_row_is_named_by_the_folders_last_component_with_the_whole_path_below() {
    let view = view_of(&with_core(session(&["/Users/o/work/kensai-main"])));
    let row = &rows(&view)[0];
    assert_eq!(row.name, "kensai-main");
    assert_eq!(row.path, "/Users/o/work/kensai-main");
    assert_eq!(row.id, "/Users/o/work/kensai-main");
    assert_eq!(row.projects_line, words::PROJECTS_LINE);
    assert_eq!(row.copy_path_name, None);
}

#[test]
fn a_missing_instance_is_marked_in_words_and_offers_removal() {
    let mut session = session(&["/a", "/b"]);
    session.instances_mut()[1].presence = Presence::Missing;
    let view = view_of(&with_core(session));
    let rows = rows(&view);
    assert_eq!(rows[0].missing, None);
    assert_eq!(rows[1].missing.as_deref(), Some(words::MISSING));
    assert_eq!(rows[1].no_core, None);
    assert_eq!(rows[1].removal.label, words::REMOVE_FROM_LIST);
}

#[test]
fn no_view_holds_a_move_control_or_an_answer_field() {
    let mut views = vec![view_of(&session(&[])), view_of(&session(&["/a"]))];
    views.push(view_of(&with_core(session(&["/a", "/b"]))));
    for view in views {
        let text = serde_json::to_string(&view)
            .expect("a view serializes")
            .to_lowercase();
        for forbidden in ["\"move\"", "answer", "approve", "reject", "send"] {
            assert!(!text.contains(forbidden), "the view holds {forbidden}");
        }
    }
}

const CORE: &str = "/core";

fn connect(session: &mut Session, offered: Offered) {
    session
        .connections
        .record(std::path::Path::new(CORE), &offered);
}

fn connected(journey: bool) -> Offered {
    Offered::Connected {
        generation: Generation(1),
        offers: Offers {
            journey,
            change_step: true,
            walk_states: true,
        },
    }
}

fn list_of(view: &View) -> &[Row] {
    match &view.body {
        Body::ProjectList { instances } => instances,
        Body::ProjectView { list, .. } => list,
        other => panic!("expected a list of rows, found {other:?}"),
    }
}

fn open_project(session: &mut Session, instance: &str, name: &str) {
    session.project = Some(OpenProject::new(1, PathBuf::from(instance), name.into()));
}

fn field_of(view: &View, index: usize) -> Option<&crate::domain::ProjectField> {
    list_of(view)[index].field.as_ref()
}

#[test]
fn the_project_view_comes_after_core_choosing_and_before_the_list() {
    let mut choosing = session(&["/a"]);
    open_project(&mut choosing, "/a", "tracker18");
    assert_eq!(tag(&view_of(&choosing)), "core_choosing");

    let mut open = with_core(session(&["/a"]));
    open_project(&mut open, "/a", "tracker18");
    assert_eq!(tag(&view_of(&open)), "project_view");

    assert_eq!(tag(&view_of(&with_core(session(&["/a"])))), "project_list");
}

#[test]
fn a_row_gets_a_field_only_when_it_is_present_and_has_a_core() {
    let mut session = session(&["/a", "/b", "/c"]);
    session.instances_mut()[0].found_core = Some(PathBuf::from(CORE));
    session.instances_mut()[1].found_core = Some(PathBuf::from(CORE));
    session.instances_mut()[1].presence = Presence::Missing;
    let view = view_of(&session);
    let field = field_of(&view, 0).expect("a present instance with a core has the field");
    assert_eq!(field.label, words::FIELD_LABEL);
    assert_eq!(field.open, words::OPEN_CONTROL);
    assert_eq!(
        field.label_name.as_deref(),
        Some("Project name for a"),
        "several instances name the field for a screen reader"
    );
    assert_eq!(field.open_name.as_deref(), Some("Open the project for a"));
    assert!(field_of(&view, 1).is_none(), "a Missing row has none");
    assert!(field_of(&view, 2).is_none(), "a row with no core has none");

    let alone = view_of(&with_core(session_of_one()));
    let field = field_of(&alone, 0).expect("the field");
    assert_eq!((&field.label_name, &field.open_name), (&None, &None));
}

fn session_of_one() -> Session {
    session(&["/a"])
}

#[test]
fn the_field_is_withdrawn_with_each_line_of_cp_63_and_not_offered_while_the_core_is_not_yet() {
    let mut not_yet = with_core(session(&["/a"]));
    let view = view_of(&not_yet);
    let field = field_of(&view, 0).expect("the field");
    assert!(!field.offered);
    assert_eq!(field.withdrawn, None);

    connect(
        &mut not_yet,
        Offered::Unreachable {
            cause: LossCause::DidNotStart,
        },
    );
    let view = view_of(&not_yet);
    let field = field_of(&view, 0).expect("the field");
    assert!(!field.offered);
    assert_eq!(
        field.withdrawn.as_deref(),
        Some(words::WITHDRAWN_UNREACHABLE)
    );

    connect(&mut not_yet, connected(false));
    let view = view_of(&not_yet);
    let field = field_of(&view, 0).expect("the field");
    assert!(!field.offered);
    assert_eq!(
        field.withdrawn.as_deref(),
        Some(words::WITHDRAWN_NOT_OFFERED)
    );
}

#[test]
fn the_control_is_offered_only_while_the_core_is_connected_and_offers_read_journey() {
    let mut session = with_core(session(&["/a"]));
    connect(&mut session, connected(true));
    let view = view_of(&session);
    let field = field_of(&view, 0).expect("the field");
    assert!(field.offered);
    assert_eq!(field.withdrawn, None);
}

#[test]
fn the_being_read_line_names_the_project_for_an_opening_and_for_a_reopening() {
    let expected = words::fill(
        words::READING_PROJECT,
        &[(words::PROJECT_NAME, "tracker18")],
    );
    let mut opening = with_core(session(&["/a"]));
    connect(&mut opening, connected(true));
    let token = opening.begin_opening(PathBuf::from("/a"), "tracker18".into());
    let view = view_of(&opening);
    assert_eq!(
        field_of(&view, 0).expect("the field").reading,
        Some(expected.clone())
    );

    opening.end_opening(token);
    assert_eq!(
        field_of(&view_of(&opening), 0).expect("the field").reading,
        None
    );

    let mut reopening = with_core(session(&["/a"]));
    reopening.set_last_open(std::path::Path::new("/a"), "tracker18");
    reopening.start_reopening(PathBuf::from("/a"));
    let view = view_of(&reopening);
    assert_eq!(
        field_of(&view, 0).expect("the field").reading,
        Some(expected)
    );
}

#[test]
fn the_open_now_line_shows_above_the_field_for_the_open_projects_instance_only() {
    let mut session = with_core(session(&["/a", "/b"]));
    open_project(&mut session, "/a", "tracker18");
    let view = view_of(&session);
    let rows = list_of(&view);
    let open_now = rows[0]
        .open_now
        .as_ref()
        .expect("the open project's instance");
    assert_eq!(open_now.project, "tracker18");
    assert_eq!(
        open_now.text,
        words::fill(words::OPEN_NOW, &[(words::PROJECT_NAME, "tracker18")])
    );
    assert!(rows[1].open_now.is_none());
}

#[test]
fn a_refusal_and_an_unusable_line_show_under_their_instance_as_given() {
    let mut session = with_core(session(&["/a", "/b"]));
    let token = session.begin_opening(PathBuf::from("/a"), "trakcer18".into());
    session.refuse_opening(token, "No journey folder <b>here</b>".into());
    let token = session.begin_opening(PathBuf::from("/b"), "odd".into());
    session.opening_unusable(token);
    let view = view_of(&session);
    assert_eq!(
        field_of(&view, 0).expect("the field").refusal,
        Some(words::fill(
            words::REFUSAL,
            &[
                (words::PROJECT_NAME, "trakcer18"),
                (words::REASON, "No journey folder <b>here</b>"),
            ]
        ))
    );
    assert_eq!(
        field_of(&view, 1).expect("the field").unusable,
        Some(words::fill(
            words::UNUSABLE,
            &[(words::PROJECT_NAME, "odd")]
        ))
    );
    assert_eq!(
        list_of(&view)[0].missing,
        None,
        "a refusal marks nothing missing"
    );
}

#[test]
fn the_project_view_body_carries_the_project_name_the_list_and_the_five_parts() {
    let mut session = with_core(session(&["/a", "/b"]));
    open_project(&mut session, "/a", "tracker18");
    session.set_last_open(std::path::Path::new("/a"), "tracker18");
    let view = view_of(&session);
    let Body::ProjectView {
        instance,
        project,
        state,
        parts,
        list,
        ..
    } = &view.body
    else {
        panic!("expected the project view, found {:?}", view.body);
    };
    assert_eq!(instance.name, "a");
    assert_eq!(instance.id, "/a");
    assert_eq!(project, "tracker18");
    assert_eq!(state, words::STATE_CANNOT_BE_SHOWN);
    assert_eq!(
        parts.iter().map(|part| part.key).collect::<Vec<_>>(),
        [
            PartKey::Waits,
            PartKey::Running,
            PartKey::Stands,
            PartKey::Next,
            PartKey::Walked
        ]
    );
    assert_eq!(list.len(), 2);
    assert_eq!(
        view.title,
        words::fill(
            words::TITLE_PROJECT_CANNOT_BE_SHOWN,
            &[(words::PROJECT_NAME, "tracker18")]
        )
    );
}

/// The four states of the journey reading a whole session can be in with a project open.
#[derive(Clone, Copy)]
enum Reading {
    Offered,
    Withdrawn,
    OfferedAgain,
    Answered,
    Lost,
}

const ALL_READINGS: [Reading; 5] = [
    Reading::Offered,
    Reading::Withdrawn,
    Reading::OfferedAgain,
    Reading::Answered,
    Reading::Lost,
];

/// Two instances on one core with "tracker18" open under `/a`, its journey reading in `state`.
fn session_in(state: Reading) -> Session {
    let mut session = with_core(session(&["/a", "/b"]));
    let at = |seconds| crate::ports::Moment {
        since_start: std::time::Duration::from_secs(seconds),
        clock_time: "14:05".into(),
    };
    let mut project = OpenProject::new(1, PathBuf::from("/a"), "tracker18".into());
    project.journey.value = Some(crate::ports::Journey {
        seed: crate::ports::SeedState::NotPicked,
        trail_entries: 79,
        open_stations: vec![crate::ports::OpenStation {
            name: "Look".into(),
            path: "/p/look.md".into(),
            reached_when: None,
        }],
    });
    project.seen_at = Some(at(100));
    match state {
        Reading::Offered => connect(&mut session, connected(true)),
        Reading::Withdrawn => {
            connect(&mut session, connected(false));
            project.journey_offered = false;
            project.journey_change = Some(crate::domain::JourneyChange::Withdrawn(at(90)));
        }
        Reading::OfferedAgain => {
            connect(&mut session, connected(true));
            project.journey_returning = true;
            project.journey_change = Some(crate::domain::JourneyChange::Withdrawn(at(90)));
        }
        Reading::Answered => {
            connect(&mut session, connected(true));
            project.journey_change = Some(crate::domain::JourneyChange::Back(at(95)));
        }
        Reading::Lost => {
            connect(
                &mut session,
                Offered::Unreachable {
                    cause: LossCause::Exited,
                },
            );
            project.lost_since = Some(at(100));
        }
    }
    session.project = Some(project);
    session
}

/// Every object key in a serialized value, at any depth.
fn keys_in(value: &serde_json::Value, found: &mut Vec<String>) {
    match value {
        serde_json::Value::Object(map) => {
            for (key, inner) in map {
                found.push(key.to_lowercase());
                keys_in(inner, found);
            }
        }
        serde_json::Value::Array(items) => items.iter().for_each(|inner| keys_in(inner, found)),
        _ => {}
    }
}

#[test]
fn the_project_view_holds_no_move_control_or_answer_field_in_each_state_of_the_journey_reading() {
    const FORBIDDEN: [&str; 5] = ["move", "answer", "approve", "reject", "send"];
    for state in ALL_READINGS {
        let view = view_of(&session_in(state));
        let Body::ProjectView { parts, .. } = &view.body else {
            panic!("expected the project view, found {:?}", view.body);
        };
        // The words of the five parts, as the existing guard reads every other body.
        let drawn = serde_json::to_string(parts)
            .expect("parts serialize")
            .to_lowercase();
        for forbidden in FORBIDDEN {
            assert!(!drawn.contains(forbidden), "the parts hold {forbidden}");
        }
        // No field or control of the whole view is named for a move or an answer.
        let mut keys = Vec::new();
        keys_in(
            &serde_json::to_value(&view).expect("a view serializes"),
            &mut keys,
        );
        for forbidden in FORBIDDEN {
            assert!(
                !keys.iter().any(|key| key == forbidden),
                "the view names a {forbidden} field"
            );
        }
    }
}

#[test]
fn the_instances_row_keeps_its_project_name_field_and_names_no_project_found_in_a_folder() {
    for state in ALL_READINGS {
        let view = view_of(&session_in(state));
        let list = list_of(&view);
        let field = list[0].field.as_ref().expect("the project name field");
        let connected = !matches!(state, Reading::Withdrawn | Reading::Lost);
        assert_eq!(field.offered, connected);
        assert_eq!(field.withdrawn.is_some(), !connected);
        let open_now: Vec<&Row> = list.iter().filter(|row| row.open_now.is_some()).collect();
        assert_eq!(open_now.len(), 1, "only the open project is named");
        assert_eq!(open_now[0].id, "/a");
        assert!(list[1].open_now.is_none());
    }
}

#[test]
fn the_project_view_body_carries_the_scene_of_the_same_readings_as_its_parts() {
    let mut session = session_in(Reading::Offered);
    let project = session.project.as_mut().expect("the open project");
    project.change_step.value = Some(crate::ports::ChangeStep {
        state_file: "/a/state.json".into(),
        status: crate::ports::ChangeStatus::Running,
        change: None,
        steps: vec![crate::ports::StepRun {
            step: "plan".into(),
            run: "run".into(),
        }],
    });
    let view = view_of(&session);
    let Body::ProjectView { parts, scene, .. } = &view.body else {
        panic!("expected the project view, found {:?}", view.body);
    };
    let offers = Offers {
        journey: true,
        change_step: true,
        walk_states: true,
    };
    let project = session.project.as_ref().expect("the open project");
    assert_eq!(*scene, crate::domain::scene::scene_of(project, offers));
    let drawn = serde_json::to_string(parts).expect("parts serialize");
    assert!(drawn.contains("Step: plan"), "{drawn}");
    assert!(
        scene
            .objects
            .iter()
            .any(|object| object.kind == crate::domain::SceneKind::Stone && object.name == "plan")
    );
}

#[test]
fn every_screen_carries_the_three_motion_words_and_the_setting() {
    let mut checking = session(&["/a"]);
    checking.first_look_ended = false;
    let mut missing = session(&["/a"]);
    missing.missing_tools = vec![Tool::Git];
    let first_use = session(&[]);
    let mut looking = session(&["/a"]);
    looking.looking_for = Some(PathBuf::from("/a"));
    let choosing = session(&["/a"]);
    let list = with_core(session(&["/a", "/b"]));
    let mut project = with_core(session(&["/a"]));
    project.project = Some(OpenProject::new(1, PathBuf::from("/a"), "tracker18".into()));

    let mut tags = HashSet::new();
    for mut session in [
        checking, missing, first_use, looking, choosing, list, project,
    ] {
        for reduced in [false, true] {
            session.reduced_motion = reduced;

            let view = view_of(&session);

            tags.insert(tag(&view));
            assert_eq!(view.reduced_motion, reduced);
            assert_eq!(view.controls.pause_motion, "Pause motion");
            assert_eq!(view.controls.motion_paused, "Motion paused");
            assert_eq!(view.controls.motion_reduced, "Motion reduced by macOS");
        }
    }
    assert_eq!(tags.len(), 7, "{tags:?}");
}
