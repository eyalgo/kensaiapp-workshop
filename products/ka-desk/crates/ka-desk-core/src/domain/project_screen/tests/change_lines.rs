//! The tests of the change line: when a part shows one, how it is keyed, and that no other line marks a change.

use super::*;
use crate::domain::ReadingChanges;

#[test]
fn no_change_line_shows_while_the_server_is_lost() {
    for mut project in [withdrawn_at_100(5), returned_at_100(5)] {
        project.lost_since = Some(at(110, "14:07"));
        let screen = project_screen(&project, Offers::default());
        for key in [PartKey::Stands, PartKey::Walked] {
            assert!(
                !keys_of(&part_lines(&screen, key))
                    .into_iter()
                    .any(is_change_key)
            );
        }
        project.lost_since = None;
        let found = project_screen(&project, everything_offered());
        assert!(
            keys_of(&part_lines(&found, PartKey::Stands))
                .into_iter()
                .any(is_change_key)
        );
    }
}

#[test]
fn an_offered_project_that_never_changed_has_no_change_line() {
    let screen = project_screen(&stands_and_walked_project(), everything_offered());
    for key in [PartKey::Stands, PartKey::Walked] {
        assert!(
            !keys_of(&part_lines(&screen, key))
                .into_iter()
                .any(is_change_key)
        );
    }
}

#[test]
fn no_other_part_has_a_change_line() {
    let project = withdrawn_at_100(0);
    for key in [PartKey::Waits, PartKey::Running, PartKey::Next] {
        assert_eq!(super::super::changed::changed_line(&project, key), None);
    }
}

#[test]
fn before_the_first_journey_answer_walked_draws_no_count_line() {
    let lines = walked_lines(&project(), everything_offered());
    assert_eq!(keys_of(&lines), ["seeds", "changes"]);
}

/// Each change line of the part `key` as its key and whether it marks a change.
fn change_marks(project: &OpenProject, offers: Offers, key: PartKey) -> Vec<(String, bool)> {
    part_lines(&project_screen(project, offers), key)
        .into_iter()
        .filter(|line| is_change_key(&line.key))
        .map(|line| (line.key, line.marks_change))
        .collect()
}

#[test]
fn a_change_line_is_keyed_by_its_kind_and_marks_a_change() {
    for key in [PartKey::Stands, PartKey::Walked] {
        // A later age changes the words and keeps the key.
        for elapsed in [0, 90] {
            assert_eq!(
                change_marks(&withdrawn_at_100(elapsed), without_journey(), key),
                [("changed-withdrawn".to_string(), true)]
            );
            assert_eq!(
                change_marks(&returned_at_100(elapsed), everything_offered(), key),
                [("changed-back".to_string(), true)]
            );
        }
    }
}

#[test]
fn a_kept_return_line_reads_its_age_from_the_kept_moment() {
    let mut project = stands_and_walked_project();
    project.keep_journey_change(Some(&JourneyChange::Back(at(100, "14:05"))));
    project.seen_at = Some(at(220, "14:07"));

    for key in [PartKey::Stands, PartKey::Walked] {
        assert_eq!(
            change_marks(&project, everything_offered(), key),
            [("changed-back".to_string(), true)]
        );
        let line = part_lines(&project_screen(&project, everything_offered()), key)
            .into_iter()
            .find(|line| line.key == "changed-back")
            .expect("the return line is drawn");
        assert!(
            line.text.ends_with(&format!(" · {}", age_in_minutes("2"))),
            "{}",
            line.text
        );
    }
}

/// The keys of the lines that mark a change, nested lines included.
fn marking_keys(lines: &[Line]) -> Vec<String> {
    lines
        .iter()
        .flat_map(|line| {
            let own = line.marks_change.then(|| line.key.clone());
            own.into_iter().chain(marking_keys(&line.lines))
        })
        .collect()
}

#[test]
fn no_other_line_marks_a_change() {
    let mut lost = withdrawn_at_100(5);
    lost.lost_since = Some(at(110, "14:07"));
    let screens = [
        project_screen(&stands_and_walked_project(), everything_offered()),
        project_screen(&running_walk(), everything_offered()),
        project_screen(&lost, Offers::default()),
        project_screen(&withdrawn_at_100(0), without_journey()),
        project_screen(&returned_at_100(0), everything_offered()),
    ];

    for screen in screens {
        for part in &screen.parts {
            assert!(
                marking_keys(&part.lines)
                    .iter()
                    .all(|key| is_change_key(key)),
                "{:?}",
                part.lines
            );
        }
    }
}

#[test]
fn the_return_line_names_stations_and_a_seed_and_claims_none_open_or_picked() {
    let lines = part_lines(
        &project_screen(&returned_at_100(0), everything_offered()),
        PartKey::Stands,
    );
    let text = &lines
        .iter()
        .find(|line| line.key == "changed-back")
        .expect("the return line is drawn")
        .text;

    let words: Vec<String> = text
        .split(|character: char| !character.is_alphanumeric())
        .map(str::to_lowercase)
        .collect();
    let has = |one: &str, many: &str| words.iter().any(|word| word == one || word == many);
    assert!(has("station", "stations"), "{text}");
    assert!(has("seed", "seeds"), "{text}");
    assert!(
        !words
            .iter()
            .any(|word| word.starts_with("open") || word.starts_with("pick")),
        "{text}"
    );
    assert!(text.ends_with(" · just now"), "{text}");
}

