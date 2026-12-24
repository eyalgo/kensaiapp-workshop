use std::time::Duration;

use super::{HeaderRecord, HeaderWords, MarkKind};
use crate::domain::change_marks::snapshot::Stamper;
use crate::domain::project::{LatestChange, ReadingChange};
use crate::domain::words;

const RUNNING: &str = "Walk running";
const CANNOT: &str = "State cannot be shown yet";

type Drawn = Option<(MarkKind, u64)>;

fn withdrawn(number: u64) -> Option<LatestChange> {
    Some(LatestChange {
        change: ReadingChange::Withdrawn,
        number,
    })
}

fn back(number: u64) -> Option<LatestChange> {
    Some(LatestChange {
        change: ReadingChange::Back,
        number,
    })
}

/// The header record and the counter its stamps come from, as the ledger holds them.
#[derive(Default)]
struct Drawings {
    record: HeaderRecord,
    issued: u64,
}

impl Drawings {
    fn draw(&mut self, words: HeaderWords<'_>, change: Option<LatestChange>) -> Drawn {
        let mut stamper = Stamper::new(&mut self.issued, Duration::ZERO);
        self.record
            .mark_for(words, change, &mut stamper)
            .map(|mark| (mark.kind, mark.stamp.number))
    }

    /// A drawing that must give a mark of `kind`; the stamp it carries.
    fn drawn(
        &mut self,
        words: HeaderWords<'_>,
        change: Option<LatestChange>,
        kind: MarkKind,
    ) -> u64 {
        let (drawn, stamp) = self
            .draw(words, change)
            .unwrap_or_else(|| panic!("a {kind:?} mark was due on {words:?}"));
        assert_eq!(drawn, kind);
        stamp
    }
}

#[test]
fn a_withdrawal_gives_the_withdrawal_mark_from_walk_running() {
    let mut d = Drawings::default();
    assert_eq!(d.draw(HeaderWords::FromAnswer(RUNNING), None), None);
    let stamp = d.drawn(
        HeaderWords::NotGiven(CANNOT),
        withdrawn(1),
        MarkKind::WalksWithdrawn,
    );
    assert_eq!(stamp, 1, "a new stamp");
}

#[test]
fn a_withdrawal_gives_the_withdrawal_mark_from_words_that_already_read_cannot_be_shown() {
    let mut d = Drawings::default();
    assert_eq!(d.draw(HeaderWords::FromAnswer(CANNOT), None), None);
    d.drawn(
        HeaderWords::NotGiven(CANNOT),
        withdrawn(1),
        MarkKind::WalksWithdrawn,
    );
}

#[test]
fn a_return_while_the_words_are_not_from_an_answer_leaves_the_withdrawal_mark_standing() {
    let mut d = Drawings::default();
    d.draw(HeaderWords::FromAnswer(RUNNING), None);
    let stamp = d.drawn(
        HeaderWords::NotGiven(CANNOT),
        withdrawn(1),
        MarkKind::WalksWithdrawn,
    );
    for words in [HeaderWords::NotGiven(CANNOT), HeaderWords::Unread] {
        let kept = d.drawn(words, back(2), MarkKind::WalksWithdrawn);
        assert_eq!(kept, stamp, "the withdrawal's own stamp on {words:?}");
    }
    assert_eq!(d.issued, 1, "the return took no stamp");
}

#[test]
fn a_second_withdrawal_seen_with_no_view_of_its_return_between_gives_a_new_withdrawal_mark() {
    let mut d = Drawings::default();
    d.draw(HeaderWords::FromAnswer(RUNNING), None);
    let first = d.drawn(
        HeaderWords::NotGiven(CANNOT),
        withdrawn(1),
        MarkKind::WalksWithdrawn,
    );
    let second = d.drawn(
        HeaderWords::NotGiven(CANNOT),
        withdrawn(3),
        MarkKind::WalksWithdrawn,
    );
    assert!(second > first, "a mark new in this view: {first} {second}");
}

