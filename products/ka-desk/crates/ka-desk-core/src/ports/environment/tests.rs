use std::path::PathBuf;

use super::SearchPath;

fn folders(value: &str) -> Vec<PathBuf> {
    SearchPath::from_path_value(value).folders().to_vec()
}

#[test]
fn search_path_keeps_folders_in_the_order_given() {
    let expected: Vec<PathBuf> = ["a", "b", "c"].map(PathBuf::from).to_vec();
    assert_eq!(folders("a:b:c"), expected);
}

#[test]
fn search_path_drops_empty_entries() {
    let expected: Vec<PathBuf> = ["a", "b"].map(PathBuf::from).to_vec();
    assert_eq!(folders("a::b:"), expected);
}

#[test]
fn search_path_of_an_empty_value_is_empty() {
    assert!(folders("").is_empty());
}
