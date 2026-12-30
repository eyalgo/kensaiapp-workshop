//! The plain words on a stone (CP-700 to CP-702): the step's name read as words, and the audit's
//! run read as the audit it names.

use crate::domain::words;

/// The one step whose stones name which audit they stand for.
pub(in crate::domain) const AUDIT_STEP: &str = "audit";
/// What an audit's run starts with when it names the step it audits.
const AUDIT_RUN_PREFIX: &str = "audit-development-";

/// The plain words of the stone of `step`, whose entry's run is `run`.
///
/// Only the step `audit` reads its run: a run `audit-development-<step>` gives `<step>`'s plain
/// words and "Audit", a run of another form gives its own plain words, and an audit with no
/// readable run says "Audit". The words never guess which audit it is.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the scene takes it in the next task")
)]
pub(in crate::domain) fn stone_words(step: &str, run: Option<&str>) -> String {
    if step == AUDIT_STEP {
        audit_words(run)
    } else {
        plain_words_or_given(step)
    }
}

fn audit_words(run: Option<&str>) -> String {
    let Some(run) = run else {
        return words::AUDIT.into();
    };
    let run_words = plain_words(run);
    if !holds_a_word(&run_words) {
        return words::AUDIT.into();
    }
    match run.strip_prefix(AUDIT_RUN_PREFIX).map(plain_words) {
        Some(audited) if holds_a_word(&audited) => {
            words::fill(words::AUDIT_OF, &[(words::AUDITED_STEP_WORDS, &audited)])
        }
        _ => run_words,
    }
}

/// The name's plain words, or the name as given when the rule leaves nothing to read.
fn plain_words_or_given(name: &str) -> String {
    let plain = plain_words(name);
    if holds_a_word(&plain) {
        plain
    } else {
        name.into()
    }
}

/// Each hyphen made one space, and the first character of every word made a capital by Unicode's
/// upper-case mapping. Nothing else changes.
fn plain_words(name: &str) -> String {
    let mut plain = String::with_capacity(name.len());
    let mut starts_a_word = true;
    for character in name.chars() {
        match character {
            '-' | ' ' => {
                plain.push(' ');
                starts_a_word = true;
            }
            _ if starts_a_word => {
                plain.extend(character.to_uppercase());
                starts_a_word = false;
            }
            _ => plain.push(character),
        }
    }
    plain
}

fn holds_a_word(plain: &str) -> bool {
    plain.chars().any(|character| character != ' ')
}

#[cfg(test)]
mod tests;