#[test]
fn a_return_gives_the_return_mark_on_the_first_answer_words() {
    let mut d = Drawings::default();
    d.draw(HeaderWords::FromAnswer(RUNNING), None);
    let withdrawal = d.drawn(
        HeaderWords::NotGiven(CANNOT),
        withdrawn(1),
        MarkKind::WalksWithdrawn,
    );
    d.draw(HeaderWords::NotGiven(CANNOT), back(2));
    let back_stamp = d.drawn(
        HeaderWords::FromAnswer(RUNNING),
        back(2),
        MarkKind::WalksBack,
    );
    assert!(back_stamp > withdrawal, "a new stamp");
}

#[test]
fn a_return_to_the_same_words_as_before_the_withdrawal_still_gives_the_return_mark() {
    let mut d = Drawings::default();
    d.draw(HeaderWords::FromAnswer(RUNNING), None);
    d.draw(HeaderWords::NotGiven(CANNOT), withdrawn(1));
    d.drawn(
        HeaderWords::FromAnswer(RUNNING),
        back(2),
        MarkKind::WalksBack,
    );
}

#[test]
fn a_reading_first_listed_after_the_opening_gives_updated_when_its_answer_changes_the_words() {
    let mut d = Drawings::default();
    d.draw(HeaderWords::NotGiven(CANNOT), None);
    d.draw(HeaderWords::NotGiven(CANNOT), None);
    d.drawn(HeaderWords::FromAnswer(RUNNING), None, MarkKind::Updated);

    let mut unread_between = Drawings::default();
    unread_between.draw(HeaderWords::NotGiven(CANNOT), None);
    unread_between.draw(HeaderWords::Unread, None);
    unread_between.drawn(HeaderWords::FromAnswer(RUNNING), None, MarkKind::Updated);
}

#[test]
fn a_reading_first_listed_after_the_opening_gives_nothing_when_its_answer_keeps_the_words() {
    let mut d = Drawings::default();
    d.draw(HeaderWords::NotGiven(CANNOT), None);
    assert_eq!(d.draw(HeaderWords::FromAnswer(CANNOT), None), None);
}

#[test]
fn the_projects_first_reading_gives_no_mark() {
    let mut d = Drawings::default();
    d.draw(HeaderWords::Unread, None);
    d.draw(HeaderWords::Unread, None);
    assert_eq!(d.draw(HeaderWords::FromAnswer(RUNNING), None), None);
}

#[test]
fn a_withdrawal_replaces_a_standing_updated_mark_and_it_never_comes_back() {
    let mut d = Drawings::default();
    d.draw(HeaderWords::FromAnswer(CANNOT), None);
    d.drawn(HeaderWords::FromAnswer(RUNNING), None, MarkKind::Updated);
    d.drawn(
        HeaderWords::NotGiven(CANNOT),
        withdrawn(1),
        MarkKind::WalksWithdrawn,
    );
    let returned = d.drawn(
        HeaderWords::FromAnswer(CANNOT),
        back(2),
        MarkKind::WalksBack,
    );
    let again = d.drawn(
        HeaderWords::FromAnswer(CANNOT),
        back(2),
        MarkKind::WalksBack,
    );
    assert_eq!(
        again, returned,
        "the return mark stands, and no Updated comes back"
    );
}

#[test]
fn the_next_answer_with_other_words_after_a_return_gives_updated_again() {
    let mut d = Drawings::default();
    d.draw(HeaderWords::FromAnswer(RUNNING), None);
    d.draw(HeaderWords::NotGiven(CANNOT), withdrawn(1));
    let returned = d.drawn(
        HeaderWords::FromAnswer(CANNOT),
        back(2),
        MarkKind::WalksBack,
    );
    let updated = d.drawn(HeaderWords::FromAnswer(RUNNING), back(2), MarkKind::Updated);
    assert!(
        updated > returned,
        "compared with the words drawn in the return's view"
    );
}

#[test]
fn each_change_gives_a_new_stamp() {
    let mut d = Drawings::default();
    d.draw(HeaderWords::FromAnswer(RUNNING), None);
    let first = d.drawn(
        HeaderWords::NotGiven(CANNOT),
        withdrawn(1),
        MarkKind::WalksWithdrawn,
    );
    let second = d.drawn(
        HeaderWords::FromAnswer(RUNNING),
        back(2),
        MarkKind::WalksBack,
    );
    let third = d.drawn(
        HeaderWords::NotGiven(CANNOT),
        withdrawn(3),
        MarkKind::WalksWithdrawn,
    );
    assert!(first < second && second < third, "{first} {second} {third}");
}

