//! Linux dock icon helpers; freedesktop lookup comes in Task 4, this keeps the shared resampling tests and API building.

use super::model::IconSource;
use crate::thumbs::Bgra;

pub fn fit_square(img: &Bgra, px: u32) -> Bgra {
    super::resample::square(img, px)
}

/// Loads the first icon of `srcs` that the desktop theme can give.
pub fn icon_bgra_chain(srcs: &[IconSource], px: u32) -> anyhow::Result<Bgra> {
    super::iconload::load_one(srcs, px)
}

/// The icon handle of a window set by its own program (`WM_GETICON`). None on Linux in stage 1: no window icons are asked for.
pub(super) fn asked_icon(_hwnd: isize) -> Option<isize> {
    None
}
