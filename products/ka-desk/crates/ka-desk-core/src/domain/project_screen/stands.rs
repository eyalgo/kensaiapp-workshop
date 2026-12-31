//! *Where the project stands*, from the journey reading (CP-83): the open stations, the change in
//! flight, the picked seed with its stations and count, and the finish line's place. Every name,
//! path and reached-when text is the server's, as given.

use super::change_place::change_place;
use super::changed::changed_line;
use crate::domain::change_marks::{Answered, Source};
use crate::domain::project::OpenProject;
use crate::domain::reading_view::{
    Status, answered_group, is_open, journey_status, old_mark, plain,
};
use crate::domain::view::{Line, Part, PartKey};
use crate::domain::words;
use crate::ports::{Journey, Offers, OpenStation, SeedState, SeedStation};

/// The part, with the lines each reading's answer drew in it. The change in flight stands after the
/// open station's lines and before the seed, and stands without the journey reading too.
pub(super) fn stands_part(project: &OpenProject, offers: Offers) -> (Part, Vec<Answered>) {
    let held = &project.journey;
    let place = change_place(project, offers);
    let mut lines = Vec::new();
    let mut answered = Vec::new();
    match journey_status(project, offers) {
        Status::Value(journey) => {
            let old = old_mark(held);
            let mut drawn = open_station_lines(&journey.open_stations, &old);
            let seed = seed_line(journey, old);
            let mut group = answered_group(PartKey::Stands, Source::Journey, &drawn);
            group.keys.push(seed.key.clone());
            answered.push(group);
            lines.append(&mut drawn);
            lines.extend(place.lines);
            lines.push(seed);
        }
        Status::CannotBeShown => {
            lines.push(plain("journey-unavailable", words::STANDS_CANNOT_BE_SHOWN));
            lines.extend(place.lines);
        }
        Status::Unread | Status::Unreachable => lines.extend(place.lines),
    }
    answered.extend(place.answered);
    lines.extend(changed_line(project, PartKey::Stands));
    lines.push(plain("finish", words::FINISH_LINE_CANNOT_BE_SHOWN));
    let part = Part {
        key: PartKey::Stands,
        heading: words::HEADING_STANDS.into(),
        lines,
    };
    (part, answered)
}

fn open_station_lines(stations: &[OpenStation], old: &Option<String>) -> Vec<Line> {
    if stations.is_empty() {
        let mut line = plain("no-station", words::NO_STATION_OPEN);
        line.old.clone_from(old);
        return vec![line];
    }
    stations
        .iter()
        .enumerate()
        .map(|(index, station)| {
            let text = words::fill(words::OPEN_STATION, &[(words::STATION_NAME, &station.name)]);
            let mut line = plain(&format!("open-{index}"), &text);
            line.path = Some(station.path.clone());
            line.old = old.clone();
            line.lines.push(reached_when_line(station));
            line
        })
        .collect()
}

fn reached_when_line(station: &OpenStation) -> Line {
    match &station.reached_when {
        Some(text) => plain(
            "reached-when",
            &words::fill(words::REACHED_WHEN, &[(words::REACHED_WHEN_TEXT, text)]),
        ),
        None => plain("reached-when", words::NO_REACHED_WHEN),
    }
}

fn seed_line(journey: &Journey, old: Option<String>) -> Line {
    let SeedState::Picked { path, stations } = &journey.seed else {
        let mut line = plain("seed", words::NO_SEED_PICKED);
        line.old = old;
        return line;
    };
    let mut line = match path {
        Some(path) => {
            let text = words::fill(
                words::PICKED_SEED,
                &[(words::SEED_FILE_NAME, seed_name(path))],
            );
            let mut line = plain("seed", &text);
            line.path = Some(path.clone());
            line
        }
        None => plain("seed", words::SEED_NO_NAME),
    };
    line.old = old;
    line.lines = seed_station_lines(stations, &journey.open_stations);
    line
}

/// The seed's stations in the server's order, then how many are ticked.
fn seed_station_lines(stations: &[SeedStation], open: &[OpenStation]) -> Vec<Line> {
    if stations.is_empty() {
        return vec![plain("none", words::SEED_NO_STATIONS)];
    }
    let mut lines: Vec<Line> = stations
        .iter()
        .enumerate()
        .map(|(index, station)| {
            let text = words::fill(
                station_words(station.ticked, is_open(station, open)),
                &[(words::STATION_NAME, &station.name)],
            );
            plain(&format!("station-{index}"), &text)
        })
        .collect();
    lines.push(count_line(stations));
    lines
}

fn count_line(stations: &[SeedStation]) -> Line {
    let ticked = stations.iter().filter(|station| station.ticked).count();
    let template = if stations.len() == 1 {
        words::SEED_COUNT_ONE
    } else {
        words::SEED_COUNT
    };
    let text = words::fill(
        template,
        &[
            (words::TICKED_COUNT, &ticked.to_string()),
            (words::STATION_COUNT, &stations.len().to_string()),
        ],
    );
    plain("count", &text)
}

fn station_words(ticked: bool, open: bool) -> &'static str {
    match (open, ticked) {
        (false, true) => words::SEED_STATION_TICKED,
        (false, false) => words::SEED_STATION_NOT_TICKED,
        (true, true) => words::SEED_STATION_OPEN_TICKED,
        (true, false) => words::SEED_STATION_OPEN_NOT_TICKED,
    }
}

/// The file a seed held as a folder is kept in.
const FOLDER_SEED_FILE: &str = "seed.md";
const MARKDOWN_ENDING: &str = ".md";

/// A seed's name from the path the server gives: the folder's name for a seed held as a folder,
/// else the file's name without its `.md` ending. Every other character stays as given.
fn seed_name(path: &str) -> &str {
    let mut parts = path.rsplit('/').filter(|part| !part.is_empty());
    let last = parts.next().unwrap_or(path);
    if last == FOLDER_SEED_FILE {
        return parts.next().unwrap_or(last);
    }
    match last.strip_suffix(MARKDOWN_ENDING) {
        Some(stem) if !stem.is_empty() => stem,
        _ => last,
    }
}
