//! Pinned apps on Linux: own pin file and desktop entry records. The real reader/seeder is implemented in Task 3.

use std::path::{Path, PathBuf};

use super::model::{IconSource, Launch, PinnedApp};

/// What a shortcut says: its target, its AppUserModelID, its arguments and its icon location.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct LinkFacts {
    pub target: PathBuf,
    pub aumid: Option<String>,
    pub args: String,
    pub icon_file: String,
    pub icon_index: i32,
}

pub(crate) fn read_link(_path: &Path) -> Option<LinkFacts> {
    None
}

pub fn pinned_from_shortcut(_path: &Path, _name: &str) -> Option<PinnedApp> {
    None
}

pub fn packaged_name(_aumid: &str) -> Option<String> {
    None
}

pub fn read_pins() -> Vec<PinnedApp> {
    Vec::new()
}

pub fn read_pins_checked() -> Option<Vec<PinnedApp>> {
    Some(Vec::new())
}

#[allow(dead_code)]
fn _keep_imports(_: Launch, _: IconSource) {}
