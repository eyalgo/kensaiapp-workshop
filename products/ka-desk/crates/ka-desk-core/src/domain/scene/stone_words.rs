//! The plain words on a stone (CP-700 to CP-702): the step's name read as words, and the audit's
//! run read as the audit it names.

/// The plain words of the stone of `step`, whose entry's run is `run`.
pub(in crate::domain) fn stone_words(_step: &str, _run: Option<&str>) -> String {
    String::new()
}

#[cfg(test)]
mod tests;
