//! Dispatches each command the page sends to its intent.

use super::Desk;
use crate::domain::command::{Command, CopyTarget, Outcome, Reply, Revision, ViewAsk};
use crate::domain::failure::Failure;
use crate::domain::screen::path_text;
use crate::domain::session::Session;
use crate::domain::view::View;
use crate::ports::KENSAIAPP_ADDRESS;

impl Desk {
    /// Sends the command to its intent and answers with the view or the outcome.
    pub fn handle(&self, command: Command) -> Reply {
        match command {
            Command::ReadView { after, ask } => Reply::View(Box::new(self.read_view(after, ask))),
            Command::AddInstance {} => Reply::Outcome(self.add_instance()),
            Command::ChooseInstanceCore { instance } => {
                Reply::Outcome(self.choose_instance_core(&instance))
            }
            Command::RemoveInstance { instance } => Reply::Outcome(self.remove_instance(&instance)),
            Command::CopyPath { target } => Reply::Outcome(self.copy_path(&target)),
            Command::OpenKensaiappHelp {} => Reply::Outcome(self.open_help()),
            Command::OpenProject { instance, project } => {
                Reply::Outcome(self.open_project(&instance, &project))
            }
        }
    }

    /// Carries out the ask first, which always publishes, then waits for a view past `after`.
    fn read_view(&self, after: Option<Revision>, ask: Option<ViewAsk>) -> View {
        if let Some(ask) = ask {
            let before = self.lock().revision;
            match ask {
                ViewAsk::CheckToolsAgain => self.check_tools_again(),
                ViewAsk::CloseNotice => self.adjust(|session| session.notice = None),
                ViewAsk::CloseList => self.adjust(Session::clear_project_lines),
            }
            if self.lock().revision == before {
                self.publish();
            }
        }
        self.wait_for_view(after)
    }

    /// Copies the notice's path, KensaiApp's address, a listed instance's folder or a path the
    /// open project's body shows. A target
    /// that names nothing is refused and copies nothing.
    fn copy_path(&self, target: &CopyTarget) -> Outcome {
        let text = match target {
            CopyTarget::NoticePath => self
                .lock()
                .session
                .notice
                .as_ref()
                .map(|notice| path_text(&notice.path)),
            CopyTarget::KensaiappAddress => Some(KENSAIAPP_ADDRESS.to_string()),
            CopyTarget::ShownPath(path) => {
                self.lock().view.body.shows_path(path).then(|| path.clone())
            }
            CopyTarget::InstancePath(folder) => self
                .lock()
                .session
                .is_listed(folder)
                .then(|| path_text(folder)),
        };
        let Some(text) = text else {
            return Outcome::Refused;
        };
        match self.ports.clipboard.copy_text(&text) {
            Ok(()) => Outcome::Done,
            Err(failure) => {
                self.ports.log.failure(&Failure::CopyFailed { failure });
                Outcome::Refused
            }
        }
    }

    /// Hands KensaiApp's fixed address to the browser; the page names no destination.
    fn open_help(&self) -> Outcome {
        match self.ports.help.hand_address_to_browser() {
            Ok(()) => Outcome::Done,
            Err(failure) => {
                self.ports
                    .log
                    .failure(&Failure::HelpHandoffFailed { failure });
                Outcome::Refused
            }
        }
    }
}
