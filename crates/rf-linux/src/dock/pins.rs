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

/// The machine questions the pin rules ask of the disk and the shell, so the rules are pure and tested.
pub trait Disk {
    fn exists(&self, p: &Path) -> bool;
    fn folders(&self, dir: &Path) -> Vec<String>;
    fn registered(&self, exe_name: &str) -> Option<PathBuf>;
    fn start_menu(&self, exe_name: &str) -> Vec<PathBuf>;
}

/// Why a pin is left out of the dock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dead {
    NoTarget,
    TargetGone,
}

/// What a shortcut of the taskbar amounts to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Fate {
    Alive,
    Moved(PathBuf),
    Dead(Dead),
}

/// The real machine for [`Disk`].
pub struct RealDisk;

impl Disk for RealDisk {
    fn exists(&self, p: &Path) -> bool {
        p.exists()
    }
    fn folders(&self, dir: &Path) -> Vec<String> {
        let Ok(rd) = std::fs::read_dir(dir) else { return Vec::new() };
        rd.flatten().filter(|e| e.file_type().is_ok_and(|t| t.is_dir())).map(|e| e.file_name().to_string_lossy().into_owned()).collect()
    }
    fn registered(&self, _exe_name: &str) -> Option<PathBuf> {
        None
    }
    fn start_menu(&self, _exe_name: &str) -> Vec<PathBuf> {
        Vec::new()
    }
}

/// What the dock does with one pin, for the dock and for the probe.
#[derive(Clone, Debug)]
pub struct PinReport {
    pub file: String,
    pub facts: Option<LinkFacts>,
    pub fate: Fate,
    pub app: Option<PinnedApp>,
}

impl PinReport {
    pub fn unreadable(&self) -> bool {
        self.facts.is_none() && self.fate == Fate::Dead(Dead::NoTarget)
    }
}

/// The folder Windows keeps pinned shortcuts in. None on Linux in stage 1.
pub fn pin_folder() -> Option<PathBuf> {
    None
}

/// Reads the taskbar's pinned shortcuts. Empty on Linux in stage 1.
pub fn inspect_pins(_disk: &dyn Disk) -> Vec<PinReport> {
    Vec::new()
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
