//! The session service: the session behind one lock, the twelve ports, and the revisioned view.
//!
//! Every method may be called from any thread at the same time as any other. A method takes the
//! lock to read or change the session and drops it before it calls a port, so a slow port never
//! holds the lock. A wait has no timeout and ends when a publish passes it; the clock port is used
//! only by `follow`, to pause between ticks, and to time what a reading was read at.

use std::path::Path;
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};

use super::project::OpenProject;
use super::screen::{screen, screen_and_marks};
use super::session::{NoticeKind, SaveMode, Session, SessionNotice};
use super::view::{Body, Revision, View};
use crate::ports::{
    Clipboard, Clock, Failure, FolderChooser, InstanceCores, JourneyServer, KensaiAppHelp, Log,
    LoginEnvironment, MotionSetting, SearchPath, Setting, SettingRead, SettingsStore, ToolFinder,
    WindowTitle,
};

mod environment;
mod following;
mod instances;
mod motion;
mod opening;
mod requests;

/// The twelve ports a desk works through.
pub struct DeskPorts {
    pub settings: Box<dyn SettingsStore>,
    pub cores: Box<dyn InstanceCores>,
    pub login: Box<dyn LoginEnvironment>,
    pub finder: Box<dyn ToolFinder>,
    pub chooser: Box<dyn FolderChooser>,
    pub clipboard: Box<dyn Clipboard>,
    pub help: Box<dyn KensaiAppHelp>,
    pub title: Box<dyn WindowTitle>,
    pub journey: Box<dyn JourneyServer>,
    pub clock: Box<dyn Clock>,
    /// Shared: the composition root hands the one log to every adapter that warns.
    pub log: Arc<dyn Log>,
    pub motion: Box<dyn MotionSetting>,
}

/// What the lock guards: the session, and the last view published from it.
struct State {
    session: Session,
    revision: Revision,
    view: View,
    /// The title last handed to the window; `None` until the first publish.
    title: Option<String>,
}

/// The session service.
pub struct Desk {
    ports: DeskPorts,
    /// The `PATH` the tools are looked for on: the start path until the login shell gives one.
    looked_on: Mutex<SearchPath>,
    state: Mutex<State>,
    published: Condvar,
}

impl Desk {
    /// Reads the setting once, settles the notice and the save mode, and publishes revision 1
    /// with the checking body.
    pub fn open(ports: DeskPorts, start_path: SearchPath) -> Self {
        let (setting, save_mode, notice) = read_setting(&ports);
        let mut session = Session::new(setting, save_mode, notice);
        // Read before the first view, so a launch with reduced motion on never draws it moving.
        session.reduced_motion = ports.motion.reduced();
        let view = screen(&session, 0);
        let desk = Self {
            ports,
            looked_on: Mutex::new(start_path),
            state: Mutex::new(State {
                session,
                revision: 0,
                view,
                title: None,
            }),
            published: Condvar::new(),
        };
        desk.publish();
        desk
    }

    /// The first view whose revision is past `after`; any view when `after` is `None`.
    pub fn wait_for_view(&self, after: Option<Revision>) -> View {
        let mut state = self.lock();
        while after.is_some_and(|after| state.revision <= after) {
            state = self
                .published
                .wait(state)
                .unwrap_or_else(PoisonError::into_inner);
        }
        state.view.clone()
    }

    /// Rebuilds and publishes the view of the session as it stands.
    fn publish(&self) {
        self.update(|_| ());
    }

    /// Publishes only when the view built from the session differs from the last one, ignoring
    /// the revision and the stones' movement, so a tick that changes nothing wakes no waiting
    /// page. A movement is given once, in the view that gives its mark, so the view built after
    /// it never holds it, and a mark in the view's lines already tells that view apart.
    fn publish_if_changed(&self) {
        let unchanged = {
            let state = self.lock();
            without_moves(screen(&state.session, state.revision))
                == without_moves(state.view.clone())
        };
        if !unchanged {
            self.publish();
        }
    }

    /// Changes the session without publishing; a publish follows once the change is saved.
    fn adjust<R>(&self, change: impl FnOnce(&mut Session) -> R) -> R {
        change(&mut self.lock().session)
    }

    /// Changes the session and publishes the new view, in one hold of the lock, which also
    /// keeps the marks as that view drew them. The window's
    /// title is handed to its port after the lock is dropped, and only when it changed.
    fn update<R>(&self, change: impl FnOnce(&mut Session) -> R) -> R {
        let (result, new_title) = {
            let mut state = self.lock();
            let result = change(&mut state.session);
            state.revision += 1;
            let (view, marks) = screen_and_marks(&state.session, state.revision);
            state.session.marks = marks;
            stamp_first_shown(&mut state.session, &view);
            let new_title =
                (state.title.as_deref() != Some(view.title.as_str())).then(|| view.title.clone());
            if let Some(title) = &new_title {
                state.title = Some(title.clone());
            }
            state.view = view;
            self.published.notify_all();
            (result, new_title)
        };
        if let Some(title) = new_title {
            self.ports.title.set_title(&title);
        }
        result
    }

    /// The lock, recovered when another thread panicked while holding it.
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Stamps each reading line `view` has just drawn for the first time with the moment it was
/// drawn, so its age counts from that publish (CP-576). Only a project view draws one.
fn stamp_first_shown(session: &mut Session, view: &View) {
    if !matches!(view.body, Body::ProjectView { .. }) {
        return;
    }
    if let Some(project) = session.project.as_mut()
        && let Some(seen) = project.seen_at.clone()
    {
        project.reading_changes.stamp(&seen);
    }
}

/// The view with no stone moving, to compare two views by what they draw.
fn without_moves(mut view: View) -> View {
    if let Body::ProjectView { scene, .. } = &mut view.body {
        for object in &mut scene.objects {
            object.moves = None;
        }
    }
    view
}

/// Reads the setting, settling what the session starts from. An unreadable setting starts the
/// session empty, with the notice that says where the file is, and logs one failure (CP-32,
/// CP-33, CP-39).
fn read_setting(ports: &DeskPorts) -> (Setting, SaveMode, Option<SessionNotice>) {
    match ports.settings.read() {
        SettingRead::Absent => (Setting::default(), SaveMode::Normal, None),
        SettingRead::Loaded(setting) => (setting, SaveMode::Normal, None),
        SettingRead::SetAside { set_aside_to, why } => {
            ports.log.failure(&Failure::SettingUnreadable {
                set_aside_to: set_aside_to.clone(),
                why,
            });
            let notice = SessionNotice {
                kind: NoticeKind::SetAside,
                path: set_aside_to,
            };
            (Setting::default(), SaveMode::Normal, Some(notice))
        }
        SettingRead::NotSetAside { path, why, failure } => {
            ports.log.failure(&Failure::SetAsideFailed {
                path: path.clone(),
                why,
                failure,
            });
            let notice = SessionNotice {
                kind: NoticeKind::NotSetAside,
                path,
            };
            (Setting::default(), SaveMode::Refusing, Some(notice))
        }
    }
}

/// The open project, when its instance is listed on `core`.
fn project_on<'a>(session: &'a mut Session, core: &Path) -> Option<&'a mut OpenProject> {
    let on_core = session.project.as_ref().is_some_and(|project| {
        session.instances().iter().any(|listed| {
            listed.entry.folder == project.instance && listed.found_core.as_deref() == Some(core)
        })
    });
    if on_core {
        session.project.as_mut()
    } else {
        None
    }
}

#[cfg(test)]
mod tests;
