//! The tests of the walked part and of the change line's age.

use super::*;

#[test]
fn with_the_reading_offered_walked_shows_the_count_as_before() {
    let lines = walked_lines(&stands_and_walked_project(), everything_offered());
    assert_eq!(keys_of(&lines), ["count", "seeds", "changes"]);
    assert_eq!(
        words_of(&lines),
        [
            "79 stations",
            words::WALKED_SEEDS_CANNOT_BE_SHOWN,
            words::WALKED_CHANGES_CANNOT_BE_SHOWN,
        ]
    );
}

#[test]
fn withdrawn_while_connected_walked_says_the_count_cannot_be_shown_and_keeps_the_other_two_lines() {
    let lines = walked_lines(&stands_and_walked_project(), without_journey());
    assert_eq!(keys_of(&lines), ["count-unavailable", "seeds", "changes"]);
    assert_eq!(
        words_of(&lines),
        [
            words::WALKED_COUNT_CANNOT_BE_SHOWN,
            words::WALKED_SEEDS_CANNOT_BE_SHOWN,
            words::WALKED_CHANGES_CANNOT_BE_SHOWN,
        ]
    );
    let shown = format!("{lines:?}");
    for held in ["79", "0 stations", "1 station"] {
        assert!(!shown.contains(held), "{held} is not shown");
    }
    assert!(!shown.contains(" stations"), "no station count is shown");
    assert!(lines.iter().all(|line| line.old.is_none()));
}

#[test]
fn an_offer_that_came_back_and_is_not_yet_answered_walked_reads_as_withdrawn() {
    let mut project = stands_and_walked_project();
    project.journey_returning = true;
    let lines = walked_lines(&project, everything_offered());
    assert_eq!(keys_of(&lines), ["count-unavailable", "seeds", "changes"]);
    assert_eq!(lines[0].text, words::WALKED_COUNT_CANNOT_BE_SHOWN);
}

#[test]
fn an_offer_that_came_back_and_was_answered_walked_shows_the_count() {
    let mut project = stands_and_walked_project();
    project.journey_returning = false;
    if let Some(journey) = project.journey.value.as_mut() {
        journey.trail_entries = 80;
    }
    let lines = walked_lines(&project, everything_offered());
    assert_eq!(keys_of(&lines), ["count", "seeds", "changes"]);
    assert_eq!(lines[0].text, "80 stations");
}

#[test]
fn lost_after_a_withdrawal_walked_shows_the_held_count_marked_old() {
    let mut project = stands_and_walked_project();
    project.journey_offered = false;
    project.journey.old = true;
    project.lost_since = Some(at(20, "14:06"));
    let lines = walked_lines(&project, Offers::default());
    assert_eq!(keys_of(&lines), ["count", "seeds", "changes"]);
    assert_eq!(lines[0].text, "79 stations");
    assert_eq!(lines[0].old, Some(the_old_mark()));
}

#[test]
fn a_journey_answer_that_failed_its_check_with_nothing_held_says_the_count_cannot_be_shown() {
    let mut project = project();
    project.journey.unusable = true;
    let lines = walked_lines(&project, everything_offered());
    assert_eq!(keys_of(&lines), ["count-unavailable", "seeds", "changes"]);
}

#[test]
fn the_change_line_reads_just_now_at_zero_and_at_fifty_nine_seconds() {
    for elapsed in [0, 59] {
        assert_eq!(
            stands_change_words(elapsed),
            withdrawn_words(words::AGE_JUST_NOW)
        );
    }
}

#[test]
fn the_change_line_counts_whole_minutes_and_never_rounds_up() {
    assert_eq!(
        stands_change_words(60),
        withdrawn_words(&age_in_minutes("1"))
    );
    assert_eq!(
        stands_change_words(3_599),
        withdrawn_words(&age_in_minutes("59"))
    );
}

#[test]
fn the_change_line_counts_whole_hours_and_never_rounds_up() {
    assert_eq!(
        stands_change_words(3_600),
        withdrawn_words(&age_in_hours("1"))
    );
    assert_eq!(
        stands_change_words(86_399),
        withdrawn_words(&age_in_hours("23"))
    );
}

#[test]
fn the_change_line_counts_whole_days() {
    assert_eq!(
        stands_change_words(86_400),
        withdrawn_words(words::AGE_ONE_DAY)
    );
    assert_eq!(
        stands_change_words(172_800),
        withdrawn_words(&age_in_days("2"))
    );
}

#[test]
fn a_change_later_than_the_latest_moment_seen_reads_just_now() {
    let mut project = withdrawn_at_100(0);
    project.seen_at = Some(at(40, "14:04"));
    let lines = part_lines(
        &project_screen(&project, without_journey()),
        PartKey::Stands,
    );
    let changed = lines
        .iter()
        .find(|line| line.key == "changed-withdrawn")
        .unwrap();
    assert_eq!(changed.text, withdrawn_words(words::AGE_JUST_NOW));
}

#[test]
fn with_nothing_seen_after_the_change_the_age_reads_the_changes_own_moment() {
    let mut project = withdrawn_at_100(0);
    project.seen_at = None;
    let lines = part_lines(
        &project_screen(&project, without_journey()),
        PartKey::Stands,
    );
    let changed = lines
        .iter()
        .find(|line| line.key == "changed-withdrawn")
        .unwrap();
    assert_eq!(changed.text, withdrawn_words(words::AGE_JUST_NOW));
}

