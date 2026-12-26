//! The steps of one named change that usable answers gave, kept while the project is open, and
//! which of them are done (CP-672 to CP-677, CP-680).
//!
//! The record is held in memory only and written nowhere (QC-31). The core decides which steps
//! are done and in what order they stand, so the page draws them as given (CP-691).

use crate::ports::{ChangeStatus, ChangeStep};

/// The prefix of an entry's suffix while the change has no name.
const UNNAMED: &str = "unnamed-";

/// One kept step: its name, whether it is done, and the step names of the most recent answer that
/// gave it an entry.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Kept {
    name: String,
    done: bool,
    last_given: Vec<String>,
}

/// The steps of the one change the open project was given, in the order each was first given.
/// Nothing outside the crate builds or reads one.
///
/// ```
/// use ka_desk_core::KeptSteps;
/// assert_eq!(KeptSteps::default(), KeptSteps::default());
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KeptSteps {
    change: Option<String>,
    steps: Vec<Kept>,
}

/// A step to draw, with one entry for each stone and line it gives.
#[derive(Debug)]
pub(crate) struct ShownStep<'a> {
    pub name: &'a str,
    pub done: bool,
    pub entries: Vec<ShownEntry<'a>>,
}

/// One stone and line of a step. `suffix` is the one source of both keys, and `run` is the run
/// that names it, none on a done step.
#[derive(Debug)]
pub(crate) struct ShownEntry<'a> {
    pub suffix: String,
    pub run: Option<&'a str>,
}

impl KeptSteps {
    /// Takes an answer. Only a running answer that names its change changes the record.
    pub(crate) fn take(&mut self, answer: &ChangeStep) {
        let (ChangeStatus::Running, Some(name)) = (answer.status, &answer.change) else {
            return;
        };
        if self.change.as_ref() != Some(name) {
            *self = Self {
                change: Some(name.clone()),
                steps: Vec::new(),
            };
        }
        let given = distinct_names(answer);
        for kept in self.steps.iter_mut().filter(|kept| !kept.done) {
            let gave_it = given.contains(&kept.name.as_str());
            let anything_new = given
                .iter()
                .any(|step| !kept.last_given.iter().any(|s| s == step));
            if !gave_it && anything_new {
                kept.done = true;
            }
        }
        let names: Vec<String> = given.iter().map(|step| (*step).to_owned()).collect();
        for step in &given {
            match self.steps.iter_mut().find(|kept| kept.name == *step) {
                Some(kept) => {
                    kept.done = false;
                    kept.last_given = names.clone();
                }
                None => self.steps.push(Kept {
                    name: (*step).to_owned(),
                    done: false,
                    last_given: names.clone(),
                }),
            }
        }
    }

    /// The steps to draw for the answer held now, nearest first.
    pub(crate) fn shown<'a>(&'a self, held: &'a ChangeStep) -> Vec<ShownStep<'a>> {
        if held.status != ChangeStatus::Running {
            return Vec::new();
        }
        let named = held.change.is_some();
        let prefix = if named { "" } else { UNNAMED };
        let kept: &[Kept] = if named && held.change == self.change {
            &self.steps
        } else {
            &[]
        };
        let mut shown = Vec::new();
        for (place, step) in kept.iter().enumerate() {
            let runs = runs_of(held, &step.name);
            if !runs.is_empty() {
                shown.push(running_step(&step.name, place, &runs, prefix));
            } else if step.done {
                shown.push(ShownStep {
                    name: &step.name,
                    done: true,
                    entries: vec![ShownEntry {
                        suffix: place.to_string(),
                        run: None,
                    }],
                });
            }
        }
        let unkept = distinct_names(held)
            .into_iter()
            .filter(|name| !kept.iter().any(|step| step.name == *name));
        for (offset, name) in unkept.enumerate() {
            let runs = runs_of(held, name);
            shown.push(running_step(name, kept.len() + offset, &runs, prefix));
        }
        shown
    }

    /// The suffixes of the done steps this record keeps that `shown` does not draw for `held`.
    pub(crate) fn held_back(&self, held: &ChangeStep) -> Vec<String> {
        let shown = self.shown(held);
        self.steps
            .iter()
            .enumerate()
            .filter(|(_, step)| step.done && !shown.iter().any(|drawn| drawn.name == step.name))
            .map(|(place, _)| place.to_string())
            .collect()
    }
}

/// The step names of an answer, each once, in the order each first appears.
fn distinct_names(answer: &ChangeStep) -> Vec<&str> {
    let mut names: Vec<&str> = Vec::new();
    for run in &answer.steps {
        if !names.contains(&run.step.as_str()) {
            names.push(&run.step);
        }
    }
    names
}

/// The runs an answer gives a step, in the answer's order.
fn runs_of<'a>(answer: &'a ChangeStep, name: &str) -> Vec<&'a str> {
    answer
        .steps
        .iter()
        .filter(|run| run.step == name)
        .map(|run| run.run.as_str())
        .collect()
}

/// A running step at `place`: its first run takes the place's suffix, and run `r` after it takes
/// `{place}-{r}`.
fn running_step<'a>(name: &'a str, place: usize, runs: &[&'a str], prefix: &str) -> ShownStep<'a> {
    let entries = runs
        .iter()
        .enumerate()
        .map(|(run_index, run)| ShownEntry {
            suffix: if run_index == 0 {
                format!("{prefix}{place}")
            } else {
                format!("{prefix}{place}-{run_index}")
            },
            run: Some(*run),
        })
        .collect();
    ShownStep {
        name,
        done: false,
        entries,
    }
}

#[cfg(test)]
mod tests;
