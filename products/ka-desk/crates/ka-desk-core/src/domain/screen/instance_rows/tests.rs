use super::*;
use crate::domain::{OpenProject, SaveMode};
use crate::ports::{Generation, InstanceEntry, Offered, Offers, Setting};
use std::path::PathBuf;

fn session() -> Session {
    let mut session = Session::new(
        Setting {
            instances: ["/fixture/one", "/fixture/two"]
                .map(|folder| InstanceEntry {
                    folder: folder.into(),
                    chosen_core: None,
                })
                .into(),
            last_open: None,
        },
        SaveMode::Normal,
        None,
    );
    for listed in session.instances_mut() {
        listed.presence = Presence::Present;
    }
    session
}

#[test]
fn instance_rows_preserve_missing_core_and_field_cases() {
    let mut session = session();
    let list = rows_for(&session);
    assert_eq!(
        list.iter().map(|row| row.name.as_str()).collect::<Vec<_>>(),
        ["one", "two"]
    );
    assert_eq!(list[0].no_core.as_deref(), Some(words::NO_CORE));
    assert!(list[0].field.is_none());
    assert_eq!(
        list[0].removal.label_name.as_deref(),
        Some("Remove from the list for one")
    );
    session.instances_mut()[0].found_core = Some("/fixture/core".into());
    session.instances_mut()[1].presence = Presence::Missing;
    let list = rows_for(&session);
    assert!(list[0].no_core.is_none() && list[0].field.is_some());
    assert_eq!(list[1].missing.as_deref(), Some(words::MISSING));
    assert!(list[1].no_core.is_none() && list[1].field.is_none());
    let mut single = Session::new(
        Setting {
            instances: vec![InstanceEntry {
                folder: "/fixture/only".into(),
                chosen_core: None,
            }],
            last_open: None,
        },
        SaveMode::Normal,
        None,
    );
    single.instances_mut()[0].presence = Presence::Present;
    let list = rows_for(&single);
    assert!(list[0].copy_path_name.is_none() && list[0].removal.label_name.is_none());
    assert_eq!(
        list[0].removal.confirmation,
        words::with_instance(words::REMOVAL_CONFIRMATION, "only")
    );
}

#[test]
fn project_field_and_open_now_remain_bound_to_their_instance() {
    let mut session = session();
    let core = PathBuf::from("/fixture/core");
    for listed in session.instances_mut() {
        listed.found_core = Some(core.clone());
    }
    session.connections.record(
        &core,
        &Offered::Connected {
            generation: Generation(1),
            offers: Offers {
                journey: true,
                ..Default::default()
            },
        },
    );
    let token = session.begin_opening("/fixture/one".into(), "typed".into());
    assert!(
        rows_for(&session)[0]
            .field
            .as_ref()
            .unwrap()
            .reading
            .as_ref()
            .unwrap()
            .contains("typed")
    );
    session.refuse_opening(token, "server reason".into());
    let list = rows_for(&session);
    let field = list[0].field.as_ref().unwrap();
    assert!(field.offered);
    assert!(field.refusal.as_ref().unwrap().contains("typed"));
    assert!(field.refusal.as_ref().unwrap().contains("server reason"));
    assert!(list[1].field.as_ref().unwrap().refusal.is_none());
    session.project = Some(OpenProject::new(1, "/fixture/one".into(), "opened".into()));
    let list = rows_for(&session);
    assert_eq!(list[0].open_now.as_ref().unwrap().project, "opened");
    assert!(list[1].open_now.is_none());
    let token = session.begin_opening("/fixture/two".into(), "unusable name".into());
    session.opening_unusable(token);
    assert!(
        rows_for(&session)[1]
            .field
            .as_ref()
            .unwrap()
            .unusable
            .as_ref()
            .unwrap()
            .contains("unusable name")
    );
    session.connections.record(
        &core,
        &Offered::Unreachable {
            cause: crate::ports::LossCause::Exited,
        },
    );
    let list = rows_for(&session);
    assert!(!list[0].field.as_ref().unwrap().offered);
    assert_eq!(
        list[0].field.as_ref().unwrap().withdrawn.as_deref(),
        Some(words::WITHDRAWN_UNREACHABLE)
    );
}