/// Only `read_change_step` and `read_walk_states` are listed, as the offers say.
fn listing(change_step: bool, walk_states: bool) -> Offers {
    Offers {
        journey: true,
        change_step,
        walk_states,
    }
}

/// A project whose readings have answered, that held `before` when it opened, then took each of
/// `listings` in turn, and whose lines a publish first showed at `shown` seconds, seen at `seen`.
fn project_that_took(before: Offers, listings: &[Offers], shown: u64, seen: u64) -> OpenProject {
    let mut project = answered(nothing_in_flight(), Vec::new());
    project.reading_changes = ReadingChanges::baseline(before, None);
    for offers in listings {
        project.reading_changes.take(*offers);
    }
    project.reading_changes.stamp(&at(shown, "14:05"));
    project.seen_at = Some(at(seen, "14:06"));
    project
}

fn both_withdrawn(shown: u64, seen: u64) -> OpenProject {
    project_that_took(listing(true, true), &[listing(false, false)], shown, seen)
}

fn all_four_templates() -> [&'static str; 4] {
    [
        words::CHANGE_STEP_WITHDRAWN,
        words::CHANGE_STEP_BACK,
        words::WALK_STATES_WITHDRAWN,
        words::WALK_STATES_BACK,
    ]
}

fn key_text(lines: &[Line], key: &str) -> String {
    lines
        .iter()
        .find(|line| line.key == key)
        .unwrap_or_else(|| panic!("{key} is drawn: {:?}", keys_of(lines)))
        .text
        .clone()
}

#[test]
fn both_readings_withdrawn_draw_each_cannot_be_shown_line_then_its_withdrawal_line() {
    let lines = running_lines_with(&both_withdrawn(10, 10), listing(false, false));
    assert_eq!(
        keys_of(&lines),
        [
            "change",
            "changed-change-step-withdrawn",
            "walks",
            "changed-walk-states-withdrawn"
        ]
    );
    assert_eq!(lines[0].text, words::CHANGE_CANNOT_BE_SHOWN);
    assert_eq!(lines[2].text, words::WALKS_CANNOT_BE_SHOWN);
}

fn running_lines_with(project: &OpenProject, offers: Offers) -> Vec<Line> {
    part_lines(&project_screen(project, offers), PartKey::Running)
}

#[test]
fn a_change_step_return_with_nothing_pending_and_no_walk_draws_the_return_then_nothing_is_running_last()
 {
    let project = project_that_took(
        listing(true, true),
        &[listing(false, true), listing(true, true)],
        10,
        10,
    );
    let lines = running_lines_with(&project, listing(true, true));
    assert_eq!(keys_of(&lines), ["changed-change-step-back", "nothing"]);
    assert_eq!(lines[1].text, words::NOTHING_RUNNING);
}

#[test]
fn each_reading_line_has_its_key_marks_a_change_and_has_no_path_old_or_mark() {
    let cases = [
        (listing(false, true), "changed-change-step-withdrawn"),
        (listing(true, false), "changed-walk-states-withdrawn"),
    ];
    for (then, key) in cases {
        let project = project_that_took(listing(true, true), &[then], 10, 10);
        let lines = running_lines_with(&project, then);
        let line = lines.iter().find(|line| line.key == key).expect(key);
        assert!(line.marks_change, "{key}");
        assert_eq!((&line.path, &line.old, &line.mark), (&None, &None, &None));
        assert!(line.lines.is_empty(), "{key}");
    }
    let backs = [
        (
            [listing(false, true), listing(true, true)],
            "changed-change-step-back",
        ),
        (
            [listing(true, false), listing(true, true)],
            "changed-walk-states-back",
        ),
    ];
    for (listings, key) in backs {
        let project = project_that_took(listing(true, true), &listings, 10, 10);
        let lines = running_lines_with(&project, listing(true, true));
        let line = lines.iter().find(|line| line.key == key).expect(key);
        assert!(line.marks_change, "{key}");
        assert_eq!((&line.path, &line.old, &line.mark), (&None, &None, &None));
        assert!(line.lines.is_empty(), "{key}");
    }
}

#[test]
fn an_age_counts_from_the_first_shown_moment() {
    let project = both_withdrawn(10, 190);
    let lines = running_lines_with(&project, listing(false, false));
    for key in [
        "changed-change-step-withdrawn",
        "changed-walk-states-withdrawn",
    ] {
        assert!(key_text(&lines, key).ends_with(" · 3 min ago"), "{key}");
    }
}

