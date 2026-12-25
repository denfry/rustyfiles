//! What a click on the dock does to other programs on Linux: stage 1 is a safe stub; starting `.desktop` apps arrives with the
//! pinned desktop-entry work.
//!
//! Everything here can wait on another program, so callers run it on a worker thread, never on the UI thread.

use std::path::{Path, PathBuf};

use super::model::{ClickAction, IconSource, Launch};

/// Starts an app. Not supported on Linux yet.
pub fn start(_launch: &Launch) -> anyhow::Result<()> {
    anyhow::bail!("not supported on Linux yet")
}

/// Starts an executable and asks for its task window to come forward. Not supported on Linux yet.
pub fn start_and_activate(launch: &Launch, _front: isize) -> anyhow::Result<()> {
    start(launch)
}

/// Opens `files` with an app. Not supported on Linux yet.
pub fn open_files(_launch: &Launch, files: &[PathBuf]) -> anyhow::Result<()> {
    anyhow::ensure!(!files.is_empty(), "no files");
    anyhow::bail!("not supported on Linux yet")
}

/// The program behind a running window. None on Linux until window tracking arrives.
pub fn program_of_window(_hwnd: isize) -> Option<PathBuf> {
    None
}

/// Starts a packaged app by its AppUserModelID. Not supported on Linux yet.
pub fn start_packaged_with(_aumid: &str, _args: &str) -> anyhow::Result<()> {
    anyhow::bail!("not supported on Linux yet")
}

/// How a click brings a running window forward: the front or the Alt+Tab route. Kept for parity with the Windows API.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// The ordinary calls.
    Front,
    /// A window that refused the restore: switched to through the Alt+Tab way.
    AltTab,
}

/// [`Way`] for a click on a window (pure).
pub fn way(minimized: bool, restore_taken: bool) -> Way {
    if minimized && !restore_taken { Way::AltTab } else { Way::Front }
}

/// Whether the restore goes without its animation. Kept for parity with the Windows API.
pub fn restore_without_animation(_shell: bool, _win11: bool) -> bool {
    false
}

/// Brings a window forward. No-op on Linux until window tracking arrives.
pub fn activate(_hwnd: isize) {}

/// Minimizes a window. No-op on Linux until window tracking arrives.
pub fn minimize(_hwnd: isize) {}

/// What a click on an app does, once decided by [`super::model::click_action`]. `launch` is the app's way to start (needed for
/// [`ClickAction::Start`]; an app that cannot be started again just does nothing).
pub fn perform(action: ClickAction, launch: Option<&Launch>) -> anyhow::Result<()> {
    match action {
        ClickAction::Start => match launch {
            Some(l) => start(l),
            None => Ok(()),
        },
        ClickAction::Raise(h) => {
            activate(h);
            Ok(())
        }
        ClickAction::Minimize(h) => {
            minimize(h);
            Ok(())
        }
    }
}

/// What the app is called for a tooltip: the packaged app's display name, a program's file description, else the file's name.
pub fn friendly_name(icon: &IconSource) -> Option<String> {
    match icon {
        IconSource::Packaged(id) => super::pins::packaged_name(id),
        IconSource::File(p) | IconSource::Resource { file: p, .. } => p.file_stem().map(|s| s.to_string_lossy().into_owned()),
        IconSource::Shell(_) | IconSource::Window(_) => None,
    }
}

/// What the shell can say about an app's name, the two sources the app menu prefers over the bare file name.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KnownNames {
    /// The name "All apps" shows for a packaged app.
    pub display: Option<String>,
    /// The program file's description.
    pub description: Option<String>,
}

/// Asks for the names of an app. No description source on Linux in stage 1: only the packaged name can be known.
pub fn known_names(packaged: Option<&str>, _exe: Option<&Path>) -> KnownNames {
    KnownNames { display: packaged.and_then(super::pins::packaged_name), description: None }
}

/// The packaged part of a jump-list identity's AppUserModelID.
pub fn packaged_id(aumid: Option<&str>) -> Option<&str> {
    aumid.filter(|a| super::model::looks_packaged(a))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_packaged_apps_id_is_asked_for_a_display_name() {
        assert_eq!(packaged_id(Some("Microsoft.Paint_8wekyb3d8bbwe!App")), Some("Microsoft.Paint_8wekyb3d8bbwe!App"));
        assert_eq!(packaged_id(Some("Microsoft.VisualStudioCode")), None);
        assert_eq!(packaged_id(None), None);
    }

    #[test]
    fn nothing_to_start_is_not_an_error() {
        assert!(perform(ClickAction::Start, None).is_ok());
        assert!(start(&Launch::Packaged("missing.desktop".into())).is_err());
    }
}
