//! The tests of the where-it-stands part: stations, the picked seed, and the reading withdrawn and returned.

use super::*;

#[test]
fn an_open_station_shows_its_name_its_path_and_its_reached_when_as_given() {
    let reached = "When <b>done</b> & more\n  lines";
    let project = journey_with(
        vec![station("specs", "/p/specs.md", Some(reached))],
        SeedState::NotPicked,
    );
    let lines = stands_lines(&project);
    assert_eq!(lines[0].text, "Open station: specs");
    assert_eq!(lines[0].path.as_deref(), Some("/p/specs.md"));
    assert_eq!(
        words_of(&lines[0].lines),
        [format!("Reached when: {reached}")]
    );
}

#[test]
fn an_open_station_with_a_null_reached_when_says_it_has_none() {
    let project = journey_with(
        vec![station("specs", "/p/specs.md", None)],
        SeedState::NotPicked,
    );
    let lines = stands_lines(&project);
    assert_eq!(words_of(&lines[0].lines), [words::NO_REACHED_WHEN]);
}

#[test]
fn a_picked_seed_with_five_stations_two_ticked_the_third_open_shows_two_of_five_and_marks_the_third_open()
 {
    let stations = vec![
        seed_station("one", true, "/p/one.md"),
        seed_station("two", true, "/p/two.md"),
        seed_station("three", false, "/p/three.md"),
        seed_station("four", false, "/p/four.md"),
        seed_station("five", false, "/p/five.md"),
    ];
    let project = journey_with(
        vec![station("three", "/p/three.md", None)],
        picked(Some(SEED), stations),
    );
    let lines = stands_lines(&project);
    let seed = lines
        .iter()
        .find(|line| line.key == "seed")
        .expect("the seed line");
    assert_eq!(
        words_of(&seed.lines),
        [
            "one · ticked",
            "two · ticked",
            "three · open · not ticked",
            "four · not ticked",
            "five · not ticked",
            "2 of 5 stations ticked",
        ]
    );
}

fn seed_line_for(path: &str) -> Line {
    let project = journey_with(vec![], picked(Some(path), vec![]));
    stands_lines(&project)
        .into_iter()
        .find(|line| line.key == "seed")
        .expect("the seed line")
}

#[test]
fn a_seed_is_named_from_its_path_with_the_md_ending_dropped() {
    let seed = seed_line_for(SEED);
    assert_eq!(seed.text, "Picked seed: seed-a");
    assert_eq!(seed.path.as_deref(), Some(SEED));
}

#[test]
fn a_seed_held_as_a_folder_is_named_by_the_folder() {
    let path = "/work/inst/journeys/tracker18/2026-12-08_open-a-project/seed.md";
    let seed = seed_line_for(path);
    assert_eq!(seed.text, "Picked seed: 2026-12-08_open-a-project");
    assert_eq!(seed.path.as_deref(), Some(path));
}

#[test]
fn a_trailing_slash_is_skipped_when_a_seed_is_named() {
    let seed = seed_line_for("/p/2026-12-08_one/seed.md/");
    assert_eq!(seed.text, "Picked seed: 2026-12-08_one");
}

#[test]
fn a_seed_md_with_no_folder_before_it_keeps_its_whole_name() {
    assert_eq!(seed_line_for("seed.md").text, "Picked seed: seed.md");
    assert_eq!(seed_line_for("/seed.md").text, "Picked seed: seed.md");
}

#[test]
fn a_seed_name_that_is_not_a_markdown_ending_is_kept_as_given() {
    assert_eq!(seed_line_for("/p/notes.txt").text, "Picked seed: notes.txt");
    assert_eq!(seed_line_for("/p/.md").text, "Picked seed: .md");
}

#[test]
fn a_seed_name_keeps_its_case_spaces_and_language_as_given() {
    assert_eq!(
        seed_line_for("/p/Mi Semilla ñ.MD/seed.md").text,
        "Picked seed: Mi Semilla ñ.MD"
    );
    assert_eq!(
        seed_line_for("/p/Two Words.md").text,
        "Picked seed: Two Words"
    );
}

#[test]
fn a_seed_folder_whose_name_ends_in_md_keeps_its_whole_name() {
    assert_eq!(
        seed_line_for("/p/notes.md/seed.md").text,
        "Picked seed: notes.md"
    );
}

