//! Tells an elapsed time in the product's age words.

use std::time::Duration;

use super::words;

const SECONDS_PER_MINUTE: u64 = 60;
const SECONDS_PER_HOUR: u64 = 60 * SECONDS_PER_MINUTE;
const SECONDS_PER_DAY: u64 = 24 * SECONDS_PER_HOUR;

/// The age in whole units, each by the first threshold the time is below. Never rounded up.
pub(crate) fn age_words(elapsed: Duration) -> String {
    let seconds = elapsed.as_secs();
    let counted = |template: &str, unit: u64| {
        words::fill(
            template,
            &[(words::AGE_COUNT, &(seconds / unit).to_string())],
        )
    };
    if seconds < SECONDS_PER_MINUTE {
        words::AGE_JUST_NOW.to_string()
    } else if seconds < SECONDS_PER_HOUR {
        counted(words::AGE_MINUTES, SECONDS_PER_MINUTE)
    } else if seconds < SECONDS_PER_DAY {
        counted(words::AGE_HOURS, SECONDS_PER_HOUR)
    } else if seconds < 2 * SECONDS_PER_DAY {
        words::AGE_ONE_DAY.to_string()
    } else {
        counted(words::AGE_DAYS, SECONDS_PER_DAY)
    }
}

#[cfg(test)]
mod tests;
