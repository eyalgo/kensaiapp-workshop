//! The header's mark, and when a mark is drawn, kept or ended.

use super::*;

const RUNNING: &str = "Walk running";
const CANNOT: &str = "State cannot be shown yet";

fn header(words: &str) -> Shot {
    shot().state(words)
}

fn state_text(marked: &Marked) -> Option<&str> {
    marked.state_mark.as_ref().map(|mark| mark.text.as_str())
}

fn plan() -> Shot {
    running_change("first", &["plan"])
}

fn review() -> Shot {
    running_change("first", &["plan", "review"])
}

#[test]
fn walks_going_from_running_to_none_mark_the_header() {
    let marked = draw_all(&[&header(RUNNING), &header(CANNOT)]);

    assert_eq!(state_text(&marked), Some(UPDATED_NOW));
}

#[test]
fn header_words_not_from_an_answer_draw_no_header_mark() {
    let changed = draw_all(&[&header(RUNNING), &header(CANNOT)]);

    let withdrawn = shot().draw(&changed.after);
    assert_eq!(withdrawn.state_mark, None);

    let back = header(CANNOT).draw(&withdrawn.after);
    assert_eq!(back.state_mark, changed.state_mark);
}

#[test]
fn an_older_mark_keeps_its_key_and_reads_its_age() {
    let marked = draw_all(&[&plan(), &review()]);

    let later = review().at(220).draw(&marked.after);

    assert_eq!(says(&later, "Step: review"), Some("New · 2 min ago"));
    assert_eq!(
        mark_of(&later, "Step: review").map(|mark| &mark.key),
        mark_of(&marked, "Step: review").map(|mark| &mark.key)
    );
}

#[test]
fn a_line_that_changes_again_gets_a_new_key_at_just_now_and_no_gone_line() {
    let first = draw_all(&[&plan(), &review()]);
    let close = running_change("first", &["plan", "close"]).at(400);

    let again = close.draw(&first.after);

    assert_eq!(says(&again, "Step: close"), Some(UPDATED_NOW));
    assert_ne!(
        mark_of(&again, "Step: close").map(|mark| &mark.key),
        mark_of(&first, "Step: review").map(|mark| &mark.key)
    );
    assert!(gone_lines(&again).is_empty());
}

#[test]
fn drawing_again_against_the_returned_ledger_changes_nothing() {
    let marked = draw_all(&[&plan().state(RUNNING), &review().state(CANNOT)]);

    let again = review().state(CANNOT).draw(&marked.after);

    assert_eq!(again.parts, marked.parts);
    assert_eq!(again.state_mark, marked.state_mark);
    assert_eq!(again.after, marked.after);
}

#[test]
fn another_project_or_instance_starts_with_no_mark_and_so_does_switching_back() {
    let marked = draw_all(&[&plan().state(RUNNING), &review().state(CANNOT)]);
    for other in [
        review().state(RUNNING).project("other"),
        review().state(RUNNING).instance("/work/second"),
    ] {
        let switched = other.draw(&marked.after);
        assert_nothing_marked(&switched);

        assert_nothing_marked(&review().state(CANNOT).draw(&switched.after));
    }
}

#[test]
fn a_switch_while_lost_still_drops_the_old_projects_marks() {
    let marked = draw_all(&[&plan(), &review()]);

    let switched = review().project("other").lost().draw(&marked.after);

    assert_nothing_marked(&switched);
    assert_ne!(switched.after, marked.after);
    assert_nothing_marked(&review().draw(&switched.after));
}

#[test]
fn the_same_project_keeps_every_mark_with_its_first_moment_and_compares_with_the_last_drawn() {
    let marked = draw_all(&[&plan(), &review()]);

    let reopened = review().at(160).draw(&marked.after);
    assert_eq!(says(&reopened, "Step: review"), Some("New · 1 min ago"));

    let next = running_change("first", &["plan", "close"])
        .at(170)
        .draw(&reopened.after);
    assert_eq!(says(&next, "Step: close"), Some(UPDATED_NOW));
}

#[test]
fn while_lost_nothing_is_marked_and_the_ledger_does_not_move() {
    let marked = draw_all(&[&plan().state(RUNNING), &review().state(CANNOT)]);

    let lost = running_change("first", &[])
        .state(RUNNING)
        .lost()
        .draw(&marked.after);

    assert_nothing_marked(&lost);
    assert_eq!(lost.after, marked.after);
}

