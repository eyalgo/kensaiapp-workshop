use super::KeptSteps;
use crate::ports::{ChangeStatus, ChangeStep, StepRun};

fn answer(change: Option<&str>, status: ChangeStatus, runs: &[(&str, &str)]) -> ChangeStep {
    ChangeStep {
        state_file: "/work/inst/state.json".into(),
        status,
        change: change.map(str::to_owned),
        steps: runs
            .iter()
            .map(|(step, run)| StepRun {
                step: (*step).into(),
                run: (*run).into(),
            })
            .collect(),
    }
}

/// A running answer for change `x`, one run for each step named.
fn given(steps: &[&str]) -> ChangeStep {
    let runs: Vec<(&str, String)> = steps.iter().map(|s| (*s, format!("run-{s}"))).collect();
    let runs: Vec<(&str, &str)> = runs.iter().map(|(s, r)| (*s, r.as_str())).collect();
    answer(Some("x"), ChangeStatus::Running, &runs)
}

fn running_runs(change: Option<&str>, runs: &[(&str, &str)]) -> ChangeStep {
    answer(change, ChangeStatus::Running, runs)
}

fn kept(answers: &[ChangeStep]) -> KeptSteps {
    let mut record = KeptSteps::default();
    for each in answers {
        record.take(each);
    }
    record
}

/// What `shown` gives: each step's name, whether it is done, and its entries' suffixes.
fn drawn(record: &KeptSteps, held: &ChangeStep) -> Vec<(String, bool, Vec<String>)> {
    record
        .shown(held)
        .iter()
        .map(|step| {
            let suffixes = step.entries.iter().map(|e| e.suffix.clone()).collect();
            (step.name.to_owned(), step.done, suffixes)
        })
        .collect()
}

fn step(name: &str, done: bool, suffixes: &[&str]) -> (String, bool, Vec<String>) {
    (
        name.to_owned(),
        done,
        suffixes.iter().map(|s| (*s).to_owned()).collect(),
    )
}

#[test]
fn a_step_the_walk_went_past_is_done_and_the_next_is_running() {
    let held = given(&["review"]);
    let record = kept(&[given(&["plan"]), held.clone()]);
    assert_eq!(
        drawn(&record, &held),
        vec![step("plan", true, &["0"]), step("review", false, &["1"])]
    );
}

#[test]
fn a_step_given_again_keeps_its_place_and_a_new_step_stands_farther() {
    let held = given(&["review", "build"]);
    let record = kept(&[given(&["plan", "build"]), held.clone()]);
    assert_eq!(
        drawn(&record, &held),
        vec![
            step("plan", true, &["0"]),
            step("build", false, &["1"]),
            step("review", false, &["2"]),
        ]
    );
}

#[test]
fn a_step_with_nothing_taking_its_place_is_not_done_and_is_not_shown() {
    let held = given(&["plan"]);
    let mut record = kept(&[given(&["plan", "review"]), held.clone()]);
    assert_eq!(drawn(&record, &held), vec![step("plan", false, &["0"])]);

    let empty = given(&[]);
    record.take(&empty);
    assert_eq!(drawn(&record, &empty), Vec::new());
    assert_eq!(record.held_back(&empty), Vec::<String>::new());
}

#[test]
fn a_done_step_stays_done_when_a_later_answer_gives_nothing_new() {
    let empty = given(&[]);
    let record = kept(&[given(&["plan"]), given(&["review"]), empty.clone()]);
    assert_eq!(drawn(&record, &empty), vec![step("plan", true, &["0"])]);
}

#[test]
fn a_step_that_left_turns_done_at_a_later_answer_that_gives_a_new_step() {
    let held = given(&["plan", "close"]);
    let record = kept(&[given(&["plan"]), given(&["plan", "review"]), held.clone()]);
    assert_eq!(
        drawn(&record, &held),
        vec![
            step("plan", false, &["0"]),
            step("review", true, &["1"]),
            step("close", false, &["2"]),
        ]
    );
}

#[test]
fn any_later_answer_counts_not_only_the_next() {
    let held = given(&["close"]);
    let record = kept(&[given(&["plan", "review"]), given(&["plan"]), held.clone()]);
    assert_eq!(
        drawn(&record, &held),
        vec![
            step("plan", true, &["0"]),
            step("review", true, &["1"]),
            step("close", false, &["2"]),
        ]
    );
}