#[test]
fn only_a_file_named_exactly_seed_md_is_named_by_its_folder() {
    assert_eq!(seed_line_for("/p/one/Seed.md").text, "Picked seed: Seed");
    assert_eq!(
        seed_line_for("/p/one/my-seed.md").text,
        "Picked seed: my-seed"
    );
}

#[test]
fn a_seed_station_whose_path_matches_no_open_station_is_not_marked() {
    let project = journey_with(
        vec![station("other", "/p/other.md", None)],
        picked(Some(SEED), vec![seed_station("one", false, "/p/one.md")]),
    );
    let lines = stands_lines(&project);
    let seed = lines
        .iter()
        .find(|line| line.key == "seed")
        .expect("the seed line");
    assert_eq!(seed.lines[0].text, "one · not ticked");
}

#[test]
fn a_picked_seed_with_a_null_path_says_its_name_cannot_be_shown_and_lists_its_stations() {
    let project = journey_with(
        vec![],
        picked(None, vec![seed_station("one", true, "/p/one.md")]),
    );
    let lines = stands_lines(&project);
    let seed = lines
        .iter()
        .find(|line| line.key == "seed")
        .expect("the seed line");
    assert_eq!(seed.text, words::SEED_NO_NAME);
    assert_eq!(seed.path, None, "no path, so nothing to copy");
    assert_eq!(
        words_of(&seed.lines),
        ["one · ticked", "1 of 1 station ticked"]
    );
}

#[test]
fn no_open_station_and_no_picked_seed_say_so_and_the_finish_line_cannot_be_shown_yet() {
    let project = journey_with(vec![], SeedState::NotPicked);
    assert_eq!(
        words_of(&stands_lines(&project)),
        [
            words::NO_STATION_OPEN,
            words::NO_SEED_PICKED,
            words::FINISH_LINE_CANNOT_BE_SHOWN,
        ]
    );
}

#[test]
fn a_picked_seed_with_no_stations_says_so_and_shows_no_count() {
    let project = journey_with(vec![], picked(Some(SEED), vec![]));
    let lines = stands_lines(&project);
    let seed = lines
        .iter()
        .find(|line| line.key == "seed")
        .expect("the seed line");
    assert_eq!(words_of(&seed.lines), [words::SEED_NO_STATIONS]);
}

#[test]
fn each_path_the_part_shows_carries_its_copy_target() {
    let project = journey_with(
        vec![
            station("a", "/p/a.md", None),
            station("b", "/p/b.md", Some("x")),
        ],
        picked(Some(SEED), vec![seed_station("one", false, "/p/one.md")]),
    );
    let lines = stands_lines(&project);
    let paths: Vec<Option<&str>> = lines.iter().map(|line| line.path.as_deref()).collect();
    assert_eq!(paths, [Some("/p/a.md"), Some("/p/b.md"), Some(SEED), None]);
}

#[test]
fn with_the_reading_offered_the_stands_part_reads_as_before() {
    let lines = part_lines(
        &project_screen(&stands_and_walked_project(), everything_offered()),
        PartKey::Stands,
    );
    assert_eq!(keys_of(&lines), ["open-0", "seed", "finish"]);
    assert_eq!(lines[0].text, "Open station: Look");
    assert_eq!(
        words_of(&lines[0].lines),
        ["Reached when: the look is done"]
    );
    assert_eq!(lines[1].text, "Picked seed: seed-a");
    assert_eq!(lines[2].text, words::FINISH_LINE_CANNOT_BE_SHOWN);
}

#[test]
fn withdrawn_while_connected_the_stands_part_says_it_cannot_be_shown_and_draws_nothing_held() {
    let lines = part_lines(
        &project_screen(&stands_and_walked_project(), without_journey()),
        PartKey::Stands,
    );
    assert_eq!(keys_of(&lines), ["journey-unavailable", "finish"]);
    assert_eq!(lines[0].text, words::STANDS_CANNOT_BE_SHOWN);
    assert_eq!(lines[1].text, words::FINISH_LINE_CANNOT_BE_SHOWN);
    let shown = format!("{lines:?}");
    for held in [
        "Look",
        "look.md",
        "seed-a",
        words::NO_STATION_OPEN,
        words::NO_SEED_PICKED,
    ] {
        assert!(!shown.contains(held), "{held} is not shown");
    }
    for line in &lines {
        assert_eq!(line.old, None);
        assert_eq!(line.path, None);
        assert!(line.lines.is_empty());
    }
}

