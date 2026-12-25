//! The island window layer. Stage 1 keeps the API and window bookkeeping; X11/Wayland placement is implemented in Task 6.

use std::collections::HashMap;
use std::sync::Mutex;

use super::layout::Rect;

/// Extended style bits Windows adds to an island window; no meaning on Linux, kept for API parity.
pub const ISLAND_EX_ADD: u32 = 0;

pub fn island_ex_style(ex: u32) -> u32 {
    ex
}

pub fn island_reply(_msg: u32) -> Option<isize> {
    None
}

fn remembered_rects() -> std::sync::MutexGuard<'static, HashMap<isize, Rect>> {
    static RECTS: std::sync::OnceLock<Mutex<HashMap<isize, Rect>>> = std::sync::OnceLock::new();
    RECTS.get_or_init(|| Mutex::new(HashMap::new())).lock().unwrap_or_else(|p| p.into_inner())
}

pub fn remember(hwnd: isize, client: Rect) {
    remembered_rects().insert(hwnd, client);
}

pub fn remembered(hwnd: isize) -> Option<Rect> {
    remembered_rects().get(&hwnd).copied()
}

pub fn frameless_reply(_msg: u32, _frameless: bool) -> Option<isize> {
    None
}

pub fn make_island(_hwnd: isize) -> anyhow::Result<()> {
    Ok(())
}

pub fn make_popup(_hwnd: isize) -> anyhow::Result<()> {
    Ok(())
}

pub fn make_click_through(_hwnd: isize) -> anyhow::Result<()> {
    Ok(())
}

pub fn place(hwnd: isize, r: Rect) -> bool {
    remember(hwnd, r);
    false
}

pub fn raise(_hwnd: isize) {}

pub fn is_above(_above: isize, _below: isize) -> bool {
    false
}

pub fn set_visible(_hwnd: isize, _visible: bool) {}

pub fn rect(hwnd: isize) -> Option<Rect> {
    remembered(hwnd)
}