#[test]
fn a_step_that_left_and_comes_back_is_running_at_its_place() {
    let held = given(&["plan", "review"]);
    let record = kept(&[given(&["plan", "review"]), given(&["plan"]), held.clone()]);
    assert_eq!(
        drawn(&record, &held),
        vec![step("plan", false, &["0"]), step("review", false, &["1"])]
    );
}

#[test]
fn a_done_step_given_again_is_running_again_at_its_place() {
    let held = given(&["plan", "close"]);
    let record = kept(&[given(&["plan"]), given(&["review"]), held.clone()]);
    assert_eq!(drawn(&record, &held)[0], step("plan", false, &["0"]));
}

#[test]
fn parallel_runs_leaving_one_by_one_keep_the_step_running() {
    let held = running_runs(Some("x"), &[("plan", "run-1"), ("review", "run-1")]);
    let record = kept(&[
        running_runs(Some("x"), &[("plan", "run-1"), ("plan", "run-2")]),
        held.clone(),
    ]);
    assert_eq!(
        drawn(&record, &held),
        vec![step("plan", false, &["0"]), step("review", false, &["1"])]
    );
}

#[test]
fn parallel_runs_all_leaving_give_one_done_entry_with_no_run() {
    let held = given(&["review"]);
    let record = kept(&[
        running_runs(Some("x"), &[("plan", "run-1"), ("plan", "run-2")]),
        held.clone(),
    ]);
    let shown = record.shown(&held);
    assert_eq!(shown[0].name, "plan");
    assert!(shown[0].done);
    assert_eq!(shown[0].entries.len(), 1);
    assert_eq!(shown[0].entries[0].run, None);
}

#[test]
fn a_first_answer_keeps_only_the_steps_it_gives() {
    let held = given(&["design"]);
    let record = kept(std::slice::from_ref(&held));
    assert_eq!(drawn(&record, &held), vec![step("design", false, &["0"])]);
}

#[test]
fn an_ended_answer_shows_nothing_and_the_last_step_is_never_done() {
    let ended = answer(Some("x"), ChangeStatus::Ended, &[("close", "run-close")]);
    let record = kept(&[given(&["close"]), ended.clone()]);
    assert!(record.shown(&ended).is_empty());
    let empty = given(&[]);
    assert_eq!(drawn(&record, &empty), Vec::new());
}

#[test]
fn an_answer_whose_status_is_not_running_leaves_the_record_unchanged() {
    for status in [
        ChangeStatus::NoStateFile,
        ChangeStatus::Unreadable,
        ChangeStatus::NotAChangeWalk,
        ChangeStatus::Ended,
        ChangeStatus::NothingPending,
    ] {
        let mut record = kept(&[given(&["plan"]), given(&["review"])]);
        let before = record.clone();
        let other = answer(Some("x"), status, &[("build", "run-build")]);
        record.take(&other);
        assert_eq!(record, before);
        assert!(record.shown(&other).is_empty());
    }
}

#[test]
fn a_running_change_with_no_name_adds_nothing_and_shows_only_its_own_steps() {
    let mut record = kept(&[given(&["plan"])]);
    let before = record.clone();
    let nameless = running_runs(None, &[("review", "run-1"), ("build", "run-1")]);
    record.take(&nameless);
    assert_eq!(record, before);
    assert_eq!(
        drawn(&record, &nameless),
        vec![
            step("review", false, &["unnamed-0"]),
            step("build", false, &["unnamed-1"]),
        ]
    );
    assert_eq!(drawn(&record, &given(&[])), Vec::new());
}

#[test]
fn a_done_step_is_shown_again_when_the_named_change_returns() {
    let held = given(&["review"]);
    let mut record = kept(&[given(&["plan"]), held.clone()]);
    record.take(&running_runs(None, &[("build", "run-1")]));
    record.take(&held);
    assert_eq!(
        drawn(&record, &held),
        vec![step("plan", true, &["0"]), step("review", false, &["1"])]
    );
}