#[test]
fn back_from_lost_with_the_same_answers_each_standing_mark_is_drawn_again_with_its_age() {
    let marked = draw_all(&[&plan().state(RUNNING), &review().state(CANNOT)]);
    let lost = review().state(CANNOT).lost().at(130).draw(&marked.after);
    assert_nothing_marked(&lost);

    let back = review().state(CANNOT).at(220).draw(&lost.after);

    assert_eq!(mark_texts(&back), vec!["New · 2 min ago"]);
    assert_eq!(
        mark_of(&back, "Step: review").map(|mark| &mark.key),
        mark_of(&marked, "Step: review").map(|mark| &mark.key)
    );
    assert_eq!(state_text(&back), Some("Updated · 2 min ago"));
    assert_eq!(
        back.state_mark.as_ref().map(|mark| &mark.key),
        marked.state_mark.as_ref().map(|mark| &mark.key)
    );
    assert!(gone_lines(&back).is_empty());
}

#[test]
fn back_from_lost_a_changed_step_is_marked_at_just_now() {
    let before = draw_all(&[&plan(), &plan().lost()]);

    let back = running_change("first", &["close"])
        .at(500)
        .draw(&before.after);

    assert_eq!(says(&back, "Step: close"), Some(UPDATED_NOW));
}

#[test]
fn a_part_draws_one_gone_line_and_a_later_removal_replaces_it() {
    let three = stands(open_stations(&["One", "Two", "Three"]));
    let two = stands(open_stations(&["One", "Two"]));
    let one = stands(open_stations(&["One"])).at(400);
    let first = draw_all(&[&three, &two]);

    let second = one.draw(&first.after);

    let gone = gone_lines(&second);
    assert_eq!(gone.len(), 1);
    assert_eq!(gone[0].text, GONE_NOW);
    assert_ne!(gone[0].key, gone_lines(&first)[0].key);
}

#[test]
fn a_mark_on_a_reading_not_drawn_is_hidden_and_returns_with_its_first_moment() {
    let marked = draw_all(&[
        &stands(open_stations(&["One", "Two"])),
        &stands(open_stations(&["Three"])),
    ]);
    assert_eq!(gone_lines(&marked).len(), 1);

    let hidden = shot()
        .fixed(
            PartKey::Stands,
            line("finish", "The finish line can't be shown yet."),
        )
        .draw(&marked.after);
    assert_nothing_marked(&hidden);

    let back = stands(open_stations(&["Three"]))
        .at(220)
        .draw(&hidden.after);
    assert_eq!(
        says(&back, "Open station: Three"),
        Some("Updated · 2 min ago")
    );
    assert_eq!(gone_lines(&back)[0].key, gone_lines(&marked)[0].key);
    assert_eq!(
        gone_lines(&back)[0].text,
        "Something shown here before is no longer given · 2 min ago"
    );
}

#[test]
fn every_mark_is_a_template_filled_with_an_age_alone() {
    let marked = draw_all(&[
        &stands(open_stations(&["Lantern", "Bridge"])).state(RUNNING),
        &stands(
            open_stations(&["Gate"])
                .into_iter()
                .chain([line("seed", "Picked seed: a.md")])
                .collect(),
        )
        .state(CANNOT),
    ]);

    let mut shown: Vec<&str> = mark_texts(&marked);
    shown.extend(gone_lines(&marked).iter().map(|line| line.text.as_str()));
    shown.extend(state_text(&marked));

    assert_eq!(shown, vec![UPDATED_NOW, NEW_NOW, GONE_NOW, UPDATED_NOW]);
}

#[test]
fn each_mark_template_ends_with_the_age_and_no_period() {
    for template in [
        words::MARK_NEW,
        words::MARK_CHANGED,
        words::STATE_MARK,
        words::PART_GONE,
    ] {
        assert!(template.ends_with(" · {age}"), "{template}");
    }
}

#[test]
fn a_journey_update_keeps_the_running_removal_stamp_with_its_original_age() {
    let (removed, station) = two_stamps();
    let gone = gone_following(&station, "change");
    assert_eq!(gone.key, gone_following(&removed, "change").key);
    assert_eq!(
        gone.text,
        "Something shown here before is no longer given · 2 min ago"
    );
    assert_eq!(says(&station, "Open station: Two"), Some(NEW_NOW));
    assert_eq!(says(&station, "Step: plan"), None);
    assert_eq!(says(&station, "Change in flight: first"), None);
}

