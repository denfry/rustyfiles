//! The Linux dock's display/watch layer. Stage 1 keeps one primary monitor cache filled by the app; the X11/Wayland watcher comes
//! with the island work. The same `MonitorInfo`, `SystemEvent` and `DockSystem` API as `rf-win/src/dock/system.rs`.

use std::sync::Mutex;

use super::layout::{DockEdge, Rect, placement_area_on_edge};
use crate::shellhost::ShellMode;

/// The primary monitor as the dock sees it, device px.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MonitorInfo {
    pub handle: isize,
    pub rect: Rect,
    pub work: Rect,
    pub dpi: u32,
}

impl MonitorInfo {
    pub fn scale(&self) -> f32 {
        self.dpi as f32 / 96.0
    }
}

static DISPLAYS: Mutex<Vec<super::monitors::Display>> = Mutex::new(Vec::new());

/// Replaces the cached display list with what GPUI reported at dock start (or the X11 fallback).
pub fn set_displays(mut list: Vec<super::monitors::Display>) {
    super::monitors::order(&mut list);
    *DISPLAYS.lock().unwrap_or_else(|p| p.into_inner()) = list;
}

pub(crate) fn cached_displays() -> Vec<super::monitors::Display> {
    DISPLAYS.lock().unwrap_or_else(|p| p.into_inner()).clone()
}

/// The primary monitor now; `None` when no display has been reported yet.
pub fn primary_monitor() -> Option<MonitorInfo> {
    let displays = DISPLAYS.lock().unwrap_or_else(|p| p.into_inner());
    displays.iter().find(|d| d.primary).or_else(|| displays.first()).map(|d| d.info)
}

/// What changed on the system, for the dock to react to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SystemEvent {
    LayoutChanged,
    ThemeChanged,
    Fullscreen(bool),
    FullscreenHint,
    TimeChanged,
    ShellChanged(ShellMode),
    DisplayWake,
}

/// The stage 1 system watcher: no toolbar band, no Windows hidden window.
pub struct DockSystem;

impl DockSystem {
    pub fn start(_on_event: impl Fn(SystemEvent) + Send + 'static) -> anyhow::Result<DockSystem> {
        Ok(DockSystem)
    }

    pub fn reserve(&self, _thickness_px: i32) {}

    pub fn reserve_on(&self, _thickness_px: Option<i32>, _edge: DockEdge) {}

    pub fn release(&self) {}

    pub fn band(&self) -> Option<Rect> {
        None
    }

    pub fn placement_area(&self) -> Option<(MonitorInfo, Rect)> {
        primary_monitor().map(|m| (m, m.work))
    }

    pub fn fullscreen(&self) -> bool {
        false
    }
}

pub fn set_own_band(_band: Option<Rect>) {}
pub fn watch_all_monitors(_on: bool) {}
pub fn check_fullscreen_now() {}
pub fn take_edge(_band: Rect) {}
pub fn give_back_edge() {}
pub fn appbar_held() -> bool {
    false
}
pub fn set_other_bands(_bands: Vec<(String, i32)>) {}

/// Kept for parity with the Windows `system` module; no-op on Linux.
pub(super) fn aware_thread() {}

/// Stage 1 placement uses the work area directly; reserved bands return when X11 struts/Wayland exclusive zones are wired.
#[allow(dead_code)]
fn placement(work: Rect, band: Option<Rect>, monitor: Rect, edge: DockEdge) -> Rect {
    placement_area_on_edge(work, band, monitor, edge)
}
