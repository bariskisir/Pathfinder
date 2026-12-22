use crate::state::{ActiveModal, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{modal_field, primary_btn, secondary_btn};
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px,
};
use pathfinder_core::PathFinderPalette;

/// Renders the `Rebase <branch> onto HEAD` modal with local branch quick picks.
pub(super) fn render_rebase_to_head(
    app: &mut PathFinderApp,
    autostash: bool,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);
    let chip_bg = color_to_hsla(p.widget_bg);
    let border = color_to_hsla(p.border);

    let local_branches: Vec<String> = app
        .active_tab()
        .map(|tab| {
            tab.branches
                .iter()
                .filter(|b| !b.is_remote && !b.is_current)
                .map(|b| b.name.clone())
                .take(8)
                .collect()
        })
        .unwrap_or_default();

    let mut chips = div().flex().flex_wrap().gap(px(4.0));
    for (idx, br) in local_branches.into_iter().enumerate() {
        let br_set = br.clone();
        chips = chips.child(
            div()
                .id(SharedString::from(format!("rth-br-{idx}")))
                .px(px(6.0))
                .py(px(2.0))
                .rounded(px(4.0))
                .bg(chip_bg)
                .border_1()
                .border_color(border)
                .text_xs()
                .text_color(fg)
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, w, cx| {
                    this.modal_input_1
                        .update(cx, |s, cx| s.set_value(br_set.clone(), w, cx));
                    cx.notify();
                }))
                .child(br),
        );
    }

    (
        t("dialog.rebase_to_head_title"),
        460.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(modal_field(t("field.branch"), &app.modal_input_1, muted))
            .child(chips)
            .child(
                div()
                    .id("rth-autostash")
                    .cursor_pointer()
                    .text_xs()
                    .text_color(fg)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.modal = ActiveModal::RebaseToHead {
                            autostash: !autostash,
                        };
                        cx.notify();
                    }))
                    .child(format!("{} --autostash", if autostash { "☑" } else { "☐" })),
            )
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(px(8.0))
                    .child(secondary_btn(
                        "rth-cancel",
                        t("common.cancel"),
                        p,
                        cx,
                        Box::new(|a, _, cx| {
                            a.modal = ActiveModal::None;
                            cx.notify();
                        }),
                    ))
                    .child(primary_btn(
                        "rth-ok",
                        t("dialog.rebase_to_head_btn"),
                        p,
                        cx,
                        Box::new(move |a, _, cx| {
                            let branch = a.modal_input_1.read(cx).value().trim().to_string();
                            a.rebase_branch_onto_head_async(branch, autostash, cx);
                        }),
                    )),
            )
            .into_any_element(),
    )
}