#[test]
fn an_offer_that_came_back_and_is_not_yet_answered_reads_as_withdrawn() {
    let mut project = stands_and_walked_project();
    project.journey_returning = true;
    let lines = part_lines(&screen_of(&project), PartKey::Stands);
    assert_eq!(keys_of(&lines), ["journey-unavailable", "finish"]);
    assert_eq!(lines[0].text, words::STANDS_CANNOT_BE_SHOWN);
}

#[test]
fn an_offer_that_came_back_and_was_answered_draws_the_reading() {
    let project = stands_and_walked_project();
    assert!(!project.journey_returning);
    let lines = part_lines(&screen_of(&project), PartKey::Stands);
    assert_eq!(lines[0].text, "Open station: Look");
    assert!(!keys_of(&lines).contains(&"journey-unavailable"));
}

#[test]
fn lost_after_a_withdrawal_keeps_the_held_reading_marked_old() {
    let mut project = stands_and_walked_project();
    project.journey_offered = false;
    project.journey.old = true;
    project.lost_since = Some(at(20, "14:06"));
    let lines = part_lines(
        &project_screen(&project, Offers::default()),
        PartKey::Stands,
    );
    assert_eq!(lines[0].text, "Open station: Look");
    assert_eq!(lines[0].old, Some(the_old_mark()));
    assert_eq!(lines[1].old, Some(the_old_mark()));
    assert!(!keys_of(&lines).contains(&"journey-unavailable"));
}

#[test]
fn an_unusable_answer_while_offered_keeps_the_previous_value_marked_old() {
    let mut project = stands_and_walked_project();
    project.journey.old = true;
    project.journey.unusable = true;
    let lines = part_lines(&screen_of(&project), PartKey::Stands);
    assert_eq!(lines[0].text, "Open station: Look");
    assert_eq!(lines[0].old, Some(the_old_mark()));
}

#[test]
fn a_journey_answer_that_failed_its_check_with_nothing_held_says_it_cannot_be_shown() {
    let mut project = project();
    project.journey.unusable = true;
    let lines = part_lines(&screen_of(&project), PartKey::Stands);
    assert_eq!(keys_of(&lines), ["journey-unavailable", "finish"]);
}

#[test]
fn the_unavailable_line_stands_where_the_first_open_station_stood() {
    let project = stands_and_walked_project();
    let offered = part_lines(&screen_of(&project), PartKey::Stands);
    let withdrawn = part_lines(
        &project_screen(&project, without_journey()),
        PartKey::Stands,
    );
    let first_open = offered.iter().position(|line| line.key == "open-0");
    let unavailable = withdrawn
        .iter()
        .position(|line| line.key == "journey-unavailable");
    assert_eq!(first_open, Some(0));
    assert_eq!(unavailable, first_open);
}

#[test]
fn the_header_the_title_and_the_change_read_the_same_whether_or_not_the_journey_is_offered() {
    let mut project = stands_and_walked_project();
    project.change_step = held(
        change(ChangeStatus::Running, Some("k"), &[("plan", "r1")]),
        10,
        "14:05",
    );
    project.walk_states = held(
        walks(vec![walk(WalkKind::Walk, WalkCase::Running)]),
        10,
        "14:05",
    );
    let offered = project_screen(&project, everything_offered());
    let withdrawn = project_screen(&project, without_journey());
    assert_eq!(offered.title, withdrawn.title);
    assert_eq!(offered.state, withdrawn.state);
    assert_eq!(offered.old, withdrawn.old);
    assert_eq!(offered.lost, withdrawn.lost);
    assert_eq!(offered.reading_again, withdrawn.reading_again);
    let change_of = |screen: &ProjectScreen| {
        all_part_lines(screen, PartKey::Stands)
            .into_iter()
            .find(|line| line.key == "change")
    };
    assert!(change_of(&offered).is_some());
    assert_eq!(change_of(&offered), change_of(&withdrawn));
}
