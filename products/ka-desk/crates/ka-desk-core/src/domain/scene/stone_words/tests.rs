use super::stone_words;

#[test]
fn each_hyphen_becomes_a_space_and_every_word_takes_a_capital() {
    assert_eq!(stone_words("spec-review", None), "Spec Review");
    assert_eq!(stone_words("code-integrity", None), "Code Integrity");
    assert_eq!(stone_words("red-behaviour", None), "Red Behaviour");
    assert_eq!(stone_words("specs", None), "Specs");
}

#[test]
fn a_step_never_seen_follows_the_same_rule() {
    assert_eq!(
        stone_words("walk-the-long-way-home", None),
        "Walk The Long Way Home"
    );
}

#[test]
fn nothing_else_in_the_name_changes() {
    assert_eq!(stone_words("spec-reVIEW", None), "Spec ReVIEW");
    assert_eq!(stone_words("x_y", None), "X_y");
    assert_eq!(stone_words("a--b", None), "A  B");
    assert_eq!(stone_words("step-2b", None), "Step 2b");
    assert_eq!(stone_words("<b>x</b>", None), "<b>x</b>");
}

#[test]
fn a_first_letter_with_a_longer_capital_takes_it_whole() {
    assert_eq!(stone_words("ßtep", None), "SStep");
}

#[test]
fn a_name_the_rule_leaves_nothing_of_shows_as_given() {
    assert_eq!(stone_words("---", None), "---");
    assert_eq!(stone_words("", None), "");
}

#[test]
fn a_running_audit_of_a_step_says_which_audit() {
    for (run, words) in [
        ("audit-development-specs", "Specs Audit"),
        ("audit-development-design", "Design Audit"),
        ("audit-development-plan", "Plan Audit"),
        ("audit-development-content", "Content Audit"),
        ("audit-development-implementation", "Implementation Audit"),
        ("audit-development-spec-review", "Spec Review Audit"),
        ("audit-development-code-integrity", "Code Integrity Audit"),
    ] {
        assert_eq!(stone_words("audit", Some(run)), words, "run {run}");
    }
}

#[test]
fn an_audit_run_of_another_form_shows_the_run_in_plain_words() {
    assert_eq!(
        stone_words("audit", Some("audit-other-thing")),
        "Audit Other Thing"
    );
    assert_eq!(
        stone_words("audit", Some("audit-development-")),
        "Audit Development "
    );
    assert_eq!(
        stone_words("audit", Some("audit-development---")),
        "Audit Development   "
    );
}

#[test]
fn an_audit_with_no_readable_run_says_audit() {
    assert_eq!(stone_words("audit", None), "Audit");
    assert_eq!(stone_words("audit", Some("")), "Audit");
    assert_eq!(stone_words("audit", Some("---")), "Audit");
}

#[test]
fn another_step_with_a_run_carries_its_own_words() {
    assert_eq!(
        stone_words("design", Some("audit-development-plan")),
        "Design"
    );
}
