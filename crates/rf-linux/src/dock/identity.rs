//! Process identity and task grouping arrive with Linux window tracking (stage 2); safe stubs for now.

use std::path::Path;

pub(super) fn store_id(_exe: &Path) -> Option<String> {
    None
}
