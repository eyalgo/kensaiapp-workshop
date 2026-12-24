//! The header's marks across ticks, openings, screens and a lost server (CP-592 to CP-595, CP-601).

use super::*;

const RUNNING: &str = "Walk running";
const CANNOT: &str = "State cannot be shown yet";

/// The published header: its state words, its title and its mark.
fn header_of(desk: &Desk) -> (String, String, Option<Mark>) {
    let view = desk.wait_for_view(None);
    let Body::ProjectView {
        state, state_mark, ..
    } = view.body
    else {
        panic!("expected the project view");
    };
    (state, view.title, state_mark)
}

fn mark_of_header(desk: &Desk) -> Option<Mark> {
    header_of(desk).2
}

/// The published header's words, the title and the old mark.
fn words_title_and_old(desk: &Desk) -> (String, String, Option<String>) {
    let (state, title, _) = header_of(desk);
    let Body::ProjectView { old, .. } = desk.wait_for_view(None).body else {
        panic!("expected the project view");
    };
    (state, title, old)
}

/// The header and the title of a project whose state cannot be shown, while its server answers.
fn cannot_be_shown() -> (String, String, Option<String>) {
    let title = "tracker18 — State cannot be shown yet";
    (CANNOT.into(), title.into(), None)
}

/// The same, once the server is lost.
fn cannot_be_shown_and_old() -> (String, String, Option<String>) {
    let title = "tracker18 — State cannot be shown yet · Old";
    (CANNOT.into(), title.into(), Some("Old".into()))
}

fn aged(template: &str, age: &str) -> String {
    template.replace(words::AGE, age)
}

fn tick_at(script: &Script, desk: &Desk, seconds: u64) {
    script.time_is(seconds);
    desk.follow_once();
}

/// A desk showing the project over a scripted server that may be lost; each loss is logged.
fn showing_a_server_that_may_be_lost(script: &Script) -> Desk {
    let mut mocks = serving(script);
    mocks.log.expect_failure().return_const(());
    showing_with(mocks)
}

/// A desk whose walk is running, then whose server stops listing `read_walk_states` at 20 s.
fn withdrawn_at_20(script: &Script) -> Desk {
    script.walking.store(true, Ordering::SeqCst);
    let desk = showing_a_server_that_may_be_lost(script);
    script.walk_states_listed.store(false, Ordering::SeqCst);
    tick_at(script, &desk, 20);
    desk
}

#[test]
fn a_walks_withdrawal_marks_the_header_beside_the_cannot_be_shown_words() {
    let script = Script::new();
    script.walking.store(true, Ordering::SeqCst);
    let desk = showing_the_project(&script);
    assert_eq!(header_of(&desk).0, RUNNING);
    assert_eq!(mark_of_header(&desk), None);

    script.walk_states_listed.store(false, Ordering::SeqCst);
    tick_at(&script, &desk, 20);

    let (state, title, mark) = header_of(&desk);
    assert_eq!(state, CANNOT);
    assert_eq!(title, "tracker18 — State cannot be shown yet");
    assert_eq!(
        mark.map(|mark| mark.text),
        Some(aged(words::HEADER_MARK_WITHDRAWN, "just now"))
    );
}

#[test]
fn a_walks_return_marks_the_header_with_a_new_key() {
    let script = Script::new();
    let desk = withdrawn_at_20(&script);
    let withdrawal = mark_of_header(&desk).expect("the withdrawal mark");

    script.walk_states_listed.store(true, Ordering::SeqCst);
    script.walking.store(false, Ordering::SeqCst);
    tick_at(&script, &desk, 30);

    let back = mark_of_header(&desk).expect("the return mark");
    assert_eq!(back.text, aged(words::HEADER_MARK_BACK, "just now"));
    assert_ne!(back.key, withdrawal.key);
    assert_eq!(header_of(&desk).0, CANNOT);
}