#[test]
fn a_withdrawal_and_a_return_taken_between_two_drawings_give_the_return_mark() {
    let mut d = Drawings::default();
    d.draw(HeaderWords::FromAnswer(RUNNING), None);
    d.drawn(
        HeaderWords::FromAnswer(CANNOT),
        back(2),
        MarkKind::WalksBack,
    );
}

#[test]
fn an_updated_mark_is_drawn_on_answer_words_only_and_a_walks_mark_on_any_words() {
    let mut d = Drawings::default();
    d.draw(HeaderWords::NotGiven(CANNOT), None);
    let updated = d.drawn(HeaderWords::FromAnswer(RUNNING), None, MarkKind::Updated);
    assert_eq!(d.draw(HeaderWords::NotGiven(CANNOT), None), None);
    assert_eq!(d.draw(HeaderWords::Unread, None), None);
    let again = d.drawn(HeaderWords::FromAnswer(RUNNING), None, MarkKind::Updated);
    assert_eq!(
        again, updated,
        "it comes back with its words, none having been withdrawn"
    );

    let withdrawal = d.drawn(HeaderWords::Unread, withdrawn(1), MarkKind::WalksWithdrawn);
    for words in [
        HeaderWords::NotGiven(CANNOT),
        HeaderWords::FromAnswer(RUNNING),
    ] {
        d.drawn(words, withdrawn(1), MarkKind::WalksWithdrawn);
    }
    let returned = d.drawn(
        HeaderWords::FromAnswer(RUNNING),
        back(2),
        MarkKind::WalksBack,
    );
    assert!(returned > withdrawal);
    for words in [HeaderWords::Unread, HeaderWords::NotGiven(CANNOT)] {
        assert_eq!(d.drawn(words, back(2), MarkKind::WalksBack), returned);
    }
}

#[test]
fn a_walks_change_already_taken_gives_the_standing_mark_with_its_stamp_unchanged() {
    let mut d = Drawings::default();
    d.draw(HeaderWords::FromAnswer(RUNNING), None);
    let stamp = d.drawn(
        HeaderWords::NotGiven(CANNOT),
        withdrawn(1),
        MarkKind::WalksWithdrawn,
    );
    for _ in 0..3 {
        assert_eq!(
            d.drawn(
                HeaderWords::NotGiven(CANNOT),
                withdrawn(1),
                MarkKind::WalksWithdrawn
            ),
            stamp
        );
    }
    assert_eq!(d.issued, 1, "no further stamp was given out");
}

const TEMPLATES: [&str; 2] = [words::HEADER_MARK_WITHDRAWN, words::HEADER_MARK_BACK];

fn whole_words(text: &str) -> Vec<String> {
    text.split(|character: char| !character.is_alphanumeric())
        .map(str::to_lowercase)
        .collect()
}

fn holds_any(template: &str, banned: &[&str]) -> bool {
    let found = whole_words(template);
    banned
        .iter()
        .any(|word| found.iter().any(|one| one == word))
}

#[test]
fn each_header_mark_template_ends_with_the_age_and_no_final_period() {
    for template in TEMPLATES {
        assert!(template.ends_with(" · {age}"), "{template}");
        assert!(!template.ends_with('.'), "{template}");
        assert_eq!(template.matches(words::AGE).count(), 1, "{template}");
    }
}

#[test]
fn the_two_header_mark_templates_differ() {
    assert_ne!(words::HEADER_MARK_WITHDRAWN, words::HEADER_MARK_BACK);
}

#[test]
fn neither_header_mark_claims_a_walk_started_or_stopped_or_reads_as_updated() {
    let banned = [
        "started", "stopped", "ended", "finished", "done", "new", "updated", "changed",
    ];
    for template in TEMPLATES {
        assert!(!holds_any(template, &banned), "{template}");
    }
}

#[test]
fn the_return_mark_holds_no_whole_word_state() {
    assert!(!holds_any(words::HEADER_MARK_BACK, &["state"]));
}

#[test]
fn neither_header_mark_names_a_change_step_run_station_seed_or_file() {
    let banned = ["change", "step", "run", "station", "seed", "file"];
    for template in TEMPLATES {
        assert!(!holds_any(template, &banned), "{template}");
    }
}
