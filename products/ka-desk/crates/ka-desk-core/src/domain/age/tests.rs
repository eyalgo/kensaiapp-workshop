use std::time::Duration;

use super::age_words;

fn at(seconds: u64) -> String {
    age_words(Duration::from_secs(seconds))
}

#[test]
fn age_words_below_a_minute_reads_just_now() {
    assert_eq!(at(0), "just now");
    assert_eq!(at(59), "just now");
}

#[test]
fn age_words_counts_whole_minutes_and_hours_without_rounding_up() {
    assert_eq!(at(60), "1 min ago");
    assert_eq!(at(3599), "59 min ago");
    assert_eq!(at(3600), "1 hr ago");
    assert_eq!(at(86_399), "23 hr ago");
}

#[test]
fn age_words_counts_whole_days() {
    assert_eq!(at(86_400), "1 day ago");
    assert_eq!(at(172_799), "1 day ago");
    assert_eq!(at(172_800), "2 days ago");
}
