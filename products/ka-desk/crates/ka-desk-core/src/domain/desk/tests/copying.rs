//! The tests of copying a shown path, and of the refusal a path the body does not show gets.

use super::*;

/// A desk with a project open on `/a`, whose journey shows one open station at `/p/specs.md`.
fn showing_a_station(mocks: Mocks) -> Desk {
    let desk = settled(mocks, loaded(&["/a"]));
    desk.update(|session| {
        session.instances_mut()[0].found_core = Some(PathBuf::from("/core"));
        // The journey is drawn only while its server offers `read_journey` (CP-110).
        session.connections.record(
            Path::new("/core"),
            &crate::domain::Offered::Connected {
                generation: crate::domain::Generation(1),
                offers: crate::domain::Offers {
                    journey: true,
                    change_step: true,
                    walk_states: true,
                },
            },
        );
        let mut project =
            crate::domain::OpenProject::new(1, PathBuf::from("/a"), "tracker18".into());
        project.journey.value = Some(crate::domain::Journey {
            seed: crate::domain::SeedState::NotPicked,
            trail_entries: 0,
            open_stations: vec![crate::domain::OpenStation {
                name: "specs".into(),
                path: "/p/specs.md".into(),
                reached_when: None,
            }],
        });
        session.project = Some(project);
    });
    desk
}

#[test]
fn a_shown_path_is_copied() {
    let mut mocks = Mocks::new();
    mocks
        .clipboard
        .expect_copy_text()
        .withf(|text| text == "/p/specs.md")
        .times(1)
        .returning(|_| Ok(()));
    let desk = showing_a_station(mocks);
    let reply = desk.handle(copying(CopyTarget::ShownPath("/p/specs.md".into())));
    assert_eq!(reply, Reply::Outcome(Outcome::Done));
}

#[test]
fn a_path_the_body_does_not_show_is_refused_and_copies_nothing() {
    let mut mocks = Mocks::new();
    mocks.clipboard.expect_copy_text().never();
    let desk = showing_a_station(mocks);
    let reply = desk.handle(copying(CopyTarget::ShownPath("/etc/passwd".into())));
    assert_eq!(reply, Reply::Outcome(Outcome::Refused));

    let list = settled(Mocks::new(), loaded(&["/a"]));
    let reply = list.handle(copying(CopyTarget::ShownPath("/p/specs.md".into())));
    assert_eq!(
        reply,
        Reply::Outcome(Outcome::Refused),
        "no project is open"
    );
}

#[test]
fn close_list_clears_a_refusal_so_the_next_view_has_none() {
    let mut mocks = Mocks::new();
    mocks.clock.expect_now().returning(|| crate::ports::Moment {
        since_start: Duration::from_secs(1),
        clock_time: "14:05".into(),
    });
    mocks
        .journey
        .expect_read_journey()
        .times(1)
        .returning(|_| crate::domain::Answer::Refused {
            generation: crate::domain::Generation(1),
            text: "No such project".into(),
        });
    mocks.log.expect_failure().return_const(());
    let desk = settled(mocks, loaded(&["/a"]));
    desk.update(|session| {
        session.instances_mut()[0].found_core = Some(PathBuf::from("/core"));
        session.connections.record(
            Path::new("/core"),
            &crate::domain::Offered::Connected {
                generation: crate::domain::Generation(1),
                offers: crate::domain::Offers {
                    journey: true,
                    change_step: true,
                    walk_states: true,
                },
            },
        );
    });
    desk.open_project(Path::new("/a"), "nope");
    let shown = |view: crate::domain::View| match view.body {
        Body::ProjectList { instances } => instances[0].field.clone().and_then(|f| f.refusal),
        other => panic!("expected the list, found {other:?}"),
    };
    assert!(shown(desk.wait_for_view(None)).is_some());
    let reply = desk.handle(Command::ReadView {
        after: None,
        ask: Some(ViewAsk::CloseList),
    });
    let Reply::View(view) = reply else {
        panic!("read_view answers with the view");
    };
    assert!(shown(*view).is_none());
}
