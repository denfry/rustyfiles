//! Linux icon loading is implemented in Task 4; this placeholder resolves desktop ids and files through the theme later.

use super::model::IconSource;
use crate::thumbs::Bgra;

pub fn load_one(_srcs: &[IconSource], _px: u32) -> anyhow::Result<Bgra> {
    anyhow::bail!("no icon source on Linux yet")
}