#[test]
fn a_running_update_keeps_the_stations_standing_stamp_with_its_original_age() {
    let (removed, station) = two_stamps();
    let changed = independent(&["close"], &["One", "Two"], 460).draw(&station.after);
    assert_eq!(
        gone_following(&changed, "change").key,
        gone_following(&removed, "change").key
    );
    assert_eq!(
        gone_following(&changed, "change").text,
        "Something shown here before is no longer given · 5 min ago"
    );
    let before = mark_of(&station, "Open station: Two").unwrap();
    let after = mark_of(&changed, "Open station: Two").unwrap();
    assert_eq!(after.key, before.key);
    assert_eq!(after.text, "New · 3 min ago");
    let step = mark_of(&changed, "Step: close").unwrap();
    assert_eq!(step.text, UPDATED_NOW);
    assert_ne!(step.key, before.key);
    assert_eq!(mark_texts(&changed), vec![UPDATED_NOW, "New · 3 min ago"]);
}

#[test]
fn only_another_removal_of_the_same_reading_replaces_that_readings_removal_stamp() {
    let (_, station) = two_stamps();
    let removed = independent(&[], &["One", "Two"], 400).draw(&station.after);
    assert_ne!(
        gone_following(&removed, "change").key,
        gone_following(&station, "change").key
    );
    assert_eq!(gone_following(&removed, "change").text, GONE_NOW);
    let journey = independent(&[], &["Two"], 520).draw(&removed.after);
    assert_eq!(
        gone_following(&journey, "change").key,
        gone_following(&removed, "change").key
    );
    assert_eq!(
        gone_following(&journey, "change").text,
        "Something shown here before is no longer given · 2 min ago"
    );
    let gone = gone_following(&journey, "open-");
    assert_eq!(gone.text, GONE_NOW);
    assert_eq!(
        keys_in(&journey, PartKey::Stands),
        vec![
            "change",
            gone_following(&journey, "change").key.as_str(),
            "open-0",
            &gone.key,
            "journey-back",
            "finish"
        ]
    );
    assert_eq!(
        mark_of(&journey, "Open station: Two").unwrap().key,
        mark_of(&station, "Open station: Two").unwrap().key
    );
}

#[test]
fn empty_absent_and_unchanged_returning_groups_keep_independent_stamp_lifetimes() {
    let (_, station) = two_stamps();
    let empty = shot()
        .with(
            PartKey::Stands,
            Source::ChangeStep,
            vec![line("change", "No change is in flight.")],
        )
        .with(
            PartKey::Stands,
            Source::Journey,
            open_stations(&["One", "Two"]),
        )
        .at(400)
        .draw(&station.after);
    let again = shot()
        .with(
            PartKey::Stands,
            Source::ChangeStep,
            vec![line("change", "No change is in flight.")],
        )
        .at(460)
        .draw(&empty.after);
    assert_eq!(
        gone_following(&again, "change").key,
        gone_following(&empty, "change").key
    );
    assert_eq!(
        gone_following(&again, "change").text,
        "Something shown here before is no longer given · 1 min ago"
    );
    let absent = shot().at(520).draw(&again.after);
    assert_nothing_marked(&absent);
    assert_eq!(absent.after, again.after);
    let returned = shot()
        .with(
            PartKey::Stands,
            Source::ChangeStep,
            vec![line("change", "No change is in flight.")],
        )
        .with(
            PartKey::Stands,
            Source::Journey,
            open_stations(&["One", "Two"]),
        )
        .at(580)
        .draw(&absent.after);
    assert_eq!(
        gone_following(&returned, "change").key,
        gone_following(&empty, "change").key
    );
    assert_eq!(
        gone_following(&returned, "change").text,
        "Something shown here before is no longer given · 3 min ago"
    );
    let mark = mark_of(&returned, "Open station: Two").unwrap();
    assert_eq!(
        mark.key,
        mark_of(&station, "Open station: Two").unwrap().key
    );
    assert_eq!(mark.text, "New · 5 min ago");
}

#[test]
fn drawing_the_merged_memory_again_is_idempotent() {
    let (_, station) = two_stamps();
    let shot = independent(&["close"], &["One", "Two"], 460).state(CANNOT);
    let changed = shot.draw(&station.after);
    let again = shot.draw(&changed.after);
    assert_eq!(again, changed);
    assert_eq!(
        gone_following(&again, "change").text,
        "Something shown here before is no longer given · 5 min ago"
    );
    assert_eq!(says(&again, "Open station: Two"), Some("New · 3 min ago"));
}

