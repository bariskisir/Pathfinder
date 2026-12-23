use super::*;

pub(super) fn render_hscroll_track(
    id: &'static str,
    scroll_x: f32,
    max_scroll_x: f32,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> impl IntoElement + use<> {
    let border = color_to_hsla(p.border);
    let track_bg = color_to_hsla(p.panel_bg);
    let thumb_bg = color_to_hsla(p.muted_fg).opacity(0.45);
    let hover = color_to_hsla(p.list_hover_bg);

    let step_left = 120.0_f32;
    let max_x = max_scroll_x;
    let frac = if max_scroll_x <= 1.0 { 0.0 } else { (scroll_x / max_scroll_x).clamp(0.0, 1.0) };
    let thumb_w_frac = if max_scroll_x <= 1.0 { 1.0 } else { (240.0 / (240.0 + max_scroll_x)).clamp(0.18, 0.72) };
    let left_frac = frac * (1.0 - thumb_w_frac);

    div()
        .id(id)
        .flex_1()
        .min_w(px(0.0))
        .h(px(12.0))
        .bg(track_bg)
        .border_t_1()
        .border_color(border)
        .flex()
        .items_center()
        .child(
            div()
                .id((id, 1usize))
                .w(px(12.0))
                .h_full()
                .cursor_pointer()
                .flex()
                .items_center()
                .justify_center()
                .text_size(rems(0.5625))
                .text_color(color_to_hsla(p.muted_fg))
                .hover(move |s| s.bg(hover))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.index_editor_scroll_x = (this.index_editor_scroll_x - step_left).max(0.0);
                    cx.notify();
                }))
                .child("◀"),
        )
        .child(
            div()
                .id((id, 2usize))
                .relative()
                .flex_1()
                .min_w(px(0.0))
                .h_full()
                .cursor_pointer()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _evt: &MouseDownEvent, _, cx| {
                        let next = if this.index_editor_scroll_x > max_x * 0.5 {
                            (this.index_editor_scroll_x - step_left * 2.0).max(0.0)
                        } else {
                            (this.index_editor_scroll_x + step_left * 2.0).min(max_x)
                        };
                        this.index_editor_scroll_x = next;
                        cx.notify();
                    }),
                )
                .child(
                    div()
                        .absolute()
                        .top(px(2.0))
                        .bottom(px(2.0))
                        .left(relative(left_frac))
                        .w(relative(thumb_w_frac))
                        .rounded(px(3.0))
                        .bg(thumb_bg),
                ),
        )
        .child(
            div()
                .id((id, 3usize))
                .w(px(12.0))
                .h_full()
                .cursor_pointer()
                .flex()
                .items_center()
                .justify_center()
                .text_size(rems(0.5625))
                .text_color(color_to_hsla(p.muted_fg))
                .hover(move |s| s.bg(hover))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.index_editor_scroll_x = (this.index_editor_scroll_x + step_left).min(max_x);
                    cx.notify();
                }))
                .child("▶"),
        )
}
