//! A Run field over Start (#4875). It uses the dock's keyboard and dismissal
//! rules, including a shortcut layer when no pointer press opened it on Wayland.

use std::rc::Rc;

use gpui::*;
use rf_ui::{IconName as L, h_flex, v_flex, input::{InputEvent, InputState}};

use super::{CloseCause, Hooks, PanelId, Side, Slot, host, host_global, open_hidden, panel};
use crate::{t, theme::Palette};

pub(super) const RUN: PanelId = PanelId("run");
const SIZE: (f32, f32) = (408., 156.);

pub(super) fn create(cx: &mut App) -> bool {
    let Some((scale, _)) = host::monitor_work(cx) else { return false };
    let Some(near) = host::start_anchor(cx) else { return false };
    let kind = host::leading_kind(cx);
    let Some(island) = host::island_glass(kind, cx).or_else(|| panel(cx).and_then(|p| p.left_island.clone())) else { return false };
    let display = cx.primary_display().map(|d| d.id());
    let Some(handle) = open_hidden(SIZE, display, near, scale, Run::new, cx) else { return false };
    let Ok(hwnd) = handle.update(cx, |_, w, _| crate::dock::popup_win::hwnd_of(w)) else { return false };
    host_global(cx).slots.push(Slot {
        id: RUN, kind, side: Side::Left, hwnd, window: handle.window_id(), island, hooks: Rc::new(RunHooks(handle)),
    });
    true
}

struct RunHooks(WindowHandle<Run>);

impl Hooks for RunHooks {
    fn on_open(&self, _: bool, cx: &mut App) {
        let _ = self.0.update(cx, |v, w, cx| v.reset(true, w, cx));
    }

    fn on_shown(&self, _: bool, cx: &mut App) {
        let _ = self.0.update(cx, |v, w, cx| v.input.update(cx, |s, cx| s.focus(w, cx)));
    }

    fn on_close(&self, cx: &mut App) {
        let _ = self.0.update(cx, |v, _, _| v.open = false);
    }

    fn on_hidden(&self, cx: &mut App) {
        let _ = self.0.update(cx, |v, w, cx| v.reset(false, w, cx));
    }

    fn size(&self, _: &App) -> (f32, f32) { SIZE }

    fn remove(&self, cx: &mut App) {
        let _ = self.0.update(cx, |_, w, _| w.remove_window());
    }
}

struct Run {
    input: Entity<InputState>,
    open: bool,
    serial: u64,
    busy: bool,
    failed: bool,
    _input: Subscription,
}

impl Run {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx).placeholder(t!("Program, dosya, klasör veya adres")));
        let sub = cx.subscribe_in(&input, window, |this, _, ev: &InputEvent, _, cx| match ev {
            InputEvent::PressEnter { .. } => this.submit(cx),
            InputEvent::Change => {
                this.failed = false;
                cx.notify();
            }
            _ => {}
        });
        Self { input, open: false, serial: 0, busy: false, failed: false, _input: sub }
    }

    fn reset(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.serial = self.serial.wrapping_add(1);
        self.open = open;
        self.busy = false;
        self.failed = false;
        self.input.update(cx, |s, cx| s.set_value("", window, cx));
        cx.notify();
    }

    fn submit(&mut self, cx: &mut Context<Self>) {
        let line = self.input.read(cx).value().to_string();
        if !self.open || self.busy || line.trim().is_empty() { return; }
        self.busy = true;
        self.failed = false;
        cx.notify();
        let serial = self.serial;
        cx.spawn(async move |this, cx| {
            let ok = cx.background_spawn(async move { rf_win::dock::run::run(&line) }).await;
            let _ = this.update(cx, |me, cx| {
                // A network path can take longer to answer than this opening lasts.
                if !me.open || me.serial != serial { return; }
                me.busy = false;
                me.failed = !ok;
                if ok {
                    cx.defer(|cx| super::close(CloseCause::Chosen, cx));
                }
                cx.notify();
            });
        }).detach();
    }
}

impl Render for Run {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.open { return div().size_full().into_any_element(); }
        let p = Palette::for_window(window);
        let enabled = !self.busy && !self.input.read(cx).value().trim().is_empty();
        let button = |id: &'static str| {
            h_flex().id(id).h(px(32.)).min_w(px(86.)).px_3().justify_center().rounded(px(7.)).cursor_pointer()
        };
        v_flex().id("dock-run").size_full().justify_between().p(px(14.)).rounded(px(12.))
            .border_1().border_color(p.border).bg(p.card_bg).text_color(p.text).text_size(px(14.))
            .capture_key_down(cx.listener(|_, ev: &KeyDownEvent, _, cx| {
                if ev.keystroke.key == "escape" {
                    cx.stop_propagation();
                    cx.defer(|cx| super::close(CloseCause::Escape, cx));
                }
            }))
            .child(h_flex().justify_between()
                .child(div().font_weight(FontWeight::SEMIBOLD).child(t!("Çalıştır")))
                .child(div().text_size(px(12.)).text_color(if self.failed { p.danger } else { p.text_secondary })
                    .child(if self.failed { t!("Açılamadı") } else if self.busy { t!("Açılıyor…") } else { "" })))
            .child(crate::text_menu::palette_input(&self.input, &p, L::Terminal))
            .child(h_flex().justify_end().gap_2()
                .child(button("run-cancel").bg(p.hover).hover(move |d| d.bg(p.pressed)).child(t!("İptal"))
                    .on_click(|_, _, cx| cx.defer(|cx| super::close(CloseCause::Escape, cx))))
                .child(button("run-confirm").bg(p.accent).text_color(p.accent_text).opacity(if enabled { 1. } else { 0.45 })
                    .hover(|d| d.opacity(0.85)).child(t!("Çalıştır"))
                    .on_click(cx.listener(|this, _, _, cx| this.submit(cx)))))
            .into_any_element()
    }
}
