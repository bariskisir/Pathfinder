use crate::foundation::PathFinderPalette;
use crate::state::{ActiveModal, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use gpui_kit::{
    AnyElement, Context, InteractiveElement, IntoElement, MouseButton, MouseMoveEvent, MouseUpEvent,
    ParentElement, StatefulInteractiveElement, Styled, Window, deferred, div, prelude::FluentBuilder as _, px,
};

pub(super) fn wrap_modal(
    app: &PathFinderApp,
    title: String,
    width: f32,
    body: AnyElement,
    window: &Window,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let card_bg = color_to_hsla(p.widget_bg);
    let muted = color_to_hsla(p.muted_fg);
    let border = color_to_hsla(p.border);
    let is_picker = matches!(app.modal, ActiveModal::Integration(_));
    let is_fullscreen =
        matches!(app.modal, ActiveModal::CommitInspector { .. } | ActiveModal::StashInspector { .. });
    let modal_focus = app.modal_focus_handle.clone();
    let modal_focus_key = modal_focus.clone();
    let editor_bg = color_to_hsla(p.editor_bg);
    let panel_bg = color_to_hsla(p.panel_bg);
    let hover_bg = color_to_hsla(p.list_hover_bg);

    let is_commit_inspector = matches!(app.modal, ActiveModal::CommitInspector { .. });
    let meta_open = app.ci_meta_expanded;

    let header = div()
        .flex_shrink_0()
        .px(px(14.0))
        .py(px(10.0))
        .when(is_fullscreen, |el| el.bg(panel_bg))
        .border_b_1()
        .border_color(border)
        .flex()
        .items_center()
        .justify_between()
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .child(
                    div()
                        .text_sm()
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .text_color(color_to_hsla(p.tab_active_fg))
                        .child(title),
                )
                .when(is_commit_inspector, |el| {
                    el.child(
                        div()
                            .id("ci-meta-toggle")
                            .debug_selector(|| "ci-meta-toggle".to_string())
                            .px(px(6.0))
                            .py(px(1.0))
                            .rounded(px(3.0))
                            .bg(card_bg)
                            .border_1()
                            .border_color(border)
                            .cursor_pointer()
                            .text_xs()
                            .text_color(color_to_hsla(p.tab_active_fg))
                            .hover(move |s| s.bg(hover_bg))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.ci_meta_expanded = !this.ci_meta_expanded;
                                this.settings.ci_meta_expanded = this.ci_meta_expanded;
                                this.persist_settings();
                                cx.notify();
                            }))
                            .child(if meta_open { "▴" } else { "▾" }),
                    )
                }),
        )
        .child(
            div()
                .id("modal-close-x")
                .debug_selector(|| "modal-close-x".to_string())
                .px(px(6.0))
                .py(px(2.0))
                .rounded(px(3.0))
                .cursor_pointer()
                .text_color(muted)
                .hover(move |s| s.bg(hover_bg))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.close_inspector_modal(cx);
                }))
                .child("✕"),
        );

    let card = if is_fullscreen {
        div()
            .id("modal-card")
            .debug_selector(|| "commit-inspector-popup".to_string())
            .size_full()
            .bg(editor_bg)
            .flex()
            .flex_col()
            .overflow_hidden()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(|_, _, cx| cx.stop_propagation())
            .child(header)
            .child(
                div().flex_1().min_h(px(0.0)).w_full().p(px(12.0)).overflow_hidden().flex().flex_col().child(body),
            )
    } else {
        let vp = window.viewport_size();
        let eff_w = width.min((f32::from(vp.width) - 32.0).max(340.0));
        let max_h = (f32::from(vp.height) - 32.0).clamp(300.0, 680.0);
        div()
            .id("modal-card")
            .debug_selector(|| "modal-card".to_string())
            .w(px(eff_w))
            .max_w_full()
            .max_h(px(max_h))
            .when(is_picker, |el| el.h(px(max_h)))
            .rounded(px(f32::from(p.panel_radius_px)))
            .bg(card_bg)
            .border_1()
            .border_color(border)
            .shadow_lg()
            .flex()
            .flex_col()
            .overflow_hidden()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(|_, _, cx| cx.stop_propagation())
            .child(header)
            .child(
                div()
                    .w_full()
                    .min_w(px(0.0))
                    .flex_1()
                    .min_h(px(0.0))
                    .overflow_hidden()
                    .when(!is_picker, |el| el.p(px(14.0)))
                    .child(body),
            )
    };

    deferred(
        div()
            .id("modal-backdrop")
            .debug_selector(|| "modal-backdrop".to_string())
            .absolute()
            .inset_0()
            .size_full()
            .bg(if is_fullscreen { editor_bg } else { gpui_kit::Hsla::from(gpui_kit::rgba(0x0000007A)) })
            .flex()
            .items_center()
            .justify_center()
            .occlude()
            .track_focus(&modal_focus)
            .key_context("PathfinderModal")
            .when(app.active_col_resize.is_some(), gpui_kit::Styled::cursor_col_resize)
            .on_scroll(|_, _, cx| cx.stop_propagation())
            .on_mouse_move(cx.listener(|this, evt: &MouseMoveEvent, _, cx| {
                if this.active_col_resize.is_some() {
                    if evt.dragging() {
                        this.update_column_resize(f32::from(evt.position.x), cx);
                    } else {
                        this.finish_column_resize(cx);
                    }
                }
                cx.stop_propagation();
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _: &MouseUpEvent, _, cx| {
                    this.finish_column_resize(cx);
                }),
            )
            .on_mouse_down(MouseButton::Right, |_, _, cx| cx.stop_propagation())
            .on_mouse_down(MouseButton::Middle, |_, _, cx| cx.stop_propagation())
            .capture_key_down(cx.listener(|this, evt: &gpui_kit::KeyDownEvent, window, cx| {
                let m = evt.keystroke.modifiers;
                if m.control || m.platform || m.alt || m.shift {
                    return;
                }
                let key = evt.keystroke.key.as_str();
                if matches!(key, "home" | "end") {
                    let filter_empty = match &this.modal {
                        ActiveModal::Integration(_) => this.revision_filter.read(cx).value().is_empty(),
                        ActiveModal::CommandPalette | ActiveModal::FindObject { .. } => {
                            this.modal_input_1.read(cx).value().is_empty()
                        }
                        _ => false,
                    };
                    if !filter_empty {
                        return;
                    }
                }
                if this.navigate_revisions(key, cx) || this.navigate_quick_find(key, window, cx) {
                    cx.stop_propagation();
                }
            }))
            .on_key_down(cx.listener(move |this, evt: &gpui_kit::KeyDownEvent, window, cx| {
                if matches!(this.modal, ActiveModal::CommitInspector { .. } | ActiveModal::StashInspector { .. })
                    && !this.is_modal_input_focused(window, cx)
                    && this.handle_commit_inspector_key(&evt.keystroke.key, cx)
                {
                    cx.stop_propagation();
                    return;
                }
                if evt.keystroke.key == "tab" || modal_focus_key.is_focused(window) {
                    cx.stop_propagation();
                }
            }))
            .when(!is_fullscreen, |el| {
                el.on_click(cx.listener(|this, _, _, cx| {
                    this.close_inspector_modal(cx);
                }))
            })
            .child(card),
    )
    .with_priority(30)
}