#[test]
fn recovery_keeps_the_removal_and_station_marks_at_their_independent_ages() {
    let (removed, station) = two_stamps();
    let lost = independent(&["plan"], &["One", "Two"], 400)
        .lost()
        .draw(&station.after);
    assert_nothing_marked(&lost);
    assert_eq!(lost.after, station.after);

    let recovered = independent(&["plan"], &["One", "Two"], 460).draw(&lost.after);
    let gone = gone_following(&recovered, "change");
    assert_eq!(gone.key, gone_following(&removed, "change").key);
    assert_eq!(
        gone.text,
        "Something shown here before is no longer given · 5 min ago"
    );
    let standing = mark_of(&recovered, "Open station: Two").unwrap();
    assert_eq!(
        standing.key,
        mark_of(&station, "Open station: Two").unwrap().key
    );
    assert_eq!(standing.text, "New · 3 min ago");
    assert_eq!(mark_texts(&recovered), vec!["New · 3 min ago"]);
    assert_eq!(says(&recovered, "Step: plan"), None);
}

fn withdrawn_at(seconds: u64) -> Shot {
    shot()
        .not_given(CANNOT)
        .walks(ReadingChange::Withdrawn, 1)
        .at(seconds)
}

fn withdrawal_words(age: &str) -> String {
    words::HEADER_MARK_WITHDRAWN.replace(words::AGE, age)
}

#[test]
fn a_withdrawal_mark_key_is_first_given_once_and_ages_with_the_same_key() {
    let before = header(RUNNING).at(100).draw(&ChangeMarks::default());

    let given = withdrawn_at(110).draw(&before.after);
    let key = given
        .state_mark
        .as_ref()
        .expect("the withdrawal mark")
        .key
        .clone();
    let later = withdrawn_at(300).draw(&given.after);

    assert_eq!(
        state_text(&given),
        Some(withdrawal_words("just now").as_str())
    );
    assert_eq!(given.first_given, vec![key.clone()]);
    assert_eq!(
        state_text(&later),
        Some(withdrawal_words("3 min ago").as_str())
    );
    assert_eq!(later.state_mark.as_ref().map(|mark| &mark.key), Some(&key));
    assert!(later.first_given.is_empty());
}

#[test]
fn a_lost_drawing_draws_no_header_mark_and_leaves_the_ledger_as_it_was() {
    let given = withdrawn_at(110).draw(&header(RUNNING).draw(&ChangeMarks::default()).after);

    let lost = withdrawn_at(150).lost().draw(&given.after);

    assert_eq!(lost.state_mark, None);
    assert!(lost.first_given.is_empty());
    assert_eq!(lost.after, given.after);
}

#[test]
fn the_first_drawing_after_a_loss_draws_the_standing_mark_again_with_its_key_and_older_age() {
    let given = withdrawn_at(110).draw(&header(RUNNING).draw(&ChangeMarks::default()).after);
    let lost = withdrawn_at(150).lost().draw(&given.after);

    let again = withdrawn_at(250).draw(&lost.after);

    assert_eq!(
        state_text(&again),
        Some(withdrawal_words("2 min ago").as_str())
    );
    assert_eq!(
        again.state_mark.as_ref().map(|mark| &mark.key),
        given.state_mark.as_ref().map(|mark| &mark.key)
    );
    assert!(again.first_given.is_empty());
}

#[test]
fn a_withdrawal_first_seen_after_a_lost_drawing_gives_its_mark_at_just_now() {
    let before = header(RUNNING).draw(&ChangeMarks::default());
    let lost = shot().not_given(CANNOT).at(150).lost().draw(&before.after);

    let seen = withdrawn_at(300).draw(&lost.after);

    assert_eq!(
        state_text(&seen),
        Some(withdrawal_words("just now").as_str())
    );
    assert_eq!(seen.first_given.len(), 1);
}

#[test]
fn another_project_or_instance_draws_no_header_mark_and_switching_back_draws_none() {
    let given = withdrawn_at(110).draw(&header(RUNNING).draw(&ChangeMarks::default()).after);
    for other in [
        shot().not_given(CANNOT).project("other"),
        shot().not_given(CANNOT).instance("/work/second"),
    ] {
        let switched = other.draw(&given.after);
        assert_eq!(switched.state_mark, None);

        let back = shot().not_given(CANNOT).draw(&switched.after);
        assert_eq!(back.state_mark, None);
    }
}
