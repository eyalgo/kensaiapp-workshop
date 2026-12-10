//! The marks of *Where the project stands* and *Walked so far*.

use super::*;

fn seed(stations: &[&str], count: &str) -> Vec<Line> {
    let mut lines: Vec<Line> = stations
        .iter()
        .enumerate()
        .map(|(index, text)| line(&format!("station-{index}"), text))
        .collect();
    lines.push(line("count", count));
    vec![nested("seed", "Picked seed: seed-a.md", lines)]
}

fn no_station() -> Vec<Line> {
    vec![line("no-station", "No station is open.")]
}

fn walked(count: &str) -> Shot {
    shot().with(PartKey::Walked, Source::Journey, vec![line("count", count)])
}

#[test]
fn a_station_that_opens_is_marked_and_the_open_one_is_not_wherever_it_is_inserted() {
    for opened in [["Lantern", "Walk it"], ["Walk it", "Lantern"]] {
        let marked = draw_all(&[
            &stands(open_stations(&["Walk it"])),
            &stands(open_stations(&opened)),
        ]);

        assert_eq!(says(&marked, "Open station: Lantern"), Some(NEW_NOW));
        assert_eq!(says(&marked, "Open station: Walk it"), None);
        assert!(gone_lines(&marked).is_empty());
    }
}

#[test]
fn a_station_inserted_before_a_marked_one_keeps_that_mark_and_its_key() {
    let first = stands(open_stations(&["Walk it"]));
    let second = stands(open_stations(&["Walk it", "Lantern"]));
    let third = stands(open_stations(&["Gate", "Walk it", "Lantern"]));
    let before = draw_all(&[&first, &second]);

    let after = third.draw(&before.after);

    assert_eq!(
        mark_of(&after, "Open station: Lantern"),
        mark_of(&before, "Open station: Lantern")
    );
    assert_eq!(says(&after, "Open station: Gate"), Some(NEW_NOW));
    assert_eq!(says(&after, "Open station: Walk it"), None);
}

#[test]
fn a_ticked_seed_station_and_the_count_are_marked_and_the_seed_line_is_not() {
    let marked = draw_all(&[
        &stands(seed(
            &["Walk it · open · not ticked"],
            "0 of 1 station ticked",
        )),
        &stands(seed(&["Walk it · open · ticked"], "1 of 1 station ticked")),
    ]);

    assert_eq!(says(&marked, "Walk it · open · ticked"), Some(UPDATED_NOW));
    assert_eq!(says(&marked, "1 of 1 station ticked"), Some(UPDATED_NOW));
    assert_eq!(says(&marked, "Picked seed: seed-a.md"), None);
    assert!(gone_lines(&marked).is_empty());
}

#[test]
fn the_open_station_leaving_marks_no_station_open_and_draws_one_gone_line_naming_nothing() {
    let marked = draw_all(&[&stands(open_stations(&["Walk it"])), &stands(no_station())]);

    assert_eq!(says(&marked, "No station is open."), Some(NEW_NOW));
    let gone = gone_lines(&marked);
    assert_eq!(gone.len(), 1);
    assert_eq!(gone[0].text, GONE_NOW);
    assert_eq!(
        keys_in(&marked, PartKey::Stands),
        vec!["no-station", gone[0].key.as_str(), "finish"]
    );
}

#[test]
fn a_station_replacing_no_station_open_is_new_and_the_placeholder_draws_a_gone_line() {
    let marked = draw_all(&[&stands(no_station()), &stands(open_stations(&["Walk it"]))]);

    assert_eq!(says(&marked, "Open station: Walk it"), Some(NEW_NOW));
    assert_eq!(gone_lines(&marked).len(), 1);
}

#[test]
fn the_gone_line_comes_before_the_journey_change_line() {
    let after = shot()
        .with(PartKey::Stands, Source::Journey, no_station())
        .fixed(
            PartKey::Stands,
            line(
                "changed-back",
                "Station and seed details shown again · just now",
            ),
        )
        .fixed(
            PartKey::Stands,
            line("finish", "The finish line can't be shown yet."),
        );

    let marked = draw_all(&[&stands(open_stations(&["Walk it"])), &after]);

    let gone = gone_lines(&marked)[0].key.clone();
    assert_eq!(
        keys_in(&marked, PartKey::Stands),
        vec!["no-station", gone.as_str(), "changed-back", "finish"]
    );
}

#[test]
fn a_changed_trail_count_is_marked() {
    let marked = draw_all(&[&walked("79 stations"), &walked("80 stations")]);

    assert_eq!(says(&marked, "80 stations"), Some(UPDATED_NOW));
}

#[test]
fn a_journey_reading_withdrawn_and_returned_with_the_same_answer_marks_no_line() {
    let read = stands(open_stations(&["Walk it"]));
    let withdrawn = shot().fixed(
        PartKey::Stands,
        line(
            "journey-unavailable",
            "Which stations are open and which seed is picked can't be shown yet.",
        ),
    );

    let while_withdrawn = draw_all(&[&read, &withdrawn]);
    assert_nothing_marked(&while_withdrawn);

    assert_nothing_marked(&read.draw(&while_withdrawn.after));
}