#[test]
fn a_withdrawal_adds_the_change_line_beside_each_part() {
    let screen = project_screen(&withdrawn_at_100(0), without_journey());
    let stands = part_lines(&screen, PartKey::Stands);
    assert_eq!(
        keys_of(&stands),
        ["journey-unavailable", "changed-withdrawn", "finish"]
    );
    let walked = part_lines(&screen, PartKey::Walked);
    assert_eq!(
        keys_of(&walked),
        ["count-unavailable", "changed-withdrawn", "seeds", "changes"]
    );
    assert_eq!(stands[1].text, withdrawn_words(words::AGE_JUST_NOW));
    assert_eq!(
        walked[1].text,
        words::fill(
            words::WALKED_WITHDRAWN,
            &[(words::AGE, words::AGE_JUST_NOW)]
        )
    );
    for line in [&stands[1], &walked[1]] {
        assert_eq!(line.path, None);
        assert_eq!(line.old, None);
    }
}

#[test]
fn the_same_unanswered_return_keeps_the_withdrawn_words() {
    let mut project = withdrawn_at_100(5);
    project.journey_offered = true;
    project.journey_returning = true;
    let screen = project_screen(&project, everything_offered());
    for (key, template) in [
        (PartKey::Stands, words::STANDS_WITHDRAWN),
        (PartKey::Walked, words::WALKED_WITHDRAWN),
    ] {
        let lines = part_lines(&screen, key);
        let changed = lines
            .iter()
            .find(|line| line.key == "changed-withdrawn")
            .unwrap();
        assert_eq!(
            changed.text,
            words::fill(template, &[(words::AGE, words::AGE_JUST_NOW)])
        );
    }
}

// CP-110, CP-112 and CP-439, Examples 1 to 3, 9 and 10, driven through the open project's own
// state changes rather than set by hand: withdrawn at 100 s, offered again three minutes later,
// and answered one second after that with two open stations and 80 trail entries.
#[test]
fn a_withdrawal_then_a_return_answered_with_two_open_stations_draws_both_parts_from_that_answer() {
    let mut project = stands_and_walked_project();
    project.see_offers(false, &at(100, "14:05"));
    let withdrawn = project_screen(&project, without_journey());
    assert_eq!(
        keys_of(&part_lines(&withdrawn, PartKey::Stands)),
        ["journey-unavailable", "changed-withdrawn", "finish"]
    );
    assert_eq!(
        keys_of(&part_lines(&withdrawn, PartKey::Walked)),
        ["count-unavailable", "changed-withdrawn", "seeds", "changes"]
    );

    project.see_offers(true, &at(280, "14:08"));
    let offered_again = project_screen(&project, everything_offered());
    assert_eq!(
        keys_of(&part_lines(&offered_again, PartKey::Stands)),
        ["journey-unavailable", "changed-withdrawn", "finish"],
        "nothing held from before the withdrawal is drawn until the answer lands"
    );
    assert_eq!(
        change_text(&offered_again, PartKey::Stands),
        Some(withdrawn_words(&age_in_minutes("3")))
    );

    let answer = crate::domain::Answer::Read {
        generation: crate::domain::Generation(1),
        value: Journey {
            seed: picked(Some(SEED), vec![seed_station("Look", false, "/p/look.md")]),
            trail_entries: 80,
            open_stations: vec![
                station("Look", "/p/look.md", None),
                station("Read", "/p/read.md", None),
            ],
        },
    };
    let arrival = crate::domain::Arrival {
        open_serial: project.open_serial,
        core_generation: crate::domain::Generation(1),
    };
    project.apply_journey(&answer, arrival, &at(281, "14:08"));
    let back = project_screen(&project, everything_offered());
    let stands = part_lines(&back, PartKey::Stands);
    assert_eq!(
        keys_of(&stands),
        ["open-0", "open-1", "seed", "changed-back", "finish"]
    );
    assert_eq!(stands[0].path.as_deref(), Some("/p/look.md"));
    assert_eq!(stands[1].path.as_deref(), Some("/p/read.md"));
    assert!(stands.iter().all(|line| line.old.is_none()));
    assert_eq!(
        stands[3].text,
        words::fill(words::STANDS_BACK, &[(words::AGE, words::AGE_JUST_NOW)])
    );
    let walked = part_lines(&back, PartKey::Walked);
    assert_eq!(
        keys_of(&walked),
        ["count", "changed-back", "seeds", "changes"]
    );
    assert_eq!(walked[0].text, "80 stations");
    assert_eq!(
        walked[1].text,
        words::fill(words::WALKED_BACK, &[(words::AGE, words::AGE_JUST_NOW)])
    );
}

#[test]
fn a_return_replaces_the_words_under_its_own_key() {
    let screen = project_screen(&returned_at_100(90), everything_offered());
    let stands = part_lines(&screen, PartKey::Stands);
    assert_eq!(
        keys_of(&stands),
        ["open-0", "seed", "changed-back", "finish"]
    );
    assert_eq!(
        stands[2].text,
        words::fill(words::STANDS_BACK, &[(words::AGE, &age_in_minutes("1"))])
    );
    let walked = part_lines(&screen, PartKey::Walked);
    assert_eq!(
        keys_of(&walked),
        ["count", "changed-back", "seeds", "changes"]
    );
    assert_eq!(
        walked[1].text,
        words::fill(words::WALKED_BACK, &[(words::AGE, &age_in_minutes("1"))])
    );
}