#[test]
fn a_reading_listed_after_the_opening_gives_updated_when_the_words_change() {
    let script = Script::new();
    script.walk_states_listed.store(false, Ordering::SeqCst);
    script.walking.store(true, Ordering::SeqCst);
    let desk = showing_the_project(&script);
    assert_eq!(header_of(&desk).0, CANNOT);
    assert_eq!(mark_of_header(&desk), None);

    script.walk_states_listed.store(true, Ordering::SeqCst);
    tick_at(&script, &desk, 20);

    let (state, _, mark) = header_of(&desk);
    assert_eq!(state, RUNNING);
    assert_eq!(
        mark.map(|mark| mark.text).as_deref(),
        Some("Updated · just now")
    );

    let quiet = Script::new();
    quiet.walk_states_listed.store(false, Ordering::SeqCst);
    let desk = showing_the_project(&quiet);
    quiet.walk_states_listed.store(true, Ordering::SeqCst);
    tick_at(&quiet, &desk, 20);
    assert_eq!(header_of(&desk).0, CANNOT);
    assert_eq!(mark_of_header(&desk), None);
}

#[test]
fn a_withdrawal_made_while_lost_gives_its_mark_after_the_server_answers() {
    let script = Script::new();
    script.walking.store(true, Ordering::SeqCst);
    let desk = showing_a_server_that_may_be_lost(&script);

    script.reachable.store(false, Ordering::SeqCst);
    tick_at(&script, &desk, 20);
    script.walk_states_listed.store(false, Ordering::SeqCst);
    tick_at(&script, &desk, 30);
    assert_eq!(mark_of_header(&desk), None);

    script.reachable.store(true, Ordering::SeqCst);
    tick_at(&script, &desk, 40);

    assert_eq!(
        mark_of_header(&desk).map(|mark| mark.text),
        Some(aged(words::HEADER_MARK_WITHDRAWN, "just now"))
    );
}

#[test]
fn a_standing_header_mark_is_not_drawn_while_lost_and_is_drawn_again_with_the_same_key() {
    let script = Script::new();
    let desk = withdrawn_at_20(&script);
    let key = mark_of_header(&desk).expect("the withdrawal mark").key;
    tick_at(&script, &desk, 80);
    assert_eq!(
        mark_of_header(&desk).map(|mark| mark.text),
        Some(aged(words::HEADER_MARK_WITHDRAWN, "1 min ago"))
    );

    script.reachable.store(false, Ordering::SeqCst);
    tick_at(&script, &desk, 140);
    let Body::ProjectView {
        old, state_mark, ..
    } = desk.wait_for_view(None).body
    else {
        panic!("expected the project view");
    };
    assert_eq!(state_mark, None);
    assert!(old.is_some(), "the header's words are marked old");

    script.reachable.store(true, Ordering::SeqCst);
    tick_at(&script, &desk, 320);
    let again = mark_of_header(&desk).expect("the mark is drawn again");
    assert_eq!(again.key, key);
    assert_eq!(again.text, aged(words::HEADER_MARK_WITHDRAWN, "5 min ago"));
}

#[test]
fn a_header_mark_stays_through_the_same_project_opened_again() {
    let script = Script::new();
    let desk = withdrawn_at_20(&script);
    let key = mark_of_header(&desk).expect("the withdrawal mark").key;

    script.time_is(80);
    open_by_name(&desk);

    let (state, _, mark) = header_of(&desk);
    assert_eq!(state, CANNOT);
    let mark = mark.expect("the mark stays");
    assert_eq!(mark.key, key);
    assert_eq!(mark.text, aged(words::HEADER_MARK_WITHDRAWN, "1 min ago"));
}

#[test]
fn a_server_lost_after_the_project_is_opened_again_while_withdrawn_marks_the_header_old() {
    let script = Script::new();
    let desk = withdrawn_at_20(&script);
    script.time_is(80);
    open_by_name(&desk);
    assert_eq!(words_title_and_old(&desk), cannot_be_shown());

    script.reachable.store(false, Ordering::SeqCst);
    tick_at(&script, &desk, 90);
    assert_eq!(words_title_and_old(&desk), cannot_be_shown_and_old());
    assert_eq!(mark_of_header(&desk), None);

    script.reachable.store(true, Ordering::SeqCst);
    tick_at(&script, &desk, 100);
    assert_eq!(words_title_and_old(&desk), cannot_be_shown());
}

