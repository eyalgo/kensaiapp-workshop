//! The tests of the change line: when a part shows one, how it is keyed, and that no other line marks a change.

use super::*;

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
