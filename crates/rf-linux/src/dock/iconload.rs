//! Linux icon loading is implemented in Task 4; this placeholder resolves desktop ids and files through the theme later.

use super::model::IconSource;
use crate::thumbs::Bgra;

/// The levels a load made: the picture at each requested size.
#[derive(Clone, Default)]
pub struct Loaded {
    pub levels: Vec<Bgra>,
}

pub fn load_one(_srcs: &[IconSource], _px: u32) -> anyhow::Result<Bgra> {
    anyhow::bail!("no icon source on Linux yet")
}

pub fn load_levels(_srcs: &[IconSource], _sizes: &[u32]) -> anyhow::Result<Loaded> {
    anyhow::bail!("no icon source on Linux yet")
}