#[test]
fn an_unshown_line_reads_just_now() {
    let mut project = answered(nothing_in_flight(), Vec::new());
    project.reading_changes = ReadingChanges::baseline(listing(true, true), None);
    project.reading_changes.take(listing(false, true));
    project.seen_at = Some(at(500, "14:10"));
    let lines = running_lines_with(&project, listing(false, true));
    assert!(key_text(&lines, "changed-change-step-withdrawn").ends_with(" · just now"));
}

#[test]
fn a_standing_line_is_drawn_while_the_server_is_lost_and_its_age_moves_on() {
    let mut project = both_withdrawn(10, 130);
    let before = running_lines_with(&project, listing(false, false));
    assert!(key_text(&before, "changed-change-step-withdrawn").ends_with(" · 2 min ago"));

    project.lost_since = Some(at(140, "14:07"));
    project.seen_at = Some(at(190, "14:08"));
    let lost = running_lines_with(&project, Offers::default());
    for key in [
        "changed-change-step-withdrawn",
        "changed-walk-states-withdrawn",
    ] {
        assert!(key_text(&lost, key).ends_with(" · 3 min ago"), "{key}");
    }
}

#[test]
fn the_return_line_is_drawn_while_reading_the_journey_stands() {
    let mut project = project();
    project.reading_changes = ReadingChanges::baseline(listing(true, true), None);
    project.reading_changes.take(listing(false, true));
    project.reading_changes.take(listing(true, true));
    let lines = running_lines_with(&project, listing(true, true));
    assert_eq!(keys_of(&lines), ["reading", "changed-change-step-back"]);
}

#[test]
fn no_other_part_draws_a_line_of_either_reading() {
    let project = both_withdrawn(10, 10);
    let screen = project_screen(&project, listing(false, false));
    for part in screen
        .parts
        .iter()
        .filter(|part| part.key != PartKey::Running)
    {
        let keys = keys_of(&part.lines);
        assert!(
            !keys.iter().any(|key| key.starts_with("changed-change-step")
                || key.starts_with("changed-walk-states")),
            "{keys:?}"
        );
    }
}

#[test]
fn the_four_templates_end_with_a_separator_and_the_age_and_no_final_period() {
    for template in all_four_templates() {
        assert!(template.ends_with(" · {age}"), "{template}");
        assert_eq!(template.matches(" · ").count(), 1, "{template}");
        assert!(!template.ends_with('.'), "{template}");
        assert!(template.contains(words::AGE), "{template}");
    }
}

#[test]
fn the_two_withdrawal_lines_differ_and_so_do_the_two_returns() {
    assert_ne!(words::CHANGE_STEP_WITHDRAWN, words::WALK_STATES_WITHDRAWN);
    assert_ne!(words::CHANGE_STEP_BACK, words::WALK_STATES_BACK);
}

fn whole_words(text: &str) -> Vec<String> {
    text.split(|character: char| !character.is_alphanumeric())
        .map(str::to_lowercase)
        .collect()
}

#[test]
fn no_line_holds_a_word_of_change_or_completion() {
    let banned = [
        "new", "updated", "changed", "started", "ended", "finished", "done",
    ];
    for template in all_four_templates() {
        let found = whole_words(template);
        assert!(
            !banned
                .iter()
                .any(|word| found.iter().any(|one| one == word)),
            "{template}"
        );
    }
}

#[test]
fn a_return_line_never_says_shown() {
    for template in [words::CHANGE_STEP_BACK, words::WALK_STATES_BACK] {
        let found = whole_words(template);
        assert!(
            !["show", "shows", "shown"]
                .iter()
                .any(|word| found.iter().any(|one| one == word)),
            "{template}"
        );
    }
}

#[test]
fn a_walks_return_line_stands_after_the_walks_lines_and_before_nothing_is_running() {
    let project = project_that_took(
        listing(true, true),
        &[listing(true, false), listing(true, true)],
        10,
        10,
    );
    let lines = running_lines_with(&project, listing(true, true));
    assert_eq!(keys_of(&lines), ["changed-walk-states-back", "nothing"]);
    assert_eq!(lines[1].text, words::NOTHING_RUNNING);
}

#[test]
fn with_both_readings_drawing_lines_each_return_line_follows_its_own_readings_lines() {
    let mut project = answered(
        change(ChangeStatus::Running, Some("first"), &[("plan", "a")]),
        vec![walk(WalkKind::Walk, WalkCase::Running)],
    );
    project.reading_changes = ReadingChanges::baseline(listing(true, true), None);
    for offers in [listing(false, false), listing(true, true)] {
        project.reading_changes.take(offers);
    }
    let lines = running_lines_with(&project, listing(true, true));
    assert_eq!(
        keys_of(&lines),
        [
            "change",
            "changed-change-step-back",
            "walk-0",
            "changed-walk-states-back"
        ]
    );
}

#[test]
fn no_template_has_a_slot_for_a_name_the_journey_gives_only_the_age() {
    for template in all_four_templates() {
        assert_eq!(template.matches('{').count(), 1, "{template}");
        assert_eq!(template.matches(words::AGE).count(), 1, "{template}");
    }
}
