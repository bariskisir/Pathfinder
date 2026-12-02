use crate::state::{ActiveModal, PathFinderApp};
use crate::theme_bridge::color_to_hsla;
use crate::ui::widgets::{modal_field, primary_btn, secondary_btn};
use gpui_kit::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, px,
};
use pathfinder_core::PathFinderPalette;
use pathfinder_git::StashSaveOptions;

pub(super) fn render_save_stash(
    app: &mut PathFinderApp,
    include_untracked: bool,
    keep_index: bool,
    selected_only: bool,
    p: &PathFinderPalette,
    cx: &mut Context<PathFinderApp>,
) -> (String, f32, gpui_kit::AnyElement) {
    let cat = app.catalog.clone();
    let t = |k: &str| cat.t(k).to_string();
    let fg = color_to_hsla(p.editor_fg);
    let muted = color_to_hsla(p.muted_fg);

    (
        t("dialog.save_stash_title"),
        480.0,
        div()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(modal_field(
                t("field.stash_description"),
                &app.modal_input_1,
                muted,
            ))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(10.0))
                    .text_xs()
                    .text_color(fg)
                    .child(
                        div()
                            .id("st-untr")
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.modal = ActiveModal::SaveStash {
                                    include_untracked: !include_untracked,
                                    keep_index,
                                    selected_only,
                                };
                                cx.notify();
                            }))
                            .child(format!(
                                "{} {}",
                                if include_untracked { "☑" } else { "☐" },
                                t("stash.include_untracked")
                            )),
                    )
                    .child(
                        div()
                            .id("st-keep")
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.modal = ActiveModal::SaveStash {
                                    include_untracked,
                                    keep_index: !keep_index,
                                    selected_only,
                                };
                                cx.notify();
                            }))
                            .child(format!(
                                "{} {}",
                                if keep_index { "☑" } else { "☐" },
                                t("stash.keep_index")
                            )),
                    )
                    .child(
                        div()
                            .id("st-sel")
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.modal = ActiveModal::SaveStash {
                                    include_untracked,
                                    keep_index,
                                    selected_only: !selected_only,
                                };
                                cx.notify();
                            }))
                            .child(format!(
                                "{} {}",
                                if selected_only { "☑" } else { "☐" },
                                t("stash.selected_only")
                            )),
                    ),
            )
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(px(8.0))
                    .child(secondary_btn(
                        "m-cancel",
                        t("common.cancel"),
                        p,
                        cx,
                        Box::new(|a, _, cx| {
                            a.modal = ActiveModal::None;
                            cx.notify();
                        }),
                    ))
                    .child(primary_btn(
                        "m-stash-ok",
                        t("dialog.save_stash_title"),
                        p,
                        cx,
                        Box::new(move |a, _, cx| {
                            let msg = a.modal_input_1.read(cx).value().to_string();
                            let paths = if selected_only {
                                a.active_tab()
                                    .map(|t| t.selected_files.clone())
                                    .unwrap_or_default()
                            } else {
                                Vec::new()
                            };
                            let opts = StashSaveOptions {
                                message: (!msg.trim().is_empty()).then_some(msg),
                                include_untracked,
                                keep_index,
                                paths,
                            };
                            let busy = a.t("busy.saving_stash").to_string();
                            let ok = a.t("toast.saved_stash").to_string();
                            a.modal = ActiveModal::None;
                            a.run_async_git_op(busy, ok, move |repo| repo.save_stash(&opts), cx);
                        }),
                    )),
            )
            .into_any_element(),
    )
}