#[test]
fn another_change_empties_the_record_and_keeps_the_new_ones_steps() {
    let held = running_runs(Some("b"), &[("plan", "run-1"), ("build", "run-1")]);
    let record = kept(&[given(&["plan"]), given(&["review"]), held.clone()]);
    assert_eq!(
        drawn(&record, &held),
        vec![step("plan", false, &["0"]), step("build", false, &["1"])]
    );
}

#[test]
fn another_change_given_with_no_steps_still_empties_the_record() {
    let held = running_runs(Some("b"), &[]);
    let record = kept(&[given(&["plan"]), given(&["review"]), held.clone()]);
    assert_eq!(drawn(&record, &held), Vec::new());
    assert_eq!(record.held_back(&held), Vec::<String>::new());
    let later = running_runs(Some("b"), &[("plan", "run-1")]);
    assert_eq!(drawn(&record, &later), vec![step("plan", false, &["0"])]);
}

#[test]
fn an_answer_repeated_unchanged_turns_nothing_done() {
    let held = given(&["plan", "build"]);
    let record = kept(&[held.clone(), held.clone(), held.clone()]);
    assert_eq!(
        drawn(&record, &held),
        vec![step("plan", false, &["0"]), step("build", false, &["1"])]
    );
}

#[test]
fn held_back_lists_the_done_steps_for_a_held_answer_that_does_not_name_the_change() {
    let named = given(&["review"]);
    let record = kept(&[given(&["plan"]), named.clone()]);
    let nameless = running_runs(None, &[("build", "run-1")]);
    let ended = answer(Some("x"), ChangeStatus::Ended, &[]);
    assert_eq!(record.held_back(&nameless), vec!["0".to_owned()]);
    assert_eq!(record.held_back(&ended), vec!["0".to_owned()]);
    assert_eq!(record.held_back(&named), Vec::<String>::new());

    let none_done = kept(&[given(&["plan"])]);
    assert_eq!(none_done.held_back(&nameless), Vec::<String>::new());
}

#[test]
fn suffixes_follow_the_place_and_the_run() {
    let held = running_runs(
        Some("x"),
        &[("a", "r1"), ("a", "r2"), ("a", "r3"), ("b", "r1")],
    );
    let record = kept(std::slice::from_ref(&held));
    assert_eq!(
        drawn(&record, &held),
        vec![
            step("a", false, &["0", "0-1", "0-2"]),
            step("b", false, &["1"])
        ]
    );

    let past = given(&["c"]);
    let after = kept(&[given(&["a", "b"]), past.clone()]);
    assert_eq!(
        drawn(&after, &past),
        vec![
            step("a", true, &["0"]),
            step("b", true, &["1"]),
            step("c", false, &["2"]),
        ]
    );

    let nameless = running_runs(None, &[("a", "r1"), ("a", "r2")]);
    assert_eq!(
        drawn(&KeptSteps::default(), &nameless),
        vec![step("a", false, &["unnamed-0", "unnamed-0-1"])]
    );
}

#[test]
fn interleaved_runs_of_one_step_stand_together_at_its_place() {
    let held = running_runs(
        Some("x"),
        &[("plan", "r1"), ("build", "r1"), ("plan", "r2")],
    );
    let record = kept(std::slice::from_ref(&held));
    assert_eq!(
        drawn(&record, &held),
        vec![
            step("plan", false, &["0", "0-1"]),
            step("build", false, &["1"])
        ]
    );
}

#[test]
fn a_held_value_the_record_never_took_is_drawn_as_running_in_the_answers_order() {
    let held = given(&["plan", "build"]);
    assert_eq!(
        drawn(&KeptSteps::default(), &held),
        vec![step("plan", false, &["0"]), step("build", false, &["1"])]
    );
}

#[test]
fn a_step_is_judged_against_the_most_recent_answer_that_gave_it() {
    let held = given(&["review"]);
    let mut record = kept(&[given(&["plan"]), given(&["plan", "review"]), held.clone()]);
    assert_eq!(drawn(&record, &held), vec![step("review", false, &["1"])]);
    assert_eq!(record.held_back(&held), Vec::<String>::new());

    let close = given(&["close"]);
    record.take(&close);
    assert_eq!(
        drawn(&record, &close),
        vec![
            step("plan", true, &["0"]),
            step("review", true, &["1"]),
            step("close", false, &["2"]),
        ]
    );
}