#[test]
fn a_server_lost_before_the_project_opened_again_reads_its_walks_marks_the_header_old() {
    let script = Script::new();
    let desk = showing_a_server_that_may_be_lost(&script);
    desk.open_project(Path::new(INSTANCE), "tracker18");
    assert_eq!(words_title_and_old(&desk), cannot_be_shown());

    script.reachable.store(false, Ordering::SeqCst);
    tick_at(&script, &desk, 20);
    assert_eq!(words_title_and_old(&desk), cannot_be_shown_and_old());
}

#[test]
fn a_header_mark_ends_on_a_switch() {
    let script = Script::new();
    let desk = withdrawn_at_20(&script);
    assert!(mark_of_header(&desk).is_some());

    desk.open_project(Path::new(INSTANCE), "ledger");
    desk.follow_once();
    assert_eq!(mark_of_header(&desk), None);

    open_by_name(&desk);
    assert_eq!(mark_of_header(&desk), None);
}

#[test]
fn a_header_mark_stays_through_a_screen_that_hides_the_project_view() {
    let script = Script::new();
    let desk = withdrawn_at_20(&script);
    let key = mark_of_header(&desk).expect("the withdrawal mark").key;

    desk.update(|session| session.missing_tools = vec![Tool::Git]);
    tick_at(&script, &desk, 80);
    assert!(matches!(
        desk.wait_for_view(None).body,
        Body::MissingTools { .. }
    ));
    desk.update(|session| session.missing_tools = Vec::new());

    let back = mark_of_header(&desk).expect("the mark stays");
    assert_eq!(back.key, key);
    assert_eq!(back.text, aged(words::HEADER_MARK_WITHDRAWN, "1 min ago"));
}

#[test]
fn the_other_readings_going_and_coming_back_give_the_header_no_mark() {
    let script = Script::new();
    let desk = showing_the_project(&script);
    script.walking.store(true, Ordering::SeqCst);
    tick_at(&script, &desk, 20);
    let standing = mark_of_header(&desk).expect("Updated stands on the new words");
    assert_eq!(standing.text, "Updated · just now");

    for (listed, seconds) in [(false, 30), (true, 40)] {
        script.change_step_listed.store(listed, Ordering::SeqCst);
        tick_at(&script, &desk, seconds);
        assert_eq!(
            mark_of_header(&desk).map(|mark| mark.key),
            Some(standing.key.clone())
        );
    }
    script.journey_listed.store(false, Ordering::SeqCst);
    tick_at(&script, &desk, 50);
    let (state, _, mark) = header_of(&desk);
    assert_eq!(state, RUNNING);
    assert_eq!(mark.map(|mark| mark.key), Some(standing.key));
}

#[test]
fn a_journey_line_stays_through_a_screen_that_hides_the_project_view() {
    let script = Script::new();
    let desk = showing_the_project(&script);
    script.journey_listed.store(false, Ordering::SeqCst);
    tick_at(&script, &desk, 20);
    let withdrawal = |desk: &Desk| {
        let Body::ProjectView { parts, .. } = desk.wait_for_view(None).body else {
            panic!("expected the project view");
        };
        parts
            .into_iter()
            .flat_map(|part| part.lines)
            .find(|line| line.key == "changed-withdrawn")
            .map(|line| line.text)
    };
    let standing = withdrawal(&desk).expect("the withdrawal line stands");
    assert!(standing.ends_with(" · just now"), "{standing}");

    desk.update(|session| session.missing_tools = vec![Tool::Git]);
    tick_at(&script, &desk, 80);
    assert!(matches!(
        desk.wait_for_view(None).body,
        Body::MissingTools { .. }
    ));
    desk.update(|session| session.missing_tools = Vec::new());

    let again = withdrawal(&desk).expect("the line is drawn again");
    assert!(again.ends_with(" · 1 min ago"), "{again}");
}
